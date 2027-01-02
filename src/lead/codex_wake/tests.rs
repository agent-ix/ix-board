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

thread_local! {
    static READBACK_FIXTURE: std::cell::OnceCell<Snapshot> = const { std::cell::OnceCell::new() };
}

pub(super) fn readback_fixture() -> Option<Snapshot> {
    READBACK_FIXTURE.with(|fixture| fixture.get().cloned())
}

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

fn running_build_rebind_row(report: &Report) -> LaneRow {
    use crate::fleet::{contract::Fact, evidence::TurnFacts, signals::RelayInput};
    let mut row = inventory_row(
        Observation {
            value: Some(Builds {
                tickets: report.builds.clone().unwrap(),
                running: 1,
                observed_client_count: Some(0),
                ..Default::default()
            }),
            unknown: None,
        },
        Some(NOW),
    );
    row.class = ClassKind::Waiting;
    row.session_id = Some(report.binding.session.clone());
    row.scope.as_mut().unwrap().set_at_ms = report.scope_set_at_ms;
    let activity = row.activity.as_mut().unwrap();
    activity.signals.turn_open = Some(false);
    activity.signals.relay_input = Some(RelayInput {
        queued: 0,
        in_flight: 0,
        oldest_sent_at_ms: None,
    });
    let at = (NOW / 1000) as u64;
    activity.sources.pane_live = true;
    activity.sources.host_probe.value = Some(true);
    activity.sources.host_probe.unknown = None;
    activity.sources.workers.value = Some(Vec::new());
    activity.sources.workers.unknown = None;
    activity.sources.turn.value = Some(TurnFacts {
        session_id: Fact::known(report.binding.session.clone(), at),
        turn_open: Fact::known(false, at),
        turn_started_at: Fact::known(Some(at - 3), at),
        turn_ended_at: Fact::known(Some(at - 2), at),
        last_record_at: Fact::known(Some(at - 1), at),
        open_tool_calls: Fact::known(Vec::new(), at),
        live_children: Fact::known(Vec::new(), at),
    });
    activity.sources.turn.unknown = None;
    row
}

#[test]
#[trace("FR-058-AC-5")]
fn original_running_build_allows_recipient_rebind_but_not_delivery() {
    let fixture = Fixture::delivery(None);
    let mut report = fixture.classify("running");
    let original = fixture.register(&report);
    report.binding.process_id += 1;
    let row = running_build_rebind_row(&report);
    let mut replacement = original.clone();
    replacement.recipient = work_binding(&report.binding).unwrap();

    assert_eq!(
        replacement_rebind_eligibility(&row, &report, &replacement, None, NOW),
        Ok(())
    );
    let rebound = rebind_from_stored(
        &original,
        &replacement,
        |prior| {
            assert_eq!(prior, &original.recipient);
            Ok(())
        },
        |observed, recipient| {
            assert_eq!(observed, &original);
            assert_eq!(recipient, &replacement.recipient);
            Ok(Some(replacement.clone()))
        },
    )
    .unwrap();
    assert_eq!(rebound, replacement);
    assert!(!recovery::eligible_row(&row, &report));
    assert!(completion_for(report.builds.as_ref().unwrap(), &original, NOW).is_none());
}

