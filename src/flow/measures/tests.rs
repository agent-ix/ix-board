// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::Path;

use ix_trace_rs::trace;

use super::*;
use crate::flow::pack::Pack;
use crate::flow::ticket_report::{Figure, TicketReport, Tokens};
use crate::plan::document::{Actuals, Estimate, Radius, Risk, Status};
use crate::project::samples::Visit;

fn lifecycle() -> Lifecycle {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change");
    Lifecycle::load(&Pack::load(&dir).expect("pack")).expect("lifecycle")
}

fn journey(item: &str, stays: &[(&str, i64, Option<i64>)]) -> Journey {
    Journey {
        item: item.to_owned(),
        visits: stays
            .iter()
            .map(|(stage, start, end)| Visit {
                stage: (*stage).to_owned(),
                start: *start,
                end: *end,
            })
            .collect(),
    }
}

fn recorded<T>(figure: Figure<T>) -> T {
    match figure {
        Figure::Recorded { value } => value,
        Figure::NotRecorded { reason } => panic!("not recorded: {reason}"),
    }
}

fn reason<T>(figure: &Figure<T>) -> &str {
    match figure {
        Figure::NotRecorded { reason } => reason,
        Figure::Recorded { .. } => panic!("recorded"),
    }
}

#[test]
#[trace("FR-086-AC-1")]
fn a_wait_state_is_waiting_and_a_plain_state_is_working() {
    let lifecycle = lifecycle();
    assert_eq!(classify(Some(&lifecycle), "Making").0, Kind::Working);
    assert_eq!(classify(Some(&lifecycle), "Asked").0, Kind::Waiting);
    assert_eq!(classify(Some(&lifecycle), "Listed").0, Kind::Waiting);
    assert_eq!(classify(Some(&lifecycle), "Paused").0, Kind::Waiting);
    let (kind, why) = classify(Some(&lifecycle), "Done");
    assert_eq!(kind, Kind::NotRecorded);
    assert!(why.unwrap().contains("final"));
    let (kind, why) = classify(Some(&lifecycle), "Mystery");
    assert_eq!(kind, Kind::NotRecorded);
    assert!(why.unwrap().contains("not a state"));
    let (kind, why) = classify(None, "Making");
    assert_eq!(kind, Kind::NotRecorded);
    assert!(why.unwrap().contains("no change pack"));
}

#[test]
#[trace("FR-086-AC-2")]
fn finished_stays_split_and_the_open_stay_counts_in_neither() {
    let lifecycle = lifecycle();
    let journeys = [journey(
        "r#1",
        &[
            ("Making", 100, Some(400)),
            ("Asked", 400, Some(700)),
            ("Making", 700, Some(800)),
            ("Mystery", 800, Some(830)),
            ("Checking", 830, None),
        ],
    )];
    let found = segments(&journeys, Some(&lifecycle), 2000);
    assert_eq!(found.len(), 5);
    assert_eq!(found[4].end_ms, None);
    assert_eq!(found[4].seconds, 1170);
    let split = recorded(work_wait(&found));
    assert_eq!(split.working_seconds, 400);
    assert_eq!(split.waiting_seconds, 300);
    assert_eq!(split.not_recorded_seconds, 30);
    let making = split.stages.iter().find(|s| s.stage == "Making").unwrap();
    assert_eq!(making.seconds, 400);
}

#[test]
#[trace("FR-086-AC-2")]
fn a_ticket_with_no_ended_stay_is_not_recorded() {
    let journeys = [journey("r#1", &[("Making", 100, None)])];
    let found = segments(&journeys, Some(&lifecycle()), 200);
    assert!(reason(&work_wait(&found)).contains("no stage has ended"));
}

#[test]
#[trace("FR-086-AC-3")]
fn a_batch_runs_from_the_first_working_stage_to_the_last_final_state() {
    let lifecycle = lifecycle();
    let first = journey(
        "A-1",
        &[
            ("Listed", 0, Some(50)),
            ("Making", 100, Some(300)),
            ("Done", 300, None),
        ],
    );
    let second = journey("A-2", &[("Making", 200, Some(900)), ("Done", 900, None)]);
    let spans = [
        ("A-1", Some(span(&[first], Some(&lifecycle)))),
        ("A-2", Some(span(&[second], Some(&lifecycle)))),
    ];
    let time = recorded(batch_time(&spans));
    assert_eq!(
        (time.start_ms, time.end_ms, time.seconds),
        (100_000, 900_000, 800)
    );
}

