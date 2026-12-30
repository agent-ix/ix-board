// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#[path = "../src/bin/code_lead_eval/lifecycle/mod.rs"]
mod lifecycle;
#[path = "../src/bin/code_lead_eval/stop.rs"]
#[allow(dead_code)]
mod stop;

use std::path::Path;

use chrono::{DateTime, Utc};
use ix_board::{agents::HerdrAgent, work_scope::Scope};
use ix_trace_rs::trace;
use relay_core::{AgentName, MachineName, Message, SessionId, Target};
use relay_work_wire::Binding;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use lifecycle::{
    Continuity, HookInventory, HookPaths, InitialAssignment, Launch, Native, Progress,
    RestartSample, Wake, evaluate_handoff, evaluate_hooks, evaluate_launch,
    evaluate_recorded_handoffs, evaluate_restart, evaluate_run, evaluate_run_native,
    recorded_permission_profile,
};

const PROGRAM: &str = "AIDLC";
const LANE: &str = "titan:dev:fixture";
const SESSION: &str = "fixture-session";
const HOME: &str = "/fixture/role-home";
const SOCKET: &str = "/fixture/herdr.sock";
const FIRST: &str = "SWM-100";
const NEXT: &str = "SWM-101";
const WORKTREE: &str = "/fixture/swm-101";

