// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    cell::Cell,
    fs::{self, File, FileTimes},
    io::Write,
    os::unix::fs::symlink,
    path::Path,
    time::UNIX_EPOCH,
};

use serde_json::Value;

use super::*;
use crate::role_state::Role;

const RUN: &str = "IX_BOARD_DUE_STOP_TEST_STAGE";
const FILTER: &str =
    "lead::assignment_epoch_tests::due_stop::scoped_stop_refusals_name_the_actual_due_ticket";
const SESSION: &str = "01a2c772-538f-7051-acab-f289829675b0";
const TURN: &str = "01a2c773-fd81-7fb1-ae9d-ac63b1ea3f44";
const CLOSED_TICKET: &str = "SWM-1391";
const EARLIER_TICKET: &str = "SWM-1390";
const MERGE_COMMIT: &str = "489aab3934df97088a55bea2eee58f288b7ddf6a";
const MERGE_REPO: &str = "agent-ix/qualification";
const MARKER: &str = "B1_NATIVE_WORKER ";

#[test]
#[trace("FR-057-AC-26", "FR-057-AC-27")]
fn scoped_stop_refusals_name_the_actual_due_ticket() {
    let policy = crate::lead::declared_policy::embedded().unwrap();
    if !policy
        .rule_ids()
        .any(|rule| rule == "LaneStopDeclarationRequired")
    {
        return;
    }
    match std::env::var(RUN).as_deref() {
        Ok("callback") => {
            let target = crate::lead::Target {
                program: PROGRAM.into(),
                lane: LANE.into(),
            };
            let stop = crate::lead::ScopedStop {
                target: &target,
                authority: None,
                assignment_file: None,
                hosted_openshell_authority: None,
                assignment_harness: None,
                role: Some(Role::CodeLead),
            };
            assert!(stop.managed_code_lead());
            let answer = stop.worker(Instant::now() + Duration::from_secs(7), None);
            println!("{MARKER}{answer}");
        }
        Ok("native-parent") => native_parent_fixture(false),
        Ok("declared-parent") => native_parent_fixture(true),
        _ => {
            run_native_fixture(false);
            if policy.verified_merge_trigger_facts().is_some() {
                run_native_fixture(true);
            }
        }
    }
}

fn run_native_fixture(declared: bool) {
    let root = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let server = PrivateRedis::start(root.path());
    let path = root.path();
    let role = path.join("role");
    fs::create_dir_all(path.join(".codex/sessions")).unwrap();
    for directory in [
        role.clone(),
        role.join("sessions"),
        role.join(".role-bin"),
        path.join("bin"),
    ] {
        fs::create_dir(&directory).unwrap();
        fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let socket = path.join("private-herdr.sock");
    let mut hooks = vec!["board_stop", "herdr_session", "relay"];
    if declared {
        hooks.push("child_dispatch");
    }
    protected_file(
        &role.join(".codex-role-lane.json"),
        &json!({
            "program":PROGRAM, "lane":LANE, "role":"code_lead", "socket":socket,
            "hooks":hooks,
        })
        .to_string(),
    );
    let board = std::env::current_exe().unwrap();
    symlink(&board, role.join(".role-bin/ix-board")).unwrap();
    protected_file(&role.join("hooks.json"), &json!({"hooks":{"Stop":[{"hooks":[{
                "command":format!("'{}' lead stop --program {PROGRAM} --lane '{LANE}' --enforce --require-halt --role-state code_lead", board.display()),
                "timeout":8, "type":"command"
            }]}]}}).to_string());
    protected_file(&path.join("board.toml"), "");
    // Supply external reads. The registered binding, assignment,
    // native ancestry, rollout and adopted case are checked normally.
    install_provider_fixture(path);
    let cache = path.join("tracker-tripwire.sqlite3");
    protected_file(&cache, "a tracker read must not enter this path");
    let cache_file = File::open(&cache).unwrap();
    cache_file
        .set_times(FileTimes::new().set_accessed(UNIX_EPOCH))
        .unwrap();
    let untouched = cache_file.metadata().unwrap().accessed().unwrap();
    let result = Command::new(board)
        .args(["--exact", FILTER, "--nocapture"])
        .current_dir(path)
        .env(
            RUN,
            if declared {
                "declared-parent"
            } else {
                "native-parent"
            },
        )
        .env("HOME", path)
        .env("PATH", path.join("bin"))
        .env("CODEX_HOME", role)
        .env_remove("CODEX_THREAD_ID")
        .env("HERDR_SOCKET_PATH", socket)
        .env("HERDR_PANE_ID", "w1:p1")
        .env("IX_RELAY_URL", &server.url)
        .env("IX_RELAY_PREFIX", PREFIX)
        .env("IX_RELAY_MACHINE", "host-c")
        .env("IX_RELAY_CONFIG", path.join("absent-relay.toml"))
        .env("IX_BOARD_CONFIG_PATH", path.join("board.toml"))
        .env("IX_BOARD_LEDGER_PATH", path.join("fleet.sqlite3"))
        .env("IX_BOARD_CACHE_PATH", &cache)
        .env_remove("LINEAR_API_KEY")
        .env_remove("LINEAR_API_TOKEN")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        cache_file.metadata().unwrap().accessed().unwrap(),
        untouched
    );
}

