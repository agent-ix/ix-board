// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;
use std::path::PathBuf;

use ix_trace_rs::trace;

use super::*;
use crate::flow::batch_report::BatchReportArgs;
use crate::plan::document::{Actuals, Batch, Change, Event, Radius, Risk, Status};

fn status(state: &str, ended: bool) -> Status {
    Status {
        lifecycle: "EXAMPLE-JOB".to_owned(),
        state: state.to_owned(),
        since_ms: 0,
        lane: None,
        wait: None,
        ended,
    }
}

fn change(ticket: &str, time_s: u64) -> Change {
    Change {
        ticket: ticket.to_owned(),
        repository: "o/r".to_owned(),
        radius: Some(Radius {
            risk: Some(Risk {
                level: "high".to_owned(),
                reason: "why".to_owned(),
            }),
            actuals: Some(Actuals {
                time_s: Some(time_s),
                ..Actuals::default()
            }),
            ..Radius::default()
        }),
        status: status("Done", true),
    }
}

fn event(at_s: i64, item: &str, to: &str) -> Event {
    Event {
        at_ms: at_s * 1000,
        item: item.to_owned(),
        to: Some(to.to_owned()),
        ..Event::default()
    }
}

/// Finished tickets, each making, then asking (a wait), in one batch.
fn plan(times: &[(&str, u64)]) -> Plan {
    let mut history = Vec::new();
    for (ticket, _) in times {
        history.push(event(100, ticket, "Making"));
        history.push(event(400, ticket, "Asked"));
        history.push(event(700, ticket, "Checking"));
        history.push(event(800, ticket, "Done"));
    }
    Plan {
        changes: times.iter().map(|(t, s)| change(t, *s)).collect(),
        batches: vec![Batch {
            name: "B".to_owned(),
            repository: "o/r".to_owned(),
            other_repositories: Vec::new(),
            members: times.iter().map(|(t, _)| (*t).to_owned()).collect(),
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            status: status("Done", true),
        }],
        history,
        ..Plan::default()
    }
}

fn sources() -> SourceArgs {
    SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change"),
        ),
        builds: None,
        tokens: None,
        live_since: None,
        reviews: false,
    }
}

fn round(plan: &Plan, history: &[Round], now: i64) -> Round {
    let report = batch_report::report_of(
        &BatchReportArgs {
            program: "p".to_owned(),
            batches: Vec::new(),
            sources: sources(),
        },
        plan,
    )
    .unwrap();
    compute("p", plan, &report, history, now).unwrap()
}

fn slow() -> Plan {
    plan(&[("T-1", 600)])
}

#[test]
#[trace("FR-087-AC-1")]
fn the_first_round_has_no_previous_and_says_effects_are_not_yet_measurable() {
    let first = round(&slow(), &[], 1_000);
    assert_eq!(first.number, 1);
    assert_eq!(first.previous_round, None);
    assert!(first.effects.is_empty());
    assert!(first.effects_note.contains("not yet measurable"));
    assert_eq!(first.measures[0].level, "high");
    assert_eq!(first.measures[0].time_seconds.delta, None);
    // The wait in Asked is the logjam, and the proposal built on it carries its figures.
    assert_eq!(first.logjams[0].state, "Asked");
    assert_eq!(first.logjams[0].waiting_seconds, 300);
    assert!(!first.rule_changes.is_empty());
    assert!(!first.rule_changes[0].evidence.is_empty());
}

#[test]
#[trace("FR-087-AC-2", "FR-087-AC-5")]
fn the_second_round_judges_the_first_rounds_items_and_shows_the_delta() {
    let first = round(&slow(), &[], 1_000);
    let times: Vec<(String, u64)> = (1..=1 + MIN_SAMPLES)
        .map(|n| (format!("T-{n}"), if n == 1 { 600 } else { 300 }))
        .collect();
    let refs: Vec<(&str, u64)> = times.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    let second = round(&plan(&refs), std::slice::from_ref(&first), 2_000);

    assert_eq!(second.number, 2);
    assert_eq!(second.previous_round, Some(1));
    let rule = &first.rule_changes[0].id;
    let effect = second.effects.iter().find(|e| &e.item == rule).unwrap();
    assert_eq!(effect.samples, MIN_SAMPLES);
    assert_eq!(effect.verdict, Verdict::Helped);
    // mean(600, 300 x3) = 375 against 600.
    assert!((second.measures[0].time_seconds.delta.unwrap() + 225.0).abs() < 1e-9);
    // The batch gained members: re-planned, judged by the same rule once enough finished.
    let replan = &second.replanned[0];
    assert_eq!(replan.change, ReplanKind::Changed);
    assert!(!second.effects.iter().any(|e| e.item == replan.id));
}

