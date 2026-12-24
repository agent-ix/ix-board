// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow report` (FR-075) on a log whose readings have known times.

use std::collections::BTreeMap;

use super::*;
use crate::flow::log::{LoggedFinding, LoggedResult, Observation};
use crate::flow::pack::{Measure, MeasureKind, time_text};
use crate::flow::report::{Status, report};

fn reading(at: i64, item: &str, state: Option<&str>, broken: &[&str]) -> (i64, Observation) {
    (
        at,
        Observation {
            format: "flow-observation/1".into(),
            at: time_text(at),
            lifecycle: "example lifecycle".into(),
            item: item.into(),
            state: state.map(str::to_owned),
            state_reason: None,
            facts: BTreeMap::new(),
            findings: broken
                .iter()
                .map(|rule| LoggedFinding {
                    rule: (*rule).into(),
                    title: (*rule).into(),
                    result: LoggedResult::Violation,
                    missing: None,
                })
                .collect(),
        },
    )
}

/// Item A asks at 0, reworks at 100 and asks again at 400. Item B asks at 0 and is still asking at
/// 1000, where the log ends. A breaks `SealedBeforeSent` at 100.
fn log() -> Vec<(i64, Observation)> {
    vec![
        reading(0, "A", Some("Asked"), &[]),
        reading(0, "B", Some("Asked"), &[]),
        reading(100, "A", Some("Rework"), &["SealedBeforeSent"]),
        reading(400, "A", Some("Asked"), &[]),
        reading(1000, "B", Some("Asked"), &[]),
    ]
}

fn measure(id: &str, kind: MeasureKind, subject: &str, target: Option<i64>) -> Measure {
    let (state, rule) = match kind {
        MeasureKind::ViolatingItems => (None, Some(subject.to_owned())),
        _ => (Some(subject.to_owned()), None),
    };
    Measure {
        id: id.into(),
        title: format!("{id} title"),
        kind,
        state,
        rule,
        owner: Some("lead".into()),
        source: Some("the log".into()),
        target,
    }
}

fn pack_with(measures: Vec<Measure>) -> Pack {
    let mut pack = example();
    pack.measures = measures;
    pack
}

#[test]
#[trace("FR-075-AC-3")]
fn the_state_with_the_most_time_is_the_first_bottleneck_and_open_stays_run_to_the_log_end() {
    let report = report(&pack_with(vec![]), &log(), None, None).unwrap();
    let asked = &report.bottlenecks[0];
    assert_eq!(asked.state, "Asked");
    // A: 0..100 and 400..1000, B: 0..1000.
    assert_eq!((asked.stays, asked.open, asked.total), (3, 2, 1700));
    assert_eq!((asked.median, asked.longest), (600, 1000));
    assert_eq!(asked.longest_item, "B");
    let rework = &report.bottlenecks[1];
    assert_eq!(
        (rework.state.as_str(), rework.total, rework.open),
        ("Rework", 300, 0)
    );
    assert_eq!((report.readings, report.items), (5, 2));
}

