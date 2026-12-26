// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::Path;

use ix_trace_rs::{implements, trace};

use crate::flow::pack::Pack;
use crate::plan::document::{Batch, Change, Landing, LandingGroup, Plan, Status, Wait};
use crate::plan::lifecycle::Lifecycle;

use super::model::{Instant, Projection};
use super::samples::{Journey, Visit};
use super::{Input, build};

const NOW_MS: i64 = 1_000_000_000;

fn lifecycle() -> Lifecycle {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change");
    let pack = Pack::load(&dir).expect("the fixture pack loads");
    Lifecycle::load(&pack).expect("the fixture lifecycle loads")
}

fn status(state: &str, since_ms: i64, lane: Option<&str>) -> Status {
    Status {
        lifecycle: "EXAMPLE-JOB".to_owned(),
        state: state.to_owned(),
        since_ms,
        lane: lane.map(str::to_owned),
        wait: None,
        ended: state == "Done",
    }
}

fn change(ticket: &str, state: &str, since_ms: i64, lane: Option<&str>) -> Change {
    Change {
        ticket: ticket.to_owned(),
        repository: "o/r".to_owned(),
        radius: None,
        status: status(state, since_ms, lane),
    }
}

fn batch(name: &str, members: &[&str]) -> Batch {
    Batch {
        name: name.to_owned(),
        repository: "o/r".to_owned(),
        other_repositories: Vec::new(),
        members: members.iter().map(|m| (*m).to_owned()).collect(),
        facts: Default::default(),
        heads: Default::default(),
        waits_on: Vec::new(),
        builds: Vec::new(),
        dispatch: None,
        planning: Default::default(),
        verification: None,
        status: status("Listed", 0, None),
    }
}

/// A journey through the whole lifecycle with `making` seconds in Making.
fn finished(item: &str, making: i64) -> Journey {
    let stays = [
        ("Listed", 10),
        ("Cleared", 20),
        ("Taken", 30),
        ("Making", making),
        ("Checking", 40),
    ];
    let mut at = 0;
    let mut visits = Vec::new();
    for (stage, seconds) in stays {
        visits.push(Visit {
            stage: stage.to_owned(),
            start: at,
            end: Some(at + seconds),
        });
        at += seconds;
    }
    visits.push(Visit {
        stage: "Done".to_owned(),
        start: at,
        end: None,
    });
    Journey {
        item: item.to_owned(),
        visits,
    }
}

fn four_finished() -> Vec<Journey> {
    [("p1", 100), ("p2", 110), ("p3", 120), ("p4", 130)]
        .iter()
        .map(|(item, making)| finished(item, *making))
        .collect()
}

fn project(plan: &Plan, journeys: Vec<Journey>, lanes: u32) -> Projection {
    build(&Input {
        program: "P",
        revision: 7,
        plan,
        lifecycle: &lifecycle(),
        lanes,
        lanes_source: "flag",
        plan_journeys: Vec::new(),
        log_journeys: journeys,
        pull_requests: &[],
        notes: Vec::new(),
        now_ms: NOW_MS,
    })
}

fn plan_of_two() -> Plan {
    Plan {
        changes: vec![
            change("X-1", "Making", NOW_MS - 30_000, Some("lane-a")),
            change("X-2", "Listed", NOW_MS - 5_000, None),
        ],
        batches: vec![batch("b", &["X-1", "X-2"])],
        ..Plan::default()
    }
}

fn finish_of(projection: &Projection, ticket: &str) -> Instant {
    projection.batches[0]
        .tickets
        .iter()
        .find(|t| t.ticket == ticket)
        .unwrap()
        .finish
        .clone()
}

#[test]
#[implements("FR-083-AC-3", "FR-083-AC-5")]
fn one_lane_queues_the_second_ticket_behind_the_running_one() {
    let projection = project(&plan_of_two(), four_finished(), 1);
    // Making has stays 100..130 (median 115): 85 s left of it, then Checking 40 s.
    let first = finish_of(&projection, "X-1").span().unwrap();
    assert_eq!(first.median_ms, NOW_MS + 125_000);
    // The second starts when the lane frees. It has sat 5 s in Listed, so it needs (10+20+30+115+40) - 5.
    let second = finish_of(&projection, "X-2").span().unwrap();
    assert_eq!(second.median_ms, NOW_MS + 125_000 + 210_000);
    assert!(second.low_ms < second.median_ms && second.median_ms < second.high_ms);
    assert_eq!(
        projection.finish.span().unwrap().median_ms,
        second.median_ms
    );
    let path = &projection.critical_path.steps;
    assert_eq!(
        path.iter().map(|s| s.ticket.as_str()).collect::<Vec<_>>(),
        ["X-1", "X-2"]
    );
    assert_eq!(path[1].after_by.as_deref(), Some("lane"));
}

