// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use serde_json::{Value as Json, json};

use super::*;
use crate::factory::event::{
    Event, NewEvent, Payload, PullMerged, PullOpened, ReviewRecorded, ReviewVerdict,
};
use crate::factory::model::{
    CommitId, PullRequestRef, Repository, ReviewMethod, Subject, Timestamp,
};
use crate::flow::measures::{Ended, ReviewSum};
use crate::flow::{BUILD_RECORDS, OBSERVATION_LOG, REVIEW_RECORDS, TOKEN_RECORDS};
use crate::plan::document::{
    Actuals, Batch, Change, Estimate, Event as PlanEvent, Plan, Radius, Status as PlanStatus,
};

const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;
const WEEK: i64 = 7 * DAY;
/// 2026-12-01T00:00:00Z.
const START: i64 = 1_796_083_200;

fn declared() -> Json {
    let metric = |reading: &str| json!({"id": format!("KPI-{reading}"), "title": reading, "reading": reading, "tolerance": 0.25});
    json!({
        "format": "flow-general-metrics/1",
        "landed_state": "Done",
        "window_seconds": WEEK,
        "hold_seconds": 4 * WEEK,
        "minimum": 2,
        "metrics": [
            {"id": "KPI-landed_tickets", "title": "landed", "reading": "landed_tickets", "tolerance": 0.25, "ratchet": false},
            metric("merge_time"), metric("waiting_time"), metric("batch_time"), metric("builds"),
            metric("tokens"), metric("review_rounds"), metric("files_off_plan"), metric("time_off_plan"),
            {"id": "KPI-unreviewed_merges", "title": "unreviewed", "reading": "unreviewed_merges", "tolerance": 0.0}
        ]
    })
}

/// The example change pack with `metrics` as its metrics.json.
fn pack(dir: &Path, metrics: &Json) -> PathBuf {
    let from = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change");
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            std::fs::copy(entry.path(), dir.join(entry.file_name())).unwrap();
        }
    }
    std::fs::write(dir.join("metrics.json"), metrics.to_string()).unwrap();
    dir.to_owned()
}

fn declaration(metrics: &Json) -> Result<Declaration, FlowError> {
    let dir = tempfile::tempdir().unwrap();
    Declaration::load(&pack(dir.path(), metrics))
}

#[test]
#[trace("FR-095-AC-1")]
fn the_change_pack_declares_every_value_and_a_bad_one_is_refused() {
    let read = declaration(&declared()).unwrap();
    assert_eq!(read.landed_state, "Done");
    assert_eq!((read.window_seconds, read.hold_seconds), (WEEK, 4 * WEEK));
    assert_eq!((read.minimum, read.metrics.len()), (2, 10));
    assert!(!read.metrics[0].ratchet && read.metrics[1].ratchet);

    let refused = |path: &str, value: Json, wanted: &str| {
        let mut changed = declared();
        match path.rsplit_once('/') {
            Some((parent, key)) => changed.pointer_mut(parent).unwrap()[key] = value,
            None => unreachable!(),
        }
        let error = declaration(&changed).unwrap_err();
        assert_eq!(error.code, FlowCode::Pack);
        assert!(error.message.contains(wanted), "{path}: {error}");
    };
    refused("/format", json!("other/1"), "format");
    refused("/landed_state", json!("Making"), "landed_state");
    refused("/landed_state", json!("Nowhere"), "landed_state");
    refused("/window_seconds", json!(0), "window_seconds");
    refused("/hold_seconds", json!(WEEK + 1), "hold_seconds");
    refused("/hold_seconds", json!(0), "hold_seconds");
    refused("/minimum", json!(0), "minimum");
    refused("/metrics", json!([]), "no metric");
    refused("/extra", json!(1), "extra");
    refused("/metrics/1/reading", json!("agents"), "agents");
    refused("/metrics/1/reading", json!("builds"), "repeats");
    refused("/metrics/1/tolerance", json!(-0.1), "tolerance");
    refused("/metrics/1/title", json!(" "), "title");

    let dir = tempfile::tempdir().unwrap();
    pack(dir.path(), &declared());
    std::fs::remove_file(dir.path().join("metrics.json")).unwrap();
    assert!(
        Declaration::load(dir.path())
            .unwrap_err()
            .message
            .contains("metrics.json")
    );
}