#[test]
#[trace("FR-075-AC-2", "FR-075-AC-4")]
fn a_measure_is_in_range_out_of_range_or_incomplete_and_names_what_is_missing() {
    let mut unowned = measure("m-own", MeasureKind::DwellMax, "Rework", Some(600));
    unowned.owner = None;
    let pack = pack_with(vec![
        measure("m-max", MeasureKind::DwellMax, "Asked", Some(900)),
        measure("m-median", MeasureKind::DwellMedian, "Rework", Some(600)),
        measure(
            "m-rule",
            MeasureKind::ViolatingItems,
            "SealedBeforeSent",
            Some(0),
        ),
        measure("m-none", MeasureKind::DwellMax, "Held", Some(10)),
        measure("m-target", MeasureKind::DwellMax, "Rework", None),
        unowned,
    ]);
    let report = report(&pack, &log(), None, None).unwrap();
    let seen = |id: &str| {
        let reading = report.measures.iter().find(|m| m.measure.id == id).unwrap();
        (reading.value, reading.status, reading.missing.clone())
    };
    assert_eq!(seen("m-max"), (Some(1000), Status::OutOfRange, vec![]));
    assert_eq!(seen("m-median"), (Some(300), Status::InRange, vec![]));
    assert_eq!(seen("m-rule"), (Some(1), Status::OutOfRange, vec![]));
    assert_eq!(seen("m-none"), (None, Status::Incomplete, vec!["data"]));
    assert_eq!(
        seen("m-target"),
        (Some(300), Status::Incomplete, vec!["target"])
    );
    // A missing owner is named and does not hide the reading.
    assert_eq!(seen("m-own"), (Some(300), Status::InRange, vec!["owner"]));
    assert!(!report.clean());
    let lead = report.owners.iter().find(|o| o.owner == "lead").unwrap();
    assert_eq!(
        (lead.in_range, lead.out_of_range, lead.incomplete),
        (1, 2, 2)
    );
    let none = report
        .owners
        .iter()
        .find(|o| o.owner == "(no owner)")
        .unwrap();
    assert_eq!(none.in_range, 1);
}

#[test]
#[trace("FR-075-AC-5")]
fn the_improvement_run_compares_the_readings_since_a_time_with_those_before() {
    let pack = pack_with(vec![
        measure(
            "m-rule",
            MeasureKind::ViolatingItems,
            "SealedBeforeSent",
            Some(0),
        ),
        measure("m-rework", MeasureKind::DwellMax, "Rework", Some(600)),
    ]);
    let report = report(&pack, &log(), None, Some(300)).unwrap();
    assert_eq!(report.readings, 2);
    let improvement = report.improvement.unwrap();
    let rule = &improvement.measures[0];
    assert_eq!(
        (rule.before, rule.after, rule.better),
        (Some(1), Some(0), Some(true))
    );
    // A was in Rework from 100: 200 before the split, and 100 from the split to its next line.
    let rework = &improvement.measures[1];
    assert_eq!(
        (rework.before, rework.after, rework.better),
        (Some(200), Some(100), Some(true))
    );
}

#[test]
#[trace("FR-075-AC-1")]
fn a_window_without_a_reading_is_refused_and_from_leaves_out_earlier_ones() {
    let pack = pack_with(vec![]);
    let kept = report(&pack, &log(), Some(400), None).unwrap();
    assert_eq!(kept.readings, 2);
    let error = report(&pack, &log(), Some(2000), None).unwrap_err();
    assert_eq!(error.code, FlowCode::Log);
}

#[test]
#[trace("FR-075-AC-6")]
fn the_brief_leaves_out_what_is_in_range_and_all_but_the_three_slowest_states() {
    let mut fine = measure("m-fine", MeasureKind::DwellMax, "S1", Some(100));
    fine.owner = Some("calm".into());
    let pack = pack_with(vec![
        fine,
        measure("m-late", MeasureKind::DwellMax, "S4", Some(10)),
    ]);
    // Stays of A: S1 10, S2 20, S3 30 and S4 40, which no reading ends.
    let log = vec![
        reading(0, "A", Some("S1"), &[]),
        reading(10, "A", Some("S2"), &[]),
        reading(30, "A", Some("S3"), &[]),
        reading(60, "A", Some("S4"), &[]),
        reading(100, "A", Some("S4"), &[]),
    ];
    let report = report(&pack, &log, None, None).unwrap();
    let full = report.render_text(false);
    let brief = report.render_text(true);
    for text in ["m-fine", "calm:", "S1:", "m-late", "lead:", "S4:"] {
        assert!(full.contains(text), "{text} in {full}");
    }
    for text in ["m-fine", "calm:", "S1:"] {
        assert!(!brief.contains(text), "{text} in {brief}");
    }
    for text in ["m-late", "OUT OF RANGE", "lead:", "S4:", "S3:", "S2:"] {
        assert!(brief.contains(text), "{text} in {brief}");
    }
}

