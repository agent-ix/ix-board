// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use relay_core::{
    CodexWakeCompletionV2, CodexWakeLeaseV2, CodexWakeProvider, CodexWakeRequestV2,
    CodexWakeTerminalAdmission, RecoveryRequest, Relay,
};

use super::*;
use crate::{
    fleet::contract::ixbuild::{RequestObservation, RequestPhase},
    lead::declared_child::{
        encode_empty_wake_journal_fixture, encode_occupied_wake_journal_fixture,
        load_wake_fence_fixture,
    },
};

#[test]
#[trace("FR-058-AC-2", "FR-058-AC-5")]
fn governed_replacement_and_terminal_selectors_require_exact_protected_inventory() {
    let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
        return;
    };
    let mut raw = redis::Client::open(url).unwrap().get_connection().unwrap();
    let prefix = format!("test:wake-selection:{}:", crate::work_scope::now_ms());
    let fixture = Fixture::delivery(None);
    let mut report = fixture.classify("running");
    report.binding.session = "00000000-0000-4000-8000-000000000001".into();
    let mut lease = fixture.register(&report);
    report.declared_build_route = true;
    report.binding.process_id += 1;
    lease.recipient = work_binding(&report.binding).unwrap();
    let assignment = AssignmentRevision {
        revision: lease.scope_revision.to_string(),
        set_at_ms: lease.request.scope_set_at_ms,
        tickets: [(TICKET.into(), lease.request.ticket_epoch_ms)].into(),
    };
    let hook_digest = "a".repeat(64);
    let key = format!(
        "{prefix}board:declared-child:v2:{}:{}:{}",
        report.program.to_lowercase(),
        report.lane.to_lowercase(),
        report.binding.session
    );
    let empty =
        encode_empty_wake_journal_fixture(&report.program, &report.binding, &hook_digest).unwrap();
    let occupied = encode_occupied_wake_journal_fixture(
        &report.program,
        &report.binding,
        &assignment,
        &hook_digest,
    );
    let mut waiting = running_build_rebind_row(&report);
    waiting
        .activity
        .as_mut()
        .unwrap()
        .sources
        .protected_children = Some(Observation {
        value: Some(0),
        unknown: None,
    });
    let mut idle = waiting.clone();
    idle.class = ClassKind::Idle;
    idle.activity
        .as_mut()
        .unwrap()
        .sources
        .builds
        .value
        .as_mut()
        .unwrap()
        .running = 0;
    let running = RequestObservation {
        host: "draco".into(),
        store_id: "fixture-store".into(),
        owner: LANE.into(),
        ticket: TICKET.into(),
        request_id: ORIGINAL.into(),
        observed_at_ms: NOW,
        next_event_sequence: 2,
        queued_at_ms: lease.request.queued_at_ms,
        admitted_at_ms: Some(lease.request.queued_at_ms),
        running_at_ms: Some(lease.request.running_at_ms),
        phase: RequestPhase::Running,
    };
    let terminal = RequestObservation {
        phase: RequestPhase::Terminal {
            state: "succeeded".into(),
            finished_at_ms: NOW,
            event_sequence: Some(1),
        },
        ..running.clone()
    };
    let v1_rebind = |report, assignment| {
        replacement_rebind_eligibility(&waiting, report, &lease, Some(assignment), NOW).is_ok()
    };
    let v2_rebind = |row, report, source, assignment| {
        request::replacement_request_eligibility(
            row,
            report,
            &lease.recipient,
            source,
            assignment,
            NOW,
        )
        .is_ok()
    };
    let delivery = |row, report, assignment| {
        governed_idle_delivery(row, report, &lease.recipient, assignment, NOW)
    };
    let assert_refused = |report, assignment| {
        assert!(!v1_rebind(report, assignment));
        assert!(!v2_rebind(&waiting, report, &running, assignment));
        assert!(!v2_rebind(&idle, report, &terminal, assignment));
        assert!(!delivery(&idle, report, assignment));
    };

    assert_refused(&report, &assignment);
    for (journal, allowed) in [(&occupied, false), (&empty, true)] {
        redis::cmd("SET")
            .arg(&key)
            .arg(journal)
            .exec(&mut raw)
            .unwrap();
        report.child_journal_fence = Some(
            load_wake_fence_fixture(
                &mut raw,
                &prefix,
                &report.program,
                &report.binding,
                &assignment,
                &hook_digest,
            )
            .unwrap(),
        );
        assert_eq!(v1_rebind(&report, &assignment), allowed);
        assert_eq!(v2_rebind(&waiting, &report, &running, &assignment), allowed);
        assert_eq!(v2_rebind(&idle, &report, &terminal, &assignment), allowed);
        assert_eq!(delivery(&idle, &report, &assignment), allowed);
    }
    let mut changed = assignment.clone();
    *changed.tickets.get_mut(TICKET).unwrap() += 1;
    assert_refused(&report, &changed);
    assert!(!recovery::eligible_row(&idle, &report));
    assert!(!delivery(&waiting, &report, &assignment));
    idle.activity
        .as_mut()
        .unwrap()
        .signals
        .relay_input
        .as_mut()
        .unwrap()
        .queued = 1;
    assert!(!governed_idle_delivery(
        &idle,
        &report,
        &lease.recipient,
        &assignment,
        NOW
    ));
    idle.activity
        .as_mut()
        .unwrap()
        .signals
        .relay_input
        .as_mut()
        .unwrap()
        .queued = 0;
    idle.activity
        .as_mut()
        .unwrap()
        .sources
        .protected_children
        .as_mut()
        .unwrap()
        .value = Some(1);
    assert!(!governed_idle_delivery(
        &idle,
        &report,
        &lease.recipient,
        &assignment,
        NOW
    ));
    redis::cmd("DEL").arg(&key).exec(&mut raw).unwrap();
}