#[test]
#[trace("FR-058-AC-5")]
fn running_build_rebind_refuses_other_work_and_incomplete_native_evidence() {
    use crate::fleet::contract::{Fact, rollout::OpenCall};

    const AT: u64 = (NOW / 1000) as u64;
    let fixture = Fixture::delivery(None);
    let report = fixture.classify("running");
    let lease = fixture.register(&report);
    let row = running_build_rebind_row(&report);
    let mut stale = row.clone();
    stale
        .activity
        .as_mut()
        .unwrap()
        .sources
        .builds_observed_at_ms = Some(NOW - SOURCE_AGE_MS - 1);
    assert_eq!(
        replacement_rebind_eligibility(&stale, &report, &lease, None, NOW),
        Err(RebindGap::BuildFreshness)
    );
    let mut incomplete = row.clone();
    incomplete.evidence_complete = false;
    assert_eq!(
        replacement_rebind_eligibility(&incomplete, &report, &lease, None, NOW),
        Err(RebindGap::LaneEvidence)
    );

    let cases: [(fn(&mut Activity), RebindGap); 12] = [
        (
            |activity| {
                activity.signals.relay_input.as_mut().unwrap().queued = 1;
            },
            RebindGap::RelayInputPending,
        ),
        (
            |activity| {
                activity.signals.relay_input.as_mut().unwrap().in_flight = 1;
            },
            RebindGap::RelayInputPending,
        ),
        (
            |activity| {
                activity.signals.relay_input = None;
            },
            RebindGap::RelayInputUnavailable,
        ),
        (
            |activity| {
                activity.sources.turn.value.as_mut().unwrap().turn_open = Fact::known(true, AT);
            },
            RebindGap::Native(NativeQuiescenceGap::Turn),
        ),
        (
            |activity| {
                activity
                    .sources
                    .turn
                    .value
                    .as_mut()
                    .unwrap()
                    .open_tool_calls = Fact::known(
                    vec![OpenCall {
                        name: "exec_command".into(),
                        at: Some(AT),
                    }],
                    AT,
                );
            },
            RebindGap::Native(NativeQuiescenceGap::OpenTool),
        ),
        (
            |activity| {
                activity
                    .sources
                    .worker_partial
                    .push("partial native graph".into());
            },
            RebindGap::Native(NativeQuiescenceGap::WorkerInventory),
        ),
        (
            |activity| {
                activity.sources.workers.value.as_mut().unwrap().push(
                    crate::agents::WorkerObservation {
                        id: crate::agents::AgentId("native-child".into()),
                        parent_id: None,
                        agent_path: Some("/root/coder".into()),
                        declared_depth: Some(1),
                        role: crate::agents::WorkerRole::Worker,
                        state: crate::agents::WorkerState::Running,
                        last_activity_at: Some(AT),
                        state_changed_at: Some(AT),
                        timestamp_unavailable_reason: None,
                        observed_at: AT,
                        source: crate::agents::EvidenceSource::Codex,
                        provenance: Vec::new(),
                        descendants_complete: true,
                        issues: Vec::new(),
                    },
                );
            },
            RebindGap::Native(NativeQuiescenceGap::ActiveWorker),
        ),
        (
            |activity| {
                activity.sources.builds.value.as_mut().unwrap().queued = 1;
            },
            RebindGap::CompetingBuild,
        ),
        (
            |activity| {
                activity.sources.builds.value.as_mut().unwrap().running = 2;
            },
            RebindGap::CompetingBuild,
        ),
        (
            |activity| {
                let builds = activity.sources.builds.value.as_mut().unwrap();
                builds.processes = 1;
                builds.observed_client_count = Some(1);
            },
            RebindGap::ForegroundClient,
        ),
        (
            |activity| {
                activity
                    .sources
                    .builds
                    .value
                    .as_mut()
                    .unwrap()
                    .observed_client_count = None;
            },
            RebindGap::ClientInventory,
        ),
        (
            |activity| {
                activity.sources.builds.value.as_mut().unwrap().tickets =
                    status_for(LANE, TICKET, "running", NOW - 2000, "unrelated");
            },
            RebindGap::ExactBuild,
        ),
    ];
    for (mutate, reason) in cases {
        let mut blocked = row.clone();
        mutate(blocked.activity.as_mut().unwrap());
        assert_eq!(
            replacement_rebind_eligibility(&blocked, &report, &lease, None, NOW),
            Err(reason)
        );
    }
    let mut foreign = row.clone();
    foreign.session_id = Some("foreign-thread".into());
    assert_eq!(
        replacement_rebind_eligibility(&foreign, &report, &lease, None, NOW),
        Err(RebindGap::Assignment)
    );
    let mut different_scope = row;
    different_scope.scope.as_mut().unwrap().set_at_ms += 1;
    assert_eq!(
        replacement_rebind_eligibility(&different_scope, &report, &lease, None, NOW),
        Err(RebindGap::Assignment)
    );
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
fn declared_build_renews_only_the_exact_live_running_resumed_lease_near_expiry() {
    let fixture = Fixture::delivery(None);
    let report = fixture.classify("running");
    let lease = fixture.register(&report);
    let builds = report.builds.as_deref().unwrap();
    let near = lease.expires_at_ms - RESUMED_RENEWAL_WINDOW_MS;
    assert!(resumed_renewal_request(builds, &lease, near - 1, near - 1).is_none());
    assert!(
        resumed_renewal_request(builds, &lease, lease.expires_at_ms, lease.expires_at_ms).is_none()
    );
    let terminal = fixture.classify("succeeded");
    assert!(
        resumed_renewal_request(terminal.builds.as_deref().unwrap(), &lease, near, near).is_none()
    );
    let other = status_for(LANE, TICKET, "running", NOW - 2000, "different-attempt");
    assert!(resumed_renewal_request(&other, &lease, near, near).is_none());

    let request = resumed_renewal_request(builds, &lease, near, near).unwrap();
    assert_eq!(
        request,
        CodexWakeRequest {
            observed_at_ms: near,
            ..lease.request.clone()
        }
    );
    let renewed = CodexWakeLease {
        request: request.clone(),
        observed_at_ms: near,
        expires_at_ms: near + 65_000,
        ..lease.clone()
    };
    assert!(verified_resumed_renewal(&lease, &renewed, &request));
    assert!(!verified_resumed_renewal(
        &lease,
        &CodexWakeLease {
            id: "b".repeat(64),
            ..renewed
        },
        &request
    ));
}

#[test]
#[trace("FR-058-AC-5")]
fn declared_build_readback_routes_only_a_verified_recipient_task() {
    let mut delivery = Fixture::delivery(None);
    delivery
        .work
        .scope
        .as_mut()
        .unwrap()
        .refs
        .push(serde_json::from_value(json!({"kind":"ticket","id":"QSL-3"})).unwrap());
    let report = delivery.classify("succeeded");
    let lease = delivery.register(&delivery.classify("running"));
    let accepted = accepted_wait(&stop_record(&report, &lease), &report).unwrap();
    let builds = report.builds.clone().unwrap();
    let completion = completion_for(&builds, &lease, NOW).unwrap();
    let duty = terminal_duty(&lease, &completion);
    let claim = recovery::wake_request(&report, &duty.ticket, duty.action, &duty.subject)
        .unwrap()
        .claim;
    for (spent, now) in [(vec![], NOW), (vec![claim.clone()], lease.expires_at_ms)] {
        assert!(
            exact_recipient_task(&report, &accepted, &lease.id, |report, wait| {
                Ok(recipient_task(
                    report,
                    &lease,
                    wait,
                    &lease.recipient,
                    &builds,
                    &spent,
                    now,
                ))
            })
            .is_err()
        );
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
    assert_eq!(report.assigned.len(), 2);
    assert!(
        exact_recipient_task(&report, &accepted, &"b".repeat(64), |_, _| {
            panic!("foreign lease may not resolve a recipient task")
        })
        .is_err()
    );
    let explicit = exact_recipient_task(&report, &accepted, &lease.id, |report, wait| {
        Ok(recipient_task(
            report,
            &lease,
            wait,
            &lease.recipient,
            &builds,
            &[claim],
            NOW,
        ))
    })
    .unwrap();
    assert_eq!(explicit.ticket, TICKET);
}

#[test]
#[trace("FR-058-AC-5")]
fn explicit_readback_samples_the_local_source_without_a_fleet_row_or_halt() {
    use crate::{
        fleet::activity::{Policy, parse_wake_builds},
        lead::{
            attach_explicit_wake_source, decide_with_source, evidence,
            sources::tests::status_payload_for,
        },
    };

    let fixture = Fixture::delivery(None);
    let running = fixture.classify("running");
    let lease = fixture.register(&running);
    let accepted = accepted_wait(&stop_record(&running, &lease), &running).unwrap();
    let payload = status_payload_for(LANE, TICKET, "succeeded", NOW - 2000, ORIGINAL);
    let parse = |payload: &serde_json::Value, binding: &Binding| {
        parse_wake_builds(
            &payload.to_string(),
            &binding.address,
            &Policy::default(),
            NOW,
        )
        .ok()
        .map(|builds| builds.tickets)
    };
    let classify = |work: &Snapshot, payload: &serde_json::Value| {
        let mut sample = native::fixture(work, vec![]);
        attach_explicit_wake_source(
            EvaluationMode::BuildWake,
            None,
            work,
            None,
            Some(&mut sample),
            NOW,
            |binding| {
                assert_eq!(binding, &work.binding);
                parse(payload, binding)
            },
        )?;
        decide_with_source(
            LANE,
            &fixture.program,
            work,
            None,
            NOW,
            (&evidence::Pulls::new(), &reviews::Records::default()),
            Some(&sample),
            EvaluationMode::BuildWake,
        )
    };
    let report = classify(&fixture.work, &payload).unwrap();
    let terminal = completion_for(report.builds.as_deref().unwrap(), &lease, NOW).unwrap();
    let task = terminal_duty(&lease, &terminal);
    let claim = recovery::wake_request(&report, &task.ticket, task.action, &task.subject)
        .unwrap()
        .claim;
    let read = |report: &Report| {
        exact_recipient_task(report, &accepted, &lease.id, |report, wait| {
            Ok(recipient_task(
                report,
                &lease,
                wait,
                &lease.recipient,
                report.builds.as_deref().unwrap(),
                std::slice::from_ref(&claim),
                NOW,
            ))
        })
    };
    assert_eq!(read(&report).unwrap().ticket, TICKET);

    for timestamp in [
        serde_json::Value::Null,
        json!(NOW - SOURCE_AGE_MS),
        json!(NOW + 1),
    ] {
        let mut unavailable = payload.clone();
        unavailable["observed_at_ms"] = timestamp;
        assert_eq!(
            classify(&fixture.work, &unavailable).unwrap_err(),
            "fresh local build status unavailable for explicit wake readback"
        );
    }
    let mut foreign = payload.clone();
    foreign["requests"][0]["owner"] = json!("draco:foreign:other");
    assert!(read(&classify(&fixture.work, &foreign).unwrap()).is_err());

    let mut conflicting = payload.clone();
    conflicting["requests"]
        .as_array_mut()
        .unwrap()
        .push(foreign["requests"][0].clone());
    assert_eq!(
        classify(&fixture.work, &conflicting).unwrap_err(),
        "fresh local build status unavailable for explicit wake readback"
    );
    conflicting["requests"][1]["request_id"] = json!("different-foreign-attempt");
    assert_eq!(
        read(&classify(&fixture.work, &conflicting).unwrap())
            .unwrap()
            .ticket,
        TICKET
    );

    let mut impossible_finish = payload.clone();
    impossible_finish["observed_at_ms"] = json!(NOW - 600);
    assert_eq!(
        classify(&fixture.work, &impossible_finish).unwrap_err(),
        "fresh local build status unavailable for explicit wake readback"
    );
    impossible_finish["observed_at_ms"] = json!(NOW - 500);
    assert_eq!(
        read(&classify(&fixture.work, &impossible_finish).unwrap())
            .unwrap()
            .ticket,
        TICKET
    );

    let mut different_attempt = payload.clone();
    different_attempt["requests"][0]["request_id"] = json!("another-attempt");
    assert!(read(&classify(&fixture.work, &different_attempt).unwrap()).is_err());

    let mut reassigned = fixture.work.clone();
    reassigned.scope.as_mut().unwrap().set_at_ms += 1;
    assert!(read(&classify(&reassigned, &payload).unwrap()).is_err());

    assert!(
        attach_explicit_wake_source(
            EvaluationMode::BuildWake,
            None,
            &fixture.work,
            None,
            None,
            NOW,
            |_| panic!("local readback source requires verified native evidence"),
        )
        .is_err()
    );
}

#[test]
#[trace("FR-058-AC-5")]
fn declared_build_watcher_rebinds_pinned_relay_and_refuses_actual_lease_expiry() {
    exercise_scoped_rebound_wait(ScopedWakeTest::Expiry);
}

#[test]
#[trace("FR-058-AC-5")]
fn rebound_readback_preserves_registration_until_expiry() {
    exercise_scoped_rebound_wait(ScopedWakeTest::Settlement);
}

#[test]
#[trace("FR-058-AC-2", "FR-058-AC-5")]
fn governed_v1_wake_rebind_and_enqueue_require_the_same_child_journal_and_assignment() {
    exercise_scoped_rebound_wait(ScopedWakeTest::GuardedV1);
}

#[test]
#[trace("FR-058-AC-2", "FR-058-AC-5")]
fn governed_v2_wake_rebind_and_enqueue_require_the_same_child_journal_and_assignment() {
    exercise_scoped_rebound_wait(ScopedWakeTest::GuardedV2);
}

#[cfg(target_os = "linux")]
#[test]
#[trace("FR-058-AC-5")]
fn exact_v1_and_v2_readback_survive_output_failure() {
    use crate::lead::declared_policy::{self, PolicyFormat};
    if !declared_policy::embedded().is_ok_and(|policy| policy.format() == PolicyFormat::V2) {
        return;
    }
    if std::env::var_os("IX_BOARD_EXACT_READBACK_TEST_VERSION").is_some() {
        exercise_scoped_rebound_wait(ScopedWakeTest::ExactReadback);
        return;
    }
    let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
        return;
    };
    for version in ["v1", "v2"] {
        let prefix = format!(
            "test:board-readback:{}:{}:{version}:",
            std::process::id(),
            crate::work_scope::now_ms()
        );
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "lead::codex_wake::tests::exact_v1_and_v2_readback_survive_output_failure",
            ])
            .env("IX_RELAY_URL", &url)
            .env("IX_RELAY_PREFIX", &prefix)
            .env("IX_RELAY_CODEX_WAKE_ROUTE", "scoped")
            .env("IX_BOARD_EXACT_READBACK_TEST_PREFIX", prefix)
            .env("IX_BOARD_EXACT_READBACK_TEST_VERSION", version)
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{version}: {}",
            String::from_utf8_lossy(&child.stdout)
        );
    }
}