/// A ticket that began at `begun`, waited `waited` seconds and entered `state` at `ended`.
struct Work {
    ticket: &'static str,
    state: &'static str,
    ended: i64,
    waited: i64,
    builds: u64,
    planned_files: usize,
    actual_files: usize,
}

const fn work(ticket: &'static str, state: &'static str, ended: i64) -> Work {
    Work {
        ticket,
        state,
        ended,
        waited: HOUR,
        builds: 4,
        planned_files: 4,
        actual_files: 5,
    }
}

fn names(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("f{n}")).collect()
}

/// One batch per ticket, each working for ten hours and waiting beside it.
fn plan(all: &[Work]) -> Plan {
    let status = |state: &str| PlanStatus {
        lifecycle: "EXAMPLE-JOB".to_owned(),
        state: state.to_owned(),
        since_ms: 0,
        lane: None,
        wait: None,
        ended: true,
    };
    let mut plan = Plan::default();
    for item in all {
        let mut moved = |at: i64, to: &str| {
            plan.history.push(PlanEvent {
                at_ms: at * 1000,
                item: item.ticket.to_owned(),
                to: Some(to.to_owned()),
                ..PlanEvent::default()
            });
        };
        let begun = item.ended - 10 * HOUR - item.waited;
        moved(begun, "Making");
        moved(begun + 5 * HOUR, "Paused");
        moved(begun + 5 * HOUR + item.waited, "Checking");
        moved(item.ended, item.state);
        plan.changes.push(Change {
            ticket: item.ticket.to_owned(),
            repository: "o/r".to_owned(),
            radius: Some(Radius {
                files: names(item.planned_files),
                estimate: Some(Estimate {
                    time_likely_s: Some(5 * HOUR as u64),
                    ..Estimate::default()
                }),
                actuals: Some(Actuals {
                    files: names(item.actual_files),
                    ..Actuals::default()
                }),
                ..Radius::default()
            }),
            status: status(item.state),
        });
        plan.batches.push(Batch {
            name: format!("B-{}", item.ticket),
            repository: "o/r".to_owned(),
            other_repositories: Vec::new(),
            members: vec![item.ticket.to_owned()],
            facts: Default::default(),
            heads: Default::default(),
            waits_on: Vec::new(),
            builds: Vec::new(),
            dispatch: None,
            planning: Default::default(),
            verification: None,
            status: status(item.state),
        });
    }
    plan.history.sort_by_key(|event| event.at_ms);
    plan
}

type Ends = BTreeMap<String, Ended>;

fn report(plan: &Plan, all: &[Work]) -> (batch_report::Report, Ends) {
    let sources = SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change"),
        ),
        builds: Vec::new(),
        tokens: Vec::new(),
        live_since: None,
        reviews: false,
    };
    let (mut report, ends) = batch_report::report_and_ends(
        &BatchReportArgs {
            program: "p".to_owned(),
            batches: Vec::new(),
            sources,
        },
        plan,
        &[],
    )
    .unwrap();
    for (batch, item) in report.batches.iter_mut().zip(all) {
        let line = &mut batch.tickets[0].comparison;
        line.builds.actual = Figure::Recorded { value: item.builds };
        line.tokens.actual_durable = Figure::Recorded {
            value: item.builds * 1000,
        };
        line.reviews = Figure::Recorded {
            value: ReviewSum {
                rounds: item.builds / 2,
                ..ReviewSum::default()
            },
        };
    }
    (report, ends)
}

fn pull(number: u64) -> PullRequestRef {
    PullRequestRef {
        repository: Repository::new("o/r").unwrap(),
        number,
    }
}

fn logged(id: &str, at: i64, number: u64, payload: Payload) -> Event {
    let time = Timestamp::from_millis(at * 1000).unwrap();
    Event {
        fact: NewEvent::exact(id, time, Subject::PullRequest(pull(number)), payload).unwrap(),
        observed_time: time,
    }
}

fn head() -> CommitId {
    CommitId::new("a".repeat(40)).unwrap()
}

