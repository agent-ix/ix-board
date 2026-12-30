// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;

use ix_trace_rs::trace;
use serde_json::json;

use super::*;
use crate::{
    WorkspaceSnapshot,
    lead::{
        decide_with_workers, native, reviews,
        sources::{journal::event_payload, tests::status_for},
        tests::{LANE, NOW, pr_fixture},
    },
    program_review::ProgramScope,
};

const WATCHER: &str = "draco:QSL:planner";
const TICKET: &str = "QSL-2";
const ORIGINAL: &str = "source-attempt-a";

struct Fixture {
    program: ProgramScope,
    work: Snapshot,
    tracker: WorkspaceSnapshot,
    pulls: super::super::evidence::Pulls,
}

impl Fixture {
    fn delivery(role: Option<&str>) -> Self {
        let (mut program, mut work, tracker, pulls) = pr_fixture(5655);
        work.scope
            .as_mut()
            .unwrap()
            .refs
            .retain(|reference| reference.id == TICKET);
        if let Some(role) = role {
            let mut body = program.to_body().unwrap();
            body["lanes"][0]["binding"] = json!({"role":role,"domain":"agent-ix/example",
                "request":{"id":"driver","ticket":TICKET,"scope_set_at_ms":42,"pr":5655}});
            program = ProgramScope::from_body("QSL", &body).unwrap();
        }
        Self {
            program,
            work,
            tracker,
            pulls,
        }
    }

    fn classify(&self, phase: &str) -> Report {
        self.classify_with(Some(status_for(LANE, TICKET, phase, NOW - 2000, ORIGINAL)))
    }

    fn classify_with(&self, builds: Option<Vec<super::super::sources::Build>>) -> Report {
        let mut sample = native::fixture(&self.work, vec![]);
        sample.builds = builds;
        decide_with_workers(
            LANE,
            &self.program,
            &self.work,
            &self.tracker,
            NOW,
            (&self.pulls, &reviews::Records::default()),
            Some(&sample),
        )
        .unwrap()
    }

    fn register(&self, report: &Report) -> CodexWakeLease {
        let request = running_request(report, NOW, None).unwrap().unwrap();
        let recipient = work_binding(&report.binding).unwrap();
        let mut watcher = recipient.clone();
        watcher.address = WATCHER.into();
        watcher.session = "watcher-session".parse().unwrap();
        CodexWakeLease {
            id: "a".repeat(64),
            request,
            watcher,
            recipient,
            scope_revision: 10,
            retained_tickets: report.assigned.clone(),
            observed_at_ms: NOW - 900,
            expires_at_ms: NOW + 65_000,
        }
    }
}