#[test]
#[trace("FR-075-AC-3")]
fn a_stay_that_began_before_the_window_counts_from_the_start_of_it() {
    let pack = pack_with(vec![measure(
        "m-asked",
        MeasureKind::DwellMax,
        "Asked",
        Some(900),
    )]);
    // B asked at 0 and has no line since: from 300 to the end of the log it has waited 700.
    let report = report(&pack, &log(), None, Some(300)).unwrap();
    assert_eq!(report.measures[0].value, Some(700));
    assert_eq!(report.readings, 2);
    // Before 300 B had waited 300, and A had asked for 100.
    let change = &report.improvement.unwrap().measures[0];
    assert_eq!(
        (change.before, change.after, change.better),
        (Some(300), Some(700), Some(false))
    );
    // The same from a start with no baseline.
    let report = crate::flow::report::report(&pack, &log(), Some(300), None).unwrap();
    assert_eq!(report.measures[0].value, Some(700));
}

#[test]
#[trace("FR-075-AC-1")]
fn the_log_is_read_back_by_time_and_an_unfinished_last_line_is_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("log.jsonl");
    let (_, late) = reading(500, "A", Some("Asked"), &[]);
    let (_, early) = reading(100, "A", Some("Rework"), &[]);
    let (_, other) = reading(300, "Z", Some("Asked"), &[]);
    let other = Observation {
        lifecycle: "another".into(),
        ..other
    };
    log::append(&path, &[late, early, other]).unwrap();
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str("{\"format\":");
    std::fs::write(&path, text).unwrap();
    let read = log::readings(&path, "example lifecycle").unwrap();
    assert_eq!(
        read.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
        [100, 500]
    );
    let missing = log::readings(&dir.path().join("none.jsonl"), "example lifecycle").unwrap_err();
    assert_eq!(missing.code, FlowCode::Log);
}

#[test]
#[trace("FR-075-AC-7")]
fn a_pack_measure_must_name_a_state_or_rule_the_pack_has() {
    let with = |measures: &str| {
        let dir = edited("pack.json", |text| {
            text.replace(
                "\"limits_file\"",
                "\"measures_file\": \"measures.json\",\n  \"limits_file\"",
            )
        });
        std::fs::write(dir.path().join("measures.json"), measures).unwrap();
        let loaded = Pack::load(dir.path());
        (dir, loaded)
    };
    let (_dir, loaded) = with(
        r#"{"format":"flow-measures/1","measures":[
            {"id":"m1","title":"t","kind":"dwell_max","state":"Waiting","target":60},
            {"id":"m2","title":"t","kind":"violating_items","rule":"SealedBeforeSent"}]}"#,
    );
    assert_eq!(loaded.unwrap().measures.len(), 2);
    for (measures, reason) in [
        (
            r#"{"format":"flow-measures/1","measures":[{"id":"m","title":"t","kind":"dwell_max","state":"Nope"}]}"#,
            "state Nope",
        ),
        (
            r#"{"format":"flow-measures/1","measures":[{"id":"m","title":"t","kind":"violating_items","rule":"Nope"}]}"#,
            "rule Nope",
        ),
        (
            r#"{"format":"flow-measures/1","measures":[{"id":"m","title":"t","kind":"dwell_max"}]}"#,
            "needs a state",
        ),
        (
            r#"{"format":"flow-measures/1","measures":[{"id":"m","title":"t","kind":"violating_items","rule":"SealedBeforeSent"},{"id":"m","title":"t","kind":"violating_items","rule":"SealedBeforeSent"}]}"#,
            "twice",
        ),
        (r#"{"format":"other/1","measures":[]}"#, "format"),
    ] {
        let (_dir, loaded) = with(measures);
        let error = loaded.unwrap_err();
        assert_eq!(error.code, FlowCode::Pack);
        assert!(error.message.contains(reason), "{error}");
    }
}