/// A pull request opened at `opened`, merged at `merged` and, when `reviewed`, reviewed between.
fn pull_events(number: u64, opened: i64, merged: i64, reviewed: bool) -> Vec<Event> {
    let mut events = vec![
        logged(
            &format!("o{number}"),
            opened,
            number,
            Payload::RepoPullOpened(PullOpened {
                ticket: None,
                head: head(),
                draft: false,
            }),
        ),
        logged(
            &format!("m{number}"),
            merged,
            number,
            Payload::RepoPullMerged(PullMerged {
                merge_commit: head(),
                head: head(),
            }),
        ),
    ];
    if reviewed {
        events.push(logged(
            &format!("r{number}"),
            opened + 60,
            number,
            Payload::ReviewRecorded(ReviewRecorded {
                pull_request: pull(number),
                head: head(),
                method: ReviewMethod::new("code-review").unwrap(),
                verdict: ReviewVerdict::Clean,
                findings: 0,
            }),
        ));
    }
    events
}

fn figure(reading: &Reading, kind: ReadingKind) -> Result<(f64, u64), String> {
    let line = reading.metrics.iter().find(|m| m.reading == kind).unwrap();
    match &line.figure {
        Figure::Recorded { value } => Ok((value.value, value.samples)),
        Figure::NotRecorded { reason } => Err(reason.clone()),
    }
}

/// Two tickets landed in the week that ends at START, one landed before it, one after it, and one
/// was dropped in it.
fn week() -> Vec<Work> {
    vec![
        Work {
            waited: 3 * HOUR,
            builds: 8,
            actual_files: 2,
            ..work("T-1", "Done", START - DAY)
        },
        work("T-2", "Done", START),
        Work {
            builds: 90,
            waited: 50 * HOUR,
            ..work("T-3", "Done", START - WEEK)
        },
        Work {
            builds: 90,
            ..work("T-4", "Done", START + 1)
        },
        Work {
            builds: 90,
            ..work("T-5", "Dropped", START - DAY)
        },
    ]
}

fn week_events() -> Vec<Event> {
    [
        pull_events(1, START - 9 * DAY, START - 8 * DAY, true),
        pull_events(2, START - 3 * HOUR, START - HOUR, true),
        pull_events(3, START - 5 * HOUR, START - HOUR, false),
        pull_events(4, START - 5 * HOUR, START + HOUR, false),
    ]
    .concat()
}

#[test]
#[trace("FR-095-AC-2")]
fn a_reading_covers_the_work_of_its_window_only() {
    let all = week();
    let plan = plan(&all);
    let (report, ends) = report(&plan, &all);
    let events = week_events();
    let facts = Facts::new(&plan, &report, &ends, &events);
    let reading = compute("p", &declaration(&declared()).unwrap(), &facts, &[], START);

    use ReadingKind as K;
    assert_eq!(figure(&reading, K::LandedTickets), Ok((2.0, 2)));
    assert_eq!(figure(&reading, K::MergeTime), Ok((3.0 * 3600.0, 2)));
    assert_eq!(figure(&reading, K::WaitingTime), Ok((2.0 * 3600.0, 2)));
    assert_eq!(figure(&reading, K::Builds), Ok((6.0, 2)));
    assert_eq!(figure(&reading, K::Tokens), Ok((6000.0, 2)));
    assert_eq!(figure(&reading, K::ReviewRounds), Ok((3.0, 2)));
    // 2 files of 4 is half off the plan and 5 of 4 a quarter.
    assert_eq!(figure(&reading, K::FilesOffPlan), Ok((0.375, 2)));
    // 13 and 11 hours against an estimate of 5.
    let (off, _) = figure(&reading, K::TimeOffPlan).unwrap();
    assert!((off - 1.4).abs() < 1e-9, "{off}");
    assert_eq!(figure(&reading, K::UnreviewedMerges), Ok((1.0, 2)));
    // The dropped ticket's batch ended in the window too.
    assert_eq!(figure(&reading, K::BatchTime), Ok((11.0 * 3600.0, 3)));
}