#[test]
#[trace("FR-086-AC-3")]
fn a_batch_with_a_member_not_ended_or_unrecorded_is_not_recorded() {
    let lifecycle = lifecycle();
    let ended = journey("A-1", &[("Making", 100, Some(300)), ("Done", 300, None)]);
    let running = journey("A-2", &[("Making", 200, None)]);
    let spans = [
        (
            "A-1",
            Some(span(std::slice::from_ref(&ended), Some(&lifecycle))),
        ),
        ("A-2", Some(span(&[running], Some(&lifecycle)))),
    ];
    assert!(reason(&batch_time(&spans)).contains("A-2 has not ended"));
    let spans = [
        ("A-1", Some(span(&[ended], Some(&lifecycle)))),
        ("A-3", None),
    ];
    assert!(reason(&batch_time(&spans)).contains("A-3 has no recorded stages"));
    assert!(reason(&batch_time(&[("A-4", Some(Span::default()))])).contains("no member"));
}

fn change(ticket: &str, risk: Option<&str>, files: &[&str], actual_files: &[&str]) -> Change {
    Change {
        ticket: ticket.to_owned(),
        repository: "o/r".to_owned(),
        radius: Some(Radius {
            files: files.iter().map(|f| (*f).to_owned()).collect(),
            risk: risk.map(|level| Risk {
                level: level.to_owned(),
                reason: "why".to_owned(),
            }),
            expected_builds: Some(2),
            estimate: Some(Estimate {
                time_likely_s: Some(600),
                time_high_s: Some(900),
                tokens_likely: Some(1000),
                tokens_high: None,
            }),
            actuals: Some(Actuals {
                time_s: None,
                tokens: None,
                files: actual_files.iter().map(|f| (*f).to_owned()).collect(),
            }),
            ..Radius::default()
        }),
        status: Status {
            lifecycle: "L".to_owned(),
            state: "Done".to_owned(),
            since_ms: 0,
            lane: None,
            wait: None,
            ended: true,
        },
    }
}

fn missing<T>() -> Figure<T> {
    Figure::missing("none")
}

/// A request id no other call returns, so tickets built apart share no request.
fn unique_request() -> String {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    format!(
        "s/{}",
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    )
}

fn report(builds: Option<usize>) -> TicketReport {
    TicketReport {
        ticket: "T".to_owned(),
        stages: missing(),
        work_wait: missing(),
        segments: missing(),
        builds: builds.map_or_else(missing::<Builds>, |count| Figure::Recorded {
            value: Builds {
                count,
                requests: (0..count).map(|_| unique_request()).collect(),
                ..Builds::default()
            },
        }),
        reviews: missing(),
        tokens: Tokens {
            durable: missing(),
            live: missing(),
            note: String::new(),
        },
    }
}

fn span_of(start: i64, end: i64) -> Span {
    Span {
        work_start: Some(start),
        ended_at: Some(end),
    }
}

#[test]
#[trace("FR-086-AC-5")]
fn a_finished_ticket_sets_planned_and_actual_files_and_risk_side_by_side() {
    let change = change("A-1", Some("high"), &["a.rs", "b.rs"], &["b.rs", "c.rs"]);
    let line = ticket_line(
        &change,
        &report(Some(3)),
        Some(span_of(0, 500)),
        Figure::missing("x"),
    );
    assert_eq!(recorded(line.risk.clone()), "high");
    let files = &line.comparison.files;
    assert_eq!(recorded(files.planned.clone()), ["a.rs", "b.rs"]);
    assert_eq!(recorded(files.actual.clone()), ["b.rs", "c.rs"]);
    assert_eq!(files.unplanned, ["c.rs"]);
    assert_eq!(files.not_touched, ["a.rs"]);
    assert_eq!(recorded(line.comparison.time_seconds.planned.clone()), 600);
    assert_eq!(recorded(line.comparison.time_seconds.actual.clone()), 500);
    assert_eq!(recorded(line.comparison.builds.planned.clone()), 2);
    assert_eq!(recorded(line.comparison.builds.actual.clone()), 3);
}