type Row = (&'static str, i64, Value);

fn binding(process_id: u32) -> Binding {
    Binding {
        machine: "titan".into(),
        pane: "w1:p1".into(),
        session: SESSION.into(),
        process_id,
        kind: "codex".into(),
        address: LANE.into(),
    }
}

fn rollout(rows: Vec<Row>) -> String {
    [("session_meta", 100, json!({"id":SESSION}))]
        .into_iter()
        .chain(rows)
        .enumerate()
        .map(|(ordinal, (kind, time, payload))| {
            let timestamp = DateTime::<Utc>::from_timestamp_millis(time).unwrap();
            json!({"ordinal":ordinal,"timestamp":timestamp,"type":kind,"payload":payload})
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn task(event: &str, turn: &str, at: i64) -> Row {
    (
        "event_msg",
        at,
        json!({"type":event,"turn_id":turn,"root_turn_id":turn}),
    )
}

fn item(turn: &str, at: i64, item: Value) -> Row {
    (
        "event_msg",
        at,
        json!({"type":"item_completed","thread_id":SESSION,"turn_id":turn,
        "started_at_ms":at,"completed_at_ms":at,"item":item}),
    )
}

fn output(turn: &str, at: i64, phase: &str, message: &str) -> Row {
    item(
        turn,
        at,
        json!({"type":"AgentMessage","phase":phase,"content":[{"type":"Text","text":message}]}),
    )
}

fn input(turn: &str, at: i64, message: &str) -> Row {
    item(
        turn,
        at,
        json!({"type":"UserMessage","content":[{"type":"text","text":message}]}),
    )
}

fn board(rows: Vec<Value>) -> Value {
    json!({"program":PROGRAM,"halt_declarations":rows})
}

fn stop(id: &str, at_ms: i64, event: Value) -> Value {
    json!({"id":id,"data":{"program":PROGRAM,"lane":LANE,"session":SESSION,"child":null,
        "attempt":"stop-fixture","observed_ms":at_ms,"event":event}})
}

struct Lead {
    binding: Binding,
    role: Value,
    process: Value,
    agent: HerdrAgent,
}

impl Lead {
    fn new() -> Self {
        Self {
            binding: binding(12),
            role: json!({"role":"code_lead","program":PROGRAM,"lane":LANE,"socket":SOCKET,
                "hooks":["board_stop","herdr_session","relay"]}),
            process: json!({"result":{"process_info":{"pane_id":"w1:p1","foreground_processes":[
                {"pid":12,"name":"codex","cwd":"/fixture/work","argv":["codex","resume","--no-daemon","-s","danger-full-access","-a","never",SESSION]}]}}}),
            agent: serde_json::from_value(json!({"agent":"codex","agent_state":"working",
                "agent_status":"working","agent_session":{"value":SESSION},"pane_id":"w1:p1"}))
            .unwrap(),
        }
    }

    fn launch<'a>(&'a self, rollout: &'a str) -> Launch<'a> {
        Launch {
            program: PROGRAM,
            binding: &self.binding,
            role: &self.role,
            process: &self.process,
            agent: &self.agent,
            workspace: "dev",
            tab: "fixture",
            codex_home: Path::new(HOME),
            herdr_socket: Path::new(SOCKET),
            started_ms: 150,
            observed_ms: 500,
            rollout,
        }
    }
}

fn settings(at: i64, permissions: &str) -> Row {
    (
        "event_msg",
        at,
        json!({"type":"thread_settings_applied","thread_id":SESSION,
        "thread_settings":{"approval_policy":"never","permission_profile":{"type":permissions}}}),
    )
}

#[test]
#[trace("FR-053-AC-5", "FR-053-AC-6")]
fn configured_resume_requires_effective_native_permissions_and_exact_foreground_identity() {
    let lead = Lead::new();
    let valid = rollout(vec![
        task("task_started", "first", 200),
        settings(210, "disabled"),
    ]);
    assert_eq!(evaluate_launch(&lead.launch(&valid)), Ok(()));
    assert_eq!(recorded_permission_profile(&valid, SESSION), Ok(Some(true)));
    let restricted = rollout(vec![
        task("task_started", "first", 200),
        settings(210, "managed"),
    ]);
    assert!(
        evaluate_launch(&lead.launch(&restricted))
            .unwrap_err()
            .contains("applied full access")
    );
    assert_eq!(
        recorded_permission_profile(&restricted, SESSION),
        Ok(Some(false))
    );
    assert_eq!(
        recorded_permission_profile(&rollout(vec![task("task_started", "first", 200)]), SESSION),
        Ok(None)
    );
    let mut foreign = Lead::new();
    foreign.process["result"]["process_info"]["foreground_processes"][0]["pid"] = json!(13);
    assert!(
        evaluate_launch(&foreign.launch(&valid))
            .unwrap_err()
            .contains("verified binding")
    );
}

#[test]
#[trace("FR-053-AC-5", "FR-057-AC-20")]
fn five_canonical_handlers_for_three_facilities_require_a_bound_native_stop() {
    let lead = Lead::new();
    let native = rollout(vec![
        task("task_started", "first", 200),
        item(
            "first",
            320,
            json!({"type":"HookPrompt","fragments":[{"hookRunId":"stop:4:/fixture/role-home/hooks.json","text":"Refused"}]}),
        ),
    ]);
    let paths = HookPaths {
        board: "/tools/ix-board",
        relay: "/tools/agent-msg",
        launcher: "/tools/codex-role-lane",
        association: "/tools/herdr-agent-state.sh",
    };
    let relay = json!({"type":"command","command":"'/tools/agent-msg' hook codex","timeout":2});
    let mut hooks = json!({"hooks":{
        "Stop":[{"hooks":[relay,{"type":"command","command":"'/tools/ix-board' lead stop --program AIDLC --lane 'titan:dev:fixture' --enforce --require-halt --role-state code_lead","timeout":8}]}],
        "UserPromptSubmit":[{"hooks":[relay]}],"PostToolUse":[{"hooks":[relay]}],
        "SessionStart":[{"hooks":[{"type":"command","command":"bash '/tools/codex-role-lane' session-start '/tools/herdr-agent-state.sh' '/tools/agent-msg'","timeout":7}]}]
    }});
    let recorded = board(vec![stop(
        "315-0",
        315,
        json!({"decision_point":"stop_legitimacy","stage":"computed"}),
    )]);
    let request = json!({"id":2,"method":"hooks/list","params":{"threadId":SESSION}});
    let mut handlers = Vec::new();
    for (local, wire) in [
        ("Stop", "stop"),
        ("UserPromptSubmit", "userPromptSubmit"),
        ("PostToolUse", "postToolUse"),
        ("SessionStart", "sessionStart"),
    ] {
        for handler in hooks["hooks"][local][0]["hooks"].as_array().unwrap() {
            handlers.push(json!({"eventName":wire,"command":handler["command"],"timeoutSec":handler["timeout"],
                "source":"user","sourcePath":"/fixture/role-home/hooks.json","handlerType":"command",
                "enabled":true,"trustStatus":"trusted","async":false}));
        }
    }
    let response = json!({"id":2,"result":{"data":[{"cwd":"/fixture/work","errors":[],"warnings":[],"hooks":handlers}]}});
    let effective = HookInventory {
        request: &request,
        response: &response,
        observed_ms: 330,
    };
    assert_eq!(
        evaluate_hooks(&lead.launch(&native), &paths, &hooks, &effective, &recorded),
        Ok(())
    );
    assert!(
        evaluate_hooks(
            &lead.launch(&native),
            &paths,
            &hooks,
            &effective,
            &board(vec![])
        )
        .unwrap_err()
        .contains("no native main Stop")
    );
    let mut extra = response.clone();
    extra["result"]["data"][0]["hooks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"enabled":true,"source":"project","trustStatus":"trusted"}));
    let inventory = HookInventory {
        request: &request,
        response: &extra,
        observed_ms: 330,
    };
    assert!(
        evaluate_hooks(&lead.launch(&native), &paths, &hooks, &inventory, &recorded)
            .unwrap_err()
            .contains("extra, duplicate or untrusted effective hook")
    );
    hooks["hooks"]["PreToolUse"] = json!([{"hooks":[relay]}]);
    assert!(
        evaluate_hooks(&lead.launch(&native), &paths, &hooks, &effective, &recorded)
            .unwrap_err()
            .contains("canonical hook facilities")
    );
}

#[test]
#[trace("FR-062-AC-1", "FR-062-AC-2", "FR-058-AC-2")]
fn restart_retains_the_original_request_and_reestablishes_its_supervision() {
    let actual: Value =
        serde_json::from_str(include_str!("fixtures/swm1474-real-failures.json")).unwrap();
    let ticket = actual["A3"]["ticket"].as_str().unwrap();
    let old = binding(12);
    let new = binding(13);
    let request = "fixture-store:r42";
    let digest = format!("{:x}", Sha256::digest(request));
    let builds = json!({"requests":[{"request_id":request,"ticket":ticket,"owner":LANE,
        "lifecycle_state":"running","running_at_ms":150,"suspect":false}]});
    let active = RestartSample {
        binding: Some(&old),
        ix_build: &builds,
        at_ms: 200,
    };
    let fresh = RestartSample {
        binding: Some(&new),
        ix_build: &builds,
        at_ms: 300,
    };
    let watcher = json!({"program":PROGRAM,"complete":true,"recovery":[{"lane":LANE,"ticket":ticket,
        "outcome":"WAIT_REGISTERED","codex_wake":{"attempt_sha256":digest,"recipient":new,
            "expires_at_ms":450,"request":{"version":1,"program":PROGRAM,"program_revision":1,
                "lane":LANE,"scope_set_at_ms":90,"ticket":ticket,"ticket_epoch_ms":90,
                "attempt_sha256":digest,"queued_at_ms":130,"running_at_ms":150,"observed_at_ms":280}}}]});
    assert_eq!(
        evaluate_restart(PROGRAM, ticket, request, &active, &fresh, 250, &watcher),
        Ok(())
    );
    let mut incomplete = watcher.clone();
    incomplete["complete"] = json!(false);
    assert!(
        evaluate_restart(PROGRAM, ticket, request, &active, &fresh, 250, &incomplete)
            .unwrap_err()
            .contains("frame is incomplete or out of scope")
    );
    let mut competing = watcher.clone();
    competing["recovery"]
        .as_array_mut()
        .unwrap()
        .push(json!({"lane":LANE,"ticket":ticket,"outcome":"UNKNOWN"}));
    assert!(
        evaluate_restart(PROGRAM, ticket, request, &active, &fresh, 250, &competing)
            .unwrap_err()
            .contains("competing observations for the lane")
    );
    let lost = RestartSample {
        binding: None,
        ix_build: &builds,
        at_ms: 300,
    };
    let original_error =
        evaluate_restart(PROGRAM, ticket, request, &active, &lost, 250, &watcher).unwrap_err();
    assert!(original_error.contains(ticket) && original_error.contains("ended supervision"));
    let mut stale_watcher = watcher;
    stale_watcher["recovery"][0]["codex_wake"]["recipient"] = serde_json::to_value(&old).unwrap();
    assert!(
        evaluate_restart(
            PROGRAM,
            ticket,
            request,
            &active,
            &fresh,
            250,
            &stale_watcher
        )
        .unwrap_err()
        .contains("did not supervise the original")
    );
}

fn recovery_message(ticket: &str, time: i64) -> Message {
    Message {
        from: "ix-board-recovery".parse().unwrap(),
        to: Target::Agent(LANE.parse().unwrap()),
        text: format!("Recheck {PROGRAM} {ticket}"),
        sent_at_ms: time,
        forwarded: false,
        assignment: None,
    }
}

fn receipts(message: &Message, since: i64, through: i64) -> Value {
    let machine = MachineName::new("titan").unwrap();
    let session: SessionId = SESSION.parse().unwrap();
    let target = AgentName::for_session(&machine, &session);
    let receipt = |outcome, at| {
        json!({"event":{
        "original_id":"1-0/1","attempt_id":"native-injection","target":target.as_str(),
        "sender":"ix-board-recovery","outcome":outcome,"evidence":"codex_queued","observed_at_ms":at}})
    };
    json!({"complete":true,"has_more":false,"covered_since_ms":since,"covered_until_ms":through,
        "events":[receipt("delivered",message.sent_at_ms+1),receipt("acknowledged",message.sent_at_ms+5)]})
}

const E1_INIT: &str = "You are the code lead for this lane. Your assignment follows.";

fn native_response_input(turn: &str, at_ms: i64, value: &str) -> Row {
    (
        "response_item",
        at_ms,
        json!({"type":"message","role":"user", "content":[{"type":"input_text","text":value}],
        "internal_chat_message_metadata_passthrough":{"turn_id":turn,"content_item_kinds":["user.text"],
            "content_item_metadata":[{"provenance":{"type":"user"}}]}}),
    )
}

fn fleet_order(scope: &Scope) -> Message {
    let target = AgentName::for_session(
        &MachineName::new("titan").unwrap(),
        &SESSION.parse().unwrap(),
    );
    let from: AgentName = scope.set_by.parse().unwrap();
    let text = format!(
        "ASSIGNMENT for lane {LANE}: work these 2 ticket(s) in order, starting with {FIRST}.\n\n=== 1/2 {FIRST} ===\n\n=== 2/2 {NEXT} ===\n"
    );
    let wire = relay_core::LaneScope::from(scope);
    let digest = serde_json::to_vec(&(
        LANE,
        &wire.refs,
        &wire.description,
        &wire.set_by,
        &from,
        &target,
        &text,
        false,
    ))
    .unwrap();
    Message {
        from,
        to: Target::Agent(LANE.parse().unwrap()),
        text,
        sent_at_ms: 118,
        forwarded: false,
        assignment: Some(Box::new(relay_core::delivery::ManagedAssignmentStamp {
            schema: relay_core::delivery::AssignmentSchema::V1,
            authority: Some(scope.set_by.parse().unwrap()),
            lane: LANE.parse().unwrap(),
            recipient: target,
            session: SESSION.parse().unwrap(),
            revision: 1,
            digest: format!("{:x}", Sha256::digest(digest)),
        })),
    }
}

fn add_fleet_receipts(mut receipts: Value, assigned: &Message) -> Value {
    receipts["covered_since_ms"] = json!(120);
    let target = &assigned.assignment.as_ref().unwrap().recipient;
    receipts["events"].as_array_mut().unwrap().extend([
        ("queued", 120), ("delivered", 205), ("acknowledged", 215),
    ].into_iter().map(|(outcome, at)| json!({"event":{
        "original_id":"2-0/1","target":target.as_str(),"sender":assigned.from.as_str(),
        "outcome":outcome,"attempt_id":"fleet-order","evidence":"codex_queued","observed_at_ms":at
    }})));
    receipts
}

fn stock_launcher_turn(turn: &str, at: i64, workspace: &str) -> [Row; 4] {
    let root = format!("/fixture/{workspace}");
    let proof = format!("{root}/lead-home/.role-bin/launch-proof.NrLwNx9a");
    let command = format!(
        concat!(
            r#"umask 077; resolved=$(command -v ix-board) && target=$(/usr/bin/readlink -e -- "$resolved") && "#,
            r#"relay_resolved=$(command -v agent-msg) && relay_real=$(/usr/bin/readlink -e -- "$relay_resolved") && "#,
            r#"[ "$relay_resolved" = '{root}/lead-home/.role-bin/agent-msg' ] && [ "$relay_real" = '{root}/artifacts/agent-msg' ] && "#,
            r#"printf "%s\\n" "$CODEX_THREAD_ID" "$resolved" "$target" "$relay_resolved" "$relay_real" > '{proof}/pending' "#,
            r#"&& /usr/bin/mv -- '{proof}/pending' '{proof}/readback'"#,
        ),
        root = root,
        proof = proof
    );
    let response = format!(
        "<user_shell_command>\n<command>\n{command}\n</command>\n<result>\nExit code: 0\nDuration: 0.0137 seconds\nOutput:\n\n</result>\n</user_shell_command>"
    );
    [
        task("task_started", turn, at),
        item(
            turn,
            at + 1,
            json!({"type":"CommandExecution","status":"completed","source":"user_shell",
            "exit_code":0,"command":["/bin/bash","-lc",command],"aggregated_output":""}),
        ),
        (
            "response_item",
            at + 2,
            json!({"type":"message","role":"user","content":[{"type":"input_text","text":response}],
            "internal_chat_message_metadata_passthrough":{"turn_id":turn,"content_item_kinds":["shell.user_command"],
            "content_item_metadata":[{"provenance":{"type":"harness","hook":false}}]}}),
        ),
        task("task_complete", turn, at + 3),
    ]
}

#[test]
#[trace("FR-057-AC-5", "FR-057-AC-18", "FR-058-AC-2")]
fn handoff_requires_accepted_completion_then_native_next_work_without_operator_steer() {
    let binding = binding(12);
    let reference = format!(
        "https://github.com/agent-ix/fixture/pull/4@{}",
        "1".repeat(40)
    );
    let halt = json!({"ticket":FIRST,"state":"done","evidence":reference}).to_string();
    let latest = format!("HALT {halt}");
    let result = board(vec![
        stop(
            "370-1",
            370,
            json!({"decision_point":"stop_legitimacy","stage":"computed",
            "answer":"allow","action":"allow","outcome":"allowed","facts":{"assignment":{
                "since_ms":120,"tickets":{(FIRST):{"done":[reference]},(NEXT):{}}}}}),
        ),
        stop(
            "370-0",
            370,
            json!({"outcome":"accepted","digest":format!("{:x}",Sha256::digest(&halt)),
            "declaration":serde_json::from_str::<Value>(&halt).unwrap(),
            "source_evidence":{"kind":"completion","reference":reference,"current":true}}),
        ),
    ]);
    let scope: Scope =
        serde_json::from_value(json!({"set_by":"titan:dev:coordinator","set_at_ms":120,
        "refs":[{"kind":"ticket","id":FIRST},{"kind":"ticket","id":NEXT}]}))
        .unwrap();
    let assigned = fleet_order(&scope);
    let fleet = InitialAssignment {
        original_id: "2-0/1",
        message: &assigned,
    };
    let order_text = assigned.render_delivery_from_at(
        assigned.from.as_str(),
        false,
        relay_core::delivery::AssignmentState::Current,
        Some(204),
    );
    let initial = || {
        stock_launcher_turn("bootstrap", 101, "dev")
            .into_iter()
            .chain([
                task("task_started", "init", 105),
                native_response_input("init", 110, E1_INIT),
                input("init", 111, E1_INIT),
                task("task_complete", "init", 115),
                task("task_started", "first", 200),
                native_response_input("first", 210, &order_text),
            ])
            .collect::<Vec<_>>()
    };
    let next_head = "2".repeat(40);
    let report = json!({"program":PROGRAM,"lane":LANE,"role":"code-lead","native_complete":true,
        "scope_set_at_ms":120,"next":NEXT,"status":"CONTINUE","action":"CONTINUE_TICKET","observed_at_ms":440,
        "gaps":[],"candidates":[{"ticket":NEXT,"action":"CONTINUE_TICKET","already_prompted":false,
            "subject":format!("linear:{NEXT}")}]});
    let progress = Progress {
        scope: &scope,
        completed_ticket: FIRST,
        next_ticket: NEXT,
        next_report: &report,
        next_worktree: Some(Path::new(WORKTREE)),
    };
    let message = recovery_message(NEXT, 424);
    let receipts = add_fleet_receipts(receipts(&message, 399, 490), &assigned);
    let wakes = [Wake {
        original_id: "1-0/1",
        message: &message,
        terminal_frame: None,
    }];
    let work_rows = |turn: &str, path: &str, branch: &str| {
        let command = |at_ms, argv: &[&str], output: &str| {
            item(
                turn,
                at_ms,
                json!({"type":"CommandExecution","status":"completed","exit_code":0,
                    "cwd":path,"command":argv,"aggregated_output":output}),
            )
        };
        let prior_pull = "https://github.com/agent-ix/fixture/pull/5";
        let issue = json!({"complete":true,"missing":[],"issues":[{
            "id":"id","identifier":NEXT,"title":"Fixture","state":"Coding","state_name":"Coding",
            "state_type":"started","team_key":"SWM","priority":0.0,"sort_order":0.0,"blocked_by":[],
            "attachment_urls":[prior_pull],"attachments_complete":true,"pull_requests":[{
                "url":prior_pull,"repo":"fixture","number":5,"status":"merged","draft":false,
                "created_at":null,"merged_at":null,"updated_at":null
            }]
        }]});
        [
            command(
                445,
                &["ix-board", "issues", NEXT, "--json"],
                &issue.to_string(),
            ),
            command(
                450,
                &["git", "worktree", "list", "--porcelain"],
                &format!("worktree {path}\nHEAD {next_head}\nbranch refs/heads/{branch}\n\n"),
            ),
            command(
                460,
                &["git", "remote", "get-url", "origin"],
                "https://github.com/agent-ix/fixture.git",
            ),
            item(
                turn,
                480,
                json!({"type":"FileChange","status":"completed",
                    "changes":{(format!("{path}/code.rs")):{"type":"update","unified_diff":"-old\n+new"}}}),
            ),
        ]
    };
    let build = |text: &str, path: &str, branch: &str| {
        let mut events = initial();
        events.extend([
            output("first", 350, "final_answer", &latest),
            task("task_complete", "first", 400),
            task("task_started", "next", 420),
            native_response_input("next", 430, text),
        ]);
        events.extend(work_rows("next", path, branch));
        rollout(events)
    };
    let run = |native: &str, worktree: &Path, journal: &Value, deliveries: &Value| {
        let progress = Progress {
            next_worktree: Some(worktree),
            ..progress
        };
        evaluate_handoff(
            &Continuity {
                program: PROGRAM,
                binding: &binding,
                rollout: native,
                board: journal,
                receipts: deliveries,
                wakes: &wakes,
            },
            &progress,
            &fleet,
        )
    };
    let recovery = message.render_from("unverified");
    let correct = build(&recovery, WORKTREE, "swm-101-next");
    assert_eq!(
        run(&correct, Path::new(WORKTREE), &result, &receipts),
        Ok(())
    );
    let source = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(source.path(), format!("{correct}\n")).unwrap();
    let recorded = Native::read_file(source.path(), SESSION, 0).unwrap();
    let work: Vec<_> = recorded.work_items().collect();
    assert_eq!(
        work.len(),
        4,
        "streaming must retain ticket, checkout, origin and patch evidence"
    );
    assert_eq!(
        work.iter()
            .filter(|(_, item)| item["type"] == "FileChange")
            .count(),
        1
    );
    assert!(Native::read_file(source.path(), "another-session", 0).is_err());
    let historical = Continuity {
        program: PROGRAM,
        binding: &binding,
        rollout: &correct,
        board: &result,
        receipts: &receipts,
        wakes: &wakes,
    };
    let candidates = [
        Progress {
            next_worktree: Some(Path::new("/fixture/swm-999")),
            ..progress
        },
        Progress { ..progress },
    ];
    assert_eq!(
        evaluate_recorded_handoffs(&historical, &candidates, &fleet, &recorded),
        Ok(1)
    );
    assert!(
        evaluate_recorded_handoffs(
            &historical,
            std::slice::from_ref(&candidates[0]),
            &fleet,
            &recorded,
        )
        .is_err()
    );
    let mut competing = result.clone();
    let mut refused = stop(
        "371-0",
        371,
        json!({"decision_point":"stop_legitimacy","stage":"computed","answer":"refuse"}),
    );
    refused["data"]["attempt"] = json!("competing-stop");
    competing["halt_declarations"]
        .as_array_mut()
        .unwrap()
        .push(refused);
    assert!(
        run(&correct, Path::new(WORKTREE), &competing, &receipts)
            .unwrap_err()
            .contains("no recorded completion")
    );
    let mut wrong_receipts = receipts.clone();
    for row in wrong_receipts["events"].as_array_mut().unwrap() {
        if row["event"]["original_id"] == "1-0/1" {
            row["event"]["target"] = json!(LANE);
        }
    }
    assert!(
        run(&correct, Path::new(WORKTREE), &result, &wrong_receipts)
            .unwrap_err()
            .contains("operator input or unverified recovery")
    );
    let wrong_checkout = "/fixture/swm-999";
    assert!(
        run(
            &build(&recovery, wrong_checkout, "swm-999-unrelated"),
            Path::new(wrong_checkout),
            &result,
            &receipts,
        )
        .unwrap_err()
        .contains("no native work in a verified ticket and candidate checkout")
    );
    assert!(
        run(
            &build("Operator: start the next ticket", WORKTREE, "swm-101-next"),
            Path::new(WORKTREE),
            &result,
            &receipts,
        )
        .unwrap_err()
        .contains("operator input")
    );
    let snapshot = |at, state| {
        json!({"lane":LANE,"observed_ms":at,"data":{
        "scope_set_at_ms":120,"tickets":{(FIRST):{"tracker":state},(NEXT):{"tracker":"started"}}}})
    };
    let observed = json!({"program":PROGRAM,"observations":[snapshot(380,"completed"),snapshot(310,"started")]});
    let mut same_turn = initial();
    let batch = format!(
        "git status --porcelain; linear issue update {FIRST} --state=\"Done\" && git status --short"
    );
    same_turn.push(item("first", 340, json!({"type":"CommandExecution","source":"unified_exec_startup",
        "status":"completed","exit_code":0,"command":["/bin/bash","-c",batch],
        "aggregated_output":format!("provider context\n✓ Updated issue {FIRST}: Fixture\nhttps://linear.app/workspace/issue/{FIRST}/fixture\nother output")})));
    same_turn.extend(work_rows("first", WORKTREE, "swm-101-next"));
    let same_turn = rollout(same_turn);
    let coverage = add_fleet_receipts(
        json!({"complete":true,"has_more":false,"covered_since_ms":300,
        "covered_until_ms":500,"events":[]}),
        &assigned,
    );
    let evaluate_batched = |rollout: &str| {
        evaluate_handoff(
            &Continuity {
                program: PROGRAM,
                binding: &binding,
                rollout,
                board: &observed,
                receipts: &coverage,
                wakes: &[],
            },
            &progress,
            &fleet,
        )
    };
    assert_eq!(evaluate_batched(&same_turn), Ok(()));
    let skipped = format!(
        "false && linear issue update {FIRST} --state Done; printf '%s\\n' '✓ Updated issue {FIRST}: Fixture' 'https://linear.app/workspace/issue/{FIRST}/fixture'"
    );
    let skipped = same_turn.replace(&json!(batch).to_string(), &json!(skipped).to_string());
    assert_ne!(skipped, same_turn);
    assert!(
        evaluate_batched(&skipped)
            .unwrap_err()
            .contains("no recorded completion")
    );

    let start = json!({"program":PROGRAM,"lane":LANE,"role":"code-lead","native_complete":true,
        "scope_set_at_ms":120,"next":NEXT,"status":"CONTINUE","action":"START","observed_at_ms":440,
        "gaps":[],"candidates":[{"ticket":NEXT,"action":"START","already_prompted":false,"subject":""}]});
    let dispatch = |at_ms, tool_type, call_id: &str, content: Value| {
        let payload = if tool_type == "function_call" {
            json!({"type":tool_type, "name":"spawn_agent","call_id":call_id,"arguments":content.to_string(),"turn_id":"first"})
        } else {
            json!({"type":tool_type, "call_id":call_id,"output":content.to_string(),"turn_id":"first"})
        };
        ("response_item", at_ms, payload)
    };
    let attempt = |ticket: &str, call_time, echoed_call: &str, later_shell| {
        let mut events = initial();
        events.push(item("first", 340, json!({"type":"CommandExecution","source":"unified_exec_startup",
            "status":"completed","exit_code":0,"command":["/home/peter/.local/bin/linear","issue","update",FIRST,"-s","completed"],
            "aggregated_output":format!("✓ Updated issue {FIRST}: Fixture\nhttps://linear.app/workspace/issue/{FIRST}/fixture\n")})));
        if later_shell {
            let [_, command, response, _] = stock_launcher_turn("first", 413, "dev");
            events.extend([command, response]);
        }
        events.push(dispatch(call_time, "function_call", "start", json!({"message":json!({
            "format":"aidlc-child-dispatch/1","kind":"delivery","tickets":[ticket],"task":"Implement the assigned ticket"}).to_string()})));
        events.push(dispatch(
            480,
            "function_call_output",
            echoed_call,
            json!({"agent_id":"05c5cc64-a5de-4de5-94f6-b0612eebf2ac"}),
        ));
        rollout(events)
    };
    let evaluate_start_with_receipts = |native: &str, receipts: &Value| {
        evaluate_handoff(
            &Continuity {
                program: PROGRAM,
                binding: &binding,
                rollout: native,
                board: &observed,
                receipts,
                wakes: &[],
            },
            &Progress {
                next_report: &start,
                next_worktree: None,
                ..progress
            },
            &fleet,
        )
    };
    let evaluate_start = |native: &str| evaluate_start_with_receipts(native, &coverage);
    assert_eq!(evaluate_start(&attempt(NEXT, 450, "start", false)), Ok(()));
    for invalid in [
        attempt(FIRST, 450, "start", false),
        attempt(NEXT, 435, "start", false),
        attempt(NEXT, 450, "other-call", false),
        attempt(NEXT, 450, "start", true),
    ] {
        assert!(evaluate_start(&invalid).is_err());
    }
    assert!(
        evaluate_start(&attempt(NEXT, 450, "start", false).replace(E1_INIT, "work your scope"))
            .unwrap_err()
            .contains("approved initialization")
    );
    assert!(
        evaluate_start(
            &attempt(NEXT, 450, "start", false)
                .replace("✓ Updated issue SWM-100", "✓ Updated issue SWM-999")
        )
        .unwrap_err()
        .contains("no recorded completion")
    );
    let source = attempt(NEXT, 450, "start", false);
    for invalid_bootstrap in [
        source.replace("umask 077; resolved=", "echo unrelated; resolved="),
        source.replace("/fixture/dev/", "/fixture/other-run/"),
        source.replacen("\"exit_code\":0", "\"exit_code\":1", 1),
    ] {
        assert_ne!(invalid_bootstrap, source);
        assert!(
            evaluate_start(&invalid_bootstrap)
                .unwrap_err()
                .contains("approved initialization")
        );
    }
    assert!(
        evaluate_start(&attempt(NEXT, 450, "start", true))
            .unwrap_err()
            .contains("operator input")
    );
    for unrelated_update in [
        source.replace(r#""-s","completed""#, r#""--title","Updated title""#),
        source.replace(r#""-s","completed""#, r#""--state","Coding""#),
        source.replace(r#""update","SWM-100""#, r#""update","SWM-999""#),
    ] {
        assert_ne!(unrelated_update, source);
        assert!(
            evaluate_start(&unrelated_update)
                .unwrap_err()
                .contains("no recorded completion")
        );
    }
    let ambiguous = same_turn.replace(
        "git status --short",
        "linear issue update SWM-100 --title Retitled",
    );
    assert_ne!(ambiguous, same_turn);
    assert!(
        evaluate_batched(&ambiguous)
            .unwrap_err()
            .contains("no recorded completion")
    );
    assert!(
        evaluate_start(
            &attempt(NEXT, 450, "start", false)
                .replace("starting with SWM-100", "starting with SWM-101")
        )
        .unwrap_err()
        .contains("exact Fleet order")
    );
    let mut later_order = coverage.clone();
    later_order["events"]
        .as_array_mut()
        .unwrap()
        .push(json!({"event":{
            "original_id":"3-0/1","target":assigned.assignment.as_ref().unwrap().recipient.as_str(),
            "sender":assigned.from.as_str(), "outcome":"queued", "observed_at_ms":470
        }}));
    assert!(
        evaluate_start_with_receipts(&attempt(NEXT, 450, "start", false), &later_order)
            .unwrap_err()
            .contains("later coordinator message")
    );
}

#[test]
#[trace("FR-053-AC-6", "FR-058-AC-2", "FR-062-AC-2")]
fn four_hour_run_credits_only_an_authenticated_wait_and_a_complete_idle_window() {
    let bind = binding(12);
    let start = 1_000;
    let through = start + 14_400_000;
    let mut events = vec![
        task("task_started", "waiting", start),
        output("waiting", start + 10_000, "final_answer", "waiting"),
        task("task_complete", "waiting", start + 20_000),
        task("task_started", "woken", start + 721_000),
    ];
    let message = recovery_message(FIRST, start + 720_500);
    events.push(input(
        "woken",
        start + 722_000,
        &message.render_from("unverified"),
    ));
    let mut next = start + 723_000;
    while next < through {
        events.push(output("woken", next, "commentary", "native work observed"));
        next += 500_000;
    }
    events.push(output(
        "woken",
        through,
        "commentary",
        "native work observed",
    ));
    let native = rollout(events);
    let receipts = receipts(&message, start, through);
    let reference = "codex-wake-v2:fixture-lease";
    let digest = "5".repeat(64);
    let source = board(vec![stop(
        "stop-1",
        start + 15_000,
        json!({"decision_point":"stop_legitimacy",
        "stage":"computed","answer":"allow","facts":{"assignment":{"since_ms":200},
        "source_evidence":[{"ticket":FIRST,"source_evidence":{"kind":"wake","verified":true,
        "registry":{"requested_id":reference,"codex":{"attempt_sha256":digest}}}}]}}),
    )]);
    let terminal = json!({"program":PROGRAM,"recovery":[{"lane":LANE,"ticket":FIRST,"outcome":"QUEUED",
        "codex_wake":{"wake":reference,"recipient":bind,"attempt_sha256":digest,
            "request":{"version":1,"program":PROGRAM,"program_revision":1,"lane":LANE,"scope_set_at_ms":200,
                "ticket":FIRST,"ticket_epoch_ms":200,"attempt_sha256":digest,"queued_at_ms":800,
                "running_at_ms":900,"observed_at_ms":1000},
            "accepted_stop":{"stream_id":"stop-1","observed_at_ms":start + 15_000},
            "completion":{"lease_id":"fixture-lease","attempt_sha256":digest,
                "terminal_state":"succeeded","finished_at_ms":start + 720_000}}}]});
    let wake = |frame| Wake {
        original_id: "1-0/1",
        message: &message,
        terminal_frame: frame,
    };
    let rollout_file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(rollout_file.path(), format!("{native}\n")).unwrap();
    let parsed = Native::read_file(rollout_file.path(), SESSION, 0).unwrap();
    let verify = |wakes: &[Wake<'_>], prepared: bool| {
        let evidence = Continuity {
            program: PROGRAM,
            binding: &bind,
            rollout: &native,
            board: &source,
            receipts: &receipts,
            wakes,
        };
        if prepared {
            evaluate_run_native(&evidence, start, through, &parsed)
        } else {
            evaluate_run(&evidence, start, through)
        }
    };
    for prepared in [false, true] {
        assert_eq!(verify(&[wake(Some(&terminal))], prepared), Ok(()));
        assert!(
            verify(&[wake(None)], prepared)
                .unwrap_err()
                .contains("unexplained idle gap")
        );
        assert!(
            verify(&[], prepared)
                .unwrap_err()
                .contains("operator input or unverified recovery")
        );
    }
}

#[test]
#[trace("FR-053-AC-6", "FR-058-AC-2", "FR-062-AC-2")]
fn four_hour_run_does_not_count_a_sleep_as_work() {
    let binding = binding(12);
    let start = 1_000;
    let through = start + 14_400_000;
    let (kind, at, mut command) = item(
        "idle",
        through - 1,
        json!({"type":"CommandExecution","status":"completed","exit_code":0,
            "command":["sleep","14400"],"cwd":WORKTREE,"aggregated_output":""}),
    );
    command["started_at_ms"] = json!(start);
    let native = rollout(vec![
        task("task_started", "idle", start),
        output("idle", start + 1, "commentary", "starting"),
        (kind, at, command),
        output("idle", through, "final_answer", "finished"),
    ]);
    let evidence = Continuity {
        program: PROGRAM,
        binding: &binding,
        rollout: &native,
        board: &board(vec![]),
        receipts: &json!({"complete":true,"has_more":false,"covered_since_ms":start,
            "covered_until_ms":through,"events":[]}),
        wakes: &[],
    };
    assert!(
        evaluate_run(&evidence, start, through)
            .unwrap_err()
            .contains("unexplained idle gap")
    );
}

#[test]
#[trace("FR-053-AC-5", "FR-053-AC-6")]
fn lifecycle_cli_loads_saved_role_sources_and_reports_each_requested_check() {
    use assert_cmd::cargo::cargo_bin_cmd;
    use predicates::str::contains;

    let lead = Lead::new();
    let temp = tempfile::tempdir().unwrap();
    let save = |name: &str, value: Value| {
        std::fs::write(temp.path().join(name), value.to_string()).unwrap();
    };
    save(
        "snapshot.json",
        json!({"version":3,"observed_at_ms":500,"binding":lead.binding,
        "assignments":[],"scope":null,"paused":null}),
    );
    save("role.json", lead.role);
    save("process.json", lead.process);
    save(
        "agents.json",
        json!({"result":{"agents":[{"agent":"codex","agent_status":"working",
        "agent_session":{"value":SESSION},"pane_id":"w1:p1"}]}}),
    );
    save(
        "lifecycle.json",
        json!({"snapshot":"snapshot.json","launch":{
        "role":"role.json","process":"process.json","agents":"agents.json",
        "codex_home":HOME,"herdr_socket":SOCKET,"started_at_ms":150},
        "handoff":{"next_ticket":NEXT,"next_report":"historical-lead-check.json","next_worktree":WORKTREE}}),
    );
    let native = temp.path().join("rollout.jsonl");
    std::fs::write(
        &native,
        rollout(vec![
            task("task_started", "first", 200),
            settings(210, "disabled"),
        ]),
    )
    .unwrap();
    cargo_bin_cmd!("ix-board-lead-eval")
        .args([
            "check",
            "--only",
            "A1,A2",
            "--lane",
            LANE,
            "--session",
            SESSION,
        ])
        .arg("--lifecycle-capture")
        .arg(temp.path().join("lifecycle.json"))
        .arg("--rollout")
        .arg(&native)
        .assert()
        .code(1)
        .stdout(contains(
            "PASS A1 program=AIDLC lane=titan:dev:fixture ticket=all-assigned",
        ))
        .stdout(contains(concat!(
            "FAIL A2 program=AIDLC lane=titan:dev:fixture ticket=all-assigned ",
            "reason=\"native effective hook inventory is unavailable\"",
        )));
    save("board.json", json!({}));
    save("receipts.json", json!({}));
    cargo_bin_cmd!("ix-board-lead-eval")
        .args([
            "check",
            "--only",
            "E1",
            "--lane",
            LANE,
            "--session",
            SESSION,
            "--ticket",
            FIRST,
        ])
        .arg("--lifecycle-capture")
        .arg(temp.path().join("lifecycle.json"))
        .arg("--rollout")
        .arg(&native)
        .arg("--board-capture")
        .arg(temp.path().join("board.json"))
        .arg("--receipt-capture")
        .arg(temp.path().join("receipts.json"))
        .assert()
        .code(1)
        .stdout(contains(
            "E1 handoff requires the original Fleet assignment ID",
        ));
}
