// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use crate::{
    WorkflowStateType,
    fleet::activity::{Policy, parse_builds},
    lead::{
        evaluate_with_workers, native,
        tests::{LANE, NOW, fixture},
    },
};
use ix_trace_rs::trace;
use serde_json::json;

fn status(owner: &str, ticket: &str, phase: &str, queued: i64) -> Vec<super::Build> {
    let mut data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/fleet-state/ixbuild/running-qsl.json"
    ))
    .unwrap();
    let row = &mut data["requests"][0];
    row["owner"] = json!(owner);
    row["ticket"] = json!(ticket);
    row["lifecycle_state"] = json!(phase);
    row["queued_at_ms"] = json!(queued);
    row["running_at_ms"] = json!(NOW - 1000);
    if phase != "running" {
        row["finished_at_ms"] = json!(NOW - 500);
    }
    parse_builds(
        &data.to_string(),
        LANE,
        &Policy::default(),
        (NOW / 1000) as u64,
    )
    .unwrap()
    .tickets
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