#[test]
#[trace("FR-087-AC-7")]
fn a_ticket_has_ended_when_its_stays_reach_a_final_state_whatever_the_plan_says() {
    let mut planned = change("A-1", Some("high"), &[], &[]);
    planned.status.ended = false;
    let ended = ticket_line(
        &planned,
        &report(None),
        Some(span_of(0, 500)),
        Figure::missing("x"),
    );
    assert!(ended.ended);
    let working = Span {
        work_start: Some(0),
        ended_at: None,
    };
    for span in [Some(working), None] {
        let line = ticket_line(&planned, &report(None), span, Figure::missing("x"));
        assert!(!line.ended);
    }
}

#[test]
#[trace("FR-086-AC-5")]
fn files_never_recorded_and_missing_sources_are_not_recorded_never_zero() {
    let change = change("A-1", None, &["a.rs"], &[]);
    let line = ticket_line(&change, &report(None), None, Figure::missing("x"));
    assert!(reason(&line.comparison.files.actual).contains("--actual-file"));
    assert!(reason(&line.risk).contains("no risk level"));
    assert!(reason(&line.comparison.time_seconds.actual).contains("A-1"));
    assert!(reason(&line.comparison.tokens.actual_durable).contains("none"));
    assert!(reason(&line.comparison.quality).contains("defects"));
    assert!(line.comparison.files.unplanned.is_empty());
}

#[test]
#[trace("FR-086-AC-4")]
fn sums_need_every_ticket_and_name_the_ones_that_lack_a_figure() {
    let whole = ticket_line(
        &change("A-1", Some("low"), &["a"], &["a"]),
        &report(Some(1)),
        Some(span_of(0, 100)),
        Figure::missing("x"),
    );
    let other = ticket_line(
        &change("A-2", Some("low"), &["b"], &["b"]),
        &report(Some(2)),
        Some(span_of(0, 50)),
        Figure::missing("x"),
    );
    let lacking = ticket_line(
        &change("A-3", Some("high"), &["c"], &["c"]),
        &report(None),
        None,
        Figure::missing("x"),
    );
    let both = aggregate(&[&whole, &other]);
    assert_eq!(recorded(both.builds.actual), 3);
    assert_eq!(recorded(both.time_seconds.planned), 1200);
    assert_eq!(recorded(both.time_seconds.actual), 150);
    assert_eq!(recorded(both.files.planned), ["a", "b"]);
    let all = aggregate(&[&whole, &other, &lacking]);
    assert!(reason(&all.builds.actual).contains("A-3"));
    assert!(reason(&all.time_seconds.actual).contains("A-3"));
    let (groups, none) = by_risk(&[whole, other, lacking]);
    assert!(none.is_empty());
    assert_eq!(
        groups.iter().map(|g| g.level.as_str()).collect::<Vec<_>>(),
        ["high", "low"]
    );
    assert_eq!(groups[1].tickets, ["A-1", "A-2"]);
    assert_eq!(recorded(groups[1].comparison.builds.actual.clone()), 3);
    assert!(reason(&groups[0].comparison.builds.actual).contains("A-3"));
}

#[test]
#[trace("FR-086-AC-6")]
fn json_carries_the_documented_fields() {
    let lifecycle = lifecycle();
    let journeys = [journey(
        "r#1",
        &[("Making", 100, Some(400)), ("Done", 400, None)],
    )];
    let found = segments(&journeys, Some(&lifecycle), 500);
    let json = serde_json::to_value(&found[0]).unwrap();
    for key in ["item", "state", "kind", "start_ms", "end_ms", "seconds"] {
        assert!(json.get(key).is_some(), "segment lacks {key}");
    }
    assert_eq!(json["kind"], "working");
    assert!(
        serde_json::to_value(&found[1])
            .unwrap()
            .get("end_ms")
            .is_none()
    );
    let line = ticket_line(
        &change("A-1", Some("low"), &["a"], &["a"]),
        &report(Some(1)),
        Some(span_of(0, 100)),
        work_wait(&found),
    );
    let json = serde_json::to_value(&line).unwrap();
    for key in [
        "ticket",
        "repository",
        "risk",
        "work_wait",
        "time_seconds",
        "planned_time_high_seconds",
        "builds",
        "tokens",
        "files",
        "reviews",
        "quality",
    ] {
        assert!(json.get(key).is_some(), "ticket lacks {key}");
    }
    assert_eq!(json["builds"]["planned"]["status"], "recorded");
    assert_eq!(json["quality"]["status"], "not_recorded");
    assert_eq!(json["work_wait"]["value"]["working_seconds"], 300);
}
