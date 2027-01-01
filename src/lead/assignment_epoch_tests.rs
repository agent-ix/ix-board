// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Real assignment producer through protected adoption and declared lead evaluation.

use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use ix_trace_rs::trace;
use relay_core::{AgentName, HerdrPlaceIds, Place, Registration, Relay, work::WorkBinding};
use serde_json::json;

use super::{epochs, native};
use crate::fleet::assign::{AssignCaller, AssignRequest, assign};
use crate::fleet::ledger::declared_cases::{CaseStore, adopt};
use crate::fleet::{FleetConfig, WhenRelayUnreachable, ledger::AssignSink};
use crate::work_scope::{ScopeRef, ScopeRefKind};

const LANE: &str = "host-c:SWM:code";
const COORDINATOR: &str = "host-c:SWM:coord";
const PROGRAM: &str = "AIDLC";
const TICKET: &str = "SWM-1389";
const PREFIX: &str = "assignment-epoch:";
const CHILD: &str = "IX_BOARD_ASSIGNMENT_EPOCH_TEST_CHILD";
const TEST: &str =
    "lead::assignment_epoch_tests::fleet_assign_epoch_allows_case_adoption_and_declared_lead_check";
const WAKE_TEST: &str = "lead::codex_wake::tests::declared_build_watcher_rebinds_pinned_relay_and_refuses_actual_lease_expiry";

#[cfg(target_os = "linux")]
mod due_stop;

pub(super) struct PrivateRedis {
    child: Child,
    pub(super) url: String,
}