enum Lease {
    V1(CodexWakeLease),
    V2(CodexWakeLeaseV2),
}

impl Lease {
    fn rebind(
        &self,
        relay: &mut Relay,
        replacement: &WorkBinding,
        guard: CodexWakeChildGuard<'_>,
    ) -> Option<Self> {
        match self {
            Self::V1(lease) => relay
                .rebind_scoped_codex_wake_guarded(lease, replacement, guard)
                .unwrap()
                .map(Self::V1),
            Self::V2(lease) => relay
                .rebind_scoped_codex_wake_v2_guarded(lease, replacement, guard)
                .unwrap()
                .map(Self::V2),
        }
    }

    fn task(&self, now: i64) -> Task {
        match self {
            Self::V1(lease) => terminal_duty(lease, &v1_completion(lease, now)),
            Self::V2(lease) => request::terminal_task(lease, &v2_completion(lease, now)),
        }
    }

    fn recover(
        &self,
        relay: &mut Relay,
        wake: &RecoveryRequest,
        now: i64,
        guard: CodexWakeChildGuard<'_>,
    ) -> RecoveryOutcome {
        match self {
            Self::V1(lease) => relay.recover_codex_wake_guarded(
                wake,
                &lease.watcher,
                &lease.recipient,
                true,
                &v1_completion(lease, now),
                guard,
            ),
            Self::V2(lease) => relay.recover_codex_wake_v2_guarded(
                wake,
                lease,
                true,
                &v2_completion(lease, now),
                guard,
            ),
        }
        .unwrap()
    }
}

fn v1_completion(lease: &CodexWakeLease, now: i64) -> CodexWakeCompletion {
    CodexWakeCompletion {
        lease_id: lease.id.clone(),
        attempt_sha256: lease.request.attempt_sha256.clone(),
        finished_at_ms: now,
        terminal_state: "succeeded".into(),
    }
}

fn v2_completion(lease: &CodexWakeLeaseV2, now: i64) -> CodexWakeCompletionV2 {
    CodexWakeCompletionV2 {
        request_id: lease.request.request_id.clone(),
        provider: lease.request.provider.clone(),
        terminal_observed_at_ms: now,
        accepted_nonterminal_observed_at_ms: lease.request.observed_at_ms,
        accepted_nonterminal_next_event_sequence: 42,
        terminal_event_sequence: 42,
        finished_at_ms: now,
        terminal_state: "cancelled".into(),
        admission: CodexWakeTerminalAdmission::NeverAdmitted,
    }
}