fn stop_record(report: &Report, lease: &CodexWakeLease) -> StopRecord {
    let wake = RegisteredWake::new(lease, None, None);
    StopRecord {
        stream_id: format!("{}-0", NOW - 750),
        observed_at_ms: NOW - 750,
        decision: json!({"decision_point":"stop_legitimacy","outcome":"allowed","action":"allow",
        "facts":{"assignment":{"since_ms":report.scope_set_at_ms},"source_evidence":[{
                "ticket":TICKET.to_ascii_lowercase(),"source_evidence":{"kind":"wake","verified":true,"job":{"id":wake.job,"live":true},
                "registry":{"available":true,"requested_id":wake.wake,"codex":LeaseEvidence::new(lease, true)}}
        }]}}),
    }
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-2")]
fn swm1474_role_replay_completion_before_watcher_registration_is_rejected() {
    let fixture = Fixture::delivery(None);
    let report = fixture.classify("running");
    let completed_before_registration = fixture.classify("succeeded");
    let request = running_request(&completed_before_registration, NOW, None).unwrap();
    assert!(request.is_none());
    let observed = if request.is_none() {
        "not_registered"
    } else {
        "registered"
    };
    crate::role_state::replay_case(
        "completion-before-watcher-registration",
        "not_registered",
        observed,
        &[],
    );
    let request = running_request(&report, NOW - 999, None).unwrap().unwrap();
    assert_eq!(request.running_at_ms, NOW - 1000);
    assert_eq!(request.observed_at_ms, NOW - 999);
}

#[test]
#[trace("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
fn swm1474_role_replay_stop_rejects_a_replaced_registered_session() {
    let fixture = Fixture::delivery(None);
    let report = fixture.classify("running");
    let lease = fixture.register(&report);
    let request = &lease.request;
    let attempt = report.builds.as_ref().unwrap()[0]
        .running_attempt(request.ticket_epoch_ms, NOW)
        .unwrap();
    let expected = StopExpected {
        program: &report.program,
        program_revision: report.program_revision,
        watcher: WATCHER,
        recipient: &report.binding,
        scope_set_at_ms: report.scope_set_at_ms,
        ticket: TICKET,
        ticket_epoch_ms: request.ticket_epoch_ms,
        attempt: &attempt,
    };
    let receipt = RegisteredWake::new(&lease, None, None);
    assert_eq!(lease_id(&receipt.wake), Some(lease.id.as_str()));
    assert!(lease_id(&format!("codex-wake:{}", lease.id)).is_none());
    assert!(!receipt.wake.starts_with("codex-wake:"));
    assert!(lease_id("wake-1").is_none());
    assert!(stop_match(&lease, &expected, NOW));
    assert!(!stop_match(&lease, &expected, lease.expires_at_ms));
    let mut replacement = report.binding.clone();
    replacement.session = "replacement".into();
    let replacement_session_rejected = !stop_match(
        &lease,
        &StopExpected {
            recipient: &replacement,
            ..expected
        },
        NOW,
    );
    assert!(replacement_session_rejected);
    crate::role_state::replay_case(
        "replacement-session-cannot-reuse-registered-wake",
        "refused",
        if replacement_session_rejected {
            "refused"
        } else {
            "accepted"
        },
        &[],
    );
    replacement = report.binding.clone();
    replacement.process_id += 1;
    assert!(!stop_match(
        &lease,
        &StopExpected {
            recipient: &replacement,
            ..expected
        },
        NOW
    ));
    assert!(!stop_match(
        &lease,
        &StopExpected {
            ticket_epoch_ms: expected.ticket_epoch_ms + 1,
            ..expected
        },
        NOW
    ));
    assert!(!stop_match(
        &lease,
        &StopExpected {
            scope_set_at_ms: expected.scope_set_at_ms + 1,
            ..expected
        },
        NOW
    ));
    let other = RunningAttempt {
        attempt_sha256: "b".repeat(64),
        ..attempt
    };
    assert!(!stop_match(
        &lease,
        &StopExpected {
            attempt: &other,
            ..expected
        },
        NOW
    ));
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-2")]
fn swm1474_role_replay_long_build_uses_the_accepted_stop_after_129_seconds() {
    let stop: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/codex-wait/long-build-stop.json"
    ))
    .unwrap();
    let terminal: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/codex-wait/long-build-terminal.json"
    ))
    .unwrap();
    let request: CodexWakeRequest = serde_json::from_value(terminal["request"].clone()).unwrap();
    let completion: CodexWakeCompletion =
        serde_json::from_value(terminal["completion"].clone()).unwrap();
    let mut report = Fixture::delivery(Some("coder")).classify("succeeded");
    report.assigned = vec![request.ticket.clone()];
    report.wake_tickets = [request.ticket.clone()].into_iter().collect();
    report.lane.clone_from(&request.lane);
    report.program.clone_from(&request.program);
    report.program_revision = request.program_revision;
    report.scope_set_at_ms = request.scope_set_at_ms;
    report.binding = serde_json::from_value(terminal["recipient"].clone()).unwrap();
    let lease = CodexWakeLease {
        id: completion.lease_id.clone(),
        watcher: serde_json::from_value(terminal["watcher"].clone()).unwrap(),
        recipient: serde_json::from_value(terminal["recipient"].clone()).unwrap(),
        scope_revision: terminal["scope_revision"].as_u64().unwrap(),
        retained_tickets: report.assigned.clone(),
        observed_at_ms: request.observed_at_ms,
        expires_at_ms: terminal["expires_at_ms"].as_i64().unwrap(),
        request,
    };
    let mut record = StopRecord {
        stream_id: "1798579803025-1".into(),
        observed_at_ms: stop["observed_ms"].as_i64().unwrap(),
        decision: stop["event"].clone(),
    };
    assert!(accepted_wait(&record, &report).is_none());
    // Replay the recorded attempt using the version that commits the durable Stop.
    record.decision["facts"]["source_evidence"][0]["source_evidence"]["registry"]["requested_id"] =
        json!(format!("{ID_PREFIX}{}", completion.lease_id));
    let accepted = accepted_wait(&record, &report).unwrap();
    assert_eq!(
        completion.finished_at_ms - accepted.stop.observed_at_ms,
        129_300
    );
    let mut effective_claims = std::collections::BTreeSet::new();
    let mut effective_deliveries = 0;
    let outcome = recover(
        true,
        &report,
        &lease,
        &completion,
        Some(&accepted),
        |wake| {
            assert_eq!(wake.ticket, "SWM-1458");
            assert_eq!(
                wake.session.as_str(),
                "01a2c3b2-2b55-7583-813a-72189606510d"
            );
            Ok(if effective_claims.insert(wake.claim.clone()) {
                effective_deliveries += 1;
                RecoveryOutcome::Queued
            } else {
                RecoveryOutcome::Duplicate
            })
        },
    )
    .unwrap();
    assert_eq!(outcome.outcome, "QUEUED");
    assert_eq!(outcome.action.as_deref(), Some("CHECK_WORK"));
    crate::role_state::replay_case(
        "long-build-completion-after-120-second-readback-window",
        "check_work_queued_from_accepted_stop",
        if outcome.outcome == "QUEUED" && outcome.action.as_deref() == Some("CHECK_WORK") {
            "check_work_queued_from_accepted_stop"
        } else {
            "wake_not_queued"
        },
        &[],
    );
    let duplicate = recover(
        true,
        &report,
        &lease,
        &completion,
        Some(&accepted),
        |wake| {
            if effective_claims.insert(wake.claim.clone()) {
                effective_deliveries += 1;
                Ok(RecoveryOutcome::Queued)
            } else {
                Ok(RecoveryOutcome::Duplicate)
            }
        },
    )
    .unwrap();
    assert_eq!(duplicate.outcome, "DUPLICATE");
    assert_eq!(effective_deliveries, 1);
    crate::role_state::replay_case(
        "duplicate-completion-delivery-is-deduplicated",
        "duplicate_delivery",
        if duplicate.outcome == "DUPLICATE" {
            "duplicate_delivery"
        } else {
            "another_delivery"
        },
        &[],
    );
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-2")]
fn swm1474_role_replay_acknowledged_check_work_has_no_new_native_turn() {
    let case: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/codex-wait/short-ack-no-native-turn.json"
    ))
    .unwrap();
    let recovery = &case["recovery"];
    let receipt: relay_core::receipts::ReceiptEvent =
        serde_json::from_value(case["relay_receipt"].clone()).unwrap();
    let before_turn = crate::fleet::contract::Fact::known(
        Some(
            case["native_turns"]["before"]["turn_started_at"]
                .as_u64()
                .unwrap(),
        ),
        case["native_turns"]["before"]["observed_at"]
            .as_u64()
            .unwrap(),
    );
    let after_turn = crate::fleet::contract::Fact::known(
        Some(
            case["native_turns"]["after"]["turn_started_at"]
                .as_u64()
                .unwrap(),
        ),
        case["native_turns"]["after"]["observed_at"]
            .as_u64()
            .unwrap(),
    );
    let acknowledged = receipt.outcome == relay_core::receipts::ReceiptOutcome::Acknowledged;
    let native_turn_started = match (before_turn.value(), after_turn.value()) {
        (Some(before), Some(after)) => after > before,
        _ => false,
    };
    assert_eq!(recovery["outcome"], "QUEUED");
    assert_eq!(recovery["action"], "CHECK_WORK");
    assert!(acknowledged);
    assert!(!native_turn_started);
    let observed = match (acknowledged, native_turn_started) {
        (true, false) => "transport_acknowledged;no_new_native_turn",
        (true, true) => "transport_acknowledged;native_turn_started",
        (false, _) => "transport_ack_unverified",
    };
    crate::role_state::replay_case(
        "check_work-acknowledged-with-no-new-native-turn",
        "transport_acknowledged;no_new_native_turn",
        observed,
        &[],
    );
}