#[test]
#[trace("FR-087-AC-2")]
fn too_few_tickets_since_is_not_yet_measurable_and_a_slower_one_did_not_help() {
    let first = round(&slow(), &[], 1_000);
    let few = round(
        &plan(&[("T-1", 600), ("T-2", 300)]),
        std::slice::from_ref(&first),
        2_000,
    );
    let rule = &first.rule_changes[0].id;
    let effect = few.effects.iter().find(|e| &e.item == rule).unwrap();
    assert_eq!(effect.samples, 1);
    assert_eq!(effect.verdict, Verdict::NotYetMeasurable);

    let times: Vec<(String, u64)> = (1..=1 + MIN_SAMPLES)
        .map(|n| (format!("T-{n}"), if n == 1 { 600 } else { 900 }))
        .collect();
    let refs: Vec<(&str, u64)> = times.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    let worse = round(&plan(&refs), std::slice::from_ref(&first), 2_000);
    let effect = worse.effects.iter().find(|e| &e.item == rule).unwrap();
    assert_eq!(effect.verdict, Verdict::DidNot);
}

#[test]
#[trace("FR-087-AC-3")]
fn a_proposal_without_evidence_is_refused_and_never_stored() {
    let target = Target {
        measure: MeasureName::Builds,
        risk_level: "high".to_owned(),
        baseline: Figure::missing("none"),
    };
    let refused = RuleChange::new(
        "r1-rule-1".to_owned(),
        "rule".to_owned(),
        "do it".to_owned(),
        Vec::new(),
        target,
    )
    .unwrap_err();
    assert_eq!(refused.code, FlowCode::Log);
    assert!(refused.message.contains("no evidence"));

    let mut bad = round(&slow(), &[], 1_000);
    bad.rule_changes[0].evidence.clear();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    assert!(store::append(&path, &bad).is_err());
    assert!(!path.exists());
}

#[test]
#[trace("FR-087-AC-4")]
fn the_store_round_trips_and_the_next_round_numbers_from_the_last_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    assert!(store::read(&path).unwrap().is_empty());
    let first = round(&slow(), &[], 1_000);
    store::append(&path, &first).unwrap();
    let read = store::read(&path).unwrap();
    assert_eq!(read, vec![first.clone()]);
    let second = round(&slow(), &read, 2_000);
    store::append(&path, &second).unwrap();
    let read = store::read(&path).unwrap();
    assert_eq!(read.len(), 2);
    assert_eq!(read[1].number, 2);
    std::fs::write(&path, "not json\n").unwrap();
    let error = store::read(&path).unwrap_err();
    assert!(error.message.contains("line 1"), "{}", error.message);
}

#[test]
#[trace("FR-087-AC-6")]
fn the_json_carries_the_documented_fields() {
    let json = serde_json::to_value(round(&slow(), &[], 1_000)).unwrap();
    for key in [
        "format",
        "program",
        "number",
        "at",
        "measures",
        "logjams",
        "replanned",
        "rule_changes",
        "effects",
        "effects_note",
        "plan",
        "finished_tickets",
        "unavailable",
    ] {
        assert!(json.get(key).is_some(), "round lacks {key}");
    }
    assert_eq!(json["format"], "flow-round/1");
    assert_eq!(json["at"], "1970-01-01T00:16:40Z");
    let rule = &json["rule_changes"][0];
    for key in ["id", "rule", "proposal", "evidence", "target"] {
        assert!(rule.get(key).is_some(), "rule change lacks {key}");
    }
    for key in [
        "level",
        "finished",
        "time_seconds",
        "builds",
        "review_rounds",
        "findings",
    ] {
        assert!(json["measures"][0].get(key).is_some(), "row lacks {key}");
    }
    assert_eq!(
        json["measures"][0]["builds"]["figure"]["status"],
        "not_recorded"
    );
}
