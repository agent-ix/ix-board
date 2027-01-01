// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Exercise a sealed application and a separately authorized judgement.

use ix_factory_contracts::machine::{
    forecast::ClockInstant,
    improvement::{Hypothesis, Policy, Sample},
};
use ix_trace_rs::trace;

use super::{
    improvement::{self, Applied, Effect, Event, Phase, Verdict},
    tests::reference,
};

#[test]
#[trace("FR-1698-AC-1", "FR-1698-AC-2", "FR-1698-AC-3", "FR-1698-AC-4")]
fn a_window_counts_only_distinct_matching_samples_and_keeps_one_intent() {
    let domain = reference("clock", "Clock", "analysis").subject;
    let at = |milliseconds| ClockInstant {
        domain: domain.clone(),
        milliseconds,
    };
    let hypothesis = Hypothesis {
        measure: reference("measure", "measure-owner", "latency"),
        population: reference("population", "measure-owner", "controlled"),
        expected_delta: -3,
        arrangement: reference("arrangement", "Operator", "rule"),
    };
    let sample = |name: &str, start, end, value| Sample {
        sample: reference("sample", "Capacity", name).subject,
        period: reference("period", "Capacity", name),
        series: reference("series", "Capacity", "latency"),
        measure: hypothesis.measure.clone(),
        population: hypothesis.population.clone(),
        start: at(start),
        end: at(end),
        coverage: reference("coverage", "Capacity", name),
        value,
    };
    let application = Applied {
        original: reference("E268", "Operator", "apply"),
        at: at(2),
        baseline: vec![sample("baseline", 0, 2, 10)],
        policy: Policy {
            reference: reference("policy", "measure-owner", "window-policy"),
            minimum_samples: 2,
            clock: reference("clock", "Clock", "original-window"),
            window_end: at(7),
        },
    };
    let proposed = improvement::transition(
        None,
        &Event::Propose(hypothesis.clone()),
        &reference("E267", "Board", "propose"),
    )
    .unwrap()
    .state
    .unwrap();
    let applied = improvement::transition(
        Some(&proposed),
        &Event::Apply(application.clone()),
        &application.original,
    )
    .unwrap()
    .state
    .unwrap();
    assert_eq!(applied.phase, Phase::Applied);

    let measured = |state: &_, sample| {
        improvement::transition(
            Some(state),
            &Event::Samples(vec![sample]),
            &reference("E269", "Capacity", "sample"),
        )
    };
    assert!(measured(&applied, sample("too-early", 1, 3, 3)).is_err());
    let mut foreign = sample("different", 2, 4, 4);
    foreign.population = reference("population", "measure-owner", "foreign");
    let refused = measured(&applied, foreign).unwrap();
    assert_eq!(refused.rule, "M66_T09");
    assert_eq!(refused.effect, Some(Effect::Conflict));

    let first = sample("after-a", 2, 4, 4);
    let measuring = measured(&applied, first.clone()).unwrap().state.unwrap();
    let repeated = measured(&measuring, first.clone()).unwrap().state.unwrap();
    assert_eq!(repeated.after, vec![first]);
    let expire = Event::WindowElapsed {
        at: at(7),
        application: application.original,
        clock: application.policy.clock,
        purpose: reference("purpose", "Declaration", "judgement"),
    };
    let occurrence = reference("E488", "Clock", "expiry");
    let captured = improvement::transition(Some(&repeated), &expire, &occurrence).unwrap();
    assert_eq!(captured.rule, "M66_T17");
    assert_eq!(captured.effect, Some(Effect::Append));
    let pending = captured.state.unwrap();
    let double = improvement::transition(Some(&pending), &expire, &occurrence).unwrap();
    assert_eq!(double.rule, "M66_T19");
    assert!(double.effect.is_none() && double.state.is_none());
    let verdict = Event::Verdict(Verdict::Helped {
        before_total: 10,
        after_total: 4,
    });
    let refused = improvement::transition(
        Some(&pending),
        &verdict,
        &reference("E270", "Review", "first"),
    )
    .unwrap();
    assert_eq!(refused.rule, "M66_T14");
    let measured = measured(&pending, sample("after-b", 4, 7, 6))
        .unwrap()
        .state
        .unwrap();
    let verdict = Event::Verdict(Verdict::Helped {
        before_total: 10,
        after_total: 10,
    });
    let helped = improvement::transition(
        Some(&measured),
        &verdict,
        &reference("E270", "Review", "final"),
    )
    .unwrap();
    assert_eq!(helped.rule, "M66_T10");
    assert_eq!(helped.state.unwrap().phase, Phase::Helped);
}