#[test]
#[trace("FR-058-AC-1", "FR-058-AC-2", "FR-058-AC-3", "FR-062-AC-2")]
fn linked_and_bound_deliveries_resume_the_registered_attempt_after_a_restart() {
    for (role, generic_action) in [(None, None), (Some("coder"), Some("CODE"))] {
        let fixture = Fixture::delivery(role);
        let lease = fixture.register(&fixture.classify("running"));
        let mut report = fixture.classify("succeeded");
        assert_eq!(report.action, generic_action);
        if generic_action.is_none() {
            assert_eq!(report.status, "UNKNOWN");
        }
        assert!(report.wake_tickets.contains(TICKET));
        let record = stop_record(&report, &lease);
        let accepted = accepted_wait(&record, &report).unwrap();
        assert_eq!(accepted.ticket, TICKET);
        let restored = restore_wait(None, Some(&accepted), |id| {
            assert_eq!(id, lease.id);
            Ok(Some(lease.clone()))
        })
        .unwrap()
        .unwrap();
        assert!(same_assignment(
            &restored,
            &report,
            &lease.watcher,
            &lease.recipient
        ));
        let completion = completion_for(report.builds.as_deref().unwrap(), &restored, NOW).unwrap();
        assert_eq!(completion.lease_id, lease.id);
        assert_eq!(completion.finished_at_ms, NOW - 500);
        let result = recover(
            true,
            &report,
            &restored,
            &completion,
            Some(&accepted),
            |request| {
                assert_eq!(request.session.as_str(), report.binding.session);
                assert_eq!(request.ticket, TICKET);
                assert_eq!(request.claim.len(), 64);
                Ok(RecoveryOutcome::Queued)
            },
        )
        .unwrap();
        assert_eq!(result.outcome, "QUEUED");
        assert_eq!(report.action, generic_action);
        let (_, payload) = event_payload(report.scope_set_at_ms, BTreeMap::new(), None, &result);
        let row: serde_json::Value = serde_json::from_str(&payload).unwrap();
        let saved = &row["codex_wake"];
        assert_eq!(row["outcome"], "QUEUED");
        assert_eq!(saved["request"], json!(lease.request));
        assert_eq!(saved["recipient"], json!(lease.recipient));
        assert_eq!(saved["watcher"], json!(lease.watcher));
        assert_eq!(saved["scope_revision"], lease.scope_revision);
        assert_eq!(saved["accepted_stop"]["stream_id"], record.stream_id);
        assert_eq!(
            saved["accepted_stop"]["observed_at_ms"],
            record.observed_at_ms
        );
        assert_eq!(saved["completion"], json!(completion));
        assert!(payload.len() <= 16_384);
        let large = BTreeMap::from([(TICKET.into(), Some(json!("r".repeat(20_000))))]);
        let (_, truncated) = event_payload(report.scope_set_at_ms, large, None, &result);
        let truncated: serde_json::Value = serde_json::from_str(&truncated).unwrap();
        assert_eq!(truncated["codex_wake"], *saved);
        assert_eq!(truncated["truncated"], true);
        report.scope_set_at_ms += 1;
        assert!(!same_assignment(
            &restored,
            &report,
            &lease.watcher,
            &lease.recipient
        ));
    }
}

