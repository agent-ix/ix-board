// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Independent forecast histories exercise the guarded transition selection.

use ix_factory_contracts::{
    identity::{QualifiedRef, SubjectRevision},
    machine::forecast::{
        ClockInstant, Issue, ItemOutcome, PopulationItem, Prediction, TerminalOutcome,
    },
    scope::OriginalEvidence,
};
use ix_trace_rs::trace;

use super::{
    Machine,
    forecast::{self, Event, Phase},
    model,
};

fn qualified(kind: &str, issuer: &str, id: &str) -> QualifiedRef {
    QualifiedRef {
        kind: kind.into(),
        issuer: issuer.into(),
        issued_id: id.into(),
    }
}

fn revision(kind: &str, issuer: &str, id: &str) -> SubjectRevision {
    SubjectRevision {
        subject: qualified(kind, issuer, id),
        revision: "9".into(),
    }
}

fn evidence(kind: &str, id: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: revision(kind, "case-owner", id),
        bytes: id.as_bytes().to_vec(),
    }
}

#[test]
#[trace("FR-1696-AC-1", "FR-1696-AC-2", "FR-1696-AC-3", "FR-1696-AC-5")]
fn first_outcome_and_maturity_require_the_stored_population() {
    let clock = ClockInstant {
        domain: qualified("clock", "clock-owner", "UTC"),
        milliseconds: 100,
    };
    let member = PopulationItem {
        member: qualified("population-member", "source-owner", "a"),
        case: revision("non-ticket-case", "case-owner", "case-a"),
        kind: revision("declared-kind", "source-owner", "custom"),
        prediction: Prediction::Range {
            earliest_ms: 50,
            latest_ms: 90,
        },
    };
    let issue = Issue {
        profile: revision("forecast-profile", "source-owner", "profile"),
        population: revision("forecast-population", "source-owner", "population"),
        kind: qualified("forecast-kind", "source-owner", "operation"),
        plan: None,
        baseline: revision("baseline", "journal", "cut"),
        horizon: clock.clone(),
        items: vec![member.clone()],
    };
    let issued = forecast::transition(
        None,
        &Event::Issue(Box::new(issue)),
        &evidence("E257", "issue"),
    )
    .unwrap()
    .state
    .unwrap();
    assert_eq!(issued.phase, Phase::Issued);
    let premature =
        forecast::transition(Some(&issued), &Event::Mature, &evidence("E258", "early")).unwrap();
    assert_eq!(premature.rule, "M63_T10");
    assert!(premature.state.is_none());
    let item = ItemOutcome {
        member: member.member,
        enrolled_case: member.case,
        terminal: evidence("terminal", "delivery"),
        outcome: TerminalOutcome::Delivered(Some(clock.clone())),
    };
    let first = forecast::transition(
        Some(&issued),
        &Event::Item(item.clone()),
        &evidence("E480", "first"),
    )
    .unwrap();
    assert_eq!(first.rule, "M63_T03");
    let partial = first.state.unwrap();
    assert_eq!(partial.outcomes, vec![item.clone()]);
    assert_eq!(partial.phase, Phase::PartlyMatured);
    let repeated = forecast::transition(
        Some(&partial),
        &Event::Item(item.clone()),
        &evidence("E480", "repeat"),
    )
    .unwrap();
    assert_eq!(repeated.rule, "M63_T19");
    assert_eq!(repeated.effect, None);
    let alternative = ItemOutcome {
        outcome: TerminalOutcome::Cancelled,
        ..item
    };
    let conflicted = forecast::transition(
        Some(&partial),
        &Event::Item(alternative),
        &evidence("E480", "conflict"),
    )
    .unwrap();
    assert_eq!(conflicted.rule, "M63_T20");
    let conflicted = conflicted.state.unwrap();
    assert_eq!(conflicted.outcomes, partial.outcomes);
    assert!(
        forecast::transition(
            Some(&conflicted),
            &Event::Mature,
            &evidence("E258", "blocked")
        )
        .unwrap()
        .state
        .is_none()
    );
    let matured = forecast::transition(
        Some(&partial),
        &Event::Mature,
        &evidence("E258", "qualified"),
    )
    .unwrap();
    let binding = model::select(
        Machine::Forecast,
        Some(partial.phase.name()),
        Some(Phase::Matured.name()),
        "ix://agent-ix/ix-board/E258",
        "actor_2",
        matured.rule,
    )
    .unwrap();
    assert_eq!(binding.binding.id, "M63_T06_E258_actor_2_5");
    assert_eq!(matured.state.unwrap().phase, Phase::Matured);
}

#[test]
#[trace("FR-1696-AC-5", "FR-1698-AC-5", "FR-1700-AC-5", "FR-1701-AC-5")]
fn approved_operating_bindings_are_joined_to_the_transition_tables() {
    for (machine, count) in [
        (Machine::Forecast, 46),
        (Machine::Improvement, 56),
        (Machine::Obligation, 127),
        (Machine::Feature, 24),
    ] {
        let parsed = model::get(machine).unwrap();
        assert_eq!(parsed.rows.len(), count);
        for row in &parsed.rows {
            let found = model::select(
                machine,
                Some(&row.from),
                Some(&row.to),
                &row.binding.event,
                &row.binding.actor,
                &row.binding.id,
            )
            .unwrap();
            assert_eq!(found.binding.id, row.binding.id);
        }
    }
}
