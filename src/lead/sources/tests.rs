// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use crate::{
    WorkflowStateType,
    fleet::activity::{Policy, parse_builds},
    lead::{
        StopReviews, evaluate_with_workers, native, project_halt_facts,
        tests::{LANE, NOW, fixture},
    },
};
use ix_trace_rs::trace;
use serde_json::json;

fn status(owner: &str, ticket: &str, phase: &str, queued: i64) -> Vec<super::Build> {
    status_for(owner, ticket, phase, queued, "redacted-running")
}

pub(in crate::lead) fn status_for(
    owner: &str,
    ticket: &str,
    phase: &str,
    queued: i64,
    id: &str,
) -> Vec<super::Build> {
    let data = status_payload_for(owner, ticket, phase, queued, id);
    parse_builds(
        &data.to_string(),
        LANE,
        &Policy::default(),
        (NOW / 1000) as u64,
    )
    .unwrap()
    .tickets
}

pub(in crate::lead) fn status_payload_for(
    owner: &str,
    ticket: &str,
    phase: &str,
    queued: i64,
    id: &str,
) -> serde_json::Value {
    let mut data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/fleet-state/ixbuild/running-qsl.json"
    ))
    .unwrap();
    data["observed_at_ms"] = json!(NOW);
    let row = &mut data["requests"][0];
    row["owner"] = json!(owner);
    row["ticket"] = json!(ticket);
    row["request_id"] = json!(id);
    row["lifecycle_state"] = json!(phase);
    row["queued_at_ms"] = json!(queued);
    match phase {
        "queued" | "admitted" => {
            row.as_object_mut().unwrap().remove("running_at_ms");
        }
        "running" => row["running_at_ms"] = json!(NOW - 1000),
        _ => {
            row["running_at_ms"] = json!(NOW - 1000);
            row["finished_at_ms"] = json!(NOW - 500);
        }
    }
    data
}

#[test]
#[trace("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
fn codex_wait_uses_running_attribution_and_only_the_same_terminal_attempt() {
    let epoch = NOW - 2500;
    let queued_at = NOW - 2000;
    let rows = status(LANE, "QSL-3", "running", queued_at);
    let running = rows[0].running_attempt(epoch, NOW).unwrap();
    assert_eq!(&running.attempt_sha256[..16], rows[0].attempt());
    assert_eq!(running.running_at_ms, NOW - 1000);
    assert!(rows[0].running_attempt(queued_at + 1, NOW).is_none());
    assert!(rows[0].running_attempt(epoch, NOW - 1001).is_none());
    assert!(status("draco:other:code", "QSL-3", "running", queued_at).is_empty());
    for phase in ["queued", "admitted"] {
        let parked = status(LANE, "QSL-3", phase, queued_at);
        assert!(parked[0].running_attempt(epoch, NOW).is_none());
        assert!(parked[0].terminal_attempt(&running, NOW).is_none());
    }

    let done = status(LANE, "QSL-3", "succeeded", queued_at);
    let terminal = done[0].terminal_attempt(&running, NOW).unwrap();
    assert_eq!(terminal.finished_at_ms, NOW - 500);
    assert_eq!(terminal.terminal_state, "succeeded");
    assert!(done[0].terminal_attempt(&running, NOW - 501).is_none());
    let other = status_for(LANE, "QSL-3", "succeeded", queued_at + 1, "other-attempt");
    assert!(other[0].terminal_attempt(&running, NOW).is_none());
}

