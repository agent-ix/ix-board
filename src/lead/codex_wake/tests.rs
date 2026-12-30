// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;

use ix_trace_rs::trace;
use serde_json::json;

use super::*;
use crate::{
    WorkspaceSnapshot,
    fleet::{
        ClassKind, LaneRow,
        activity::{Activity, Builds, Observation},
    },
    lead::{
        decide_with_workers, native, reviews,
        sources::{journal::event_payload, tests::status_for},
        tests::{LANE, NOW, pr_fixture},
    },
    program_review::ProgramScope,
    work_scope::{Scope, ScopeRef, ScopeRefKind},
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

fn inventory_row(builds: Observation<Builds>, observed_at_ms: Option<i64>) -> LaneRow {
    let assigned = ScopeRef {
        kind: ScopeRefKind::Ticket,
        id: TICKET.into(),
        label: None,
    };
    LaneRow {
        activity: Some(Activity {
            sources: crate::fleet::activity::Input {
                builds,
                builds_observed_at_ms: observed_at_ms,
                ..Default::default()
            },
            signals: Default::default(),
            idle: None,
            phrases: vec![],
            diagnostics: Default::default(),
        }),
        lane: LANE.into(),
        session_id: Some("verified-session".into()),
        state_evidence: None,
        host: "draco".into(),
        class: ClassKind::Working,
        reason: None,
        contradictions: vec![],
        state_age_secs: Some(1),
        last_event_ms: Some(NOW),
        evidence: vec![],
        compile_seconds: None,
        observed: None,
        scope: Some(Scope {
            refs: vec![assigned],
            description: None,
            set_by: WATCHER.into(),
            set_at_ms: NOW - 3000,
        }),
        pause: None,
        thresholds_defaulted: false,
        evidence_complete: true,
        schema_version: 1,
    }
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-2")]
fn observer_skips_only_fresh_inventory_without_an_assigned_ticket_build() {
    let empty = inventory_row(
        Observation {
            value: Some(Builds::default()),
            unknown: None,
        },
        Some(NOW),
    );
    assert_eq!(assigned_builds(&empty, NOW), Ok(AssignedBuilds::None));

    let unrelated = inventory_row(
        Observation {
            value: Some(Builds {
                tickets: status_for(LANE, "QSL-3", "running", NOW - 2000, "other-ticket"),
                ..Builds::default()
            }),
            unknown: None,
        },
        Some(NOW),
    );
    assert_eq!(assigned_builds(&unrelated, NOW), Ok(AssignedBuilds::None));

    let assigned_running = inventory_row(
        Observation {
            value: Some(Builds {
                tickets: status_for(LANE, TICKET, "running", NOW - 2000, "assigned-ticket"),
                ..Builds::default()
            }),
            unknown: None,
        },
        Some(NOW),
    );
    assert_eq!(
        assigned_builds(&assigned_running, NOW),
        Ok(AssignedBuilds::Unfinished)
    );

    let assigned_terminal = inventory_row(
        Observation {
            value: Some(Builds {
                tickets: status_for(LANE, TICKET, "succeeded", NOW - 2000, "assigned-done"),
                ..Builds::default()
            }),
            unknown: None,
        },
        Some(NOW),
    );
    assert_eq!(
        assigned_builds(&assigned_terminal, NOW),
        Ok(AssignedBuilds::TerminalOnly)
    );

    let unavailable = inventory_row(
        Observation {
            value: None,
            unknown: Some("ix-build status read failed".into()),
        },
        Some(NOW),
    );
    assert_eq!(
        assigned_builds(&unavailable, NOW),
        Err("attributed build inventory unavailable")
    );

    let stale = inventory_row(
        Observation {
            value: Some(Builds::default()),
            unknown: None,
        },
        Some(NOW - SOURCE_AGE_MS - 1),
    );
    assert_eq!(
        assigned_builds(&stale, NOW),
        Err("ix-build status observation is stale or future")
    );

    let invalid_scopes = [
        Scope {
            refs: vec![],
            description: None,
            set_by: WATCHER.into(),
            set_at_ms: NOW - 3000,
        },
        Scope {
            refs: vec![ScopeRef {
                kind: ScopeRefKind::Project,
                id: "project-id".into(),
                label: None,
            }],
            description: None,
            set_by: WATCHER.into(),
            set_at_ms: NOW - 3000,
        },
        Scope {
            refs: vec![
                ScopeRef {
                    kind: ScopeRefKind::Ticket,
                    id: TICKET.into(),
                    label: None,
                },
                ScopeRef {
                    kind: ScopeRefKind::Ticket,
                    id: TICKET.to_ascii_lowercase(),
                    label: None,
                },
            ],
            description: None,
            set_by: WATCHER.into(),
            set_at_ms: NOW - 3000,
        },
        Scope {
            refs: vec![ScopeRef {
                kind: ScopeRefKind::Ticket,
                id: TICKET.into(),
                label: None,
            }],
            description: None,
            set_by: WATCHER.into(),
            set_at_ms: NOW + 1,
        },
    ];
    for scope in invalid_scopes {
        let row = LaneRow {
            scope: Some(scope),
            ..empty.clone()
        };
        assert_eq!(
            assigned_builds(&row, NOW),
            Err("current ticket assignment unavailable")
        );
    }
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-2")]
fn terminal_build_without_wait_skips_but_accepted_wait_keeps_full_reconciliation() {
    let terminal = inventory_row(
        Observation {
            value: Some(Builds {
                tickets: status_for(LANE, TICKET, "succeeded", NOW - 2000, "terminal-only"),
                ..Builds::default()
            }),
            unknown: None,
        },
        Some(NOW),
    );
    assert_eq!(
        assigned_builds(&terminal, NOW),
        Ok(AssignedBuilds::TerminalOnly)
    );
    assert!(may_skip_terminal_build(None));

    let fixture = Fixture::delivery(None);
    let running = fixture.classify("running");
    let lease = fixture.register(&running);
    let stop = stop_record(&running, &lease);
    let terminal_report = fixture.classify("succeeded");
    assert!(accepted_wait(&stop, &terminal_report).is_some());
    assert!(stop_may_have_codex_wake(&stop));
    assert!(!may_skip_terminal_build(Some(&stop)));
}

#[test]
#[trace("FR-058-AC-2", "FR-062-AC-2")]
fn build_wake_scope_uses_current_assignment_and_bound_lane_request_only() {
    let fixture = Fixture::delivery(Some("coder"));
    let report = fixture.classify("running");
    let entry = fixture
        .program
        .lanes
        .iter()
        .find(|entry| entry.address.eq_ignore_ascii_case(LANE))
        .unwrap();
    assert_eq!(
        super::super::duty::build_wake_tickets(&report, entry),
        [TICKET.to_owned()].into()
    );
    assert!(super::super::duty::build_wake_ticket_current(
        &report, entry, TICKET
    ));

    let mut request_cleared = entry.clone();
    request_cleared.binding.as_mut().unwrap().request = None;
    assert!(!super::super::duty::build_wake_ticket_current(
        &report,
        &request_cleared,
        TICKET
    ));

    let mut changed_scope = report;
    changed_scope.scope_set_at_ms += 1;
    assert!(super::super::duty::build_wake_tickets(&changed_scope, entry).is_empty());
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
#[trace("FR-058-AC-5")]
fn declared_build_resume_requires_fenced_pid_and_exact_attached_thread() {
    #[cfg(target_os = "linux")]
    assert!(!former_pid_absent(std::process::id()));
    let fixture = Fixture::delivery(None);
    let report = fixture.classify("running");
    let lease = fixture.register(&report);
    let mut current = report.binding.clone();
    current.process_id += 1;
    let verify = |binding: &Binding| (binding == &current).then_some(()).ok_or("not attached");
    let fenced = fence_recipient(
        &lease.recipient,
        &current,
        |pid| pid == lease.recipient.process_id,
        verify,
    )
    .expect("old process fenced and exact thread attached");
    assert_eq!(fenced.binding(), &report.binding);
    assert!(fence_recipient(&lease.recipient, &current, |_| false, verify).is_err());
    assert!(
        fence_recipient(
            &lease.recipient,
            &current,
            |_| true,
            |_| Err("not attached")
        )
        .is_err()
    );

    for foreign in [
        Binding {
            session: "foreign-thread".into(),
            ..current.clone()
        },
        Binding {
            pane: "other-pane".into(),
            ..current.clone()
        },
        Binding {
            machine: "other-host".into(),
            ..current.clone()
        },
        Binding {
            address: "draco:QSL:other".into(),
            ..current
        },
    ] {
        assert!(fence_recipient(&lease.recipient, &foreign, |_| true, |_| Ok(())).is_err());
    }
}

#[test]
#[trace("FR-058-AC-5")]
fn declared_build_resume_readback_uses_original_stop_and_same_spent_claim() {
    let fixture = Fixture::delivery(None);
    let running = fixture.classify("running");
    let lease = fixture.register(&running);
    let mut accepted = accepted_wait(&stop_record(&running, &lease), &running).unwrap();
    accepted.evidence.declared_case = Some(DeclaredCaseProof {
        case_id: "case".into(),
        assignment_generation: "10".into(),
    });
    let mut report = fixture.classify("succeeded");
    report.binding.process_id += 1;
    report.declared_build_route = true;
    let replacement = work_binding(&report.binding).unwrap();
    let rebound = rebound_lease(&accepted, &lease, &replacement).unwrap();
    assert_eq!(
        rebound,
        CodexWakeLease {
            recipient: replacement.clone(),
            ..lease.clone()
        }
    );
    assert!(accepted.matches(&lease));
    assert!(!accepted.matches(&rebound));
    let builds = report.builds.clone().unwrap();
    let completion = completion_for(&builds, &rebound, NOW).unwrap();
    let task = terminal_duty(&rebound, &completion);
    let claim = recovery::wake_request(&report, &task.ticket, task.action, &task.subject)
        .unwrap()
        .claim;
    let spent = [claim.clone()];
    assert!(
        recipient_task(
            &report,
            &rebound,
            &accepted,
            &replacement,
            &builds,
            &spent,
            NOW
        )
        .is_none()
    );

    report.resumed_build = Some(ResumedBuild {
        former: FencedRecipient(running.binding.clone()),
        cases: Projection::default(),
        pending_move: false,
    });
    let outcome = recover(
        true,
        &report,
        &rebound,
        &completion,
        Some(&accepted),
        |request| {
            assert_eq!(request.claim, claim);
            assert_eq!(request.session, lease.recipient.session);
            Ok(RecoveryOutcome::Queued)
        },
    )
    .unwrap();
    assert_eq!(outcome.outcome, "QUEUED");
    assert!(
        recipient_task(
            &report,
            &rebound,
            &accepted,
            &replacement,
            &builds,
            &[],
            NOW
        )
        .is_none()
    );
    let duty = recipient_task(
        &report,
        &rebound,
        &accepted,
        &replacement,
        &builds,
        &spent,
        NOW,
    )
    .expect("current replacement reads the already spent exact claim");
    assert_eq!(duty.action, "CHECK_WORK");
    assert!(
        recipient_task(
            &report,
            &rebound,
            &accepted,
            &lease.recipient,
            &builds,
            &spent,
            NOW
        )
        .is_none()
    );
    assert!(
        recipient_task(
            &report,
            &rebound,
            &accepted,
            &replacement,
            &builds,
            &spent,
            rebound.expires_at_ms
        )
        .is_none()
    );
    let mut changed = rebound.clone();
    let running_builds = running.builds.as_deref().unwrap();
    assert!(resumed_attempt_is_current(
        running_builds,
        &accepted,
        &rebound,
        NOW
    ));
    changed.request.running_at_ms += 1;
    assert!(!resumed_attempt_is_current(
        running_builds,
        &accepted,
        &changed,
        NOW
    ));
    changed = rebound.clone();
    changed.scope_revision += 1;
    assert!(rebound_lease(&accepted, &changed, &replacement).is_none());
    changed = rebound.clone();
    changed.request.attempt_sha256 = "b".repeat(64);
    assert!(rebound_lease(&accepted, &changed, &replacement).is_none());
    report.resumed_build.as_mut().unwrap().pending_move = true;
    assert!(
        recipient_task(
            &report,
            &rebound,
            &accepted,
            &replacement,
            &builds,
            &spent,
            NOW
        )
        .is_none()
    );
}

#[test]
#[trace("FR-058-AC-5")]
fn declared_build_repeat_resume_fences_the_immediate_lease_recipient() {
    let fixture = Fixture::delivery(None);
    let report = fixture.classify("running");
    let original = fixture.register(&report);
    let mut accepted = accepted_wait(&stop_record(&report, &original), &report).unwrap();
    accepted.evidence.declared_case = Some(DeclaredCaseProof {
        case_id: "case".into(),
        assignment_generation: "10".into(),
    });
    let mut middle = original.recipient.clone();
    middle.process_id += 1;
    let first = rebound_lease(&accepted, &original, &middle).unwrap();
    let mut successor = middle.clone();
    successor.process_id += 1;
    let second = rebound_lease(&accepted, &first, &successor).unwrap();
    assert_eq!(
        second,
        CodexWakeLease {
            recipient: successor,
            ..original.clone()
        }
    );
    assert_eq!(
        rebind_from_stored(
            &first,
            &second,
            |stored| {
                assert_eq!(stored, &middle);
                Err("former process live")
            },
            |_, _| panic!("live intermediate recipient may not be rebound")
        ),
        Err("former process live"),
    );
    assert_eq!(
        rebind_from_stored(
            &first,
            &second,
            |stored| {
                assert_eq!(stored, &middle);
                Ok(())
            },
            |stored, replacement| {
                assert_eq!(stored, &first);
                assert_eq!(replacement, &second.recipient);
                Ok(Some(second.clone()))
            }
        )
        .unwrap(),
        second,
    );
    assert!(rebind_from_stored(&first, &second, |_| Ok(()), |_, _| Ok(None)).is_err());
    assert!(accepted.matches(&original));
}

#[test]
#[trace("FR-058-AC-5")]
fn declared_build_readback_routes_only_a_verified_recipient_task() {
    let delivery = Fixture::delivery(None);
    let mut report = delivery.classify("succeeded");
    let lease = delivery.register(&delivery.classify("running"));
    let accepted = accepted_wait(&stop_record(&report, &lease), &report).unwrap();
    let builds = report.builds.clone().unwrap();
    let completion = completion_for(&builds, &lease, NOW).unwrap();
    let duty = terminal_duty(&lease, &completion);
    let claim = recovery::wake_request(&report, &duty.ticket, duty.action, &duty.subject)
        .unwrap()
        .claim;
    for (spent, now) in [(vec![], NOW), (vec![claim.clone()], lease.expires_at_ms)] {
        report.recipient_wake = recipient_task(
            &report,
            &lease,
            &accepted,
            &lease.recipient,
            &builds,
            &spent,
            now,
        );
        assert!(!crate::lead::declared_readback_only(&report));
        let (program, work, snapshot) = crate::lead::tests::fixture();
        let ordinary = decide_with_workers(
            LANE,
            &program,
            &work,
            &snapshot,
            NOW,
            (
                &super::super::evidence::Pulls::new(),
                &reviews::Records::default(),
            ),
            Some(&native::fixture(&work, vec![])),
        )
        .unwrap();
        assert_eq!(ordinary.next.as_deref(), Some("QSL-3"));
        assert_eq!(ordinary.action, Some("START"));
    }
    report.recipient_wake = recipient_task(
        &report,
        &lease,
        &accepted,
        &lease.recipient,
        &builds,
        &[claim],
        NOW,
    );
    assert!(crate::lead::declared_readback_only(&report));
    report.assigned.push("QSL-3".into());
    assert!(!crate::lead::declared_readback_only(&report));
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
