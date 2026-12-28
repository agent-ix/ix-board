// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::lead::{
    evaluate,
    sources::tests::status_for,
    tests::{LANE, NOW, fixture},
};
use ix_trace_rs::trace;

const WATCHER: &str = "draco:QSL:planner";
const TICKET: &str = "QSL-3";
const ORIGINAL: &str = "source-attempt-a";

fn running_fixture() -> (Report, CodexWakeLease) {
    let (program, work, tracker) = fixture();
    let mut report = evaluate(LANE, &program, &work, &tracker, NOW).unwrap();
    report.builds = Some(status_for(LANE, TICKET, "running", NOW - 2000, ORIGINAL));
    let request = running_request(&report, NOW, NOW, None).unwrap().unwrap();
    let recipient = work_binding(&report.binding).unwrap();
    let mut watcher = recipient.clone();
    watcher.address = WATCHER.into();
    watcher.session = "watcher-session".parse().unwrap();
    let lease = CodexWakeLease {
        id: "a".repeat(64),
        request,
        watcher,
        recipient,
        scope_revision: 10,
        retained_tickets: report.assigned.clone(),
        observed_at_ms: NOW,
        expires_at_ms: NOW + 65_000,
    };
    (report, lease)
}

#[test]
#[trace("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
fn stop_requires_the_live_lease_for_the_exact_native_session_and_attempt() {
    let (report, lease) = running_fixture();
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
    let receipt = RegisteredWake::new(&lease, None);
    assert_eq!(lease_id(&receipt.wake), Some(lease.id.as_str()));
    assert!(lease_id("wake-1").is_none());
    assert!(stop_match(&lease, &expected, NOW));
    assert!(!stop_match(&lease, &expected, lease.expires_at_ms));
    let mut replacement = report.binding.clone();
    replacement.session = "replacement".into();
    assert!(!stop_match(
        &lease,
        &StopExpected {
            recipient: &replacement,
            ..expected
        },
        NOW
    ));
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
#[trace("FR-058-AC-1", "FR-058-AC-2", "FR-058-AC-3", "FR-062-AC-2")]
fn only_the_same_attributed_terminal_attempt_can_send_its_current_idle_duty() {
    let (mut report, lease) = running_fixture();
    assert!(same_assignment(
        &lease,
        &report,
        &lease.watcher,
        &lease.recipient
    ));
    let rejected = status_for(
        "draco:other:code",
        TICKET,
        "succeeded",
        NOW - 2000,
        ORIGINAL,
    );
    assert!(completion_for(&rejected, &lease, NOW).is_none());
    let replaced = status_for(LANE, TICKET, "succeeded", NOW - 2000, "replacement-attempt");
    assert!(completion_for(&replaced, &lease, NOW).is_none());
    let terminal = status_for(LANE, TICKET, "succeeded", NOW - 2000, ORIGINAL);
    let completion = completion_for(&terminal, &lease, NOW).unwrap();
    assert_eq!(completion.lease_id, lease.id);
    assert_eq!(completion.finished_at_ms, NOW - 500);
    report.status = "CONTINUE";
    report.next = Some(TICKET.into());
    report.action = Some("CHECK_WORK");
    let expected = format!("build-{}-succeeded", &completion.attempt_sha256[..16]);
    report.subject = Some("unrelated-current-duty".into());
    let stale = recover(true, &report, &lease, &completion, |_| {
        panic!("stale duty sent")
    })
    .unwrap();
    assert_eq!(stale.outcome, "SKIPPED");
    report.subject = Some(expected);
    let busy = recover(false, &report, &lease, &completion, |_| {
        panic!("busy recipient sent")
    })
    .unwrap();
    assert_eq!(busy.outcome, "SKIPPED");
    let result = recover(true, &report, &lease, &completion, |request| {
        assert_eq!(request.claim, recovery::fingerprint(&report).unwrap());
        assert_eq!(request.session.as_str(), report.binding.session);
        assert_eq!(request.ticket, TICKET);
        Ok(RecoveryOutcome::Queued)
    })
    .unwrap();
    assert_eq!(result.outcome, "QUEUED");
    assert_eq!(
        result.codex_wake.unwrap().completion.as_ref(),
        Some(&completion)
    );
    report.scope_set_at_ms += 1;
    assert!(!same_assignment(
        &lease,
        &report,
        &lease.watcher,
        &lease.recipient
    ));
}