#[derive(Clone, Copy, Debug)]
enum ScopedWakeTest {
    Expiry,
    Settlement,
    ExactReadback,
    GuardedV1,
    GuardedV2,
}

fn exercise_scoped_rebound_wait(test: ScopedWakeTest) {
    let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
        return;
    };
    let fixture_prefix = std::env::var("IX_BOARD_EXACT_READBACK_TEST_PREFIX").ok();
    if std::env::var("IX_RELAY_CODEX_WAKE_ROUTE").as_deref() != Ok("scoped") {
        let name = match test {
            ScopedWakeTest::Expiry => {
                "lead::codex_wake::tests::declared_build_watcher_rebinds_pinned_relay_and_refuses_actual_lease_expiry"
            }
            ScopedWakeTest::Settlement => {
                "lead::codex_wake::tests::rebound_readback_preserves_registration_until_expiry"
            }
            ScopedWakeTest::ExactReadback => {
                "lead::codex_wake::tests::exact_v1_and_v2_readback_survive_output_failure"
            }
            ScopedWakeTest::GuardedV1 => {
                "lead::codex_wake::tests::governed_v1_wake_rebind_and_enqueue_require_the_same_child_journal_and_assignment"
            }
            ScopedWakeTest::GuardedV2 => {
                "lead::codex_wake::tests::governed_v2_wake_rebind_and_enqueue_require_the_same_child_journal_and_assignment"
            }
        };
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name])
            .env("IX_RELAY_CODEX_WAKE_ROUTE", "scoped")
            .status()
            .unwrap();
        assert!(result.success());
        return;
    }
    let prefix = fixture_prefix.unwrap_or_else(|| {
        format!(
            "test:board-resume:{}:{}:{test:?}:",
            std::process::id(),
            crate::work_scope::now_ms()
        )
    });
    let mut relay = relay_core::Relay::connect(&url, Duration::from_secs(1))
        .unwrap()
        .with_prefix(prefix.clone());
    let mut raw = redis::Client::open(url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let fixture = Fixture::delivery(None);
    let mut report = fixture.classify("running");
    if matches!(test, ScopedWakeTest::GuardedV1 | ScopedWakeTest::GuardedV2) {
        report.binding.session = "00000000-0000-4000-8000-000000000001".into();
    }
    let template = fixture.register(&report);
    let now = relay.relay_now_ms().unwrap();
    let registration = |binding: &WorkBinding, tab: &str| relay_core::Registration {
        name: relay_core::AgentName::for_session(&binding.machine, &binding.session),
        machine: binding.machine.clone(),
        kind: binding.kind.clone(),
        session_id: Some(binding.session.clone()),
        cwd: None,
        codex_home: None,
        herdr_pane: Some(binding.pane.clone()),
        place: Some(relay_core::Place {
            workspace: "QSL".into(),
            tab: tab.into(),
            herdr_ids: Some(relay_core::HerdrPlaceIds {
                workspace: "w1".parse().unwrap(),
                tab: tab.parse().unwrap(),
                pane: binding.pane.clone(),
                session_id: binding.session.clone(),
                verified_at_ms: now,
            }),
        }),
        last_seen_ms: now,
    };
    let mut watcher = template.watcher;
    watcher.pane = "w1:p2".parse().unwrap();
    let mut former = template.recipient;
    former.pane = "w1:p1".parse().unwrap();
    let recipients = [
        registration(&former, "code"),
        registration(&watcher, "planner"),
    ];
    for recipient in &recipients {
        relay.register(recipient).unwrap();
    }
    let directory = relay.begin_directory_observation(&former.machine).unwrap();
    relay
        .publish_directory(&directory, &directory.local.source_instance, &recipients)
        .unwrap();
    let heartbeat = serde_json::from_value(json!({
        "machine": former.machine, "pid": 1, "version": "test", "started_at_ms": now,
        "last_tick_ms": now, "sweep_secs": 15, "herdr_ok": true, "redis_ok": true,
        "leads_watched": 2,
    }))
    .unwrap();
    relay
        .write_heartbeat(&heartbeat, Duration::from_secs(60))
        .unwrap();
    let program = relay
        .put_program_doc(
            "QSL",
            None,
            &json!({
                "program":"QSL", "coordinator":watcher.address, "lanes":[{"address":LANE}],
            }),
            WATCHER,
        )
        .unwrap();
    let scope = relay
        .set_lane_scope(LANE, fixture.work.scope.as_ref().unwrap(), 0)
        .unwrap();
    let (_, revision) = relay.lane_scope_versioned(LANE).unwrap();
    redis::cmd("HSET")
        .arg(format!("{prefix}lane:scope-versions"))
        .arg(format!("epoch:{}", LANE.to_lowercase()))
        .arg(
            json!({"revision":revision.to_string(), "set_at_ms":scope.set_at_ms,
            "tickets":{TICKET:scope.set_at_ms}})
            .to_string(),
        )
        .query::<usize>(&mut raw)
        .unwrap();
    let observed = relay.relay_now_ms().unwrap();
    let request = CodexWakeRequest {
        program_revision: program.revision,
        scope_set_at_ms: scope.set_at_ms,
        ticket_epoch_ms: scope.set_at_ms,
        queued_at_ms: scope.set_at_ms,
        running_at_ms: observed,
        observed_at_ms: observed,
        ..template.request
    };
    assert!(
        relay
            .renew_scoped_codex_wake("QSL", LANE, &watcher)
            .unwrap()
    );
    let lease = relay
        .register_codex_wake(&request, &watcher, &former)
        .unwrap()
        .unwrap();
    report.scope_set_at_ms = scope.set_at_ms;
    let mut record = stop_record(&report, &lease);
    record.observed_at_ms = observed;
    let mut wait = accepted_wait(&record, &report).unwrap();
    wait.evidence.declared_case = Some(DeclaredCaseProof {
        case_id: "case".into(),
        assignment_generation: revision.to_string(),
    });
    let storage_key = format!("{prefix}codex-wake:{}", LANE.to_lowercase());
    if matches!(test, ScopedWakeTest::ExactReadback) {
        exercise_exact_readback(&mut relay, &url, storage_key, fixture, scope, lease, record);
        return;
    }
    if matches!(test, ScopedWakeTest::GuardedV1 | ScopedWakeTest::GuardedV2) {
        // The ordinary registration used to assemble this fixture precedes
        // either guarded replacement. Start v2 with its own exact wait.
        governed::exercise(&mut relay, &mut raw, &url, &prefix, report, lease, test);
        return;
    }
    let settle = matches!(test, ScopedWakeTest::Settlement);
    let original_expiry: i64 = redis::cmd("PEXPIRETIME")
        .arg(&storage_key)
        .query(&mut raw)
        .unwrap();
    let advance = |relay: &mut relay_core::Relay, stored: &CodexWakeLease| {
        let mut replacement = stored.recipient.clone();
        replacement.process_id += 1;
        let next = rebound_lease(&wait, stored, &replacement).unwrap();
        rebind_from_stored(
            stored,
            &next,
            |previous| {
                assert_eq!(previous, &stored.recipient);
                Ok(())
            },
            |expected, recipient| {
                relay
                    .rebind_scoped_codex_wake(expected, recipient)
                    .map_err(|_| "Relay rebind")
            },
        )
        .unwrap()
    };
    let first = advance(&mut relay, &lease);
    let second = advance(&mut relay, &first);
    assert_eq!(
        second,
        CodexWakeLease {
            recipient: second.recipient.clone(),
            ..lease.clone()
        }
    );
    assert!(
        relay
            .rebind_scoped_codex_wake(&lease, &second.recipient)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        redis::cmd("PEXPIRETIME")
            .arg(&storage_key)
            .query::<i64>(&mut raw)
            .unwrap(),
        original_expiry
    );
    assert_eq!(
        read_accepted_lease(&mut relay, &report, &wait, observed).unwrap(),
        second
    );
    let mut renewal = second.request.clone();
    while relay.relay_now_ms().unwrap() <= renewal.observed_at_ms {
        std::thread::sleep(Duration::from_millis(1));
    }
    renewal.observed_at_ms = relay.relay_now_ms().unwrap();
    let retained_until = std::cell::Cell::new(None);
    let renewed = renew_resumed_wait(
        &second,
        &renewal,
        |until| {
            retained_until.set(Some(until));
            Ok(())
        },
        || {
            assert!(retained_until.get().is_some());
            relay
                .renew_scoped_codex_wake_lease(&second, &renewal)
                .map_err(|_| "Relay renewal")
        },
    )
    .unwrap();
    assert!(verified_resumed_renewal(&second, &renewed, &renewal));
    assert!(renewed.expires_at_ms <= retained_until.get().unwrap());
    assert!(
        relay
            .renew_scoped_codex_wake_lease(&second, &renewal)
            .unwrap()
            .is_none()
    );
    report.binding.pane = renewed.recipient.pane.to_string();
    report.binding.process_id = renewed.recipient.process_id;
    report.program_revision = program.revision;
    if settle {
        let unplaced = relay_core::Registration {
            place: None,
            ..recipients[0].clone()
        };
        relay.register(&unplaced).unwrap();
        let publication = relay.begin_directory_observation(&former.machine).unwrap();
        relay
            .publish_directory(
                &publication,
                &publication.local.source_instance,
                &recipients[1..],
            )
            .unwrap();
        assert!(matches!(
            relay.directory_recipient(&LANE.parse().unwrap()).unwrap(),
            relay_core::DirectoryRead::Absent
        ));
        assert!(
            relay
                .observe_scoped_codex_resume(
                    &renewed.recipient,
                    recipients[0].place.as_ref().unwrap(),
                )
                .unwrap()
                .is_some()
        );
    }
    report.observed_at_ms = relay.relay_now_ms().unwrap();
    relay
        .record_activity(
            &LANE.parse().unwrap(),
            &relay_core::ActivityEvent::new(
                relay_core::ActivityKind::Idle,
                relay_core::Harness::Codex,
                renewed.recipient.session.as_str(),
                report.observed_at_ms,
            ),
        )
        .unwrap();
    let completion = CodexWakeCompletion {
        lease_id: renewed.id.clone(),
        attempt_sha256: renewed.request.attempt_sha256.clone(),
        finished_at_ms: report.observed_at_ms,
        terminal_state: "succeeded".into(),
    };
    let duty = terminal_duty(&renewed, &completion);
    let wake = recovery::wake_request(&report, &duty.ticket, duty.action, &duty.subject).unwrap();
    let mut old_report = report;
    old_report.binding.process_id = lease.recipient.process_id;
    let old_claim = recovery::wake_request(&old_report, &duty.ticket, duty.action, &duty.subject)
        .unwrap()
        .claim;
    assert_eq!(wake.claim, old_claim);
    assert_eq!(
        relay
            .recover_codex_wake(&wake, &watcher, &renewed.recipient, true, &completion)
            .unwrap(),
        RecoveryOutcome::Queued
    );
    assert_eq!(
        relay
            .recover_codex_wake(&wake, &watcher, &renewed.recipient, true, &completion)
            .unwrap(),
        RecoveryOutcome::Duplicate
    );
    assert!(relay.recovery_spent(LANE).unwrap().contains(&wake.claim));
    if settle {
        exercise_request_settlement(
            &mut relay,
            &url,
            &storage_key,
            &renewed,
            &wait,
            old_report,
            &completion,
            &wake.claim,
        );
        return;
    }
    let mut after_claim = renewal.clone();
    after_claim.observed_at_ms += 1;
    assert!(
        relay
            .renew_scoped_codex_wake_lease(&renewed, &after_claim)
            .unwrap()
            .is_none()
    );
    redis::cmd("PEXPIREAT")
        .arg(&storage_key)
        .arg(1)
        .query::<bool>(&mut raw)
        .unwrap();
    assert!(read_accepted_lease(&mut relay, &old_report, &wait, observed).is_err());
    let mut replacement = second.recipient.clone();
    replacement.process_id += 1;
    assert!(
        relay
            .rebind_scoped_codex_wake(&renewed, &replacement)
            .unwrap()
            .is_none()
    );
    assert!(
        relay
            .renew_scoped_codex_wake_lease(&renewed, &renewal)
            .unwrap()
            .is_none()
    );
}

