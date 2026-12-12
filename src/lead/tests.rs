// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;
use serde_json::from_value;

const LANE: &str = "draco:QSL:code";
const NOW: i64 = 5_000_000;

fn fixture() -> (ProgramScope, Snapshot, WorkspaceSnapshot) {
    let program = from_value(json!({
        "version":1,"program":"QSL","lanes":[{"address":LANE,"slots":1}],
        "scope":{"refs":[{"kind":"project","id":"p"}],"set_by":"planner","set_at_ms":42}
    }))
    .unwrap();
    let work = from_value(json!({
        "version":3,"observed_at_ms":NOW,
        "binding":{"machine":"draco","pane":"pane","session":"session","process_id":11,
            "kind":"codex","address":LANE},
        "assignments":[],"paused":null,
        "scope":{"refs":[{"kind":"ticket","id":"QSL-1"},{"kind":"ticket","id":"QSL-3"},
            {"kind":"ticket","id":"QSL-2"}],"set_by":"planner","set_at_ms":42}
    }))
    .unwrap();
    let project = from_value(json!({
        "id":"p","identifier":null,"name":"Parser","updated_at":null,"description":"",
        "content":null,"status":"Started","priority":0,"sort_order":0.0,
        "target_date":null,"team_keys":[],"milestones":[],"initiatives":[]
    }))
    .unwrap();
    let issues = (1..=3)
        .map(|n| {
            from_value(json!({
                "id":format!("id-{n}"),"identifier":format!("QSL-{n}"),"title":"Task",
                "description":null,"state":"Specced","state_name":"Specced",
                "state_type":if n==1 {"completed"} else {"unstarted"},
                "parent_id":null,"team_key":"QSL","assignee_id":null,"assignee_name":null,
                "project_id":"p","project_milestone_id":null,"priority":0.0,"sort_order":n,
                "blocked_by":[],"created_at":null,"updated_at":null,"attachment_urls":[],
                "attachments_complete":true
            }))
            .unwrap()
        })
        .collect();
    (
        program,
        work,
        WorkspaceSnapshot {
            projects: vec![project],
            issues,
            fetched_at: NOW / 1000,
        },
    )
}

#[test]
#[trace("FR-057-AC-1")]
fn progress_and_candidates_follow_assignment_order_and_readiness() {
    let (program, work, mut data) = fixture();
    let report = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    assert_eq!(
        (report.assigned.len(), report.completed, report.remaining),
        (3, 1, 2)
    );
    assert_eq!(report.next.as_deref(), Some("QSL-3"));
    data.issues[2]
        .blocked_by
        .push(crate::IssueId("missing".into()));
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .as_deref(),
        Some("QSL-2")
    );
    data.issues[1].state = "Backlog".into();
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "NO_START"
    );
    data.issues[1].state = "Specced".into();
    data.projects[0].status = "Paused".into();
    assert!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .is_none()
    );
}

#[test]
#[trace("FR-057-AC-2")]
fn only_current_unambiguous_lane_evidence_permits_a_start() {
    let (mut program, mut work, mut data) = fixture();
    assert!(evaluate("other:QSL:code", &program, &work, &data, NOW).is_err());
    assert!(evaluate(LANE, &program, &work, &data, NOW + 11_000).is_err());
    data.fetched_at -= 301;
    assert!(evaluate(LANE, &program, &work, &data, NOW).is_err());
    data.fetched_at += 301;
    work.paused = Some(from_value(json!({"by":"operator","at_ms":NOW})).unwrap());
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "PAUSED"
    );
    work.paused = None;
    work.assignments.push(
        from_value(json!({"agent_id":"a","name":"coder","ticket":"QSL-3",
        "role":"coder","status":"running","reported_at_ms":NOW}))
        .unwrap(),
    );
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW).unwrap().status,
        "FULL"
    );
    program.lanes[0].slots = Some(2);
    assert_eq!(
        evaluate(LANE, &program, &work, &data, NOW)
            .unwrap()
            .next
            .as_deref(),
        Some("QSL-2")
    );
    work.assignments[0].reported_at_ms = 0;
    assert!(evaluate(LANE, &program, &work, &data, NOW).is_err());
    work.assignments.clear();
    data.issues[2].project_id = None;
    assert!(evaluate(LANE, &program, &work, &data, NOW).is_err());
}

#[test]
#[trace("FR-057-AC-2", "FR-057-AC-3")]
fn only_main_stop_for_the_same_pane_and_session_is_eligible() {
    let (_, work, _) = fixture();
    let mut event: Event = from_value(
        json!({"hook_event_name":"Stop","session_id":"session","stop_hook_active":false}),
    )
    .unwrap();
    assert!(event.owns(&work, "pane"));
    assert!(!event.owns(&work, "wrong"));
    event.stop_hook_active = true;
    assert!(!event.owns(&work, "pane"));
    event.stop_hook_active = false;
    event.agent_id = Some("child".into());
    assert!(!event.owns(&work, "pane"));
    event.agent_id = None;
    event.session_id = "other".into();
    assert!(!event.owns(&work, "pane"));
    assert!(from_value::<Event>(json!({"hook_event_name":"Stop","session_id":"session"})).is_err());
}

#[test]
#[trace("FR-057-AC-3", "FR-057-AC-4")]
fn shadow_and_write_errors_allow_stop_and_concurrent_claims_block_once() {
    let (program, work, data) = fixture();
    let report = evaluate(LANE, &program, &work, &data, NOW).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path();
    assert_eq!(response(&report, false, path), json!({}));
    let file = tempfile::NamedTempFile::new().unwrap();
    assert_eq!(response(&report, true, file.path()), json!({}));
    let outputs = std::thread::scope(|scope| {
        let a = scope.spawn(|| response(&report, true, path));
        let b = scope.spawn(|| response(&report, true, path));
        [a.join().unwrap(), b.join().unwrap()]
    });
    assert_eq!(
        outputs
            .iter()
            .filter(|out| out["decision"] == "block")
            .count(),
        1
    );
    assert!(
        outputs
            .iter()
            .any(|out| out["reason"].as_str().is_some_and(|s| s.contains("QSL-3")))
    );
    assert_eq!(response(&report, true, path), json!({}));
    let mut reassigned = work;
    reassigned.scope.as_mut().unwrap().set_at_ms += 1;
    let other = evaluate(LANE, &program, &reassigned, &data, NOW).unwrap();
    assert_eq!(response(&other, true, path)["decision"], "block");
}
