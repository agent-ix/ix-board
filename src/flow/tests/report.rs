// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow report` (FR-077) on a log whose readings have known times.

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
#[trace("FR-077-AC-3")]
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
#[trace("FR-077-AC-2", "FR-077-AC-4")]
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
    // A missing owner is named, the reading is shown, and the measure is not complete.
    assert_eq!(
        seen("m-own"),
        (Some(300), Status::Incomplete, vec!["owner"])
    );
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
    assert_eq!((none.in_range, none.incomplete), (0, 1));
}

#[test]
#[trace("FR-077-AC-5")]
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
    // A broke the rule at 100 and has no later line: it still breaks it, so nothing improved.
    assert_eq!(
        (rule.before, rule.after, rule.better),
        (Some(1), Some(1), Some(false))
    );
    // A was in Rework from 100 to 400: 200 before the split, and its whole 300 since.
    let rework = &improvement.measures[1];
    assert_eq!(
        (rework.before, rework.after, rework.better),
        (Some(200), Some(300), Some(false))
    );
}

#[test]
#[trace("FR-077-AC-1")]
fn a_window_without_a_reading_is_refused_and_from_leaves_out_earlier_ones() {
    let pack = pack_with(vec![]);
    let kept = report(&pack, &log(), Some(400), None).unwrap();
    assert_eq!(kept.readings, 2);
    let error = report(&pack, &log(), Some(2000), None).unwrap_err();
    assert_eq!(error.code, FlowCode::Log);
}

#[test]
#[trace("FR-077-AC-6")]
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
#[trace("FR-077-AC-3")]
fn a_stay_that_began_before_the_window_counts_from_the_start_of_it() {
    let pack = pack_with(vec![measure(
        "m-asked",
        MeasureKind::DwellMax,
        "Asked",
        Some(900),
    )]);
    // B asked at 0 and has no line since: its stay is its real length, not the length of the window.
    let report = report(&pack, &log(), None, Some(300)).unwrap();
    assert_eq!(report.measures[0].value, Some(1000));
    assert_eq!(report.readings, 2);
    // Before 300 B had waited 300, and A had asked for 100: the later window is not better.
    let change = &report.improvement.unwrap().measures[0];
    assert_eq!(
        (change.before, change.after, change.better),
        (Some(300), Some(1000), Some(false))
    );
    // The same from a start with no baseline.
    let report = crate::flow::report::report(&pack, &log(), Some(300), None).unwrap();
    assert_eq!(report.measures[0].value, Some(1000));
}

#[test]
#[trace("FR-077-AC-1")]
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
#[trace("FR-077-AC-7")]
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

#[test]
#[trace("FR-077-AC-3")]
fn the_states_no_move_leaves_are_not_bottlenecks() {
    let mut pack = pack_with(vec![]);
    pack.final_states = ["Closed".to_owned()].into();
    // C closed at 50 and stays closed to the end of the log: the longest stay of all.
    let log = vec![
        reading(0, "C", Some("Asked"), &[]),
        reading(50, "C", Some("Closed"), &[]),
        reading(0, "B", Some("Asked"), &[]),
        reading(1000, "B", Some("Rework"), &[]),
    ];
    let report = report(&pack, &log, None, None).unwrap();
    let states = report.bottlenecks.iter().map(|b| b.state.as_str());
    assert_eq!(states.collect::<Vec<_>>(), ["Asked", "Rework"]);
    assert!(report.render_text(true).contains("Asked:"));
    assert!(!report.render_text(true).contains("Closed:"));
}

#[test]
#[trace("FR-077-AC-5")]
fn a_change_that_never_moves_does_not_make_the_improvement_run_better() {
    let pack = pack_with(vec![
        measure(
            "m-rule",
            MeasureKind::ViolatingItems,
            "SealedBeforeSent",
            Some(0),
        ),
        measure("m-wait", MeasureKind::DwellMax, "Asked", Some(900)),
    ]);
    // A breaks the rule from day 1 and is asking from 0, with no line since.
    let log = vec![
        reading(0, "A", Some("Asked"), &["SealedBeforeSent"]),
        reading(2000, "Z", Some("Asked"), &[]),
    ];
    let report = report(&pack, &log, None, Some(1000)).unwrap();
    let measures = report.improvement.unwrap().measures;
    assert_eq!(
        (measures[0].before, measures[0].after, measures[0].better),
        (Some(1), Some(1), Some(false))
    );
    // 1000 s before the split, 2000 s since: it lasted longer, it did not shrink.
    assert_eq!(
        (measures[1].before, measures[1].after, measures[1].better),
        (Some(1000), Some(2000), Some(false))
    );
}

#[test]
#[trace("FR-077-AC-4", "FR-077-AC-6")]
fn a_measure_without_an_owner_or_source_is_incomplete_shown_in_the_brief_and_not_clean() {
    let mut unowned = measure("m-own", MeasureKind::DwellMax, "Rework", Some(600));
    unowned.owner = None;
    let mut unsourced = measure("m-src", MeasureKind::DwellMax, "Rework", Some(600));
    unsourced.source = None;
    let report = report(&pack_with(vec![unowned, unsourced]), &log(), None, None).unwrap();
    assert!(
        report
            .measures
            .iter()
            .all(|m| m.status == Status::Incomplete)
    );
    assert!(!report.clean());
    let brief = report.render_text(true);
    assert!(
        brief.contains("m-own") && brief.contains("m-src"),
        "{brief}"
    );
    assert!(brief.contains("missing: owner"), "{brief}");
    assert!(!brief.contains("every measure is in range"), "{brief}");
}

#[test]
#[trace("FR-077-AC-5")]
fn a_rule_a_finished_change_broke_before_the_split_does_not_count_after_it() {
    let mut pack = pack_with(vec![measure(
        "m-rule",
        MeasureKind::ViolatingItems,
        "SealedBeforeSent",
        Some(0),
    )]);
    pack.final_states = ["Closed".to_owned()].into();
    // C broke the rule and closed at 200; its closing line still lists the finding. D breaks the
    // rule and has no later line.
    let log = vec![
        reading(100, "C", Some("Asked"), &["SealedBeforeSent"]),
        reading(200, "C", Some("Closed"), &["SealedBeforeSent"]),
        reading(250, "D", Some("Asked"), &["SealedBeforeSent"]),
        reading(500, "Z", Some("Asked"), &[]),
    ];
    let report = report(&pack, &log, None, Some(300)).unwrap();
    // After the split only D, which still stands, counts: C is finished.
    assert_eq!(report.measures[0].value, Some(1));
    let change = &report.improvement.unwrap().measures[0];
    assert_eq!((change.before, change.after), (Some(2), Some(1)));
    assert_eq!(change.better, Some(true));
}