#[test]
#[trace("FR-057-AC-18")]
fn ordinary_stop_verifies_either_a_scoped_live_build_or_a_session_wake() {
    let (program, mut work, data) = fixture();
    work.binding.kind = "claude".into();
    let mut report = super::super::evaluate(LANE, &program, &work, &data, NOW).unwrap();
    let ticket = "QSL-3";
    report.assigned.retain(|assigned| assigned == ticket);
    let source = |owner, source_ticket, phase, queued| {
        let mut status = status_payload_for(owner, source_ticket, phase, queued, "fixture-build");
        status["host"] = json!("draco");
        status["store_id"] = json!("fixture");
        status["schema_version"] = json!(1);
        status["next_event_sequence"] = json!(20);
        let row = &mut status["requests"][0];
        row["admitted_at_ms"] = json!(null);
        if phase == "queued" {
            row["running_at_ms"] = json!(null);
        }
        if phase != "succeeded" {
            row["finished_at_ms"] = json!(null);
        }
        parse_builds(
            &status.to_string(),
            LANE,
            &Policy::default(),
            (NOW / 1000) as u64,
        )
        .unwrap()
        .tickets
    };
    let live = source(LANE, ticket, "running", NOW - 2000);
    assert!(live[0].request_evidence.is_some());
    let job = live[0].attempt().to_owned();
    let waiting = json!({"ticket":ticket,"state":"waiting","job":job});
    let with_wake = json!({"ticket":ticket,"state":"waiting","job":job,"wake":"wake-1"});
    let cron = |ticket: &str| json!([{"id":"wake-1","schedule":"*/15 * * * *","recurring":true,"prompt":format!("RESUME {ticket} {job}")}]);
    let context = crate::halt::Context {
        program: "QSL",
        lane: LANE,
        session: &work.binding.session,
        child: None,
    };
    for (name, declaration, crons, builds, answer) in [
        (
            "build only",
            &waiting,
            json!(null),
            Some(live.clone()),
            "allow",
        ),
        ("wake only", &with_wake, cron(ticket), Some(vec![]), "allow"),
        ("no source", &waiting, json!(null), None, "cannot_decide"),
        (
            "wake unavailable",
            &with_wake,
            json!(null),
            Some(live),
            "cannot_decide",
        ),
        (
            "foreign wake",
            &with_wake,
            cron("QSL-9"),
            Some(vec![]),
            "refuse",
        ),
        (
            "foreign ticket",
            &waiting,
            json!(null),
            Some(source(LANE, "QSL-9", "running", NOW - 2000)),
            "refuse",
        ),
        (
            "stale build",
            &waiting,
            json!(null),
            Some(source(LANE, ticket, "running", 1)),
            "refuse",
        ),
        (
            "unbound queue fact",
            &waiting,
            json!(null),
            Some(source("peter@draco:code", ticket, "queued", NOW - 2000)),
            "refuse",
        ),
        (
            "terminal despite wake",
            &with_wake,
            cron(ticket),
            Some(source(LANE, ticket, "succeeded", NOW - 2000)),
            "refuse",
        ),
    ] {
        report.builds = builds;
        let facts = project_halt_facts(
            &program,
            &work,
            &data,
            &report,
            &StopReviews::Ordinary(None),
            &Default::default(),
            NOW,
        );
        let input: crate::halt::Input = serde_json::from_value(
            json!({"session_crons":crons,"last_assistant_message":format!("HALT {declaration}")}),
        )
        .unwrap();
        let reason = input.check_with_journal(&context, Ok(&facts), None, |events| {
            assert_eq!(events.last().unwrap()["answer"], answer, "{name}");
            assert_eq!(events[0]["source_evidence"]["kind"], "wake", "{name}");
            if name == "terminal despite wake" {
                assert_eq!(events[0]["reason"], "the exact build already ended");
            }
            Ok(())
        });
        assert_eq!(reason.is_none(), answer == "allow", "{name}");
    }
}

#[test]
#[trace("FR-062-AC-1", "FR-062-AC-2")]
fn build_evidence_blocks_only_the_observed_ticket_without_spending_worker_capacity() {
    let (program, work, data) = fixture();
    let mut sample = native::fixture(&work, vec![]);
    for (owner, ticket, queued, expected) in [
        (LANE, "QSL-3", NOW - 2000, "QSL-2"),
        (LANE, "QSL-3", 1, "QSL-3"),
        ("draco:other:code", "QSL-3", NOW - 2000, "QSL-3"),
        ("peter@draco:other:code", "QSL-3", NOW - 2000, "QSL-3"),
        (LANE, "QSL-42", NOW - 2000, "QSL-3"),
    ] {
        sample.builds = Some(status(owner, ticket, "running", queued));
        let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&sample)).unwrap();
        assert!(r.native_complete);
        assert_eq!(r.occupied, 0);
        assert_eq!(r.next.as_deref(), Some(expected));
        assert!(!json!(r).to_string().contains("redacted-running"));
    }
    let old = evaluate_with_workers(LANE, &program, &work, &data, NOW, None).unwrap();
    assert!(!old.native_complete);
}

#[test]
#[trace("FR-062-AC-2")]
fn build_result_is_an_inspection_duty_and_cannot_override_an_active_retry_or_pause() {
    let (program, mut work, mut data) = fixture();
    data.issues[2].state_type = WorkflowStateType::Started;
    let mut sample = native::fixture(&work, vec![]);
    for (state, action) in [("failed", "CHECK_BUILD"), ("succeeded", "CHECK_WORK")] {
        sample.builds = Some(status(LANE, "QSL-3", state, NOW - 2000));
        let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&sample)).unwrap();
        assert_eq!(r.action, Some(action));
        assert_eq!(r.next.as_deref(), Some("QSL-3"));
        assert_eq!(r.occupied, 0);
    }
    sample
        .builds
        .as_mut()
        .unwrap()
        .extend(status(LANE, "QSL-3", "running", NOW - 1500));
    let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&sample)).unwrap();
    assert_eq!(r.next.as_deref(), Some("QSL-2"));
    work.paused = Some(serde_json::from_value(json!({"by":"operator","at_ms":NOW})).unwrap());
    let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&sample)).unwrap();
    assert!(!r.native_complete);
    assert_eq!(r.status, "PAUSED");
}
