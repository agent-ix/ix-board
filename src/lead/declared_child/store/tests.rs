// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::super::{
    journal::{Observation, Outcome, tests::fixture},
    test_relay::TestRelay,
};
use super::*;

#[test]
#[trace("FR-057-AC-33", "FR-057-AC-36")]
fn pre_replay_fence_rejects_a_concurrent_journal_change() {
    let relay = TestRelay::with_programs([]);
    let client = redis::Client::open(relay.url.as_str()).unwrap();
    let mut conn = client.get_connection().unwrap();
    let mut other = client.get_connection().unwrap();
    let prefix = relay.prefix.as_str();
    let (mut journal, parent, call, operation) = fixture();
    journal
        .reserve(parent.clone(), call.clone(), operation.clone(), 2)
        .unwrap();
    journal.bind_original_generation(&call, 7).unwrap();
    let key = journal_key(prefix, &parent.program, &parent.binding);
    let raw = journal.encode().unwrap();
    redis::cmd("SET")
        .arg(&key)
        .arg(&raw)
        .exec(&mut conn)
        .unwrap();
    let lane = &parent.binding.address;
    redis::cmd("HSET")
        .arg(crate::lead::epochs::scope_versions_key(prefix))
        .arg(lane)
        .arg(&parent.assignment.revision)
        .arg(format!("epoch:{lane}"))
        .arg(serde_json::to_string(&parent.assignment).unwrap())
        .exec(&mut conn)
        .unwrap();
    let cut = load(
        &mut conn,
        prefix,
        &parent.program,
        &parent.binding,
        &journal.coverage.hook_digest,
    )
    .unwrap();
    assert_eq!(
        cut.journal
            .verify_pending_replay(&parent, &call, &operation, 7),
        Ok(())
    );
    cut.confirm(&mut conn, prefix, &parent, || Ok(())).unwrap();
    assert_eq!(
        read(&mut conn, &key).unwrap().as_deref(),
        Some(raw.as_str())
    );
    journal.invalidate();
    assert!(
        cut.confirm(&mut conn, prefix, &parent, || {
            redis::cmd("SET")
                .arg(&key)
                .arg(journal.encode().unwrap())
                .exec(&mut other)
                .unwrap();
            Ok(())
        })
        .is_err()
    );
}

#[test]
#[trace("FR-057-AC-30")]
fn protected_journal_observation_reaches_the_lead_report_without_stored_bytes() {
    use crate::lead::{
        decide_with_workers, native, reviews,
        tests::{LANE, NOW, pr_fixture},
    };

    let relay = TestRelay::isolated([]);
    let client = redis::Client::open(relay.url.as_str()).unwrap();
    let mut conn = client.get_connection().unwrap();
    let prefix = relay.prefix.as_str();
    let (mut journal, parent, call, operation) = fixture();
    let key = journal_key(prefix, &parent.program, &parent.binding);
    journal.reserve(parent.clone(), call, operation, 2).unwrap();
    let pending = journal.encode().unwrap();
    journal.invalidate();
    let conflicting = journal.encode().unwrap();
    let unsupported = r#"{"schema":73,"unknown":"private journal field"}"#;
    let (program, work, tracker, pulls) = pr_fixture(5655);
    for (raw, expected, message) in [
        (
            None,
            ObservationError::Missing,
            "protected child journal coverage is missing",
        ),
        (
            Some(pending.as_str()),
            ObservationError::Pending,
            "protected child journal has an unresolved native operation",
        ),
        (
            Some(conflicting.as_str()),
            ObservationError::Conflict,
            "protected child journal contains conflicting evidence",
        ),
        (
            Some(unsupported),
            ObservationError::Unsupported(73),
            "protected child journal version 73 is unsupported",
        ),
    ] {
        if let Some(raw) = raw {
            redis::cmd("SET")
                .arg(&key)
                .arg(raw)
                .exec(&mut conn)
                .unwrap();
        }
        let lookup = load(
            &mut conn,
            prefix,
            &parent.program,
            &parent.binding,
            &journal.coverage.hook_digest,
        )
        .and_then(|cut| Ok(cut.occupancy()?.len()));
        assert_eq!(lookup, Err(expected));
        let mut sample = native::fixture(&work, vec![]);
        sample.declared_children = Some(lookup.map(|occupied| super::super::Projection {
            occupied_slots: Some(occupied),
            ..Default::default()
        }));
        let report = decide_with_workers(
            LANE,
            &program,
            &work,
            &tracker,
            NOW,
            (&pulls, &reviews::Records::default()),
            Some(&sample),
        )
        .unwrap();
        assert!(
            report.gaps.iter().any(|gap| gap == message),
            "{:?}",
            report.gaps
        );
        assert!(report.child_journal_fence.is_none());
    }
}

