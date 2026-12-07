// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;
use relay_core::assignment::{AssignTransition, AssignedTicket, AssignmentList};

const LANE: &str = "draco:qsl:code";
const COORDINATOR: &str = "draco:qsl:arch";
const NOW: i64 = 1_000_000;

fn roster() -> Roster {
    serde_json::from_value(serde_json::json!({
        "schema_version":1,"status_request_ids":["request-1"],
        "complete_held_and_queued":true,"staffing_paused":true,
        "lanes":[{"lane":LANE,"worker_session_id":"worker-session","status_agent":"worker",
            "held_tickets":["OTHER-12"],"queued_tickets":["QSL-34"],
            "evidence_refs":["reply:request-1/worker","artifact:current-head"],
            "expected_plan_version":{"state":"version","version":1}}],
        "released_orders":[]
    }))
    .expect("bounded roster")
}

fn plan(version: u64, at: i64, tickets: &[&str]) -> AssignmentList {
    AssignmentList {
        lane: LANE.into(),
        version,
        written_at_ms: at,
        tickets: tickets
            .iter()
            .map(|id| AssignedTicket {
                id: (*id).into(),
                reference: (*id).into(),
            })
            .collect(),
    }
}

fn registration(tab: &str, name: &str, sid: &str) -> relay_core::Registration {
    serde_json::from_value(
        serde_json::json!({"name":name,"machine":"draco","kind":"claude",
            "session_id":sid,"herdr_pane":"w1:p1","last_seen_ms":NOW,
            "place":{"workspace":"qsl","tab":tab,"herdr_ids":{
                "workspace":"w1","tab":"t1","pane":"w1:p1","session_id":sid,"verified_at_ms":NOW}}
        }),
    )
    .expect("genuine session registration fixture")
}

fn coverage() -> crate::fleet::RetainedOrderCoverage {
    crate::fleet::RetainedOrderCoverage {
        available: true,
        since_ms: NOW - 100,
        until_ms: NOW,
        oldest_available_ms: Some(NOW - 100),
        skipped: 0,
        unavailable_reason: None,
        historical_gaps: Vec::new(),
    }
}

fn state() -> RosterState {
    let plans = BTreeMap::from([(
        LANE.into(),
        VerifiedPlan {
            version: 1,
            written_at_ms: NOW - 50,
            tickets: vec!["OTHER-12".into(), "QSL-34".into()],
        },
    )]);
    let mut baseline = Baseline {
        schema_version: 1,
        coordinator: COORDINATOR.into(),
        coordinator_session_id: "coordinator-session".into(),
        scope_revision: "scope-1".into(),
        adopted_at_ms: NOW - 50,
        retained_lower_ms: NOW - 100,
        roster: roster(),
        plans: plans.clone(),
        assignment_cursor: "1-0".into(),
        proof_hash: String::new(),
    };
    baseline.proof_hash = super::super::digest(&baseline).expect("baseline proof");
    RosterState {
        baseline,
        verified_plans: plans,
        assignment_cursor: "1-0".into(),
    }
}

#[test]
#[trace("FR-054-AC-11")]
fn expected_version_is_required_and_never_written_differs_from_verified_empty() {
    let mut value = serde_json::to_value(roster()).expect("roster JSON");
    value["lanes"][0]
        .as_object_mut()
        .expect("lane")
        .remove("expected_plan_version");
    assert!(serde_json::from_value::<Roster>(value.clone()).is_err());
    value["lanes"][0]["expected_plan_version"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<Roster>(value).is_err());
    let mut lane = roster().lanes.remove(0);
    lane.expected_plan_version = ExpectedPlanVersion::NeverWritten;
    assert!(lane.matches_plan(None));
    assert!(!lane.matches_plan(Some(&plan(1, NOW, &[]))));
    lane.expected_plan_version = ExpectedPlanVersion::Version { version: 1 };
    assert!(!lane.matches_plan(None));
    assert!(lane.matches_plan(Some(&plan(1, NOW, &[]))));
    assert!(!lane.matches_plan(Some(&plan(2, NOW, &[]))));
}

#[test]
#[trace("FR-054-AC-11")]
fn complete_bounded_roster_preserves_foreign_holdings_and_rejects_duplicates() {
    let original = roster();
    original.validate().expect("complete roster");
    assert_eq!(
        original.lanes[0].tickets().collect::<Vec<_>>(),
        ["OTHER-12", "QSL-34"]
    );
    for mutation in 0..5 {
        let mut changed = original.clone();
        match mutation {
            0 => changed.complete_held_and_queued = false,
            1 => changed.staffing_paused = false,
            2 => changed.lanes[0].queued_tickets.push("other-12".into()),
            3 => changed.lanes[0].evidence_refs = vec!["x".repeat(513)],
            _ => changed.lanes[0].queued_tickets = (0..51).map(|n| format!("QSL-{n}")).collect(),
        }
        assert!(changed.validate().is_err(), "mutation {mutation}");
    }
}

#[test]
#[trace("FR-054-AC-11")]
fn release_assertions_require_exact_unique_order_and_roster_session() {
    let mut valid = roster();
    valid.released_orders.push(ReleasedOrder {
        order_id: "order-1".into(),
        lane: LANE.into(),
        worker_session_id: "worker-session".into(),
        evidence_refs: vec!["artifact:release-order-1".into()],
    });
    valid.validate().expect("evidenced release");
    for mutation in 0..4 {
        let mut changed = valid.clone();
        match mutation {
            0 => changed.released_orders[0].worker_session_id = "old-session".into(),
            1 => changed.released_orders[0].lane = "draco:qsl:other".into(),
            2 => changed.released_orders[0].evidence_refs.clear(),
            _ => changed
                .released_orders
                .push(changed.released_orders[0].clone()),
        }
        assert!(changed.validate().is_err(), "mutation {mutation}");
    }
}