impl PrivateRedis {
    pub(super) fn start(directory: &std::path::Path) -> Self {
        let socket = directory.join("redis.sock");
        let child = Command::new("redis-server")
            .args(["--port", "0", "--unixsocket"])
            .arg(&socket)
            .args([
                "--unixsocketperm",
                "700",
                "--save",
                "",
                "--appendonly",
                "no",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("native redis-server is required for the assignment epoch regression");
        let mut server = Self {
            child,
            url: format!("redis+unix://{}", socket.display()),
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Ok(mut connection) =
                redis::Client::open(server.url.as_str()).and_then(|client| client.get_connection())
                && redis::cmd("PING")
                    .query::<String>(&mut connection)
                    .is_ok_and(|reply| reply == "PONG")
            {
                return server;
            }
            assert!(
                server.child.try_wait().unwrap().is_none(),
                "private Redis exited"
            );
            assert!(
                Instant::now() < deadline,
                "private Redis did not become ready"
            );
            std::thread::yield_now();
        }
    }
}

impl Drop for PrivateRedis {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
#[trace("FR-035-AC-26", "FR-057-AC-23")]
fn fleet_assign_epoch_allows_case_adoption_and_declared_lead_check() {
    if std::env::var(CHILD).as_deref() == Ok("1") {
        assigned_case_scenario();
        return;
    }
    let directory = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let server = PrivateRedis::start(directory.path());
    let settings = directory.path().join("board.toml");
    std::fs::write(&settings, "").unwrap();
    for filter in [TEST, WAKE_TEST] {
        let mut command = Command::new(std::env::current_exe().unwrap());
        let output = command
            .args(["--exact", filter, "--nocapture", "--test-threads=4"])
            .env(CHILD, "1")
            .env("IX_RELAY_URL", &server.url)
            .env("IX_RELAY_TEST_URL", &server.url)
            .env("IX_RELAY_PREFIX", PREFIX)
            .env("IX_RELAY_MACHINE", "host-c")
            .env("IX_RELAY_CODEX_WAKE_ROUTE", "scoped")
            .env(
                "IX_RELAY_CONFIG",
                directory.path().join("absent-relay.toml"),
            )
            .env("IX_BOARD_CONFIG_PATH", &settings)
            .env(
                "IX_BOARD_LEDGER_PATH",
                directory.path().join("fleet.sqlite3"),
            )
            .env("HOME", directory.path())
            .env("XDG_STATE_HOME", directory.path())
            .env_remove("LINEAR_API_KEY")
            .env_remove("LINEAR_API_TOKEN")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "isolated {filter} failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        println!("{}", String::from_utf8_lossy(&output.stdout));
    }
}

fn registered_binding(relay: &mut Relay, session: &str) -> WorkBinding {
    let machine = "host-c".parse().unwrap();
    let session: relay_core::SessionId = session.parse().unwrap();
    let now = relay.relay_now_ms().unwrap();
    let registration = Registration {
        name: AgentName::for_session(&machine, &session),
        machine: machine.clone(),
        kind: "codex".into(),
        session_id: Some(session.clone()),
        cwd: None,
        codex_home: None,
        herdr_pane: Some("w1:p1".parse().unwrap()),
        place: Some(Place {
            workspace: "SWM".into(),
            tab: "code".into(),
            herdr_ids: Some(HerdrPlaceIds {
                workspace: "w1".parse().unwrap(),
                tab: "w1:t1".parse().unwrap(),
                pane: "w1:p1".parse().unwrap(),
                session_id: session.clone(),
                verified_at_ms: now,
            }),
        }),
        last_seen_ms: now,
    };
    relay.register(&registration).unwrap();
    WorkBinding {
        machine,
        pane: registration.herdr_pane.unwrap(),
        session,
        process_id: std::process::id(),
        kind: "codex".into(),
        address: LANE.into(),
    }
}

fn assigned_case_scenario() {
    let url = std::env::var("IX_RELAY_URL").unwrap();
    let mut relay = Relay::connect(&url, Duration::from_secs(2))
        .unwrap()
        .with_prefix(PREFIX);
    let binding = registered_binding(&mut relay, "assignment-epoch-native-boundary");
    let program: crate::program_review::ProgramScope = serde_json::from_value(json!({
        "version":1,"program":PROGRAM,"coordinator":COORDINATOR,
        "lanes":[{"address":LANE,"slots":1}],
        "scope":{"refs":[{"kind":"ticket","id":TICKET}],"set_by":COORDINATOR,"set_at_ms":42}
    }))
    .unwrap();
    relay
        .put_program_doc(PROGRAM, None, &program.to_body().unwrap(), COORDINATOR)
        .unwrap();
    let settings = crate::settings_value().unwrap();
    let (fleet, definition) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(PROGRAM),
        WhenRelayUnreachable::Refuse,
    )
    .unwrap();
    let definition = definition.unwrap();
    let mut ledger = AssignSink::resolve(&fleet).unwrap();
    let (_, _, mut tracker) = super::tests::fixture();
    let mut issue = tracker.issues.remove(0);
    issue.identifier = TICKET.into();
    issue.state = "Coding".into();
    issue.state_name = "Coding".into();
    issue.state_type = crate::WorkflowStateType::Started;
    tracker.issues = vec![issue.clone()];
    let batch = crate::IssueBatch {
        issues: vec![issue],
        missing: Vec::new(),
        complete: true,
    };
    let request = AssignRequest::new(
        LANE.into(),
        vec![ScopeRef {
            kind: ScopeRefKind::Ticket,
            id: TICKET.into(),
            label: None,
        }],
        None,
        COORDINATOR,
        Some(COORDINATOR.into()),
    );
    let caller = AssignCaller::new(&binding.machine, Some(COORDINATOR.parse().unwrap()));
    let assigned = assign(&mut relay, &mut ledger, &request, &batch, &caller).unwrap();
    assert!(assigned.succeeded(), "{assigned:#?}");
    let now = relay.relay_now_ms().unwrap();
    let work = relay.work_snapshot(&binding, now).unwrap();
    assert_eq!(
        work.scope.as_ref().unwrap().set_at_ms,
        assigned.scope_set_at_ms
    );
    let mut raw = redis::Client::open(url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let key = epochs::scope_versions_key(PREFIX);
    let (revision, record) = epochs::read_scope_version(&mut raw, &key, LANE).unwrap();
    let record = record.expect("the real fleet assign writer must produce an epoch");
    assert_eq!(revision.as_deref(), Some("1"));
    let persisted: relay_work_wire::AssignmentEpochs = serde_json::from_str(&record).unwrap();
    assert_eq!(persisted.revision, "1");
    assert_eq!(persisted.set_at_ms, assigned.scope_set_at_ms);
    assert_eq!(persisted.tickets.len(), 1);
    assert_eq!(persisted.tickets[TICKET], assigned.scope_set_at_ms);
    let replay = assign(&mut relay, &mut ledger, &request, &batch, &caller).unwrap();
    assert_eq!(replay.scope_set_at_ms, assigned.scope_set_at_ms);
    assert_eq!(
        epochs::read_scope_version(&mut raw, &key, LANE)
            .unwrap()
            .1
            .as_deref(),
        Some(record.as_str())
    );

    // The Linux host-local native inventory is an external boundary fixture on macOS.
    // Epoch reads, adoption, protected case projection and the check attachment stay real.
    let mut sample = native::fixture(&work, Vec::new()).with_epochs(&work);
    sample.declared_children = Some(Ok(super::declared_child::Projection::default()));
    let verified = sample.epochs_for_declared_child(&work).unwrap();
    let assignment = verified.assignment_revision(&work).unwrap();
    assert!(assignment.matches_scope_version(revision.as_deref(), Some(&record)));
    let policy = super::declared_policy::embedded().unwrap();
    let mut cases = CaseStore::for_fleet(&fleet).unwrap();
    let evidence = vec!["relay:real-fleet-assignment".into()];
    let adopted = cases
        .adopt_case(
            policy,
            &definition,
            COORDINATOR,
            &adopt::Request {
                lane: LANE,
                ticket: TICKET,
                state: "Building",
                evidence: &evidence,
            },
            &adopt::VerifiedTarget {
                work: &work,
                native: &sample,
                assignment: &assignment,
                now_ms: now,
            },
        )
        .unwrap();
    assert_eq!(adopted.scope_revision, persisted.revision);
    assert_eq!(adopted.scope_set_at_ms, persisted.set_at_ms);
    assert_eq!(adopted.assignment_epoch_ms, persisted.tickets[TICKET]);
    tracker.fetched_at = now / 1000;
    let mut report = super::evaluate_with_workers(
        LANE,
        definition.scope(),
        &work,
        &tracker,
        now,
        Some(&sample),
    )
    .unwrap();
    report.program_revision = definition.revision();
    super::attach_declared_evaluation(
        &mut report,
        PROGRAM,
        LANE,
        &definition,
        &work,
        Some(&sample),
        None,
        now,
        true,
        false,
    );
    let declared = report.declared_evaluation.unwrap();
    assert_eq!(declared["cases"].as_array().unwrap().len(), 1, "{declared}");
    assert_eq!(declared["cases"][0]["ticket"], TICKET, "{declared}");
    assert_ne!(
        declared["lane"]["rule_id"], "LaneAuthorityRequired",
        "{declared}"
    );
    assert_ne!(
        declared["lane"]["missing_fact"], "assignment_epoch",
        "{declared}"
    );

    let mut partial = persisted.clone();
    partial.tickets.remove(TICKET);
    for invalid in [
        serde_json::to_string(&partial).unwrap(),
        serde_json::to_string(&relay_work_wire::AssignmentEpochs {
            revision: "stale".into(),
            ..persisted
        })
        .unwrap(),
    ] {
        let _: usize =
            redis::Commands::hset(&mut raw, &key, "epoch:host-c:swm:code", invalid).unwrap();
        assert!(epochs::read_assignment_revision(&work).is_none());
        assert!(
            native::fixture(&work, Vec::new())
                .with_epochs(&work)
                .epochs_for_declared_child(&work)
                .is_err()
        );
    }
    let _: usize = redis::Commands::hdel(&mut raw, &key, "epoch:host-c:swm:code").unwrap();
    assert!(epochs::read_assignment_revision(&work).is_none());
    assert!(
        native::fixture(&work, Vec::new())
            .with_epochs(&work)
            .epochs_for_declared_child(&work)
            .is_err()
    );
}

#[test]
#[trace("FR-035-AC-26", "FR-057-AC-23")]
fn persisted_epoch_compatibility_does_not_relax_the_protected_assignment_revision() {
    let canonical = json!({"revision":"1","set_at_ms":42,"tickets":{(TICKET):42}});
    let mut extended = canonical.clone();
    extended["future_field"] = json!(true);
    let record: epochs::Epochs = serde_json::from_value(extended.clone()).unwrap();
    assert_eq!(record.since(TICKET, 99), 42);
    assert!(serde_json::from_value::<epochs::AssignmentRevision>(extended).is_err());
    assert!(serde_json::from_value::<epochs::AssignmentRevision>(canonical.clone()).is_ok());
    for field in ["revision", "set_at_ms", "tickets"] {
        let mut missing = canonical.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<epochs::Epochs>(missing.clone()).is_err(),
            "{field}"
        );
        assert!(
            serde_json::from_value::<epochs::AssignmentRevision>(missing).is_err(),
            "{field}"
        );
        let mut wrong = canonical.clone();
        wrong[field] = serde_json::Value::Null;
        assert!(
            serde_json::from_value::<epochs::Epochs>(wrong.clone()).is_err(),
            "{field}"
        );
        assert!(
            serde_json::from_value::<epochs::AssignmentRevision>(wrong).is_err(),
            "{field}"
        );
    }
}