#[test]
#[trace("FR-095-AC-3")]
fn a_figure_that_rests_on_too_little_is_not_recorded_and_sets_nothing() {
    use ReadingKind as K;
    let all = week();
    let plan = plan(&all);
    let (mut report, ends) = report(&plan, &all);
    let read = |report: &batch_report::Report, events: &[Event], metrics: &Json| {
        let facts = Facts::new(&plan, report, &ends, events);
        compute("p", &declaration(metrics).unwrap(), &facts, &[], START)
    };
    let mut strict = declared();
    strict["minimum"] = json!(3);
    let reading = read(&report, &week_events(), &strict);
    let reason = figure(&reading, K::Builds).unwrap_err();
    assert!(
        reason.contains("2 landed tickets") && reason.contains('3'),
        "{reason}"
    );
    let builds = reading
        .metrics
        .iter()
        .find(|m| m.reading == K::Builds)
        .unwrap();
    assert_eq!(builds.status, Status::NotRecorded);
    assert_eq!((&builds.baseline, &builds.limit), (&None, &None));

    // The log starts inside the window: a count over it would be short.
    let late = pull_events(2, START - 3 * HOUR, START - HOUR, true);
    let reading = read(&report, &late, &declared());
    assert!(
        figure(&reading, K::UnreviewedMerges)
            .unwrap_err()
            .contains("records start")
    );
    let reading = read(
        &report,
        &pull_events(1, START - 9 * DAY, START - HOUR, false),
        &declared(),
    );
    assert!(
        figure(&reading, K::UnreviewedMerges)
            .unwrap_err()
            .contains("no review record")
    );

    // A source only partly read leaves out the figures that rest on it, and no other.
    let gaps = |source: &str| {
        let mut held = report.clone();
        held.unavailable = vec![Unavailable {
            source: source.to_owned(),
            reason: "titan: no route".to_owned(),
        }];
        let reading = read(&held, &week_events(), &declared());
        assert!(!reading.clean());
        reading
            .metrics
            .iter()
            .filter(|line| line.status == Status::NotRecorded)
            .map(|line| line.reading)
            .collect::<Vec<_>>()
    };
    assert_eq!(gaps(BUILD_RECORDS), [K::Builds]);
    assert_eq!(gaps(TOKEN_RECORDS), [K::Tokens]);
    assert_eq!(gaps(REVIEW_RECORDS), [K::ReviewRounds]);
    assert_eq!(gaps(OBSERVATION_LOG).len(), 8);
    report.unavailable.clear();
    assert!(read(&report, &week_events(), &declared()).clean());
}

/// Readings of one metric from its figures: `(day, figure)`, each judged by those before it.
fn readings(
    kind: ReadingKind,
    ratchet: bool,
    tolerance: f64,
    figures: &[(i64, Option<f64>)],
) -> Vec<Reading> {
    let mut metrics = declared();
    metrics["metrics"] = json!([{"id": "KPI-X", "title": "x", "reading": kind, "tolerance": tolerance, "ratchet": ratchet}]);
    let declared = declaration(&metrics).unwrap();
    let mut store: Vec<Reading> = Vec::new();
    for (day, value) in figures {
        let at = START + day * DAY;
        let figure = value.map_or_else(
            || Figure::missing("none"),
            |value| Figure::Recorded {
                value: Value { value, samples: 9 },
            },
        );
        let earlier: Vec<(i64, &Reading)> = store
            .iter()
            .map(|reading| (reading.at_seconds().unwrap(), reading))
            .collect();
        let past: Vec<Past<'_>> = earlier
            .iter()
            .map(|(at, reading)| Past {
                at: *at,
                line: &reading.metrics[0],
            })
            .collect();
        let line = judge(&declared, &declared.metrics[0], figure, &past, at);
        store.push(Reading {
            format: FORMAT.to_owned(),
            program: "p".to_owned(),
            at: time_text(at),
            landed_state: declared.landed_state.clone(),
            window_seconds: declared.window_seconds,
            metrics: vec![line],
            unavailable: Vec::new(),
        });
    }
    store
}

fn limits(readings: &[Reading]) -> Vec<Option<f64>> {
    readings
        .iter()
        .map(|reading| reading.metrics[0].limit.as_ref().map(|limit| limit.value))
        .collect()
}