#[test]
#[trace("FR-054-AC-11")]
fn current_plans_advance_through_owned_history_without_renewing_baseline() {
    let initial = state();
    let entry = super::super::Program {
        coordinator: COORDINATOR.into(),
        scope: "/scope".into(),
        enforce: true,
    };
    let agents = [
        registration("arch", "coordinator", "coordinator-session"),
        registration("code", "worker", "worker-session"),
    ];
    let plans = BTreeMap::from([(
        LANE.into(),
        Some(plan(1, NOW - 50, &["OTHER-12", "QSL-34"])),
    )]);
    verify_current(
        &initial,
        &entry,
        "scope-1",
        NativeRoster {
            registrations: &agents,
            observed_at_ms: NOW,
        },
        &plans,
        &coverage(),
        &[],
    )
    .expect("same valid baseline");
    let mut earlier_order_window = coverage();
    earlier_order_window.until_ms = NOW - 10;
    verify_current(&initial, &entry, "scope-1", NativeRoster { registrations: &agents, observed_at_ms: NOW }, &plans, &earlier_order_window, &[]).expect("watcher renewal after order snapshot is not a future native identity when checked against a later server observation");
    let event = AssignTransition {
        id: "2-0".into(),
        op: "append".into(),
        lane: LANE.into(),
        writer: COORDINATOR.into(),
        version: 2,
        tickets: vec!["OTHER-12".into(), "QSL-34".into(), "QSL-35".into()],
        order_id: None,
        from: None,
        reason: None,
        at_ms: NOW - 10,
    };
    let advanced = BTreeMap::from([(
        LANE.into(),
        Some(plan(2, NOW - 10, &["OTHER-12", "QSL-34", "QSL-35"])),
    )]);
    let result = verify_current(
        &initial,
        &entry,
        "scope-1",
        NativeRoster {
            registrations: &agents,
            observed_at_ms: NOW,
        },
        &advanced,
        &coverage(),
        std::slice::from_ref(&event),
    )
    .expect("known writer transition");
    assert_eq!(result.verified_plans[LANE].version, 2);
    assert_eq!(
        serde_json::to_value(&result.baseline).unwrap(),
        serde_json::to_value(&initial.baseline).unwrap()
    );
    assert!(
        verify_current(
            &initial,
            &entry,
            "scope-1",
            NativeRoster {
                registrations: &agents,
                observed_at_ms: NOW
            },
            &advanced,
            &coverage(),
            &[]
        )
        .is_err(),
        "missing history"
    );
    for mutation in 0..3 {
        let mut bad = event.clone();
        match mutation {
            0 => bad.version = 3,
            1 => bad.writer = "foreign:writer:arch".into(),
            _ => bad.op = "move".into(),
        }
        assert!(
            verify_current(
                &initial,
                &entry,
                "scope-1",
                NativeRoster {
                    registrations: &agents,
                    observed_at_ms: NOW
                },
                &advanced,
                &coverage(),
                &[bad]
            )
            .is_err()
        );
    }
    let mut expired = coverage();
    expired.since_ms = NOW - 49;
    assert!(
        verify_current(
            &initial,
            &entry,
            "scope-1",
            NativeRoster {
                registrations: &agents,
                observed_at_ms: NOW
            },
            &plans,
            &expired,
            &[]
        )
        .is_err()
    );
    assert!(
        verify_current(
            &initial,
            &entry,
            "other-scope",
            NativeRoster {
                registrations: &agents,
                observed_at_ms: NOW
            },
            &plans,
            &coverage(),
            &[]
        )
        .is_err()
    );
    let changed = [
        registration("arch", "coordinator", "new-session"),
        agents[1].clone(),
    ];
    assert!(
        verify_current(
            &initial,
            &entry,
            "scope-1",
            NativeRoster {
                registrations: &changed,
                observed_at_ms: NOW
            },
            &plans,
            &coverage(),
            &[]
        )
        .is_err()
    );
    let changed = [
        agents[0].clone(),
        registration("code", "worker", "new-worker"),
    ];
    assert!(
        verify_current(
            &initial,
            &entry,
            "scope-1",
            NativeRoster {
                registrations: &changed,
                observed_at_ms: NOW
            },
            &plans,
            &coverage(),
            &[]
        )
        .is_err()
    );
}

#[test]
#[trace("FR-054-AC-11")]
fn roster_with_the_single_status_request_id_field_is_refused() {
    let mut value = serde_json::to_value(roster()).expect("roster json");
    let object = value.as_object_mut().expect("roster object");
    object.remove("status_request_ids");
    object.insert("status_request_id".into(), "request-1".into());
    assert!(serde_json::from_value::<Roster>(value).is_err());
}

#[test]
#[trace("FR-054-AC-11")]
fn roster_requires_one_or_more_unique_status_requests() {
    let mut empty = roster();
    empty.status_request_ids.clear();
    assert!(empty.validate().is_err());
    let mut repeated = roster();
    repeated
        .status_request_ids
        .push("request-1".parse().expect("request id"));
    assert!(repeated.validate().is_err());
    let mut two = roster();
    two.status_request_ids
        .push("request-2".parse().expect("request id"));
    two.validate().expect("two distinct requests");
}
