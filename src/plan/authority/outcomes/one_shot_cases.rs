// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Original deadline, dispatch and waiver behavior for one-shot duties.

use ix_factory_contracts::machine::{
    forecast::ClockInstant,
    obligation::{DutyDefinition, Principal, Request},
};
use ix_trace_rs::trace;

use super::{
    obligation::{self, Effect, Event as DutyEvent, Phase, Waiver},
    one_shot::{self, Command, Event},
    tests::reference,
};

fn clock(milliseconds: i64) -> ClockInstant {
    ClockInstant {
        domain: reference("clock", "Clock", "duty").subject,
        milliseconds,
    }
}

pub(super) fn request() -> Request {
    Request {
        owner: reference("service", "requester", "service").subject,
        key: "original-key".into(),
        original: reference("request", "requester", "open"),
        origin: reference("E508", "requester", "release"),
        purpose: reference("purpose", "Declaration", "accept-release"),
        definition: DutyDefinition {
            role: reference("role", "Declaration", "receiver"),
            task: reference("task", "Declaration", "accept-release"),
            case: reference("case", "Board", "release"),
            principal_profile: reference("service_instance", "service-owner", "instance-profile"),
            receiver: reference("receiver", "Review", "independent"),
            artifact: reference("release", "requester", "artifact"),
        },
        deadline: clock(10),
        deadline_policy: reference("policy", "Clock", "release-window"),
        clock: reference("clock", "Clock", "first-arm"),
        method: None,
    }
}

#[test]
#[trace("FR-1700-AC-2", "FR-1700-AC-3", "FR-1700-AC-4", "FR-1700-AC-5")]
fn the_original_deadline_partitions_cancel_expiry_and_later_waiver() {
    let request = request();
    let event = |command| Event {
        request: request.clone(),
        command,
    };
    let source = |issued| reference("M68-one-shot-input", "Board", issued);
    let admitted = one_shot::transition(
        None,
        &event(Command::Admit { observed: clock(1) }),
        &source("admit"),
    )
    .unwrap();
    assert_eq!(admitted.rule, "M68_T34");
    assert!(admitted.effects.is_empty());
    let due = admitted.state.unwrap();
    assert_eq!(due.admission.as_ref(), Some(&source("admit")));
    let waive = Waiver {
        authority: reference("approval", "Operator", "authority"),
        original: reference("E276", "Board", "waiver"),
        custody: Some(reference("custody", "Custody", "settled")),
        reason: "release withdrawn".into(),
    };
    let cancel = |at| {
        event(Command::Cancel {
            waiver: waive.clone(),
            committed_at: clock(at),
            clock: request.clock.clone(),
        })
    };
    let equal = one_shot::transition(Some(&due), &cancel(10), &source("equal")).unwrap();
    assert_eq!(equal.rule, "M68_T36");
    assert!(equal.state.is_none());
    let cancelled = one_shot::transition(Some(&due), &cancel(9), &source("early")).unwrap();
    assert_eq!(cancelled.rule, "M68_T38");
    assert_eq!(
        cancelled.effects,
        [
            Effect::Settle(waive.original.clone()),
            Effect::RetireClock(request.clock.clone())
        ]
    );
    let deadline = event(Command::Deadline {
        clock: request.clock.clone(),
        elapsed_at: clock(10),
    });
    let stale_expiry =
        one_shot::transition(cancelled.state.as_ref(), &deadline, &source("expiry")).unwrap();
    assert_eq!(stale_expiry.rule, "M68_T36");
    assert!(stale_expiry.state.is_none());
    let miss = one_shot::transition(Some(&due), &deadline, &source("expiry"))
        .unwrap()
        .state
        .unwrap();
    let refused = one_shot::transition(Some(&miss), &cancel(9), &source("old-cancel")).unwrap();
    assert_eq!(refused.rule, "M68_T36");
    let waived = obligation::transition(
        Some(&miss),
        &DutyEvent::Waive(waive.clone()),
        &waive.original,
    )
    .unwrap();
    assert_eq!(waived.rule, "M68_T23");
    assert!(
        waived
            .effects
            .contains(&Effect::WithdrawMiss(source("expiry")))
    );
    let settled = waived.state.unwrap();
    assert_eq!(settled.phase, Phase::Waived);
    assert_eq!(settled.miss, Some(source("expiry")));
}

#[test]
#[trace("FR-1700-AC-2", "FR-1700-AC-3")]
fn service_binding_does_not_downgrade_a_runtime_profile() {
    let mut request = request();
    request.definition.principal_profile.subject.kind = "runtime_session".into();
    let original = reference("M68-one-shot-input", "Board", "owner");
    let due = one_shot::transition(
        None,
        &Event {
            request,
            command: Command::Admit { observed: clock(0) },
        },
        &original,
    )
    .unwrap()
    .state
    .unwrap();
    let service = Principal::Service {
        holder: reference("service", "service-owner", "holder").subject,
        instance: reference("instance", "service-owner", "actual"),
        autonomy: reference("autonomy", "service-owner", "proof"),
    };
    let claim = reference("claim", "Obligation", "original");
    assert!(
        obligation::transition(
            Some(&due),
            &DutyEvent::Assign {
                principal: service,
                dispatch: Some(claim)
            },
            &original
        )
        .is_err()
    );
}