#[test]
#[implements("FR-083-AC-3")]
fn two_lanes_run_them_together() {
    let projection = project(&plan_of_two(), four_finished(), 2);
    let second = finish_of(&projection, "X-2").span().unwrap();
    assert_eq!(second.median_ms, NOW_MS + 210_000);
    assert_eq!(projection.critical_path.steps.len(), 1);
}

#[test]
#[implements("FR-083-AC-4")]
fn a_hold_on_a_ticket_makes_it_wait_for_that_ticket() {
    let mut plan = plan_of_two();
    plan.changes[1].status.wait = Some(Wait {
        kind: None,
        reason: "needs the API".to_owned(),
        on: Some("X-1".to_owned()),
        since_ms: NOW_MS,
        by: "me".to_owned(),
        resumes_to: "Cleared".to_owned(),
    });
    let projection = project(&plan, four_finished(), 4);
    let second = projection.batches[0]
        .tickets
        .iter()
        .find(|t| t.ticket == "X-2")
        .unwrap();
    assert!(second.waits_for.iter().any(|w| w.kind == "dependency"));
    // Starts at X-1's finish, then Cleared, Taken, Making, Checking.
    assert_eq!(
        second.finish.span().unwrap().median_ms,
        NOW_MS + 125_000 + 205_000
    );
}

#[test]
#[implements("FR-083-AC-4")]
fn a_hold_on_a_person_has_no_estimate_and_says_why() {
    let mut plan = plan_of_two();
    plan.changes[1].status.wait = Some(Wait {
        kind: None,
        reason: "owner decides".to_owned(),
        on: Some("peter".to_owned()),
        since_ms: NOW_MS,
        by: "me".to_owned(),
        resumes_to: "Cleared".to_owned(),
    });
    let projection = project(&plan, four_finished(), 4);
    let reason = finish_of(&projection, "X-2").reason().unwrap().to_owned();
    assert!(reason.contains("held on peter"), "{reason}");
    assert!(
        projection
            .finish
            .reason()
            .unwrap()
            .contains("1 of 2 open tickets")
    );
}

#[test]
#[implements("FR-083-AC-2", "FR-083-AC-6")]
fn thin_history_is_no_estimate_not_a_guess() {
    let projection = project(&plan_of_two(), vec![finished("p1", 100)], 2);
    let reason = finish_of(&projection, "X-1").reason().unwrap().to_owned();
    assert!(reason.contains("needs 3"), "{reason}");
    assert!(projection.backtest.no_estimate.is_some());
    assert!(projection.critical_path.no_estimate.is_some());
    let json = serde_json::to_string(&projection).unwrap();
    assert_eq!(
        serde_json::from_str::<Projection>(&json).unwrap(),
        projection
    );
}

#[test]
#[implements("FR-083-AC-6")]
fn the_backtest_predicts_each_finished_journey_from_the_others() {
    let projection = project(&plan_of_two(), four_finished(), 2);
    let test = &projection.backtest;
    assert_eq!(test.samples, 4);
    // Actual times are 100 + making; each is predicted by the median of the other three, so the errors are 20, 10, 10 and 20 seconds.
    assert_eq!(test.median_abs_error_seconds, Some(15));
    assert_eq!(test.median_signed_error_seconds, Some(0));
    // Of the four, the predicted ranges (low to high) hold the actual 210 and 220 s of the
    // journeys with 110 and 120 s in Making, and miss 200 and 230.
    assert_eq!(test.within_range, 2);
}

