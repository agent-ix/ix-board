// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use serde::Deserialize;

use super::c1::WaitProof;

/// Read-only projection of the existing Board, build and native lifecycle records.
#[derive(Debug, Deserialize)]
pub(crate) struct Snapshot {
    pub build_state: String,
    pub native_availability: String,
    pub wake_registered: bool,
    pub turn_after_stop: String,
    #[serde(default)]
    pub open_for_ms: Option<u64>,
    #[serde(default)]
    pub independent_duty: Option<bool>,
}

/// A wait is healthy only after the waiting turn has closed; missing native
/// collection or a missing wake registration cannot turn an open turn green.
pub(crate) fn evaluate(
    snapshot: &Snapshot,
    wait: Option<&WaitProof>,
    wake_verified: bool,
) -> Result<(), String> {
    if snapshot.turn_after_stop == "open" {
        let source = match snapshot.native_availability.as_str() {
            "collection_timeout" => "native lifecycle collection timed out",
            "available" => "native task remains open after the waiting Stop",
            other => {
                return Err(format!(
                    "native lifecycle is {other}; turn state is unknown"
                ));
            }
        };
        let duration = snapshot.open_for_ms.map_or_else(
            || "duration unavailable".to_owned(),
            |ms| format!("open for {ms} ms"),
        );
        let duty = if snapshot.independent_duty == Some(false) {
            "no independent duty"
        } else if snapshot.independent_duty == Some(true) {
            "independent work claim lacks Board/native source evidence"
        } else {
            "independent-duty evidence unavailable"
        };
        return Err(format!(
            "{source}; turn remained {duration} while build state was {} and wake_registered={}; {duty}",
            snapshot.build_state, snapshot.wake_registered
        ));
    }
    if snapshot.open_for_ms.is_none() || snapshot.independent_duty.is_none() {
        return Err("C5 has no measured open-turn interval or independent-duty observation".into());
    }
    if snapshot.turn_after_stop != "closed"
        || snapshot.native_availability != "available"
        || !snapshot.wake_registered
        || !matches!(
            snapshot.build_state.as_str(),
            "succeeded" | "failed" | "cancelled" | "timed_out"
        )
        || wait.is_none()
        || !wake_verified
        || !wait.is_some_and(|proof| {
            proof
                .finished_at_ms
                .is_some_and(|finished| proof.completed_at_ms < finished)
        })
    {
        return Err(
            "C5 needs the same verified C1 wait, exact build terminal and authenticated C2 wake"
                .into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn recorded_swm1474_open_turn_failure_stays_red() {
        let snapshot = Snapshot {
            build_state: "succeeded".into(),
            native_availability: "collection_timeout".into(),
            wake_registered: false,
            turn_after_stop: "open".into(),
            open_for_ms: Some(6_420_000),
            independent_duty: Some(false),
        };
        let error = evaluate(&snapshot, None, false).unwrap_err();
        assert!(error.contains("collection timed out"));
        assert!(error.contains("6420000 ms"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn merged_real_failure_replay_keeps_timeout_and_open_turn_red() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/swm1474-real-failures.json"
        ))
        .unwrap();
        let record = &fixture["C5"];
        let snapshot = Snapshot {
            build_state: record["build_state"].as_str().unwrap().to_owned(),
            native_availability: record["native_availability"].as_str().unwrap().to_owned(),
            wake_registered: record["wake_registered"].as_bool().unwrap(),
            turn_after_stop: record["turn_after_stop"].as_str().unwrap().to_owned(),
            open_for_ms: None,
            independent_duty: Some(false),
        };
        let error = evaluate(&snapshot, None, false).unwrap_err();
        assert!(error.contains("native lifecycle collection timed out"));
        assert!(error.contains("duration unavailable"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn independent_ticket_claim_without_live_work_evidence_does_not_pass() {
        let snapshot = Snapshot {
            build_state: "running".into(),
            native_availability: "collection_timeout".into(),
            wake_registered: false,
            turn_after_stop: "open".into(),
            open_for_ms: Some(90_000),
            independent_duty: Some(true),
        };
        let error = evaluate(&snapshot, None, false).unwrap_err();
        assert!(error.contains("lacks Board/native source evidence"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn missing_or_conflicting_lifecycle_never_passes_as_a_closed_wait() {
        let snapshot = Snapshot {
            build_state: "succeeded".into(),
            native_availability: "collection_timeout".into(),
            wake_registered: false,
            turn_after_stop: "closed".into(),
            open_for_ms: None,
            independent_duty: Some(false),
        };
        assert!(evaluate(&snapshot, None, false).is_err());
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn closed_wait_requires_task_completion_before_the_exact_build_terminal() {
        let mut snapshot = Snapshot {
            build_state: "succeeded".into(),
            native_availability: "available".into(),
            wake_registered: true,
            turn_after_stop: "closed".into(),
            open_for_ms: None,
            independent_duty: None,
        };
        let proof = WaitProof {
            turn_id: "turn-test".into(),
            request_id: "request-test".into(),
            request_started_at_ms: 100,
            job: "job-test".into(),
            wake: "wake-test".into(),
            stop_attempt: "stop-test".into(),
            stop_at_ms: 101,
            completed_at_ms: 200,
            terminal_state: Some("succeeded".into()),
            delivered_at_ms: Some(250),
            finished_at_ms: Some(300),
        };
        let error = evaluate(&snapshot, Some(&proof), true).unwrap_err();
        assert!(error.contains("no measured open-turn interval"));
        snapshot.open_for_ms = Some(99);
        assert!(evaluate(&snapshot, Some(&proof), true).is_err());
        snapshot.independent_duty = Some(false);
        assert!(evaluate(&snapshot, Some(&proof), true).is_ok());
        let mut early_terminal = proof.clone();
        early_terminal.finished_at_ms = Some(199);
        assert!(evaluate(&snapshot, Some(&early_terminal), true).is_err());
    }
}