fn switch_to_v2(
    relay: &mut Relay,
    raw: &mut redis::Connection,
    prefix: &str,
    lease: &CodexWakeLease,
) -> CodexWakeLeaseV2 {
    let key = format!("{prefix}codex-wake:{}", LANE.to_lowercase());
    redis::cmd("PEXPIREAT").arg(key).arg(1).exec(raw).unwrap();
    let request = &lease.request;
    let observed = relay.relay_now_ms().unwrap();
    relay
        .register_codex_wake_v2(
            &CodexWakeRequestV2 {
                version: 2,
                program: request.program.clone(),
                program_revision: request.program_revision,
                lane: request.lane.clone(),
                scope_set_at_ms: request.scope_set_at_ms,
                ticket: request.ticket.clone(),
                ticket_epoch_ms: request.ticket_epoch_ms,
                case_id: "governed-case".into(),
                request_id: "governed-request".into(),
                provider: CodexWakeProvider {
                    host: "draco".into(),
                    store_id: "fixture-store".into(),
                },
                queued_at_ms: observed,
                observed_at_ms: observed,
            },
            &lease.watcher,
            &lease.recipient,
        )
        .unwrap()
        .unwrap()
}

struct StoredFence {
    journal_key: String,
    journal: String,
    epoch_key: String,
    epoch_field: String,
    assignment: AssignmentRevision,
}

impl StoredFence {
    fn change_journal(&self, raw: &mut redis::Connection) {
        redis::cmd("SET")
            .arg(&self.journal_key)
            .arg(format!("{}\n", self.journal))
            .exec(raw)
            .unwrap();
    }

    fn set_assignment(&self, raw: &mut redis::Connection, assignment: &AssignmentRevision) {
        redis::cmd("HSET")
            .arg(&self.epoch_key)
            .arg(&self.epoch_field)
            .arg(serde_json::to_string(assignment).unwrap())
            .exec(raw)
            .unwrap();
    }

    fn restore_journal(&self, raw: &mut redis::Connection) {
        redis::cmd("SET")
            .arg(&self.journal_key)
            .arg(&self.journal)
            .exec(raw)
            .unwrap();
    }

    fn try_changed_cuts(
        &self,
        raw: &mut redis::Connection,
        mut assert_refusal: impl FnMut(&mut redis::Connection),
    ) {
        self.change_journal(raw);
        assert_refusal(raw);
        self.restore_journal(raw);

        let mut changed = self.assignment.clone();
        *changed.tickets.get_mut(TICKET).unwrap() -= 1;
        self.set_assignment(raw, &changed);
        assert_refusal(raw);
        self.set_assignment(raw, &self.assignment);
    }
}