#[path = "tests/governed.rs"]
mod governed;

fn exercise_exact_readback(
    relay: &mut relay_core::Relay,
    url: &str,
    storage_key: String,
    fixture: Fixture,
    scope: relay_work_wire::LaneScope,
    lease: CodexWakeLease,
    mut record: StopRecord,
) {
    use relay_core::{
        CodexWakeCompletionV2, CodexWakeProvider, CodexWakeRequestV2, CodexWakeTerminalAdmission,
    };

    use crate::{
        fleet::contract::ixbuild::{RequestObservation, RequestPhase},
        lead::{declared_policy, sources::tests::status_payload_for},
    };

    let mut report = fixture.classify("succeeded");
    let mut work = fixture.work.clone();
    report.scope_set_at_ms = scope.set_at_ms;
    report.binding.pane = lease.recipient.pane.to_string();
    report.program_revision = lease.request.program_revision;
    report.declared_build_route = true;
    work.binding = report.binding.clone();
    work.scope = Some(scope);
    READBACK_FIXTURE.with(|fixture| fixture.set(work).unwrap());
    let generation = lease.scope_revision.to_string();
    let is_v1 = std::env::var("IX_BOARD_EXACT_READBACK_TEST_VERSION").unwrap() == "v1";
    let case: CaseRecord = serde_json::from_value(json!({
        "schema":1,"case_id":"readback-case","program":report.program,"lane":report.lane,
        "ticket":TICKET,"scope_revision":generation,"scope_set_at_ms":report.scope_set_at_ms,
        "assignment_epoch_ms":lease.request.ticket_epoch_ms,"binding":report.binding,
        "revision":1,"state":"Building","dependencies":[],"facts":{},"triggers":{},
        "transition":{"operation":"fixture","from":"Ready","to":"Building","actor":"fixture",
            "evidence":[],"at_ms":record.observed_at_ms}
    }))
    .unwrap();
    let retain_stop = |report: &Report, decision| {
        crate::halt::record_wait_fixture(
            &StopContext {
                program: &report.program,
                lane: &report.lane,
                session: &report.binding.session,
                child: None,
            },
            decision,
        );
    };
    if is_v1 {
        let companion =
            declared_build::CaseLease::admit(&case, &lease.request, &lease.recipient, &generation)
                .unwrap();
        declared_build::bind(&lease, &companion).unwrap();
        let source = &mut record.decision["facts"]["source_evidence"][0]["source_evidence"];
        source["registry"]["codex"]["declared_case"] = json!({
            "case_id":case.case_id,"assignment_generation":generation,
        });
        retain_stop(&report, record.decision);
    }
    report.declared_build_cases = Some(Projection {
        cases: vec![case.clone()],
        missing_tickets: vec![],
    });
    let now = relay.relay_now_ms().unwrap();
    report.observed_at_ms = now;
    relay
        .record_activity(
            &LANE.parse().unwrap(),
            &relay_core::ActivityEvent::new(
                relay_core::ActivityKind::Idle,
                relay_core::Harness::Codex,
                lease.recipient.session.as_str(),
                now,
            ),
        )
        .unwrap();
    let completion = CodexWakeCompletion {
        lease_id: lease.id.clone(),
        attempt_sha256: lease.request.attempt_sha256.clone(),
        finished_at_ms: now,
        terminal_state: "succeeded".into(),
    };
    let mut status = status_payload_for(
        LANE,
        TICKET,
        "succeeded",
        lease.request.queued_at_ms,
        ORIGINAL,
    );
    status["requests"][0]["running_at_ms"] = json!(lease.request.running_at_ms);
    status["requests"][0]["finished_at_ms"] = json!(completion.finished_at_ms);
    report.builds = Some(
        crate::fleet::activity::parse_builds(
            &status.to_string(),
            LANE,
            &Default::default(),
            (now / 1000) as u64,
        )
        .unwrap()
        .tickets,
    );
    if is_v1 {
        let duty = terminal_duty(&lease, &completion);
        let wake = recovery::wake_request(&report, TICKET, duty.action, &duty.subject).unwrap();
        assert_eq!(
            relay
                .recover_codex_wake(&wake, &lease.watcher, &lease.recipient, true, &completion)
                .unwrap(),
            RecoveryOutcome::Queued
        );
        acknowledge_scoped_wake(relay, url, &lease.recipient, &report.program);
        assert_retry_after_closed_output(
            relay,
            &mut report,
            &lease.id,
            &duty,
            &CodexWakeRegistration::V1(lease.clone()),
        );
        assert_retirement_prevents_retry(
            relay,
            &report,
            &lease.id,
            &CodexWakeRegistration::V1(lease.clone()),
        );
        return;
    }
    let mut raw = redis::Client::open(url).unwrap().get_connection().unwrap();
    redis::cmd("PEXPIREAT")
        .arg(&storage_key)
        .arg(1)
        .exec(&mut raw)
        .unwrap();
    let observed = relay.relay_now_ms().unwrap();
    let request = CodexWakeRequestV2 {
        version: 2,
        program: report.program.clone(),
        program_revision: report.program_revision,
        lane: report.lane.clone(),
        scope_set_at_ms: report.scope_set_at_ms,
        ticket: TICKET.into(),
        ticket_epoch_ms: lease.request.ticket_epoch_ms,
        case_id: case.case_id,
        request_id: "accepted-provider-request".into(),
        provider: CodexWakeProvider {
            host: "draco".into(),
            store_id: "fixture-store".into(),
        },
        queued_at_ms: observed,
        observed_at_ms: observed,
    };
    let v2 = relay
        .register_codex_wake_v2(&request, &lease.watcher, &lease.recipient)
        .unwrap()
        .unwrap();
    let queued = RequestObservation {
        host: request.provider.host.clone(),
        store_id: request.provider.store_id.clone(),
        owner: LANE.into(),
        ticket: TICKET.into(),
        request_id: request.request_id.clone(),
        observed_at_ms: observed,
        next_event_sequence: 42,
        queued_at_ms: observed,
        admitted_at_ms: None,
        running_at_ms: None,
        phase: RequestPhase::Queued,
    };
    let decision = json!({
        "decision_point":"stop_legitimacy","outcome":"allowed","action":"allow",
        "facts":{"assignment":{"since_ms":report.scope_set_at_ms},"source_evidence":[{
            "ticket":TICKET,"source_evidence":{"kind":"wake","verified":true,
                "job":{"id":request.request_id,"live":true},"registry":{"available":true,
                    "requested_id":format!("{ID_PREFIX}{}",v2.id),
                    "codex_request":{
                        "lease":v2,"observation":queued,"policy_sha256":declared_policy::embedded_sha256().unwrap(),
                        "case_state":"Building","assignment":{"revision":generation,
                            "set_at_ms":report.scope_set_at_ms,"tickets":{TICKET:request.ticket_epoch_ms}}
                    }
                }
            }
        }]}
    });
    retain_stop(&report, decision);
    let finished = relay.relay_now_ms().unwrap();
    report.observed_at_ms = finished;
    report.builds.as_mut().unwrap()[0].request_evidence = Some(RequestObservation {
        observed_at_ms: finished,
        next_event_sequence: 43,
        phase: RequestPhase::Terminal {
            state: "refused".into(),
            finished_at_ms: finished,
            event_sequence: Some(42),
        },
        ..queued
    });
    let terminal = CodexWakeCompletionV2 {
        request_id: request.request_id,
        provider: request.provider,
        terminal_observed_at_ms: finished,
        accepted_nonterminal_observed_at_ms: observed,
        accepted_nonterminal_next_event_sequence: 42,
        terminal_event_sequence: 42,
        finished_at_ms: finished,
        terminal_state: "refused".into(),
        admission: CodexWakeTerminalAdmission::NeverAdmitted,
    };
    let duty = Task {
        ticket: TICKET.into(),
        action: "CHECK_BUILD",
        subject: "build-request-accepted-provider-request-refused".into(),
    };
    let wake = recovery::wake_request(&report, TICKET, duty.action, &duty.subject).unwrap();
    assert_eq!(
        relay
            .recover_codex_wake_v2(&wake, &v2, true, &terminal)
            .unwrap(),
        RecoveryOutcome::Queued
    );
    acknowledge_scoped_wake(relay, url, &v2.recipient, &report.program);
    assert!(relay.recovery_spent(LANE).unwrap().contains(&v2.claim));
    assert_retry_after_closed_output(
        relay,
        &mut report,
        &v2.id,
        &duty,
        &CodexWakeRegistration::V2(v2.clone()),
    );
    let competing = fixture.classify_with(Some(status_for(
        LANE,
        TICKET,
        "running",
        NOW - 2_000,
        "another-active-build",
    )));
    let terminal = std::mem::replace(&mut report.executing, competing.executing);
    assert_eq!(
        read_exact_recipient(&report, &v2.id).unwrap_err(),
        "request registration expired, has competing activity, or has no spent wake claim",
    );
    report.executing = terminal;
    assert_retirement_prevents_retry(
        relay,
        &report,
        &v2.id,
        &CodexWakeRegistration::V2(v2.clone()),
    );
}