#[test]
#[trace("FR-095-AC-4")]
fn the_first_recorded_figure_is_the_baseline_and_stays_it() {
    let store = readings(
        ReadingKind::Builds,
        true,
        0.0,
        &[
            (0, None),
            (1, Some(10.0)),
            (8, Some(6.0)),
            (15, Some(5.0)),
            (22, Some(6.0)),
            (29, Some(4.0)),
        ],
    );
    assert_eq!(store[0].metrics[0].baseline, None);
    for reading in &store[1..] {
        assert_eq!(
            reading.metrics[0].baseline,
            Some(Mark {
                value: 10.0,
                at: time_text(START + DAY)
            })
        );
    }
    assert_eq!(store[1].metrics[0].change, Some(0.0));
    let last = &store[5].metrics[0];
    assert_eq!(last.change, Some(-6.0));
    assert_eq!(last.limit.as_ref().unwrap().value, 6.0);
}

#[test]
#[trace("FR-095-AC-5")]
fn a_limit_moves_to_the_worst_of_the_hold_time_and_only_when_better() {
    let weekly = |values: &[f64]| -> Vec<(i64, Option<f64>)> {
        (0..)
            .zip(values)
            .map(|(week, value)| (week * 7, Some(*value)))
            .collect()
    };
    // Four windows are needed: the first week's 10 leaves the hold time at the fifth reading.
    let lower = readings(
        ReadingKind::Builds,
        true,
        0.0,
        &weekly(&[10.0, 4.0, 6.0, 5.0, 4.0, 4.0, 4.0, 9.0, 9.0, 9.0, 9.0]),
    );
    assert_eq!(
        limits(&lower).into_iter().flatten().collect::<Vec<_>>(),
        [10.0, 10.0, 10.0, 10.0, 6.0, 6.0, 5.0, 5.0, 5.0, 5.0, 5.0]
    );
    assert_eq!(
        lower[4].metrics[0].limit.as_ref().unwrap().at,
        time_text(START + 14 * DAY)
    );

    let higher = readings(
        ReadingKind::LandedTickets,
        true,
        0.0,
        &weekly(&[10.0, 20.0, 15.0, 30.0, 25.0, 1.0]),
    );
    assert_eq!(limits(&higher).last().unwrap(), &Some(15.0));

    // The third window has no recorded figure, so the level was not held.
    let mut gap = weekly(&[10.0, 4.0, 4.0, 4.0, 4.0]);
    gap[3].1 = None;
    assert_eq!(
        limits(&readings(ReadingKind::Builds, true, 0.0, &gap)),
        [Some(10.0); 5]
    );

    let still = readings(
        ReadingKind::Builds,
        false,
        0.0,
        &weekly(&[10.0, 4.0, 4.0, 4.0, 4.0, 4.0]),
    );
    assert_eq!(limits(&still), [Some(10.0); 6]);
}

#[test]
#[trace("FR-095-AC-6")]
fn a_figure_beyond_the_tolerance_is_worse_from_the_start_of_its_run() {
    let store = readings(
        ReadingKind::Builds,
        true,
        0.25,
        &[
            (0, Some(8.0)),
            (1, Some(10.0)),
            (2, Some(10.1)),
            (3, None),
            (4, Some(11.0)),
            (5, Some(9.0)),
            (6, Some(12.0)),
        ],
    );
    let seen: Vec<(Status, Option<String>)> = store
        .iter()
        .map(|r| (r.metrics[0].status, r.metrics[0].worse_since.clone()))
        .collect();
    let since = |day: i64| Some(time_text(START + day * DAY));
    assert_eq!(
        seen,
        [
            (Status::Within, None),
            (Status::Within, None),
            (Status::Worse, since(2)),
            (Status::NotRecorded, None),
            (Status::Worse, since(2)),
            (Status::Within, None),
            (Status::Worse, since(6)),
        ]
    );
    assert!(store[1].clean() && !store[2].clean() && store[3].clean());
    assert!(
        store[2]
            .render_text()
            .contains("WORSE x: 10.1 (over 9), before 8.0, limit 8.0")
    );

    let fewer = readings(
        ReadingKind::LandedTickets,
        false,
        0.25,
        &[(0, Some(8.0)), (1, Some(6.0)), (2, Some(5.0))],
    );
    assert_eq!(fewer[1].metrics[0].status, Status::Within);
    assert_eq!(fewer[2].metrics[0].status, Status::Worse);
    // A limit of none leaves no room.
    let one = readings(
        ReadingKind::UnreviewedMerges,
        true,
        0.25,
        &[(0, Some(0.0)), (1, Some(1.0))],
    );
    assert_eq!(one[1].metrics[0].status, Status::Worse);
}