#[test]
#[trace("FR-057-AC-30", "FR-057-AC-31")]
fn protected_orphan_reconciliation_refuses_a_changed_current_fence_and_settles_once() {
    let relay = TestRelay::with_programs([]);
    let client = redis::Client::open(relay.url.as_str()).unwrap();
    let mut conn = client.get_connection().unwrap();
    let mut competing = client.get_connection().unwrap();
    let prefix = relay.prefix.as_str();
    let (mut journal, original, call, operation) = fixture();
    journal
        .reserve(original.clone(), call.clone(), operation.clone(), 2)
        .unwrap();
    journal.bind_original_generation(&call, 7).unwrap();
    let admitted = journal.encode().unwrap();
    journal
        .record_provider_outcome(
            &original,
            &call,
            &operation,
            7,
            Observation {
                outcome: Outcome::Spawned {
                    child: "01a2b3c4-d5e6-47f8-9012-3456789abcd0".into(),
                },
                observed_at_ms: 3,
            },
        )
        .unwrap();
    let coverage = journal.coverage.clone();
    let key = journal_key(prefix, &original.program, &original.binding);
    redis::cmd("SET")
        .arg(&key)
        .arg(&admitted)
        .exec(&mut conn)
        .unwrap();

    let mut current = original.clone();
    current.binding.process_id += 1;
    current.assignment.revision = "replacement".into();
    let scope = crate::lead::epochs::scope_versions_key(prefix);
    let lane = &current.binding.address;
    let set_epoch = |conn: &mut redis::Connection, parent: &Parent| {
        redis::cmd("HSET")
            .arg(&scope)
            .arg(lane)
            .arg(&parent.assignment.revision)
            .arg(format!("epoch:{lane}"))
            .arg(serde_json::to_string(&parent.assignment).unwrap())
            .exec(conn)
            .unwrap();
    };
    set_epoch(&mut conn, &current);
    let original_cut = load(
        &mut conn,
        prefix,
        &coverage.program,
        &original.binding,
        &coverage.hook_digest,
    )
    .unwrap();
    let mut wrong = original_cut.journal.clone();
    assert!(
        wrong
            .record_provider_outcome(
                &original,
                &call,
                &operation,
                8,
                Observation {
                    outcome: Outcome::Rejected,
                    observed_at_ms: 3
                },
            )
            .is_err()
    );
    assert_eq!(
        read(&mut conn, &key).unwrap().as_deref(),
        Some(admitted.as_str())
    );
    original_cut
        .retain_original(
            &mut conn,
            prefix,
            &original.program,
            &original.binding,
            &journal,
            || Ok(()),
        )
        .unwrap();

    assert!(
        reconcile_on(&mut conn, prefix, &coverage, &current, || {
            redis::cmd("HSET")
                .arg(&scope)
                .arg(lane)
                .arg("competing")
                .exec(&mut competing)
                .unwrap();
            Ok(())
        })
        .is_err()
    );
    let held = load(
        &mut conn,
        prefix,
        &coverage.program,
        &current.binding,
        &coverage.hook_digest,
    )
    .unwrap();
    assert_eq!(held.journal.unsettled_provider_calls().count(), 1);
    set_epoch(&mut conn, &current);
    assert!(
        reconcile_on(&mut conn, prefix, &coverage, &current, || {
            redis::cmd("SET")
                .arg(&key)
                .arg(&held.raw)
                .exec(&mut competing)
                .unwrap();
            Ok(())
        })
        .is_err()
    );
    assert_eq!(
        read(&mut conn, &key).unwrap().as_deref(),
        Some(held.raw.as_str())
    );

    reconcile_on(&mut conn, prefix, &coverage, &current, || Ok(())).unwrap();
    let settled = load(
        &mut conn,
        prefix,
        &coverage.program,
        &current.binding,
        &coverage.hook_digest,
    )
    .unwrap();
    assert_eq!(settled.journal.unsettled_provider_calls().count(), 0);
    assert!(
        settled
            .journal
            .occupancy()
            .unwrap()
            .values()
            .next()
            .unwrap()
            .recovered
    );
    reconcile_on(&mut conn, prefix, &coverage, &current, || {
        panic!("exact replay should not open an effect fence")
    })
    .unwrap();
    assert_eq!(read(&mut conn, &key).unwrap().unwrap(), settled.raw);
}