pub(super) fn exercise(
    relay: &mut Relay,
    raw: &mut redis::Connection,
    url: &str,
    prefix: &str,
    mut report: Report,
    lease: CodexWakeLease,
    test: ScopedWakeTest,
) {
    let former = lease.recipient.clone();
    report.binding.pane = former.pane.to_string();
    report.binding.process_id = former.process_id;
    let hook_digest = "a".repeat(64);
    let journal = super::super::super::declared_child::encode_empty_wake_journal_fixture(
        &report.program,
        &report.binding,
        &hook_digest,
    )
    .unwrap();
    let lane = report.lane.to_ascii_lowercase();
    let stored = StoredFence {
        journal_key: format!(
            "{prefix}board:declared-child:v2:{}:{lane}:{}",
            report.program.to_ascii_lowercase(),
            report.binding.session
        ),
        journal,
        epoch_key: format!("{prefix}lane:scope-versions"),
        epoch_field: format!("epoch:{lane}"),
        assignment: AssignmentRevision {
            revision: lease.scope_revision.to_string(),
            set_at_ms: lease.request.scope_set_at_ms,
            tickets: BTreeMap::from([(TICKET.into(), lease.request.ticket_epoch_ms)]),
        },
    };
    report.declared_build_route = true;
    report.program_revision = lease.request.program_revision;
    report.binding.process_id += 1;
    let replacement = work_binding(&report.binding).unwrap();
    assert!(
        guarded_child_wake::<()>(&report, &stored.assignment, |_| {
            panic!("missing child fence cannot start a wake effect")
        })
        .is_err()
    );
    stored.restore_journal(raw);
    report.child_journal_fence = Some(
        super::super::super::declared_child::load_wake_fence_fixture(
            raw,
            prefix,
            &report.program,
            &report.binding,
            &stored.assignment,
            &hook_digest,
        )
        .unwrap(),
    );
    let lease = if matches!(test, ScopedWakeTest::GuardedV2) {
        Lease::V2(switch_to_v2(relay, raw, prefix, &lease))
    } else {
        Lease::V1(lease)
    };
    let rebind = |relay: &mut Relay| {
        guarded_child_wake(&report, &stored.assignment, |guard| {
            Ok(lease.rebind(relay, &replacement, guard))
        })
        .unwrap()
    };
    let lease_key = format!("{prefix}codex-wake:{lane}");
    let original: Vec<u8> = redis::cmd("GET").arg(&lease_key).query(raw).unwrap();
    let expiry: i64 = redis::cmd("PEXPIRETIME")
        .arg(&lease_key)
        .query(raw)
        .unwrap();
    stored.try_changed_cuts(raw, |raw| {
        assert!(rebind(relay).is_none());
        assert_eq!(
            redis::cmd("GET")
                .arg(&lease_key)
                .query::<Vec<u8>>(raw)
                .unwrap(),
            original
        );
        assert_eq!(
            redis::cmd("PEXPIRETIME")
                .arg(&lease_key)
                .query::<i64>(raw)
                .unwrap(),
            expiry
        );
    });
    let rebound = rebind(relay).unwrap();
    let expected = match &lease {
        Lease::V1(lease) => CodexWakeRegistration::V1(CodexWakeLease {
            recipient: replacement.clone(),
            ..lease.clone()
        }),
        Lease::V2(lease) => CodexWakeRegistration::V2(CodexWakeLeaseV2 {
            recipient: replacement.clone(),
            ..lease.clone()
        }),
    };
    assert_eq!(relay.read_current_codex_wake(LANE).unwrap(), Some(expected));
    assert_eq!(
        redis::cmd("PEXPIRETIME")
            .arg(&lease_key)
            .query::<i64>(raw)
            .unwrap(),
        expiry
    );
    let now = relay.relay_now_ms().unwrap();
    report.observed_at_ms = now;
    relay
        .record_activity(
            &LANE.parse().unwrap(),
            &relay_core::ActivityEvent::new(
                relay_core::ActivityKind::Idle,
                relay_core::Harness::Codex,
                replacement.session.as_str(),
                now,
            ),
        )
        .unwrap();
    let task = rebound.task(now);
    let wake = recovery::wake_request(&report, &task.ticket, task.action, &task.subject).unwrap();
    let mut idle = running_build_rebind_row(&report);
    idle.class = ClassKind::Idle;
    let activity = idle.activity.as_mut().unwrap();
    activity.sources.builds.value.as_mut().unwrap().running = 0;
    activity.sources.protected_children = Some(Observation {
        value: Some(0),
        unknown: None,
    });
    let send = |relay: &mut Relay| {
        assert!(governed_idle_delivery(
            &idle,
            &report,
            &replacement,
            &stored.assignment,
            NOW
        ));
        guarded_child_wake(&report, &stored.assignment, |guard| {
            Ok(rebound.recover(relay, &wake, now, guard))
        })
        .unwrap()
    };
    let scoped = relay.scoped_codex_wake_prefix(&report.program).unwrap();
    let mut mailbox = Relay::connect(url, Duration::from_secs(1))
        .unwrap()
        .with_prefix(scoped);
    let recipient = relay_core::AgentName::for_session(&replacement.machine, &replacement.session);
    stored.try_changed_cuts(raw, |_| {
        assert_eq!(send(relay), RecoveryOutcome::Refused);
        assert!(relay.recovery_spent(LANE).unwrap().is_empty());
        assert_eq!(mailbox.inbox_len(&recipient).unwrap(), 0);
    });
    assert_eq!(send(relay), RecoveryOutcome::Queued);
    assert_eq!(send(relay), RecoveryOutcome::Duplicate);
    let claim = match &rebound {
        Lease::V1(_) => &wake.claim,
        Lease::V2(lease) => &lease.claim,
    };
    assert!(relay.recovery_spent(LANE).unwrap().contains(claim));
    assert_eq!(mailbox.inbox_len(&recipient).unwrap(), 1);
}