#[test]
#[trace("FR-095-AC-7")]
fn the_store_reads_back_what_was_appended_and_refuses_what_is_not_a_reading() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state/metrics.jsonl");
    assert_eq!(store::read(&path, "p").unwrap(), Vec::new());
    assert!(!path.exists());
    let made = readings(
        ReadingKind::Builds,
        true,
        0.25,
        &[(0, Some(8.5)), (1, None), (2, Some(20.0))],
    );
    for reading in &made {
        store::append(&path, reading).unwrap();
    }
    assert_eq!(store::read(&path, "p").unwrap(), made);

    let error = store::read(&path, "other").unwrap_err();
    assert!(
        error.message.contains("line 1") && error.message.contains("program p"),
        "{error}"
    );
    let text = std::fs::read_to_string(&path).unwrap();
    for broken in [
        "{}".to_owned(),
        text.lines()
            .next()
            .unwrap()
            .replace("reading/1", "reading/2"),
        text.lines()
            .next()
            .unwrap()
            .replacen('{', "{\"more\":1,", 1),
    ] {
        std::fs::write(&path, format!("{text}{broken}\n")).unwrap();
        let error = store::read(&path, "p").unwrap_err();
        assert_eq!(error.code, FlowCode::Log);
        assert!(error.message.contains("line 4"), "{error}");
    }
}

#[test]
#[trace("FR-095-AC-7")]
fn a_reading_is_later_than_the_last_and_not_after_now() {
    let made = readings(
        ReadingKind::Builds,
        true,
        0.25,
        &[(0, Some(8.0)), (2, Some(8.0))],
    );
    let now = START + 9 * DAY;
    let day = |day: i64| time_text(START + day * DAY);
    assert_eq!(reading_time(None, &made, now), Ok(now));
    assert_eq!(reading_time(Some(&day(3)), &made, now), Ok(START + 3 * DAY));
    assert_eq!(
        reading_time(Some(&day(-30)), &[], now),
        Ok(START - 30 * DAY)
    );
    for at in [day(2), day(1), day(10), "soon".to_owned()] {
        let error = reading_time(Some(&at), &made, now).unwrap_err();
        assert_eq!(error.code, FlowCode::Log, "{at}");
    }
}

#[test]
#[trace("FR-095-AC-8")]
fn another_definition_starts_over() {
    let all = week();
    let plan = plan(&all);
    let (report, ends) = report(&plan, &all);
    let events = week_events();
    let facts = Facts::new(&plan, &report, &ends, &events);
    let mut before = readings(ReadingKind::Builds, true, 0.25, &[(-3, Some(2.0))]);
    before[0].metrics[0].id = "KPI-builds".to_owned();
    let baseline = |metrics: &Json| {
        let reading = compute("p", &declaration(metrics).unwrap(), &facts, &before, START);
        let line = reading
            .metrics
            .into_iter()
            .find(|line| line.reading == ReadingKind::Builds)
            .unwrap();
        (line.baseline.unwrap().value, line.status)
    };
    assert_eq!(baseline(&declared()), (2.0, Status::Worse));
    let mut window = declared();
    window["window_seconds"] = json!(WEEK - 1);
    window["hold_seconds"] = json!(WEEK - 1);
    let mut state = declared();
    state["landed_state"] = json!("Dropped");
    state["minimum"] = json!(1);
    let mut id = declared();
    id["metrics"][4]["id"] = json!("KPI-other");
    assert_eq!(baseline(&window), (6.0, Status::Within));
    assert_eq!(baseline(&state), (90.0, Status::Within));
    assert_eq!(baseline(&id), (6.0, Status::Within));
}
