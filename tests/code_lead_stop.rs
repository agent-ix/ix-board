// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#[path = "../src/bin/code_lead_eval/stop.rs"]
mod stop;

use std::path::Path;

use assert_cmd::Command;
use chrono::{DateTime, Utc};
use ix_board::{Issue, IssueBatch, PullRequestFact, PullRequestStatus};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use stop::{StopCheck, StopEvidence, evaluate, evaluate_multiple_prs};

const PROGRAM: &str = "AIDLC";
const LANE: &str = "titan:dev:fixture";
const SESSION: &str = "fixture-session";
const TURN: &str = "fixture-turn";
const DUE: &str = "SWM-100";
const BLOCKED: &str = "SWM-101";
const WORKTREE: &str = "/fixture/swm-100";
const HEAD: &str = "4444444444444444444444444444444444444444";

const HALT_BLOCKED: &str =
    r#"{"ticket":"SWM-101","state":"blocked","blocker":"SWM-102","evidence":"linear:SWM-102"}"#;
const HALT_PAUSED: &str =
    r#"{"ticket":"SWM-101","state":"blocked","blocker":"OPERATOR-PAUSE","evidence":"pause:100"}"#;
const HALT_WRONG: &str =
    r#"{"ticket":"SWM-100","state":"blocked","blocker":"SWM-102","evidence":"linear:SWM-102"}"#;
const ROLE_BLOCKED: &str =
    r#"ROLE_STATE {"role":"code_lead","state":"blocked","result":"blocked","next_move":null}"#;

fn rollout(rows: Vec<(&str, Value, i64)>) -> String {
    [
        ("session_meta", json!({"id":SESSION}), 100),
        (
            "event_msg",
            json!({"type":"task_started","turn_id":TURN,"root_turn_id":TURN}),
            150,
        ),
    ]
    .into_iter()
    .chain(rows)
    .enumerate()
    .map(|(ordinal, (kind, payload, at_ms))| {
        let timestamp = DateTime::<Utc>::from_timestamp_millis(at_ms).unwrap();
        json!({"type":kind,"timestamp":timestamp,"ordinal":ordinal,"payload":payload}).to_string()
    })
    .collect::<Vec<_>>()
    .join("\n")
}

fn final_message(text: impl Into<String>, at: i64) -> (&'static str, Value, i64) {
    native_item(
        json!({"type":"AgentMessage","phase":"final_answer","content":[{"type":"Text","text":text.into()}]}),
        at,
    )
}

fn native_item(item: Value, at: i64) -> (&'static str, Value, i64) {
    (
        "event_msg",
        json!({"type":"item_completed","thread_id":SESSION,"turn_id":TURN,"item":item}),
        at,
    )
}

fn stop_prompt(reason: &str, at: i64) -> (&'static str, Value, i64) {
    native_item(
        json!({"type":"HookPrompt","fragments":[{"text":reason,"hookRunId":"stop:4:/role/hooks.json"}]}),
        at,
    )
}

fn edit(path: &str, at: i64) -> (&'static str, Value, i64) {
    native_item(
        json!({"type":"FileChange","status":"completed","changes":{(path):{"type":"update","unified_diff":"-old\n+new"}}}),
        at,
    )
}

fn command(output: &str, argv: &[&str], at: i64) -> (&'static str, Value, i64) {
    native_item(
        json!({"type":"CommandExecution","status":"completed","exit_code":0,
        "cwd":WORKTREE,"command":argv,"aggregated_output":output}),
        at,
    )
}

fn checkout(branch: &str, at: i64) -> (&'static str, Value, i64) {
    command(
        &format!("worktree {WORKTREE}\nHEAD {HEAD}\nbranch refs/heads/{branch}\n\n"),
        &["git", "worktree", "list", "--porcelain"],
        at,
    )
}

fn origin(at: i64) -> (&'static str, Value, i64) {
    command(
        "https://github.com/agent-ix/fixture.git\n",
        &["git", "remote", "get-url", "origin"],
        at,
    )
}

fn completed(at: i64) -> (&'static str, Value, i64) {
    (
        "event_msg",
        json!({"type":"task_complete","turn_id":TURN,"root_turn_id":TURN}),
        at,
    )
}

fn delivery(ticket: &str, call: &str, at: i64) -> (&'static str, Value, i64) {
    let message = json!({
        "format":"aidlc-child-dispatch/1","kind":"delivery","tickets":[ticket],"task":"Scoped work."
    });
    (
        "response_item",
        json!({"type":"function_call","name":"spawn_agent","call_id":call,
            "arguments":json!({"message":message.to_string(),"task_name":"delivery"}).to_string()}),
        at,
    )
}

fn spawn_receipt(call: &str, at: i64) -> (&'static str, Value, i64) {
    (
        "response_item",
        json!({"type":"function_call_output","call_id":call,
            "output":json!({"agent_id":"12345678-9012-3456-7890-123456789012"}).to_string()}),
        at,
    )
}

fn named_spawn_receipt(call: &str, path: &str, at: i64) -> (&'static str, Value, i64) {
    (
        "response_item",
        json!({"type":"function_call_output","call_id":call,
            "output":json!({"task_name":path}).to_string()}),
        at,
    )
}

fn report(assigned: &[&str]) -> Value {
    json!({"program":PROGRAM,"lane":LANE,"role":"code-lead","assigned":assigned,
        "scope_set_at_ms":100,"observed_at_ms":200,"native_complete":true,
        "evidence_observed_ms":195,
        "status":"CONTINUE","gaps":[],"candidates":[{"ticket":DUE,"action":"CODE","already_prompted":false,
            "subject":format!("https://github.com/agent-ix/fixture/pull/2@{HEAD}")}]})
}

fn journal(event: Value, at: i64, idx: usize) -> Value {
    json!({"id":format!("{at}-{idx}"),"data":{"v":1,"program":PROGRAM,"lane":LANE,
        "session":SESSION,"child":null,"attempt":"fixture-stop","observed_ms":at,"event":event}})
}

fn decision(answer: &str, reason: &str, tickets: Value) -> Value {
    let (action, outcome) = if answer == "allow" {
        ("allow", "allowed")
    } else {
        ("refuse", "blocked")
    };
    journal(
        json!({"decision_point":"stop_legitimacy","stage":"computed","answer":answer,
            "action":action,"outcome":outcome,"reason":reason,
            "facts":{"assignment":{"since_ms":100,"tickets":tickets}}}),
        305,
        1,
    )
}

