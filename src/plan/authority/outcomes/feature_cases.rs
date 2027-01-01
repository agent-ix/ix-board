// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Feature results retain the exact original criterion and timer bindings.

use ix_factory_contracts::machine::{
    feature::{CriterionResult, RequestBinding},
    forecast::ClockInstant,
};
use ix_trace_rs::trace;

use super::{
    feature::{
        self, Assessment, CheckerDuty, Delivery, Event, Phase, Planned, Timer, Verdict, Waived,
    },
    tests::reference,
};

#[test]
#[trace("FR-1701-AC-1", "FR-1701-AC-2", "FR-1701-AC-3", "FR-1701-AC-4")]
fn actor_scoped_criteria_and_waiver_are_independent_of_an_optional_timer() {
    let request = reference("work_request", "M01", "original");
    let case = reference("case", "M06", "change");
    let project = reference("project", "Linear", "tools").subject;
    let ticket = reference("issue", "Linear", "SWM-1").subject;
    let delivery = Delivery {
        case: case.clone(),
        ticket: ticket.clone(),
        project: project.clone(),
        tracker: reference("E205", "Linear", "closed"),
        closed: reference("E494", "M48", "delivery"),
        target: reference("target", "M48", "revision"),
    };
    let planned = Planned {
        binding: RequestBinding {
            request: request.clone(),
            intake: request.subject.clone(),
            project,
            case,
            item: reference("item", "M04", "entry"),
            ticket,
        },
        planned: reference("planned", "M01", "handoff"),
        accepted: reference("E012", "M01", "accepted"),
        e026: reference("E026", "M04", "addition"),
        governing: reference("E029", "M04", "governing"),
    };
    let entry = feature::transition(
        None,
        &Event::Found(planned),
        &reference("E026", "M04", "addition"),
    )
    .unwrap()
    .next;
    let advance = |state: &_, event| {
        feature::transition(
            Some(state),
            &event,
            &reference("source", "Board", "decision"),
        )
        .unwrap()
        .next
    };
    let implemented = advance(
        &entry,
        Event::Delivered {
            delivery: delivery.clone(),
            readback: false,
        },
    );
    let requester = reference("person", "M01", "requester").subject;
    let criterion_a = reference("criterion", "M69", "a");
    let criterion_b = reference("criterion", "M69", "b");
    let criteria = vec![criterion_a.clone(), criterion_b.clone()];
    let ready = advance(
        &implemented,
        Event::Prepare {
            target: delivery.target.clone(),
            requester: requester.clone(),
            criteria: criteria.clone(),
        },
    );
    let duty = CheckerDuty {
        request: request.clone(),
        delivered: delivery.target.clone(),
        duty: reference("duty", "M68", "check"),
        assignment: reference("E274", "M68", "assigned"),
        checker: requester.clone(),
    };
    let domain = reference("clock", "Clock", "check").subject;
    let timer = Timer {
        binding: duty.clone(),
        job: reference("job", "M57", "feature"),
        period: reference("period", "M57", "original-period"),
        clock: reference("timer", "M68", "arm"),
        policy: reference("policy", "Clock", "declared"),
        criteria: criteria.clone(),
        start: ClockInstant {
            domain: domain.clone(),
            milliseconds: 0,
        },
        deadline: ClockInstant {
            domain,
            milliseconds: 10,
        },
    };
    assert!(
        feature::transition(
            Some(&ready),
            &Event::Arm(timer.clone()),
            &reference("arm", "Clock", "unbound")
        )
        .is_err()
    );
    let assigned = advance(&ready, Event::Duty(duty.clone()));
    let assessment = Assessment {
        request,
        delivered: delivery.target,
        original: reference("assessment", "Review", "original"),
        checker: requester,
        criteria,
    };
    let checking = advance(&assigned, Event::Open(assessment.clone()));
    let input = CriterionResult {
        criterion: criterion_a.clone(),
        evidence: reference("proof", "Review", "a"),
        passed: true,
    };
    let partial = advance(
        &checking,
        Event::Evidence {
            assessment: assessment.clone(),
            results: vec![input.clone(), input],
        },
    );
    assert_eq!(partial.results.len(), 1);
    assert!(
        feature::transition(
            Some(&partial),
            &Event::Check {
                assessment: assessment.clone(),
                verdict: Verdict::Accepted,
                missing: Vec::new()
            },
            &reference("E278", "Review", "false-accept")
        )
        .is_err()
    );
    let incomplete = advance(
        &partial,
        Event::Check {
            assessment,
            verdict: Verdict::Incomplete,
            missing: vec![criterion_b],
        },
    );
    assert_eq!(incomplete.phase, Phase::Checking);
    let without_timer = advance(
        &incomplete,
        Event::Waive {
            settlement: Waived {
                duty: duty.clone(),
                original_waiver: reference("E276", "M68", "waiver"),
                original_commit: reference("duty-decision", "M68", "committed"),
                reason: "owner waiver".into(),
            },
            readback: true,
        },
    );
    assert!(without_timer.timer.is_none());
    assert_eq!(without_timer.phase, Phase::Closed);
    for state in [&assigned, &checking] {
        let armed = advance(state, Event::Arm(timer.clone()));
        let due = advance(
            &armed,
            Event::Due {
                timer: timer.clone(),
                overdue: reference("E248", "M57", "period-miss"),
                observed: timer.deadline.clone(),
            },
        );
        assert_eq!(due.phase, state.phase);
        assert!(due.expired.is_some());
    }
}