fn protected_file(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
}

fn install_provider_fixture(root: &Path) {
    let source = root.join("work_fixture.rs");
    protected_file(
        &source,
        r#"
        fn main() -> std::io::Result<()> {
            let mut args = std::env::args();
            let command = args.next().unwrap();
            let args = args.collect::<Vec<_>>();
            let response = match std::path::Path::new(&command).file_name().unwrap().to_str() {
                Some("agent-msg") => {
                    assert_eq!(args, ["work", "snapshot"]);
                    "work"
                }
                Some("gh") => {
                    assert_eq!(args, ["api", "--hostname", "github.com",
                        "repos/agent-ix/qualification/pulls/8", "--jq",
                        "{repository:.base.repo.full_name,number,merged,merged_at,merge_commit_sha}"]);
                    "merge"
                }
                _ => unreachable!("unexpected provider command"),
            };
            std::io::copy(&mut std::fs::File::open(response)?, &mut std::io::stdout())?;
            Ok(())
        }
    "#,
    );
    let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let output = Command::new(compiler)
        .arg("--edition=2024")
        .arg(&source)
        .arg("-o")
        .arg(root.join("bin/agent-msg"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    symlink("agent-msg", root.join("bin/gh")).unwrap();
}

fn native_parent_fixture(declared: bool) {
    let url = std::env::var("IX_RELAY_URL").unwrap();
    let mut relay = Relay::connect(&url, Duration::from_secs(2))
        .unwrap()
        .with_prefix(PREFIX);
    let binding = registered_binding(&mut relay, SESSION);
    let policy = crate::lead::declared_policy::embedded().unwrap();
    let has_close = declared && policy.verified_merge_trigger_facts().is_some();
    let mut ordered_tickets = vec![EARLIER_TICKET, TICKET];
    if has_close {
        ordered_tickets.insert(0, CLOSED_TICKET);
    }
    let refs = ordered_tickets
        .iter()
        .map(|ticket| ScopeRef {
            kind: ScopeRefKind::Ticket,
            id: (*ticket).into(),
            label: None,
        })
        .collect::<Vec<_>>();
    let program: crate::program_review::ProgramScope = serde_json::from_value(json!({
        "version":1,"program":PROGRAM,"coordinator":COORDINATOR,
        "lanes":[{"address":LANE,"slots":1}],
        "repos":[{"name":MERGE_REPO,"purpose":"exact fixture merge source"}],
        "scope":{"refs":refs,"set_by":COORDINATOR,"set_at_ms":42}
    }))
    .unwrap();
    relay
        .put_program_doc(PROGRAM, None, &program.to_body().unwrap(), COORDINATOR)
        .unwrap();
    let settings = crate::settings_value().unwrap();
    let (fleet, program) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(PROGRAM),
        WhenRelayUnreachable::Refuse,
    )
    .unwrap();
    let program = program.unwrap();
    let mut ledger = AssignSink::resolve(&fleet).unwrap();
    let (_, _, mut tracker) = super::super::tests::fixture();
    let mut issue = tracker.issues.remove(0);
    issue.identifier = TICKET.into();
    issue.state = "Coding".into();
    issue.state_name = "Coding".into();
    issue.state_type = crate::WorkflowStateType::Started;
    let mut earlier = issue.clone();
    earlier.id = crate::IssueId("earlier-building-case".into());
    earlier.identifier = EARLIER_TICKET.into();
    let mut batch = crate::IssueBatch {
        issues: vec![earlier, issue],
        missing: vec![],
        complete: true,
    };
    if has_close {
        let mut closed = batch.issues[0].clone();
        closed.id = crate::IssueId("10000000-0000-4000-8000-000000000008".into());
        closed.identifier = CLOSED_TICKET.into();
        batch.issues.insert(0, closed);
    }
    let request = AssignRequest::new(
        LANE.into(),
        refs,
        None,
        COORDINATOR,
        Some(COORDINATOR.into()),
    );
    let caller = AssignCaller::new(&binding.machine, Some(COORDINATOR.parse().unwrap()));
    let assigned = assign(&mut relay, &mut ledger, &request, &batch, &caller).unwrap();
    assert!(assigned.succeeded(), "{assigned:?}");
    let now_ms = relay.relay_now_ms().unwrap();
    let work = relay.work_snapshot(&binding, now_ms).unwrap();
    assert_eq!(work.scope.as_ref().unwrap().refs[0].id, ordered_tickets[0]);
    let work_path = std::env::current_dir().unwrap().join("work");
    protected_file(&work_path, &serde_json::to_string(&work).unwrap());
    assert_eq!(
        crate::agents::lead_eval::child_dispatch_enabled(PROGRAM, &work.binding).unwrap(),
        declared
    );
    if !declared {
        let cache = Path::new("ordinary-control-cache.sqlite3");
        protected_file(cache, "ordinary path must consult tracker cache");
        let answer = invoke_stop_at(&done_declarations(&ordered_tickets), Some(cache));
        let reason = answer["reason"].as_str().unwrap();
        assert!(reason.contains("tracker cache unavailable"), "{reason}");
        assert!(
            !reason.contains("Protected due-ticket authority"),
            "{reason}"
        );
    }
    let assignment = epochs::read_assignment_revision(&work).unwrap();
    let evidence = vec!["relay:protected-assignment".into()];
    let mut cases = CaseStore::for_fleet(&fleet).unwrap();
    let observed = native::fixture(&work, vec![]);
    let target = adopt::VerifiedTarget {
        work: &work,
        native: &observed,
        assignment: &assignment,
        now_ms,
    };
    let mut adopt = |ticket, state| {
        cases
            .adopt_case(
                policy,
                &program,
                COORDINATOR,
                &adopt::Request {
                    lane: LANE,
                    ticket,
                    state,
                    evidence: &evidence,
                },
                &target,
            )
            .unwrap()
    };
    adopt(EARLIER_TICKET, "Building");
    let case = adopt(TICKET, "Assigned");
    if has_close {
        settle_first_case(&mut cases, policy, &program, &target);
    }

    let mut connection = redis::Client::open(url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let halt =
        format!(r#"HALT {{"ticket":"{TICKET}","state":"done","evidence":"unverified-example"}}"#);
    for (message, expected) in [
        (halt.clone(), "ROLE_STATE declaration is missing"),
        (format!("ROLE_STATE {{broken}}\n{halt}"), "ROLE_STATE declaration is malformed or unusable"),
        (format!("ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"working\",\"result\":\"unknown\",\"next_move\":null}}\n{halt}"),
            "The case state is unknown."),
        ("ROLE_STATE {\"role\":\"code_lead\",\"state\":\"closed\",\"result\":\"terminal\",\"next_move\":null}\nHALT {\"state\":\"done\",\"evidence\":\"no-ticket\"}".into(),
            "A separate plain HALT declaration with the due ticket is required."),
        (format!("ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"closed\",\"result\":\"terminal\",\"next_move\":null}}\nHALT {{\"ticket\":\"{EARLIER_TICKET}\",\"state\":\"done\",\"evidence\":\"different-ticket\"}}"),
            "A separate plain HALT declaration with the due ticket is required."),
    ] {
        let answer = invoke_stop(&message);
        assert_eq!(answer["decision"], "block", "{answer}");
        let reason = answer["reason"].as_str().unwrap();
        assert!(reason.contains(expected), "{reason}");
        assert!(reason.contains(&format!("Due ticket {TICKET}.")), "{reason}");
        assert!(!reason.contains(&format!("Due ticket {EARLIER_TICKET}.")), "{reason}");
        assert!(!reason.contains(&format!("Due ticket {CLOSED_TICKET}.")), "{reason}");
        assert!(reason.contains(r#"ROLE_STATE {"role":"code_lead","state":"<verified role state>""#), "{reason}");
        assert!(reason.contains(&format!(r#"HALT {{"ticket":"{TICKET}","state":"<verified Stop disposition>""#)), "{reason}");
        let audit = latest_stop(&mut connection);
        assert_eq!(audit["facts"]["assignment"]["ticket"], TICKET, "{audit}");
        assert_eq!(audit["facts"]["assignment"]["scope_revision"], assignment.revision);
        assert_eq!(audit["facts"]["assignment"]["since_ms"], assignment.set_at_ms);
        let tickets = audit["facts"]["assignment"]["tickets"].as_object().unwrap();
        assert!(tickets.keys().eq(assignment.tickets.keys()), "{tickets:?}");
        assert_eq!(tickets[TICKET]["ticket_epoch_ms"], case.assignment_epoch_ms);
        assert_eq!(tickets[TICKET]["case_id"], case.case_id);
        assert_eq!(tickets[TICKET]["case_revision"], case.revision);
        assert_eq!(tickets[EARLIER_TICKET]["ticket_epoch_ms"], assignment.tickets[EARLIER_TICKET]);
        if has_close {
            assert_eq!(tickets[CLOSED_TICKET]["case_revision"], 3);
        }
        assert!(tickets[TICKET].get("active_build").is_none());
        assert_eq!(audit["facts"]["decision_inputs"]["evidence_unavailable"], false);
        assert_eq!(audit["facts"]["scoped_declaration_decision"]["rule_id"], "LaneStopDeclarationRequired");
        assert_eq!(audit["facts"]["halt_verification"], "skipped");
        assert_eq!(audit["facts"]["tracker_read"], "none");
        assert_eq!(audit["action"], "refuse");
    }

    redis::cmd("HDEL")
        .arg(epochs::scope_versions_key(PREFIX))
        .arg(format!("epoch:{}", LANE.to_lowercase()))
        .exec(&mut connection)
        .unwrap();
    let answer = invoke_stop(&halt);
    assert_eq!(answer["decision"], "block", "{answer}");
    let reason = answer["reason"].as_str().unwrap();
    assert!(
        reason.contains("protected Relay ticket assignment epoch is unavailable"),
        "{reason}"
    );
    assert!(
        !reason.contains(&format!("Due ticket {TICKET}.")),
        "{reason}"
    );
    let audit = latest_stop(&mut connection);
    assert_eq!(audit["facts"]["assignment"], Value::Null);
    assert_eq!(
        audit["facts"]["scoped_declaration_decision"]["rule_id"],
        "LaneStopDeclarationAuthorityRequired"
    );
    assert_eq!(audit["facts"]["tracker_read"], "none");
}

fn invoke_stop(message: &str) -> Value {
    invoke_stop_at(message, None)
}

fn invoke_stop_at(message: &str, cache: Option<&Path>) -> Value {
    let role = std::path::PathBuf::from(std::env::var_os("CODEX_HOME").unwrap());
    let rollout = role
        .join("sessions")
        .join(format!("rollout-2026-12-30T06-54-48-{SESSION}.jsonl"));
    let records = [
        json!({"type":"session_meta","payload":{"id":SESSION,"source":"cli"}}),
        json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}}),
        json!({"type":"turn_context","payload":{"turn_id":TURN}}),
        json!({"type":"event_msg","payload":{"type":"item_completed","turn_id":TURN,"item":{"type":"UserMessage"}}}),
        json!({"type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer",
            "id":"native-assistant-final","content":[{"type":"output_text","text":message}]}}),
    ];
    protected_file(
        &rollout,
        &(records.map(|record| record.to_string()).join("\n") + "\n"),
    );
    let event = json!({"hook_event_name":"Stop","stop_hook_active":false,"session_id":SESSION,
        "turn_id":TURN,"transcript_path":rollout,"last_assistant_message":message});
    let mut command = Command::new(std::env::current_exe().unwrap());
    if let Some(cache) = cache {
        command.env("IX_BOARD_CACHE_PATH", cache);
    }
    let mut callback = command
        .args(["--exact", FILTER, "--nocapture"])
        .env(RUN, "callback")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    callback
        .stdin
        .take()
        .unwrap()
        .write_all(event.to_string().as_bytes())
        .unwrap();
    let output = callback.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let (_, response) = text.split_once(MARKER).unwrap();
    serde_json::from_str(response.lines().next().unwrap()).unwrap()
}

fn settle_first_case(
    cases: &mut CaseStore,
    policy: &crate::lead::declared_policy::Policy,
    program: &crate::program_registry::ProgramDefinition,
    target: &adopt::VerifiedTarget<'_>,
) {
    let first_due_stop = || {
        let premature = done_declarations(&[CLOSED_TICKET, EARLIER_TICKET, TICKET]);
        for (message, failure) in [
            (
                "The lead has an unresolved case.",
                "ROLE_STATE declaration is missing",
            ),
            (
                premature.as_str(),
                "HALT cannot discharge the current protected closure obligation",
            ),
        ] {
            let answer = invoke_stop(message);
            assert_eq!(answer["decision"], "block", "{answer}");
            let reason = answer["reason"].as_str().unwrap();
            assert!(reason.contains(failure), "{reason}");
            assert!(
                reason.contains(&format!("Due ticket {CLOSED_TICKET}.")),
                "{reason}"
            );
            assert!(
                !reason.contains(&format!("Due ticket {TICKET}.")),
                "{reason}"
            );
        }
    };
    let evidence = [format!("github:{MERGE_REPO}#8@{MERGE_COMMIT}")];
    let adopted = cases
        .adopt_case(
            policy,
            program,
            COORDINATOR,
            &adopt::Request {
                lane: LANE,
                ticket: CLOSED_TICKET,
                state: "Merged",
                evidence: &evidence,
            },
            target,
        )
        .unwrap();
    first_due_stop();
    protected_file(
        Path::new("merge"),
        &json!({"repository":MERGE_REPO, "number":8, "merged":true,
            "merged_at":"1970-01-01T00:00:01Z", "merge_commit_sha":MERGE_COMMIT})
        .to_string(),
    );
    let merged = cases
        .corroborate_recorded_merge(program, &adopted, target.now_ms, || Ok(()))
        .unwrap()
        .unwrap();
    first_due_stop();
    let completed = Cell::new(None);
    let closed = cases
        .close_exact_case(
            policy,
            &merged,
            LANE,
            None,
            adopt::CloseSources {
                check_authority: || Ok(()),
                read_tracker: || {
                    Ok(crate::tracker::ExactCompletion {
                        issue_id: "10000000-0000-4000-8000-000000000008".into(),
                        completed_at_ms: completed.get(),
                    })
                },
                complete_tracker: |issue_id: &str, _| {
                    completed.set(Some(target.now_ms));
                    Ok(crate::tracker::ExactCloseAcknowledgment {
                        issue_id: issue_id.into(),
                        ticket: CLOSED_TICKET.into(),
                        completed_at_ms: target.now_ms,
                    })
                },
                now_ms: || target.now_ms,
            },
        )
        .unwrap();
    assert!(adopt::verified_close_for_case(&closed));
}

fn done_declarations(tickets: &[&str]) -> String {
    let role =
        r#"ROLE_STATE {"role":"code_lead","state":"closed","result":"terminal","next_move":null}"#;
    let declarations = tickets.iter().map(|ticket| {
        format!(r#"HALT {{"ticket":"{ticket}","state":"done","evidence":"unverified"}}"#)
    });
    std::iter::once(role.to_owned())
        .chain(declarations)
        .collect::<Vec<_>>()
        .join("\n")
}

fn latest_stop(connection: &mut redis::Connection) -> Value {
    let rows: Vec<(String, Vec<String>)> = redis::cmd("XREVRANGE")
        .arg(format!(
            "{PREFIX}board:halt:events:v1:{}",
            PROGRAM.to_lowercase()
        ))
        .arg(&["+", "-", "COUNT", "4"])
        .query(connection)
        .unwrap();
    rows.into_iter()
        .find_map(|(_, fields)| {
            let (first, remaining) = fields.split_first()?;
            assert_eq!(first, "data");
            let entry: Value = serde_json::from_str(remaining.first()?).unwrap();
            let event = &entry["event"];
            (event["decision_point"] == "stop_legitimacy").then(|| event.clone())
        })
        .unwrap()
}