#[test]
#[trace("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
fn terminal_resume_refuses_missing_stop_replaced_attempt_busy_and_inactive_delivery() {
    let mut fixture = Fixture::delivery(Some("reviewer"));
    let lease = fixture.register(&fixture.classify("running"));
    let mut report = fixture.classify("succeeded");
    let rejected = status_for(
        "draco:other:code",
        TICKET,
        "succeeded",
        NOW - 2000,
        ORIGINAL,
    );
    let replaced = status_for(LANE, TICKET, "succeeded", NOW - 2000, "replacement-attempt");
    assert!(completion_for(&rejected, &lease, NOW).is_none());
    assert!(completion_for(&replaced, &lease, NOW).is_none());
    let completion = completion_for(report.builds.as_deref().unwrap(), &lease, NOW).unwrap();
    let mut record = stop_record(&report, &lease);
    let accepted = accepted_wait(&record, &report).unwrap();
    for (idle, stop) in [(false, Some(&accepted)), (true, None)] {
        let result = recover(idle, &report, &lease, &completion, stop, |_| {
            panic!("unauthorized wake")
        })
        .unwrap();
        assert_eq!(result.outcome, "SKIPPED");
    }
    report.executing.insert(TICKET.into());
    let occupied = recover(true, &report, &lease, &completion, Some(&accepted), |_| {
        panic!("active worker woke")
    })
    .unwrap();
    assert_eq!(occupied.outcome, "SKIPPED");
    record.decision["outcome"] = json!("blocked");
    assert!(accepted_wait(&record, &report).is_none());
    let mut changed = lease.clone();
    changed.recipient.process_id += 1;
    assert!(
        restore_wait(None, Some(&accepted), |_| Ok(Some(changed)))
            .unwrap()
            .is_none()
    );
    assert!(
        restore_wait(None, Some(&accepted), |_| Ok(None))
            .unwrap()
            .is_none()
    );
    fixture.tracker.projects[0].status = "Paused".into();
    let paused = fixture.classify("succeeded");
    assert!(!paused.wake_tickets.contains(TICKET));
    fixture.tracker.projects[0].status = "Started".into();
    fixture.pulls.clear();
    let stale = fixture.classify("succeeded");
    assert!(!stale.wake_tickets.contains(TICKET));
}