fn assert_retry_after_closed_output(
    relay: &mut relay_core::Relay,
    report: &mut Report,
    id: &str,
    duty: &Task,
    registration: &CodexWakeRegistration,
) {
    let first = read_exact_recipient(report, id).expect("persisted wake must reach output");
    assert_eq!(
        (&first.ticket, first.action, &first.subject),
        (&duty.ticket, duty.action, &duty.subject)
    );
    report.recipient_wake = Some(first);
    recovery::present_recipient_wake(report);
    assert_eq!(report.status, "ALREADY_PROMPTED");
    assert_eq!(
        serde_json::to_writer(ClosedOutput, &report)
            .unwrap_err()
            .io_error_kind(),
        Some(std::io::ErrorKind::BrokenPipe)
    );
    assert_eq!(
        relay.read_current_codex_wake(LANE).unwrap().as_ref(),
        Some(registration)
    );
    let second = read_exact_recipient(report, id).expect("readback must survive lost output");
    assert_eq!(
        (&second.ticket, second.action, &second.subject),
        (&duty.ticket, duty.action, &duty.subject)
    );
    report.recipient_wake = Some(second);
    recovery::present_recipient_wake(report);
    let mut output = Vec::new();
    serde_json::to_writer(&mut output, &report).unwrap();
    let decoded: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(
        decoded["candidates"][0],
        json!({
            "ticket":duty.ticket,"action":duty.action,"subject":duty.subject,"already_prompted":true,
        })
    );
}