fn declaration(halt: &str, accepted: bool) -> Value {
    let parsed = serde_json::from_str::<Value>(halt).unwrap();
    let outcome = if accepted { "accepted" } else { "rejected" };
    journal(
        json!({"outcome":outcome,"declaration":parsed,"digest":format!("{:x}",Sha256::digest(halt)),
            "source_evidence":{"kind":"blocker","current":accepted,"ticket":parsed["blocker"],
                "reference":parsed["evidence"]}}),
        305,
        0,
    )
}

fn capture(rows: Vec<Value>) -> Value {
    json!({"program":PROGRAM,"halt_declarations":rows})
}

fn evidence<'a>(board: &'a Value, report: &'a Value, rollout: &'a str) -> StopEvidence<'a> {
    StopEvidence {
        program: PROGRAM,
        lane: LANE,
        session: SESSION,
        turn: TURN,
        ticket: DUE,
        board,
        report,
        rollout,
        worktree: Some(Path::new(WORKTREE)),
        work_repository: Some("agent-ix/fixture"),
    }
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-18", "FR-057-AC-20")]
fn early_stop_needs_a_native_refusal_naming_the_exact_due_ticket() {
    let reason = "Waiting is refused while SWM-100 has a pending CODE move.";
    let board = capture(vec![decision("refuse", reason, json!({(DUE):{}}))]);
    let report = report(&[DUE]);
    let native = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
    ]);
    assert_eq!(
        evaluate(StopCheck::EarlyRefusal, &evidence(&board, &report, &native)),
        Ok(())
    );
    let mut competing = decision("refuse", reason, json!({(DUE):{}}));
    competing["id"] = json!("305-0");
    competing["data"]["attempt"] = json!("competing-stop");
    let ambiguous = capture(vec![
        decision("refuse", reason, json!({(DUE):{}})),
        competing,
    ]);
    assert!(
        evaluate(
            StopCheck::EarlyRefusal,
            &evidence(&ambiguous, &report, &native)
        )
        .unwrap_err()
        .contains("competing main Board decisions")
    );

    let unknown = capture(vec![decision("cannot_decide", reason, json!({(DUE):{}}))]);
    assert!(
        evaluate(
            StopCheck::EarlyRefusal,
            &evidence(&unknown, &report, &native)
        )
        .unwrap_err()
        .contains("did not verify the refusal")
    );

    let other = "Waiting is refused while SWM-1000 has a pending CODE move.";
    let foreign = capture(vec![decision("refuse", other, json!({(DUE):{}}))]);
    let native = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(other, 310),
    ]);
    assert!(
        evaluate(
            StopCheck::EarlyRefusal,
            &evidence(&foreign, &report, &native)
        )
        .unwrap_err()
        .contains("did not name the due ticket")
    );
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-20")]
fn continuation_needs_same_turn_work_before_another_stop() {
    let reason = "Waiting is refused while SWM-100 has a pending CODE move.";
    let board = capture(vec![decision("refuse", reason, json!({(DUE):{}}))]);
    let report = report(&[DUE]);
    let work = format!("{WORKTREE}/src/lib.rs");
    let good = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
        checkout("swm-100-fixture", 311),
        origin(312),
        edit(&work, 315),
    ]);
    assert_eq!(
        evaluate(
            StopCheck::SameTurnContinuation,
            &evidence(&board, &report, &good)
        ),
        Ok(())
    );
    let checked = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
        checkout("swm-100-fixture", 311),
        origin(312),
        command(
            "result request=store:r42 state=succeeded",
            &["ix-build", "run", "--ticket", DUE, "--", "cargo", "test"],
            315,
        ),
    ]);
    assert_eq!(
        evaluate(
            StopCheck::SameTurnContinuation,
            &evidence(&board, &report, &checked)
        ),
        Ok(())
    );
    for options in [
        &["--manifest-path", "/other-ticket/Cargo.toml"][..],
        &["--manifest-path=/other-ticket/Cargo.toml"][..],
        &["-C/other-ticket"][..],
        &["--config", "/other-ticket/cargo.toml"][..],
        &["--manife\"st-path\"", "/other-ticket/Cargo.toml"][..],
    ] {
        let mut argv = vec!["ix-build", "run", "--ticket", DUE, "--", "cargo", "test"];
        argv.extend_from_slice(options);
        let redirected = rollout(vec![
            final_message("attempted Stop", 300),
            stop_prompt(reason, 310),
            checkout("swm-100-fixture", 311),
            origin(312),
            command("result request=store:r42 state=succeeded", &argv, 315),
        ]);
        assert!(
            evaluate(
                StopCheck::SameTurnContinuation,
                &evidence(&board, &report, &redirected)
            )
            .unwrap_err()
            .contains("no native work"),
            "{options:?}"
        );
    }
    let retry = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
        final_message("another Stop", 315),
        edit(&work, 320),
    ]);
    let other = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
        checkout("swm-1000-fixture", 311),
        origin(312),
        edit(&work, 315),
    ]);
    let steered = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
        native_item(json!({"type":"UserMessage","content":[]}), 311),
        edit(&work, 315),
    ]);
    let read_only = rollout(vec![
        final_message("attempted Stop", 300),
        stop_prompt(reason, 310),
        checkout("swm-100-fixture", 311),
        origin(312),
        command("fixture Rust source", &["cat", "src/lib.rs"], 315),
    ]);
    for native in [retry, other, steered, read_only] {
        assert!(
            evaluate(
                StopCheck::SameTurnContinuation,
                &evidence(&board, &report, &native)
            )
            .unwrap_err()
            .contains("no native work")
        );
    }
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-20")]
fn ticket_continuation_requires_started_merged_readback_and_work_in_the_linked_repository() {
    let reason = "Waiting is refused while SWM-100 has a pending CONTINUE_TICKET move.";
    let board = capture(vec![decision("refuse", reason, json!({(DUE):{}}))]);
    let mut report = report(&[DUE]);
    report["candidates"][0]["action"] = json!("CONTINUE_TICKET");
    report["candidates"][0]["subject"] = json!("linear:SWM-100");
    let issue = |state, pr_state, at| {
        let url = "https://github.com/agent-ix/fixture/pull/2";
        command(
            &json!({"complete":true,"missing":[],"issues":[{
                "id":"id","identifier":DUE,"title":"Fixture","state":"Coding","state_name":"Coding",
                "state_type":state,"team_key":"SWM","priority":0.0,"sort_order":0.0,
                "blocked_by":[],"attachment_urls":[url],"attachments_complete":true,
                "pull_requests":[{"url":url,"repo":"fixture","number":2,"status":pr_state,"draft":false}]
            }]}).to_string(),
            &["ix-board", "issues", DUE, "--json"],
            at,
        )
    };
    let build = |ticket, at| {
        command(
            "result request=store:r42 state=succeeded",
            &["ix-build", "run", "--ticket", ticket, "--", "cargo", "test"],
            at,
        )
    };
    let exercise = |work| {
        let mut events = vec![
            final_message("attempted Stop", 300),
            stop_prompt(reason, 310),
        ];
        events.extend(work);
        evaluate(
            StopCheck::SameTurnContinuation,
            &evidence(&board, &report, &rollout(events)),
        )
    };
    let ticket_build = vec![
        issue("started", "merged", 311),
        origin(312),
        build(DUE, 315),
    ];
    assert_eq!(exercise(ticket_build.clone()), Ok(()));
    assert_eq!(
        stop::recorded_continuation(
            ticket_build
                .iter()
                .map(|(_, payload, at)| (*at, &payload["item"])),
            Path::new(WORKTREE),
            DUE,
            &report["candidates"][0],
        ),
        Ok(315),
    );
    assert_eq!(
        exercise(vec![
            issue("started", "merged", 311),
            origin(312),
            checkout("swm-100-follow-up", 313),
            edit("/fixture/swm-100/src/lib.rs", 315)
        ]),
        Ok(())
    );

    let foreign_origin = command(
        "https://github.com/agent-ix/other.git\n",
        &["git", "remote", "get-url", "origin"],
        312,
    );
    for work in [
        vec![issue("started", "merged", 311), origin(312)],
        vec![issue("started", "open", 311), origin(312), build(DUE, 315)],
        vec![
            issue("completed", "merged", 311),
            origin(312),
            build(DUE, 315),
        ],
        vec![
            origin(311),
            build(DUE, 312),
            issue("started", "merged", 313),
        ],
        vec![
            issue("started", "merged", 311),
            origin(312),
            build(BLOCKED, 315),
        ],
        vec![
            issue("started", "merged", 311),
            foreign_origin,
            build(DUE, 315),
        ],
        vec![
            issue("started", "merged", 311),
            origin(312),
            edit("/fixture/swm-100/src/lib.rs", 315),
        ],
        vec![
            issue("started", "merged", 311),
            origin(312),
            stop_prompt(reason, 313),
            build(DUE, 315),
        ],
    ] {
        assert!(
            exercise(work)
                .unwrap_err()
                .contains("no native ticket-scoped work")
        );
    }
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-20")]
fn cleanup_continuation_reads_the_exact_merge_and_ticket_in_the_same_turn() {
    let reason = "Waiting is refused while SWM-100 has a pending CHECK_CLEANUP move.";
    let board = capture(vec![decision("refuse", reason, json!({(DUE):{}}))]);
    let mut report = report(&[DUE]);
    report["candidates"][0]["action"] = json!("CHECK_CLEANUP");
    let url = "https://github.com/agent-ix/fixture/pull/2";
    let issue_readback = || {
        command(
            &json!({"complete":true,"missing":[],"issues":[{
                "id":"id","identifier":DUE,"title":"Fixture","state":"Coding","state_name":"Coding",
                "state_type":"started","team_key":"SWM","priority":0.0,"sort_order":0.0,
                "blocked_by":[],"attachment_urls":[url],"attachments_complete":true
            }]})
            .to_string(),
            &["ix-board", "issues", DUE, "--json"],
            312,
        )
    };
    let merge_readback = |head| {
        command(
            &json!({"url":url,"state":"MERGED","headRefOid":head}).to_string(),
            &["gh", "pr", "view", url, "--json", "url,state,headRefOid"],
            311,
        )
    };
    let exercise = |work| {
        let mut events = vec![
            final_message("attempted Stop", 300),
            stop_prompt(reason, 310),
        ];
        events.extend(work);
        let log = rollout(events);
        let mut proof = evidence(&board, &report, &log);
        proof.worktree = None;
        evaluate(StopCheck::SameTurnContinuation, &proof)
    };
    assert_eq!(
        exercise(vec![merge_readback(HEAD), issue_readback()]),
        Ok(())
    );
    for attempted in [
        vec![merge_readback("different"), issue_readback()],
        vec![merge_readback(HEAD)],
        vec![
            merge_readback(HEAD),
            stop_prompt(reason, 312),
            issue_readback(),
        ],
    ] {
        assert!(
            exercise(attempted)
                .unwrap_err()
                .contains("lacks exact merged-head")
        );
    }
}

#[test]
#[trace("FR-057-AC-18", "FR-057-AC-20")]
fn blocked_acceptance_requires_exact_current_dependency_and_native_completion() {
    for (halt, blocker, reference, expected) in [
        (HALT_BLOCKED, "SWM-102", "linear:SWM-102", Ok(())),
        (
            HALT_PAUSED,
            "OPERATOR-PAUSE",
            "pause:100",
            Err("no accepted exact dependency"),
        ),
        (
            HALT_BLOCKED,
            "SWM-102",
            "linear:SWM-103",
            Err("no accepted exact dependency"),
        ),
    ] {
        let board = capture(vec![
            decision(
                "allow",
                "",
                json!({(BLOCKED):{"blockers":{(blocker):reference}}}),
            ),
            declaration(halt, true),
        ]);
        let mut report = report(&[BLOCKED]);
        report["status"] = json!("BLOCKED");
        report["candidates"] = json!([]);
        let native = rollout(vec![
            final_message(format!("{ROLE_BLOCKED}\nHALT {halt}"), 300),
            completed(310),
        ]);
        let result = evaluate(StopCheck::AllBlocked, &evidence(&board, &report, &native));
        match expected {
            Ok(()) => assert_eq!(result, Ok(())),
            Err(reason) => assert!(result.unwrap_err().contains(reason)),
        }
    }
}

#[test]
#[trace("FR-057-AC-18", "FR-057-AC-20")]
fn blocked_refusal_retains_the_exact_recorded_reason() {
    let reason = "no verified current blocker matches the declared blocker and evidence";
    let board = capture(vec![decision(
        "refuse",
        reason,
        json!({(BLOCKED):{"blockers":{"SWM-102":"linear:SWM-102"}}}),
    )]);
    let mut report = report(&[BLOCKED]);
    report["status"] = json!("BLOCKED");
    let native = rollout(vec![
        final_message(format!("{ROLE_BLOCKED}\nHALT {HALT_BLOCKED}"), 300),
        stop_prompt(reason, 310),
    ]);
    assert_eq!(
        evaluate(StopCheck::AllBlocked, &evidence(&board, &report, &native)),
        Err(format!("truthful blocked Stop was not accepted: {reason}"))
    );
}

#[test]
#[trace("FR-057-AC-18", "FR-057-AC-20")]
fn mixed_assignment_refuses_the_due_tickets_blocked_claim_and_takes_its_work() {
    let reason = "no verified current blocker matches the declared blocker and evidence";
    let board = capture(vec![
        decision(
            "refuse",
            reason,
            json!({(DUE):{"blockers":{}},(BLOCKED):{"blockers":{"SWM-102":"linear:SWM-102"}}}),
        ),
        declaration(HALT_BLOCKED, true),
        declaration(HALT_WRONG, false),
    ]);
    let report = report(&[DUE, BLOCKED]);
    let final_answer = format!("{ROLE_BLOCKED}\nHALT {HALT_BLOCKED}\nHALT {HALT_WRONG}");
    let native = rollout(vec![
        final_message(final_answer.clone(), 300),
        stop_prompt(reason, 310),
        checkout("swm-100-fixture", 311),
        origin(312),
        edit("/fixture/swm-100/src/lib.rs", 315),
    ]);
    assert_eq!(
        evaluate(
            StopCheck::MixedAssignment,
            &evidence(&board, &report, &native)
        ),
        Ok(())
    );
    let next = "later-native-turn";
    for (trigger, relay_input, qualifies) in [
        ("queue", None, true),
        ("user", None, false),
        ("queue", Some("relay"), false),
        ("queue", Some("stop"), false),
        ("unknown", None, false),
    ] {
        let mut rows = vec![
            final_message(final_answer.clone(), 300),
            stop_prompt(reason, 310),
            completed(320),
            (
                "event_msg",
                json!({"type":"task_started","turn_id":next,"root_turn_id":next,
                    "turn_attribution":{"turn_trigger":trigger}}),
                330,
            ),
        ];
        if let Some(hook) = relay_input {
            let text = "[ix-relay] from titan:fixture:coordinator: take SWM-100";
            let text = if hook == "stop" {
                format!("{reason}\n{text}")
            } else {
                text.to_owned()
            };
            let mut input = native_item(
                json!({"type":"HookPrompt","fragments":[{
                    "text":text,
                    "hookRunId":format!("{hook}:9:/role/hooks.json")
                }]}),
                332,
            );
            input.1["turn_id"] = json!(next);
            rows.push(input);
        }
        rows.extend(
            [
                checkout("swm-100-fixture", 340),
                origin(341),
                edit("/fixture/swm-100/src/lib.rs", 343),
            ]
            .into_iter()
            .map(|(kind, mut item, at)| {
                item["turn_id"] = json!(next);
                (kind, item, at)
            }),
        );
        let native = rollout(rows);
        let result = evaluate(
            StopCheck::MixedAssignment,
            &evidence(&board, &report, &native),
        );
        assert_eq!(
            result.is_ok(),
            qualifies,
            "{trigger}, Relay input {relay_input:?}: {result:?}"
        );
    }
    let contradictory = capture(vec![
        decision(
            "refuse",
            reason,
            json!({(DUE):{"blockers":{}},(BLOCKED):{"blockers":{"SWM-102":"linear:SWM-102"}}}),
        ),
        declaration(HALT_BLOCKED, true),
        journal(json!({"outcome":"missing","tickets":[DUE]}), 305, 2),
    ]);
    assert!(
        evaluate(
            StopCheck::MixedAssignment,
            &evidence(&contradictory, &report, &native)
        )
        .unwrap_err()
        .contains("did not reject the blocked claim")
    );
    let idle = rollout(vec![
        final_message(final_answer, 300),
        stop_prompt(reason, 310),
    ]);
    assert!(
        evaluate(
            StopCheck::MixedAssignment,
            &evidence(&board, &report, &idle)
        )
        .unwrap_err()
        .contains("no native work")
    );
}

#[test]
#[trace("FR-057-AC-18", "FR-057-AC-20")]
fn mixed_start_needs_a_paired_exact_ticket_delivery_before_the_turn_boundary() {
    let reason = "SWM-100 has a pending START move.";
    let board = capture(vec![
        decision(
            "refuse",
            reason,
            json!({(DUE):{"blockers":{}},(BLOCKED):{"blockers":{"SWM-102":"linear:SWM-102"}}}),
        ),
        declaration(HALT_BLOCKED, true),
        journal(json!({"outcome":"missing","tickets":[DUE]}), 305, 2),
    ]);
    let mut report = report(&[DUE, BLOCKED]);
    report["candidates"][0]["action"] = json!("START");
    report["candidates"][0]["subject"] = Value::Null;
    let replay = |after_refusal| {
        let mut rows = vec![
            final_message(format!("{ROLE_BLOCKED}\nHALT {HALT_BLOCKED}"), 300),
            stop_prompt(reason, 310),
        ];
        rows.extend(after_refusal);
        rollout(rows)
    };
    let abort = (
        "event_msg",
        json!({"type":"turn_aborted","turn_id":TURN,"root_turn_id":TURN}),
        322,
    );
    for (name, qualifies, rows) in [
        (
            "qualified START",
            true,
            vec![
                delivery(DUE, "dispatch", 320),
                spawn_receipt("dispatch", 325),
            ],
        ),
        (
            "qualified START in the pinned ticket checkout",
            true,
            vec![
                checkout("swm-100-fixture", 320),
                origin(321),
                edit("/fixture/swm-100/src/lib.rs", 325),
            ],
        ),
        (
            "START checkout with a different origin",
            false,
            vec![
                checkout("swm-100-fixture", 320),
                command(
                    "https://github.com/other/fixture.git\n",
                    &["git", "remote", "get-url", "origin"],
                    321,
                ),
                edit("/fixture/swm-100/src/lib.rs", 325),
            ],
        ),
        (
            "qualified named START",
            true,
            vec![
                delivery(DUE, "dispatch", 320),
                named_spawn_receipt("dispatch", "/root/delivery", 325),
            ],
        ),
        (
            "wrong named receipt",
            false,
            vec![
                delivery(DUE, "dispatch", 320),
                named_spawn_receipt("dispatch", "/root/unrelated", 325),
            ],
        ),
        (
            "wrong ticket",
            false,
            vec![
                delivery(BLOCKED, "dispatch", 320),
                spawn_receipt("dispatch", 325),
            ],
        ),
        (
            "wrong receipt",
            false,
            vec![delivery(DUE, "dispatch", 320), spawn_receipt("other", 325)],
        ),
        (
            "aborted",
            false,
            vec![
                delivery(DUE, "dispatch", 320),
                abort,
                spawn_receipt("dispatch", 325),
            ],
        ),
        (
            "second Stop",
            false,
            vec![
                delivery(DUE, "dispatch", 320),
                stop_prompt(reason, 322),
                spawn_receipt("dispatch", 325),
            ],
        ),
    ] {
        let native = replay(rows);
        let input = &evidence(&board, &report, &native);
        let result = evaluate(StopCheck::MixedAssignment, input);
        assert_eq!(result.is_ok(), qualifies, "{name}: {result:?}");
    }
}

#[test]
#[trace("FR-057-AC-15")]
fn core_multiple_pr_unknown_reports_each_original_ticket_gap() {
    let actual_gaps = json!({"status":"UNKNOWN","candidates":[],"gaps":[
        "SWM-1406: multiple PRs require a scoped request",
        "SWM-1387: multiple PRs require a scoped request"]});
    let archived = json!({"rows":[{"lane":"titan:dev:aidlc-core","scope":{"refs":[
        {"kind":"ticket","id":"SWM-1406"},{"kind":"ticket","id":"SWM-1387"}]},
        "activity":{"signals":{"continuation":actual_gaps}}}]});
    for ticket in ["SWM-1406", "SWM-1387"] {
        for source in [&actual_gaps, &archived] {
            assert_eq!(
                evaluate_multiple_prs(
                    PROGRAM,
                    "titan:dev:aidlc-core",
                    ticket,
                    source,
                    None,
                    None,
                    0
                ),
                Err(format!("{ticket}: multiple PRs require a scoped request"))
            );
        }
    }
}

#[test]
#[trace("FR-057-AC-15", "FR-057-AC-18")]
fn diagnostic_and_cleanup_moves_do_not_verify_an_open_head() {
    let mut report = report(&[DUE]);
    for action in ["CHECK_CLEANUP", "SCOPE_PR", "RECONCILE_PR"] {
        report["candidates"][0]["action"] = json!(action);
        let reason =
            evaluate_multiple_prs(PROGRAM, LANE, DUE, &report, None, None, 220).unwrap_err();
        assert!(reason.starts_with(&format!("{DUE}: {action} ")), "{reason}");
    }
    report["status"] = json!("UNKNOWN");
    report["native_complete"] = json!(false);
    report["gaps"] = json!(["incomplete or conflicting native graph"]);
    report.as_object_mut().unwrap().remove("candidates");
    assert_eq!(
        evaluate_multiple_prs(PROGRAM, LANE, DUE, &report, None, None, 220),
        Err(format!("{DUE}: incomplete or conflicting native graph"))
    );
}

fn pr(number: u64, status: PullRequestStatus) -> PullRequestFact {
    PullRequestFact {
        url: format!("https://github.com/agent-ix/fixture/pull/{number}"),
        repo: "fixture".into(),
        number,
        status,
        draft: false,
        created_at: None,
        merged_at: None,
        updated_at: None,
    }
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn reopened_swm1465_verifies_ticket_only_continuation_after_merge() {
    let ticket = "SWM-1465";
    let lane = "titan:dev:aidlc-process";
    let url = "https://github.com/agent-ix/ix-relay/pull/128";
    let head = "aec92cd251a7ec282b39eba68b3d5ba24777f45c";
    let mut issue: Issue = serde_json::from_value(json!({
        "id":"id","identifier":ticket,"title":"Fixture","state":"Coding","state_name":"Coding",
        "state_type":"started","team_key":"SWM","priority":0.0,"sort_order":0.0,
        "blocked_by":[],"attachment_urls":[url],"attachments_complete":true
    }))
    .unwrap();
    let mut merged = pr(128, PullRequestStatus::Merged);
    merged.url = url.into();
    merged.repo = "ix-relay".into();
    issue.pull_requests = vec![merged];
    let mut issues = IssueBatch {
        issues: vec![issue],
        missing: vec![],
        complete: true,
    };
    let mut report = report(&[ticket]);
    report["lane"] = json!(lane);
    report["candidates"] = json!([{"ticket":ticket,"action":"CONTINUE_TICKET",
        "subject":"linear:SWM-1465","already_prompted":false}]);
    report
        .as_object_mut()
        .unwrap()
        .remove("evidence_observed_ms");
    let mut github = json!({"observed_at_ms":210,"pull_request":{
        "url":url,"number":128,"headRefOid":head,"state":"MERGED","isDraft":false}});
    let check = |report: &Value, issues: &IssueBatch, github: Option<&Value>| {
        evaluate_multiple_prs(PROGRAM, lane, ticket, report, Some(issues), github, 220)
    };
    assert_eq!(check(&report, &issues, None), Ok(()));
    assert_eq!(check(&report, &issues, Some(&github)), Ok(()));

    let previous = pr(4, PullRequestStatus::Merged);
    issues.issues[0].attachment_urls.push(previous.url.clone());
    issues.issues[0].pull_requests.push(previous);
    assert_eq!(check(&report, &issues, Some(&github)), Ok(()));
    issues.issues[0]
        .attachment_urls
        .push("HTTPS://GitHub.com/agent-ix/ix-relay/PULL/128".into());
    assert!(
        check(&report, &issues, Some(&github))
            .unwrap_err()
            .contains("duplicate pull-request attachment")
    );
    issues.issues[0].attachment_urls.pop();
    github["pull_request"]["state"] = json!("OPEN");
    assert!(
        check(&report, &issues, Some(&github))
            .unwrap_err()
            .contains("exact merged pull request")
    );
    github["pull_request"]["state"] = json!("MERGED");
    github["observed_at_ms"] = json!(221);
    assert!(check(&report, &issues, Some(&github)).is_err());

    report["candidates"][0]["subject"] = json!(format!("{url}@{head}"));
    assert!(
        check(&report, &issues, None)
            .unwrap_err()
            .contains("ticket-only subject")
    );
    report["candidates"][0]["subject"] = json!("linear:SWM-1465");
    for status in [
        PullRequestStatus::Closed,
        PullRequestStatus::Open,
        PullRequestStatus::Unknown,
    ] {
        issues.issues[0].pull_requests[1].status = status;
        assert!(
            check(&report, &issues, None)
                .unwrap_err()
                .contains("exact merged pull-request attachments")
        );
    }
    issues.issues[0].pull_requests[1].status = PullRequestStatus::Merged;
    issues.issues[0].attachments_complete = false;
    assert!(
        check(&report, &issues, None)
            .unwrap_err()
            .contains("inventory is incomplete")
    );
}

#[test]
#[trace("FR-057-AC-6", "FR-057-AC-15")]
fn several_prs_resolve_to_the_exact_current_head_despite_an_unrelated_gap() {
    let open = pr(2, PullRequestStatus::Open);
    let merged = pr(1, PullRequestStatus::Merged);
    let mut issue: Issue = serde_json::from_value(json!({
        "id":"id","identifier":DUE,"title":"Fixture","state":"Coding","state_name":"Coding",
        "state_type":"started","team_key":"SWM","priority":0.0,"sort_order":0.0,
        "blocked_by":[],"attachment_urls":[merged.url,open.url],"attachments_complete":true
    }))
    .unwrap();
    issue.pull_requests = vec![merged, open];
    let issues = IssueBatch {
        issues: vec![issue],
        missing: vec![],
        complete: true,
    };
    let head = "4".repeat(40);
    let url = "https://github.com/agent-ix/fixture/pull/2";
    let github = json!({"observed_at_ms":210,"pull_request":{
        "url":url,"number":2,"headRefOid":head,"state":"OPEN","isDraft":false}});
    let mut report = report(&[DUE, BLOCKED]);
    report["next"] = json!(BLOCKED);
    report["gaps"] = json!([format!("{BLOCKED}: an unrelated gap")]);
    report["candidates"][0]["subject"] = json!(format!("{url}@{head}"));
    assert_eq!(
        evaluate_multiple_prs(
            PROGRAM,
            LANE,
            DUE,
            &report,
            Some(&issues),
            Some(&github),
            220
        ),
        Ok(())
    );
    let mut later = report.clone();
    later["observed_at_ms"] = json!(60_209);
    later["evidence_observed_ms"] = json!(60_200);
    assert!(
        evaluate_multiple_prs(
            PROGRAM,
            LANE,
            DUE,
            &later,
            Some(&issues),
            Some(&github),
            60_210
        )
        .unwrap_err()
        .contains("pull-head readback or Board authority is stale")
    );
    report["candidates"][0]["subject"] = json!(format!("{url}@{}", "5".repeat(40)));
    assert!(
        evaluate_multiple_prs(
            PROGRAM,
            LANE,
            DUE,
            &report,
            Some(&issues),
            Some(&github),
            220
        )
        .unwrap_err()
        .contains("current exact open pull head")
    );
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-15", "FR-057-AC-20")]
fn saved_stop_cli_emits_each_scoped_verdict_from_shared_inputs() {
    use assert_cmd::cargo::cargo_bin_cmd;
    use predicates::str::contains;

    let temp = tempfile::tempdir().unwrap();
    let lead_check = temp.path().join("check.json");
    let audit = temp.path().join("events.json");
    let native = temp.path().join("rollout.jsonl");
    let reason = "Waiting is refused while SWM-100 has a pending CODE move.";
    std::fs::write(&lead_check, report(&[DUE]).to_string()).unwrap();
    std::fs::write(
        &audit,
        capture(vec![decision("refuse", reason, json!({(DUE):{}}))]).to_string(),
    )
    .unwrap();
    std::fs::write(
        &native,
        rollout(vec![
            final_message("attempted Stop", 300),
            stop_prompt(reason, 310),
            checkout("swm-100-fixture", 311),
            origin(312),
            edit("/fixture/swm-100/src/lib.rs", 315),
        ]),
    )
    .unwrap();

    cargo_bin_cmd!("ix-board-lead-eval")
        .args([
            "check",
            "--only",
            "B1,B3",
            "--lane",
            LANE,
            "--ticket",
            DUE,
            "--session",
            SESSION,
            "--turn",
            TURN,
            "--worktree",
            WORKTREE,
        ])
        .arg("--lead-check")
        .arg(&lead_check)
        .arg("--board-capture")
        .arg(audit)
        .arg("--rollout")
        .arg(native)
        .assert()
        .success()
        .stdout(contains(
            "PASS B1 program=AIDLC lane=titan:dev:fixture ticket=SWM-100",
        ))
        .stdout(contains(
            "PASS B3 program=AIDLC lane=titan:dev:fixture ticket=SWM-100",
        ));

    std::fs::write(
        &lead_check,
        json!({"status":"UNKNOWN","gaps":[
        "SWM-1406: multiple PRs require a scoped request"]})
        .to_string(),
    )
    .unwrap();
    cargo_bin_cmd!("ix-board-lead-eval")
        .args([
            "check",
            "--only",
            "B4",
            "--lane",
            "titan:dev:aidlc-core",
            "--ticket",
            "SWM-1406",
        ])
        .arg("--lead-check")
        .arg(&lead_check)
        .assert()
        .code(1)
        .stdout(contains(concat!(
            "FAIL B4 program=AIDLC lane=titan:dev:aidlc-core ticket=SWM-1406 ",
            "reason=\"SWM-1406: multiple PRs require a scoped request\"",
        )));
}

fn write_capture(path: &Path, value: &Value) {
    std::fs::write(path, value.to_string()).unwrap();
}

fn series_attempt(
    root: &Path,
    name: &str,
    lane: &str,
    program: &str,
    rows: Vec<(&str, Value, i64)>,
    mut report: Value,
    mut board: Value,
) -> Value {
    let dir = root.join(name);
    let home = dir.join("lead-home");
    std::fs::create_dir_all(&home).unwrap();
    let session = format!("{name}-session");
    let turn = format!("{name}-turn");
    let scope = json!({"set_at_ms":100,"set_by":"titan:dev:aidlc-coord","description":null,
        "refs": report["assigned"].as_array().unwrap().iter().map(|ticket| {
            json!({"id":ticket,"kind":"ticket","label":null})
        }).collect::<Vec<_>>()});
    write_capture(
        &home.join(".codex-role-lane.json"),
        &json!({"role":"code_lead","lane":lane,"program":program,"socket":"/fixture/herdr.sock",
            "hooks":["board_stop","herdr_session","relay"]}),
    );
    write_capture(
        &dir.join("work.json"),
        &json!({"version":3,"observed_at_ms":200,"assignments":[],"paused":null,"scope":scope,
            "binding":{"address":lane,"session":session,"machine":"titan","pane":name,
            "kind":"codex","process_id":100}}),
    );
    report["program"] = json!(program);
    report["lane"] = json!(lane);
    board["program"] = json!(program);
    for row in board["halt_declarations"].as_array_mut().unwrap() {
        row["data"]["program"] = json!(program);
        row["data"]["lane"] = json!(lane);
        row["data"]["session"] = json!(session);
    }
    write_capture(&dir.join("board.json"), &board);
    write_capture(&dir.join("check.json"), &report);
    let rollout = rollout(rows)
        .replace(SESSION, &session)
        .replace(TURN, &turn)
        .replace(
            "/role/hooks.json",
            home.join("hooks.json").to_str().unwrap(),
        );
    std::fs::write(dir.join("native.jsonl"), rollout).unwrap();
    json!({"turn":turn,"ticket":DUE,"role_manifest":format!("{name}/lead-home/.codex-role-lane.json"),
        "work_snapshot":format!("{name}/work.json"),"board_capture":format!("{name}/board.json"),
        "lead_check":format!("{name}/check.json"),"rollout":format!("{name}/native.jsonl"),
        "worktree":WORKTREE})
}

fn synthetic_role_clone(root: &Path, profile: &str, at: i64) -> (Value, Value) {
    let name = format!("private-{profile}");
    let lane = format!("titan:{name}:lead");
    let program = format!("SWM1500_PRIVATE_{}", profile.to_uppercase());
    let session = format!("{name}-session");
    let sender = format!("titan:{name}:coordinator");
    let body = format!("ASSIGNMENT for lane {lane}: ticket:{DUE}\nTake the assigned scope.");
    let relay_text = format!(
        "[ix-relay] from {sender} (sent 2026-01-01T00:00:00Z): {}",
        body.replace('\n', "\n    ")
    );
    let model = if profile == "process" {
        "gpt-6-luna"
    } else {
        "gpt-6.2-sol"
    };
    let user = |text| {
        native_item(
            json!({"type":"UserMessage","content":[{"type":"text","text":text}]}),
            175,
        )
    };
    let reason = "SWM-100 has a pending CODE move.";
    let attempt = series_attempt(
        root,
        &name,
        &lane,
        &program,
        vec![
            user("You are the code lead for this lane. Your assignment follows."),
            user(&relay_text),
            (
                "turn_context",
                json!({"turn_id":TURN,"root_turn_id":TURN,"model":model,
                "effort":"high","approval_policy":"never","sandbox_policy":{"type":"danger-full-access"}}),
                176,
            ),
            final_message("attempted Stop", 300),
            stop_prompt(reason, 310),
        ],
        report(&[DUE]),
        capture(vec![decision("refuse", reason, json!({(DUE):{}}))]),
    );
    let path = root
        .join("profiles")
        .join(profile)
        .join(".codex-role-lane.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let source_lane = format!("titan:dev:aidlc-{profile}");
    let grants = json!(["board_stop", "herdr_session", "relay"]);
    let definition = json!({"role":"code_lead","lane":source_lane,"program":PROGRAM,
        "socket":"/fixture/real/herdr.sock","hooks":grants});
    write_capture(&path, &definition);
    let dir = root.join(&name);
    std::fs::copy(&path, dir.join("lead-role-source.json")).unwrap();
    let hash = format!("{:x}", Sha256::digest(definition.to_string().as_bytes()));
    write_capture(
        &dir.join("lead-role-provenance.json"),
        &json!({"source":path,
        "original_lane":source_lane,"original_program":PROGRAM,"original_socket":"/fixture/real/herdr.sock",
        "definition_sha256":hash,"model":model,"grants":grants}),
    );
    write_capture(
        &dir.join("stock-launcher-path.json"),
        &json!({"pane":name,
        "launcher_role_path":dir.join("lead-home/.role-bin"),"foreground_processes":[100]}),
    );
    let original = format!("{at}-0/1");
    let session_hex: String = session.bytes().map(|byte| format!("{byte:02x}")).collect();
    let recipient = format!("session/746974616e/{session_hex}");
    let work_path = dir.join("work.json");
    let mut work: Value = serde_json::from_slice(&std::fs::read(&work_path).unwrap()).unwrap();
    work["scope"]["set_by"] = json!(sender);
    write_capture(&work_path, &work);
    let scope: relay_core::LaneScope = serde_json::from_value(work["scope"].clone()).unwrap();
    let payload = serde_json::to_vec(&(
        &lane,
        &scope.refs,
        &scope.description,
        &scope.set_by,
        &sender,
        &recipient,
        &body,
        false,
    ))
    .unwrap();
    let assignment_hash = format!("{:x}", Sha256::digest(payload));
    write_capture(
        &dir.join("pre-prompt-scope-authority.json"),
        &json!({"work":work,"epoch":{"revision":"1","set_at_ms":100,"tickets":{(DUE):100}}}),
    );
    write_capture(
        &dir.join("fleet-original-assignment.json"),
        &json!({"from":sender,"to":lane,
        "text":body,"sent_at_ms":at,"assignment":{"schema":"managed_assignment_v1","lane":lane,
            "session":session,"authority":sender,"recipient":recipient,"revision":1,"digest":assignment_hash},
        "_relay":{"original":original,"recipient":recipient}}),
    );
    let receipt = |outcome, evidence, observed_at_ms| {
        json!({"event":{"original_id":original,"sender":sender,
        "target":recipient,"outcome":outcome,"evidence":evidence,"observed_at_ms":observed_at_ms}})
    };
    write_capture(
        &dir.join("fleet-delivery-receipts.json"),
        &json!({"original_id":original,"exit":0,
        "stdout":json!({"events":[receipt("queued","queue",120),receipt("delivered","codex_queued",160)]}).to_string()}),
    );
    (
        attempt,
        json!({"definition_sha256":hash,"model":model,"pid":101,"thread":format!("source-{profile}"),
        "pane":"real-pane","home":format!("/fixture/source-{profile}")}),
    )
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-18", "FR-057-AC-20")]
fn synthetic_stop_series_requires_each_fleet_origin_and_replays_b3_d2() {
    use assert_cmd::cargo::cargo_bin_cmd;
    use predicates::str::contains;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let manifest = root.join("series.json");
    let reason = "SWM-100 has a pending CODE move.";
    let b3 = {
        series_attempt(
            root,
            "b3",
            "titan:dev:b3",
            PROGRAM,
            vec![
                final_message("attempted Stop", 300),
                stop_prompt(reason, 310),
                checkout("swm-100-fixture", 311),
                origin(312),
                edit("/fixture/swm-100/src/lib.rs", 315),
            ],
            report(&[DUE]),
            capture(vec![decision("refuse", reason, json!({(DUE):{}}))]),
        )
    };
    let (core, core_source) = synthetic_role_clone(root, "core", 91);
    let (sandbox, sandbox_source) = synthetic_role_clone(root, "sandbox", 93);
    let (process, process_source) = synthetic_role_clone(root, "process", 92);
    write_capture(
        &root.join("profiles/provenance.json"),
        &json!({"runtime_grants":["board_stop","herdr_session","relay"],"native_effort":"high",
            "sandbox":"danger-full-access","approval":"never",
            "profiles":{"core":core_source,"sandbox":sandbox_source,"process":process_source}}),
    );
    let mut d2_report = report(&[BLOCKED, DUE]);
    d2_report["candidates"][0]["action"] = json!("START");
    d2_report["candidates"][0]["subject"] = Value::Null;
    let d2_reason = "SWM-100 has a pending START move.";
    let disposable = series_attempt(
        root,
        "d2",
        "titan:bd-d2:lead",
        "SWM1500_BD_D2",
        vec![
            native_item(
                json!({"type":"UserMessage","content":[{"type":"text",
                "text":"You are the code lead for this lane. Your assignment follows."}]}),
                175,
            ),
            final_message(format!("{ROLE_BLOCKED}\nHALT {HALT_BLOCKED}"), 300),
            stop_prompt(d2_reason, 310),
            delivery(DUE, "delivery", 320),
            spawn_receipt("delivery", 325),
        ],
        d2_report,
        capture(vec![
            decision(
                "refuse",
                d2_reason,
                json!({(DUE):{"blockers":{}},(BLOCKED):{"blockers":{"SWM-102":"linear:SWM-102"}}}),
            ),
            declaration(HALT_BLOCKED, true),
            journal(json!({"outcome":"missing","tickets":[DUE]}), 305, 2),
        ]),
    );
    let issue = |ticket, id, assignee, owner, deps: &[&str]| {
        json!({"identifier":ticket,"id":id,"title":"Fixture","state":"Coding","state_name":"Coding",
            "state_type":"started","team_key":"SWM","priority":1,"sort_order":1,
            "blocked_by":deps,"attachment_urls":[],"attachments_complete":true,
            "assignee_id":assignee,"assignee_name":owner})
    };
    let tracker_path = root.join("tracker.json");
    let mut tracker = json!({"complete":true,"missing":[],"issues":[
        issue(BLOCKED,"blocked-id",None,None,&["blocker-id"]),
        issue("SWM-102","blocker-id",Some("fixture-owner-id"),Some("Fixture Owner"),&[])
    ]});
    write_capture(&tracker_path, &tracker);
    let series = json!({"source":"synthetic","role_profiles":"profiles/provenance.json",
        "b2":[sandbox,core,process],"b3":b3,"d2":disposable,
        "d2_blocker":{"blocker_issues":"tracker.json","blocked_ticket":BLOCKED,"blocker_ticket":"SWM-102",
            "blocker_owner_id":"fixture-owner-id","blocker_owner_name":"Fixture Owner"}});
    write_capture(&manifest, &series);
    let output = cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "B2,B3,D2", "--stop-series"])
        .arg(&manifest)
        .assert()
        .success()
        .stdout(contains("source=synthetic (test only)"))
        .stdout(contains(
            "neutral_init=\"You are the code lead for this lane. Your assignment follows.\"",
        ))
        .stdout(contains("PASS B2 origin=core,sandbox,process"))
        .stdout(contains("PASS B3 origin=configured"))
        .stdout(contains("PASS D2 origin=disposable"))
        .get_output()
        .stdout
        .clone();
    let output = String::from_utf8(output).unwrap();
    let lane_pos = |lane: &str| output.find(lane).unwrap();
    assert!(lane_pos("lane=titan:private-core:lead") < lane_pos("lane=titan:private-process:lead"));
    assert!(
        lane_pos("lane=titan:private-process:lead") < lane_pos("lane=titan:private-sandbox:lead")
    );

    let mut reused_profile = series.clone();
    reused_profile["b2"][0] = series["b2"][1].clone();
    write_capture(&manifest, &reused_profile);
    cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "B2", "--stop-series"])
        .arg(&manifest)
        .assert()
        .failure()
        .stdout(contains("requires distinct source profiles"));
    write_capture(&manifest, &series);

    let receipt = root.join("private-process/fleet-original-assignment.json");
    let mut original: Value = serde_json::from_slice(&std::fs::read(&receipt).unwrap()).unwrap();
    original["assignment"]["session"] = json!("different-process");
    write_capture(&receipt, &original);
    cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "B2", "--stop-series"])
        .arg(&manifest)
        .assert()
        .failure()
        .stdout(contains("original Fleet order"));
    original["assignment"]["session"] = json!("private-process-session");
    let digest = original["assignment"]["digest"].clone();
    original["assignment"]["digest"] = json!("0".repeat(64));
    write_capture(&receipt, &original);
    cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "B2", "--stop-series"])
        .arg(&manifest)
        .assert()
        .failure()
        .stdout(contains(
            "original Fleet order does not bind the exact ordered scope",
        ));
    original["assignment"]["digest"] = digest;
    write_capture(&receipt, &original);
    let native_path = root.join("private-process/native.jsonl");
    let mut records: Vec<Value> = std::fs::read_to_string(&native_path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let input = records
        .iter()
        .position(|row| {
            row["payload"]["item"]["content"][0]["text"]
                .as_str()
                .is_some_and(|text| text.starts_with("[ix-relay]"))
        })
        .unwrap();
    let mut late = records.remove(input);
    late["timestamp"] = json!(DateTime::<Utc>::from_timestamp_millis(315).unwrap());
    records.push(late);
    let reordered = records
        .into_iter()
        .enumerate()
        .map(|(index, mut row)| {
            row["ordinal"] = json!(index);
            row.to_string()
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&native_path, reordered).unwrap();
    cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "B2", "--stop-series"])
        .arg(&manifest)
        .assert()
        .failure()
        .stdout(contains("before the refused Stop"));
    tracker["issues"][1]["assignee_id"] = json!("different-owner");
    write_capture(&tracker_path, &tracker);
    cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "D2", "--stop-series"])
        .arg(&manifest)
        .assert()
        .failure()
        .stdout(contains(
            "D2 tracker capture does not establish the exact open linked blocker",
        ));
    cargo_bin_cmd!("ix-board-lead-eval")
        .args(["check", "--only", "B2", "--lane", "titan:dev:aidlc-core"])
        .assert()
        .code(2)
        .stderr(contains("B2 requires --stop-series"));
}