#[test]
#[trace("FR-057-AC-8", "FR-058-AC-1", "FR-058-AC-2")]
fn recipient_lead_check_reads_only_the_current_spent_build_continuation() {
    for role in [None, Some("coder")] {
        let mut fixture = Fixture::delivery(role);
        if role.is_none() {
            let sibling = serde_json::from_value(json!({"kind":"ticket","id":"QSL-3"})).unwrap();
            fixture.work.scope.as_mut().unwrap().refs.push(sibling);
        }
        let lease = fixture.register(&fixture.classify("running"));
        let mut report = fixture.classify_with(None);
        assert!(report.builds.is_none());
        assert!(super::super::duty::codex_ticket_current(
            &report,
            &fixture.program.lanes[0],
            &fixture.tracker,
            &fixture.pulls,
            NOW,
            TICKET
        ));
        let accepted = accepted_wait(&stop_record(&report, &lease), &report).unwrap();
        assert_eq!(accepted.ticket, TICKET);
        let results = status_for(LANE, TICKET, "succeeded", NOW - 2000, ORIGINAL);
        let completion = completion_for(&results, &lease, NOW).unwrap();
        let task = terminal_duty(&lease, &completion);
        let claim = recovery::wake_request(&report, &task.ticket, task.action, &task.subject)
            .unwrap()
            .claim;
        assert!(
            recipient_task(
                &report,
                &lease,
                &accepted,
                &lease.recipient,
                &results,
                &[],
                NOW
            )
            .is_none()
        );
        let spent = vec![claim];
        assert!(
            recipient_task(
                &report,
                &lease,
                &accepted,
                &lease.recipient,
                &results,
                &spent,
                lease.expires_at_ms
            )
            .is_none()
        );
        let foreign = WorkBinding {
            process_id: lease.recipient.process_id + 1,
            ..lease.recipient.clone()
        };
        assert!(
            recipient_task(&report, &lease, &accepted, &foreign, &results, &spent, NOW).is_none()
        );
        let replacement = status_for(
            LANE,
            TICKET,
            "succeeded",
            NOW - 2000,
            "not-the-registered-attempt",
        );
        assert!(
            recipient_task(
                &report,
                &lease,
                &accepted,
                &lease.recipient,
                &replacement,
                &spent,
                NOW
            )
            .is_none()
        );

        report.recipient_wake = recipient_task(
            &report,
            &lease,
            &accepted,
            &lease.recipient,
            &results,
            &spent,
            NOW,
        );
        recovery::project(&mut report, Some(spent));
        recovery::present_recipient_wake(&mut report);
        let view = json!(report);
        assert_eq!(
            view["candidates"][0],
            json!({"ticket":TICKET,"action":"CHECK_WORK",
            "subject":task.subject,"already_prompted":true})
        );
        assert_eq!(
            view["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|candidate| candidate["ticket"] == TICKET)
                .count(),
            1
        );
        if role.is_none() {
            assert_eq!(view["status"], "CONTINUE");
            assert_eq!(view["next"], "QSL-3");
            assert_eq!(view["candidates"][1]["ticket"], "QSL-3");
        } else {
            assert_eq!(view["status"], "ALREADY_PROMPTED");
            assert!(view["next"].is_null());
        }
    }
}