fn assert_retirement_prevents_retry(
    relay: &mut relay_core::Relay,
    report: &Report,
    id: &str,
    registration: &CodexWakeRegistration,
) {
    // Prove a release before output would prevent the exact retry.
    assert!(relay.release_settled_codex_wake(registration).unwrap());
    assert!(read_exact_recipient(report, id).is_err());
}

struct ClosedOutput;

impl std::io::Write for ClosedOutput {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn acknowledge_scoped_wake(
    relay: &mut relay_core::Relay,
    url: &str,
    recipient: &WorkBinding,
    program: &str,
) {
    use std::num::NonZeroUsize;

    use relay_core::{Claim, Popper};

    let scoped = relay.scoped_codex_wake_prefix(program).unwrap();
    let mut scoped_relay = relay_core::Relay::connect(url, Duration::from_secs(1))
        .unwrap()
        .with_prefix(scoped);
    let target = relay_core::AgentName::for_session(&recipient.machine, &recipient.session);
    let delivery = scoped_relay
        .pop_inbox_budget(
            &target,
            NonZeroUsize::new(1).unwrap(),
            8192,
            Claim::new(Popper::Watcher).scoped_codex_wake(),
        )
        .unwrap();
    assert_eq!(delivery.messages.len(), 1);
    assert!(
        scoped_relay
            .ack(&target, delivery.batch.unwrap(), Popper::Watcher)
            .unwrap()
    );
}

fn exercise_request_settlement(
    relay: &mut relay_core::Relay,
    url: &str,
    storage_key: &str,
    lease: &CodexWakeLease,
    accepted: &AcceptedWait,
    mut report: Report,
    completion: &CodexWakeCompletion,
    claim: &str,
) {
    use crate::lead::sources::tests::status_payload_for;

    let registration = CodexWakeRegistration::V1(lease.clone());
    acknowledge_scoped_wake(relay, url, &lease.recipient, &lease.request.program);
    assert!(
        relay
            .retains_codex_resume_registration(&lease.recipient, &lease.request.program)
            .unwrap()
    );

    let former = FencedRecipient(report.binding.clone());
    report.binding.process_id = lease.recipient.process_id;
    report.declared_build_route = true;
    report.resumed_build = Some(ResumedBuild {
        former,
        cases: Projection::default(),
        pending_move: false,
    });
    let mut status = status_payload_for(
        LANE,
        TICKET,
        "succeeded",
        lease.request.queued_at_ms,
        ORIGINAL,
    );
    status["requests"][0]["running_at_ms"] = json!(lease.request.running_at_ms);
    status["requests"][0]["finished_at_ms"] = json!(completion.finished_at_ms);
    let now = relay.relay_now_ms().unwrap();
    let builds = crate::fleet::activity::parse_builds(
        &status.to_string(),
        LANE,
        &Default::default(),
        (now / 1000) as u64,
    )
    .unwrap()
    .tickets;
    let entries = relay
        .directory_entries(&lease.recipient.machine)
        .unwrap()
        .unwrap();
    let native = relay
        .begin_directory_observation(&lease.recipient.machine)
        .unwrap();
    assert!(
        relay
            .publish_directory(&native, &native.local.source_instance, &entries)
            .unwrap()
    );
    let read = |report: &Report| {
        exact_recipient_task(report, accepted, &lease.id, |report, wait| {
            Ok(recipient_task(
                report,
                lease,
                wait,
                &lease.recipient,
                &builds,
                &[claim.to_owned()],
                now,
            ))
        })
        .unwrap()
    };
    report.recipient_wake = Some(read(&report));
    recovery::present_recipient_wake(&mut report);
    assert_eq!(report.status, "ALREADY_PROMPTED");
    assert!(serde_json::to_writer(ClosedOutput, &report).is_err());
    assert_eq!(
        relay.read_current_codex_wake(LANE).unwrap(),
        Some(registration)
    );
    assert_eq!(read(&report).ticket, TICKET);

    let next = relay_core::CodexWakeRequestV2 {
        version: 2,
        program: lease.request.program.clone(),
        program_revision: lease.request.program_revision,
        lane: lease.request.lane.clone(),
        scope_set_at_ms: lease.request.scope_set_at_ms,
        ticket: lease.request.ticket.clone(),
        ticket_epoch_ms: lease.request.ticket_epoch_ms,
        case_id: "request-case".into(),
        request_id: "next-accepted-provider-request".into(),
        provider: relay_core::CodexWakeProvider {
            host: "draco".into(),
            store_id: "fixture-store".into(),
        },
        queued_at_ms: now,
        observed_at_ms: now,
    };
    assert!(
        relay
            .register_codex_wake_v2(&next, &lease.watcher, &lease.recipient)
            .unwrap()
            .is_none()
    );
    let mut raw = redis::Client::open(url).unwrap().get_connection().unwrap();
    redis::cmd("PEXPIREAT")
        .arg(storage_key)
        .arg(1)
        .exec(&mut raw)
        .unwrap();
    assert!(relay.read_current_codex_wake(LANE).unwrap().is_none());
    assert!(matches!(
        relay.directory_recipient(&LANE.parse().unwrap()).unwrap(),
        relay_core::DirectoryRead::Unique(_)
    ));
    assert!(
        relay
            .register_codex_wake_v2(&next, &lease.watcher, &lease.recipient)
            .unwrap()
            .is_some()
    );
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