#[test]
#[implements("FR-083-AC-1")]
fn merge_order_numbers_tickets_across_batches_of_a_landing_group() {
    let plan = Plan {
        changes: vec![
            change("A-1", "Making", NOW_MS - 1_000, Some("l")),
            change("A-2", "Making", NOW_MS - 1_000, Some("l")),
            change("B-1", "Making", NOW_MS - 1_000, Some("l")),
        ],
        batches: vec![batch("one", &["A-1", "A-2"]), batch("two", &["B-1"])],
        landing_groups: vec![LandingGroup {
            name: "g".to_owned(),
            repository: "o/r".to_owned(),
            members: vec![
                Landing {
                    batch: "one".to_owned(),
                    joined_ms: 0,
                },
                Landing {
                    batch: "two".to_owned(),
                    joined_ms: 0,
                },
            ],
            facts: Default::default(),
            base: None,
            requested: None,
            submitted: None,
            failed: None,
            status: status("Listed", 0, None),
        }],
        ..Plan::default()
    };
    let projection = project(&plan, four_finished(), 3);
    let orders = projection
        .batches
        .iter()
        .flat_map(|b| &b.tickets)
        .map(|t| (t.ticket.as_str(), t.merge_order.unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(orders, [("A-1", 1), ("A-2", 2), ("B-1", 3)]);
    assert_eq!(projection.batches[1].merge_order, Some(2));
    let last = projection.batches[1].tickets[0]
        .waits_for
        .iter()
        .find(|w| w.kind == "merge_order");
    assert_eq!(last.unwrap().on.as_deref(), Some("A-2"));
}

#[test]
#[implements("FR-083-AC-7")]
fn the_json_is_one_type_that_reads_back() {
    let projection = project(&plan_of_two(), four_finished(), 1);
    let json = serde_json::to_string(&projection).unwrap();
    let back: Projection = serde_json::from_str(&json).unwrap();
    assert_eq!(back, projection);
    assert!(json.contains("\"format\":\"plan-projection/1\""));
}

#[test]
#[implements("FR-083-AC-3")]
fn an_overrun_stage_leaves_the_later_stages_whole() {
    let plan = Plan {
        changes: vec![change("X-1", "Making", NOW_MS - 300_000, Some("lane-a"))],
        batches: vec![batch("b", &["X-1"])],
        ..Plan::default()
    };
    let projection = project(&plan, four_finished(), 1);
    // Making (median 115 s) has run 300 s: it is due now, and Checking (40 s) is still ahead.
    let span = finish_of(&projection, "X-1").span().unwrap();
    assert_eq!(span.median_ms, NOW_MS + 40_000);
    assert_eq!(span.low_ms, NOW_MS + 40_000);
    assert_eq!(span.high_ms, NOW_MS + 40_000);
}

#[test]
#[implements("FR-083-AC-4")]
fn a_batch_hold_makes_members_wait_on_it_without_routing_through_the_batch_state() {
    let mut plan = plan_of_two();
    plan.batches[0].status.state = "Frozen".to_owned();
    plan.batches[0].status.wait = Some(Wait {
        kind: None,
        reason: "batch waits for X-1".to_owned(),
        on: Some("X-1".to_owned()),
        since_ms: NOW_MS,
        by: "me".to_owned(),
        resumes_to: "Frozen".to_owned(),
    });
    let projection = project(&plan, four_finished(), 4);
    let ticket = |id: &str| {
        projection.batches[0]
            .tickets
            .iter()
            .find(|t| t.ticket == id)
            .unwrap()
    };
    // X-2 starts after X-1's finish
    // and keeps its own state: 5 s of Listed taken off, then the rest of the path.
    let second = ticket("X-2");
    assert!(second.finish.reason().is_none(), "{:?}", second.finish);
    assert!(second.waits_for.iter().any(|w| w.kind == "hold"));
    assert_eq!(
        second.finish.span().unwrap().median_ms,
        NOW_MS + 125_000 + 210_000
    );
}

#[test]
#[trace("FR-083-AC-4", "FR-090-AC-5")]
fn an_explicit_batch_wait_delays_start_even_when_a_lane_is_free() {
    let mut plan = plan_of_two();
    plan.batches = vec![batch("first", &["X-1"]), batch("second", &["X-2"])];
    plan.batches[1].waits_on = vec!["first".to_owned()];
    let projection = project(&plan, four_finished(), 4);
    let first = &projection.batches[0].tickets[0];
    let second = &projection.batches[1].tickets[0];
    assert_eq!(second.start.span(), first.finish.span());
    assert!(
        second
            .waits_for
            .iter()
            .any(|wait| wait.on.as_deref() == Some("first"))
    );

    plan.batches[0].status.ended = true;
    let projection = project(&plan, four_finished(), 4);
    assert_eq!(
        projection.batches[1].tickets[0]
            .start
            .span()
            .unwrap()
            .median_ms,
        NOW_MS
    );
}

#[test]
#[trace("FR-090-AC-5")]
fn dispatch_file_conflict_delays_the_forecast_despite_free_lanes() {
    let mut plan = plan_of_two();
    for change in &mut plan.changes {
        change.radius = Some(crate::plan::document::Radius {
            files: vec!["src/lib.rs".to_owned()],
            ..Default::default()
        });
    }
    let projection = project(&plan, four_finished(), 4);
    let first = &projection.batches[0].tickets[0];
    let second = &projection.batches[0].tickets[1];
    assert_eq!(second.start.span(), first.finish.span());
    assert!(
        second
            .waits_for
            .iter()
            .any(|wait| wait.kind == "file_conflict")
    );
}

#[test]
#[trace("FR-081-AC-4", "FR-083-AC-3", "FR-090-AC-5")]
fn projected_starts_reserve_shared_files_like_dispatch() {
    use crate::plan::queue::{Withheld, Withhold, next};
    use crate::plan::rules::{Fsl, PackDirs, Rules};

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs");
    let dirs = PackDirs {
        change_pack: Some(root.join("change")),
        batch_pack: Some(root.join("batch")),
        landing_pack: None,
        fsl: "fsl".into(),
    };
    let rules = Rules::load(&dirs, Box::new(Fsl(dirs.fsl.clone()))).unwrap();
    let mut plan = Plan {
        changes: vec![
            change("X-1", "Listed", NOW_MS, None),
            change("X-2", "Listed", NOW_MS, None),
        ],
        batches: vec![batch("first", &["X-1"]), batch("second", &["X-2"])],
        ..Plan::default()
    };
    for batch in &mut plan.batches {
        batch.status.lifecycle = "EXAMPLE-CRATE".to_owned();
        batch.status.state = "Named".to_owned();
    }
    for change in &mut plan.changes {
        change.radius = Some(crate::plan::document::Radius {
            files: vec!["src/lib.rs".to_owned()],
            ..Default::default()
        });
    }
    let dispatch = next(&plan, &rules, "lane-a").unwrap();
    assert_eq!(dispatch.queue.len(), 1);
    assert_eq!(dispatch.queue[0].item, "first");
    assert_eq!(
        dispatch.withheld,
        [Withheld {
            item: "second".to_owned(),
            why: Withhold::SharedFiles {
                with: "first".to_owned(),
                files: vec!["src/lib.rs".to_owned()],
            }
        }]
    );
    let projection = project(&plan, four_finished(), 2);
    let first = &projection.batches[0].tickets[0];
    let second = &projection.batches[1].tickets[0];
    assert_eq!(first.start.span().unwrap().median_ms, NOW_MS);
    assert_eq!(
        second.start.span(),
        first.finish.span(),
        "the second batch must wait for the first to release src/lib.rs"
    );
    assert!(
        second
            .waits_for
            .iter()
            .any(|wait| wait.kind == "file_conflict" && wait.on.as_deref() == Some("first"))
    );

    plan.changes[1].radius.as_mut().unwrap().files = vec!["src/other.rs".to_owned()];
    assert_eq!(next(&plan, &rules, "lane-a").unwrap().queue.len(), 2);
    let parallel = project(&plan, four_finished(), 2);
    assert_eq!(
        parallel.batches[1].tickets[0]
            .start
            .span()
            .unwrap()
            .median_ms,
        NOW_MS
    );

    plan.changes[1].radius = plan.changes[0].radius.clone();
    plan.changes[1].repository = "o/other".to_owned();
    plan.batches[1].repository = "o/other".to_owned();
    assert_eq!(next(&plan, &rules, "lane-a").unwrap().queue.len(), 2);
    let separate = project(&plan, four_finished(), 2);
    assert_eq!(
        separate.batches[1].tickets[0].start.span(),
        first.start.span()
    );

    plan.changes[1].repository = plan.changes[0].repository.clone();
    plan.batches[1].repository = plan.batches[0].repository.clone();
    plan.batches[0].status.wait = Some(Wait {
        kind: None,
        reason: "needs a decision".to_owned(),
        on: Some("owner".to_owned()),
        since_ms: NOW_MS,
        by: "me".to_owned(),
        resumes_to: "Named".to_owned(),
    });
    let held = project(&plan, four_finished(), 2);
    assert!(held.batches[0].tickets[0].start.reason().is_some());
    assert_eq!(held.batches[1].tickets[0].start.span(), first.start.span());
}

#[test]
#[trace("FR-081-AC-4", "FR-083-AC-3", "FR-090-AC-5")]
fn a_file_wait_leaves_the_second_lane_free_for_a_disjoint_offer() {
    let mut plan = Plan {
        changes: vec![
            change("X-1", "Listed", NOW_MS, None),
            change("X-2", "Listed", NOW_MS, None),
            change("X-3", "Listed", NOW_MS, None),
        ],
        batches: vec![
            batch("A", &["X-1"]),
            batch("B", &["X-2"]),
            batch("C", &["X-3"]),
        ],
        ..Plan::default()
    };
    for (change, file) in plan
        .changes
        .iter_mut()
        .zip(["lib.rs", "lib.rs", "other.rs"])
    {
        change.radius = Some(crate::plan::document::Radius {
            files: vec![file.to_owned()],
            ..Default::default()
        });
    }
    let projection = project(&plan, four_finished(), 2);
    let first = &projection.batches[0].tickets[0];
    let held = &projection.batches[1].tickets[0];
    let independent = &projection.batches[2].tickets[0];
    assert_eq!(first.start.span().unwrap().median_ms, NOW_MS);
    assert_eq!(held.start.span(), first.finish.span());
    assert_eq!(
        independent.start.span(),
        first.start.span(),
        "the offer for other.rs must fill the free lane while B waits for lib.rs"
    );
}

#[test]
#[trace("FR-081-AC-4", "FR-083-AC-4", "FR-090-AC-5")]
fn a_shared_batch_prerequisite_releases_two_competing_offers() {
    let mut plan = Plan {
        changes: vec![
            change("X-1", "Listed", NOW_MS, None),
            change("X-2", "Listed", NOW_MS, None),
            change("X-3", "Listed", NOW_MS, None),
        ],
        batches: vec![
            batch("A", &["X-1"]),
            batch("B", &["X-2"]),
            batch("C", &["X-3"]),
        ],
        ..Plan::default()
    };
    for batch in &mut plan.batches[1..] {
        batch.waits_on.push("A".to_owned());
    }
    for change in &mut plan.changes[1..] {
        change.radius = Some(crate::plan::document::Radius {
            files: vec!["src/lib.rs".to_owned()],
            ..Default::default()
        });
    }
    let projection = project(&plan, four_finished(), 2);
    let first = &projection.batches[0].tickets[0];
    let second = &projection.batches[1].tickets[0];
    let third = &projection.batches[2].tickets[0];
    assert_eq!(second.start.span(), first.finish.span());
    assert_eq!(
        third.start.span(),
        second.finish.span(),
        "the offers must reserve files when A releases them"
    );
}

#[test]
#[trace("FR-081-AC-4", "FR-083-AC-3", "FR-090-AC-5")]
fn projected_offers_release_a_batch_together_and_reserve_again() {
    let mut plan = Plan {
        changes: vec![
            change("X-1", "Listed", NOW_MS, None),
            change("X-2", "Making", NOW_MS, None),
            change("X-3", "Listed", NOW_MS, None),
            change("X-4", "Listed", NOW_MS, None),
        ],
        batches: vec![
            batch("first", &["X-1", "X-2"]),
            batch("second", &["X-3"]),
            batch("third", &["X-4"]),
        ],
        ..Plan::default()
    };
    for ticket in &mut plan.changes[1..] {
        ticket.radius = Some(crate::plan::document::Radius {
            files: vec!["src/lib.rs".to_owned()],
            ..Default::default()
        });
    }
    let projection = project(&plan, four_finished(), 4);
    let first = &projection.batches[0].tickets;
    let second = &projection.batches[1].tickets[0];
    let third = &projection.batches[2].tickets[0];
    assert_eq!(first[0].start.span(), first[1].start.span());
    assert_eq!(second.start.span(), first[0].finish.span());
    assert_eq!(third.start.span(), second.finish.span());

    // A dependency reverses the order of offers without creating a file wait in both directions.
    plan.batches[0].waits_on.push("second".to_owned());
    let reversed = project(&plan, four_finished(), 4);
    let holder = &reversed.batches[1].tickets[0];
    assert_eq!(holder.start.span().unwrap().median_ms, NOW_MS);
    assert_eq!(
        reversed.batches[0].tickets[0].start.span(),
        holder.finish.span()
    );
}

#[test]
#[implements("FR-083-AC-3")]
fn a_batch_lane_does_not_make_every_member_run() {
    let mut plan = Plan {
        changes: vec![
            change("X-1", "Making", NOW_MS - 30_000, None),
            change("X-2", "Making", NOW_MS - 30_000, None),
        ],
        batches: vec![batch("b", &["X-1", "X-2"])],
        ..Plan::default()
    };
    plan.batches[0].status.lane = Some("lane-a".to_owned());
    let projection = project(&plan, four_finished(), 1);
    let first = finish_of(&projection, "X-1").span().unwrap();
    let second = finish_of(&projection, "X-2").span().unwrap();
    assert!(first.median_ms < second.median_ms);
}

fn history_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ix-board-forecast-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("forecasts.jsonl")
}

fn with_finish(mut projection: Projection, ms: i64) -> Projection {
    projection.finish = Instant::actual(ms);
    projection.batches[0].finish = Instant::actual(ms);
    projection
}

#[test]
fn an_issued_range_is_saved_once_with_its_revision_cutoff_and_assumptions() {
    let path = history_file("save");
    let projection = project(&plan_of_two(), four_finished(), 1);
    let first = super::forecast::update(&path, &projection).unwrap();
    assert_eq!((first.saved, first.scored), (2, 0));
    let again = super::forecast::update(&path, &projection).unwrap();
    assert_eq!((again.saved, again.scored), (0, 0));
    let history = super::forecast::read(&path).unwrap();
    let super::forecast::Entry::Forecast {
        subject,
        plan_revision,
        observation_cutoff_ms,
        range,
        assumptions,
        ..
    } = &history[0]
    else {
        panic!("a forecast comes first");
    };
    assert_eq!((subject.as_str(), *plan_revision), ("plan", 7));
    assert!(observation_cutoff_ms.is_some());
    assert_eq!(Some(*range), projection.finish.span());
    assert_eq!(
        (
            assumptions.lanes,
            assumptions.log_stays + assumptions.history_stays
        ),
        (1, 20)
    );
    let mut revised = projection;
    revised.revision = 8;
    assert_eq!(super::forecast::update(&path, &revised).unwrap().saved, 2);
}

#[test]
fn a_saved_range_is_scored_unchanged_against_the_later_finish() {
    let path = history_file("score");
    let projection = project(&plan_of_two(), four_finished(), 1);
    let range = projection.finish.span().unwrap();
    super::forecast::update(&path, &projection).unwrap();
    let mut later = project(&plan_of_two(), four_finished(), 2);
    later.revision = 9;
    let actual = range.high_ms + 60_000;
    let done = with_finish(later, actual);
    let update = super::forecast::update(&path, &done).unwrap();
    assert_eq!((update.scored, update.saved), (2, 0));
    assert_eq!(super::forecast::update(&path, &done).unwrap().scored, 0);
    let history = super::forecast::read(&path).unwrap();
    let summary = super::forecast::summarize(&history, "P");
    assert_eq!(
        (summary.scored, summary.within_range, summary.open),
        (2, 0, 0)
    );
    assert_eq!(
        summary.median_abs_error_seconds,
        Some((actual - range.median_ms) / 1000)
    );
    let missed = history.iter().any(|entry| {
        matches!(entry, super::forecast::Entry::Score { error_seconds, within_range: false, .. } if *error_seconds < 0)
    });
    assert!(missed);
}

#[test]
fn a_plan_projection_issues_ranges_and_a_later_build_of_the_finished_plan_scores_them() {
    let path = history_file("end-to-end");
    let issued = project(&plan_of_two(), four_finished(), 1);
    super::forecast::update(&path, &issued).unwrap();
    let done = Plan {
        changes: vec![
            change("X-1", "Done", NOW_MS - 20_000, None),
            change("X-2", "Done", NOW_MS - 10_000, None),
        ],
        batches: vec![batch("b", &["X-1", "X-2"])],
        ..Plan::default()
    };
    let finished = project(&done, four_finished(), 1);
    assert!(matches!(
        finished.finish,
        Instant::Estimate { actual: true, .. }
    ));
    let update = super::forecast::update(&path, &finished).unwrap();
    assert_eq!((update.scored, update.saved), (2, 0));
}

#[test]
fn the_same_revision_with_a_newer_observation_is_a_new_forecast() {
    let path = history_file("cutoff");
    let projection = project(&plan_of_two(), four_finished(), 1);
    super::forecast::update(&path, &projection).unwrap();
    let mut newer = projection.clone();
    newer.inputs.observation_cutoff_ms = projection.inputs.observation_cutoff_ms.map(|ms| ms + 1);
    assert_eq!(super::forecast::update(&path, &newer).unwrap().saved, 2);
}
