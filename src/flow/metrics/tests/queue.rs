// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The landing queue, the tests of its groups and the defects that name a merge.

use std::collections::BTreeMap;

use super::*;
use crate::factory::event::{BuildOutcome, BuildSubject, BuildSubjectKind, Ended};
use crate::factory::model::{BuildRef, ItemId, RequestId, StoreId};
use crate::flow::fsl::{Evaluation, Job, Verdict};
use crate::flow::pack::{FactValue, Pack};
use crate::plan::PlanError;
use crate::plan::edit::Editor;
use crate::plan::observe::Observations;
use crate::plan::rules::{PackDirs, RuleRunner, Rules};
use crate::retro::sources::DefectCandidate;

struct Holds;

impl RuleRunner for Holds {
    fn run(&self, _: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        let holds = |_: &Job<'_>| Evaluation {
            verdict: Verdict::Holds,
            witness: Vec::new(),
            cause: None,
        };
        Ok(jobs.iter().map(holds).collect())
    }
}

struct Main;

impl Observations for Main {
    fn main_head(&self, _: &str) -> Result<String, String> {
        Ok("a".repeat(40))
    }
    fn change_facts(&self, _: &str) -> Result<BTreeMap<String, FactValue>, String> {
        Ok(BTreeMap::new())
    }
    fn pull_request_heads(&self, _: &str) -> Result<BTreeMap<String, String>, String> {
        Ok(BTreeMap::new())
    }
}

/// A plan changed by its own commands under the example packs.
struct Desk {
    plan: Plan,
    rules: Rules,
}

impl Desk {
    /// Batches `B1`, `B2`, … of one ticket each that may join the queue, in a plan as old as
    /// `begun`.
    fn new(batches: usize, begun: i64) -> Self {
        let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs");
        let dirs = PackDirs {
            change_pack: Some(packs.join("change")),
            batch_pack: Some(packs.join("batch")),
            landing_pack: Some(packs.join("landing")),
            fsl: "fsl".into(),
        };
        let mut desk = Self {
            plan: Plan::default(),
            rules: Rules::load(&dirs, Box::new(Holds))
                .unwrap()
                .with_observations(Box::new(Main)),
        };
        for n in 1..=batches {
            let (ticket, batch) = (format!("T-{n}"), format!("B{n}"));
            desk.run(begun, |e| e.add(std::slice::from_ref(&ticket), "o/r"));
            desk.run(begun, |e| {
                e.batch_create(&batch, std::slice::from_ref(&ticket), None)
            });
            desk.moves(begun, &batch, &["pack", "weigh", "seal"]);
        }
        desk
    }

    fn run(&mut self, at: i64, change: impl FnOnce(&mut Editor<'_>) -> Result<(), PlanError>) {
        let mut editor = Editor::new(self.plan.clone(), &self.rules, "test", "t", at * 1000);
        change(&mut editor).unwrap();
        self.plan = editor.plan;
    }

    fn moves(&mut self, at: i64, item: &str, operations: &[&str]) {
        for operation in operations {
            self.run(at, |e| e.move_item(item, operation, None));
        }
    }

    fn join(&mut self, at: i64, group: &str, batches: &[&str]) {
        self.run(at, |e| e.landing_create(group, "o/r", None));
        for batch in batches {
            self.run(at, |e| e.landing_add(group, batch));
        }
    }

    fn land(&mut self, at: i64, group: &str) {
        self.moves(at, group, &["close", "clear", "deliver"]);
    }
}

/// The metrics of the queue, where a batch lands in the example's `Shipped`.
fn queue_metrics() -> Json {
    let mut metrics = declared();
    metrics["landed_batch_state"] = json!("Shipped");
    let metric = |reading: &str| json!({"id": reading, "title": reading, "reading": reading, "tolerance": 0.25});
    metrics["metrics"] = json!([
        metric("queue_time"),
        metric("ejected_landings"),
        metric("repeated_landing_tests"),
        metric("escaped_defects")
    ]);
    metrics
}

fn read_with(
    plan: &Plan,
    events: &[Event],
    metrics: &Json,
    defects: Option<Result<Vec<DefectCandidate>, String>>,
) -> Reading {
    let (report, extent) = report(plan, &[]);
    let declared = declaration(metrics).unwrap();
    let mut facts = Facts::new(&report, &extent, plan, events, &declared);
    if let Some(defects) = defects {
        facts.defects(defects);
    }
    compute("p", &declared, &facts, &[], START)
}

fn read(plan: &Plan, events: &[Event]) -> Reading {
    read_with(plan, events, &queue_metrics(), None)
}

fn missing(reading: &Reading, kind: ReadingKind, wanted: &str) {
    let reason = figure(reading, kind).unwrap_err();
    assert!(reason.contains(wanted), "{reason}");
}

/// B1 is ejected, joins again and lands. B2 leaves a group that ended, joins again and lands. B3
/// is ejected and does not land, and B4 is still in the queue.
fn busy_queue() -> Desk {
    let mut desk = Desk::new(4, START - 30 * DAY);
    desk.join(START - 40 * HOUR, "L1", &["B1", "B3"]);
    desk.run(START - 37 * HOUR, |e| e.eject("B1", "its test failed"));
    desk.run(START - 37 * HOUR, |e| e.eject("B3", "its test failed"));
    desk.join(START - 30 * HOUR, "L2", &["B2"]);
    desk.moves(START - 28 * HOUR, "L2", &["close", "clear", "leave"]);
    desk.moves(START - 20 * HOUR, "B1", &["weigh", "seal"]);
    desk.join(START - 10 * HOUR, "L3", &["B1", "B2"]);
    desk.land(START - 5 * HOUR, "L3");
    desk.join(START - 4 * HOUR, "L4", &["B4"]);
    desk
}

#[test]
#[trace("FR-095-AC-9")]
fn a_landed_batch_waited_every_stay_it_had_in_the_queue() {
    let mut desk = busy_queue();
    // 3 and 5 hours of B1, 2 and 5 of B2. The time between the stays is not in the queue.
    let reading = read(&desk.plan, &[]);
    assert_eq!(
        figure(&reading, ReadingKind::QueueTime),
        Ok((7.5 * 3600.0, 2))
    );
    assert!(reading.render_text().contains("queue_time: 7h30m (over 2)"));

    // One that landed as it joined was found landed and waited an unknown time; one that landed
    // after the window is not in it.
    let mut found = Desk::new(2, START - 30 * DAY);
    found.join(START - 2 * HOUR, "L1", &["B1"]);
    found.land(START - 2 * HOUR, "L1");
    found.join(START - HOUR, "L2", &["B2"]);
    found.land(START + 1, "L2");
    missing(
        &read(&found.plan, &[]),
        ReadingKind::QueueTime,
        "0 batches landed from the queue",
    );

    // A batch that is over without its landing did not land.
    let mut metrics = queue_metrics();
    metrics["landed_batch_state"] = json!("Emptied");
    let other = read_with(&desk.plan, &[], &metrics, None);
    missing(&other, ReadingKind::QueueTime, "0 batches");
    desk.land(START - HOUR, "L4");
    assert_eq!(
        figure(&read(&desk.plan, &[]), ReadingKind::QueueTime),
        Ok((7.0 * 3600.0, 3))
    );
}

#[test]
#[trace("FR-095-AC-10")]
fn ejects_are_counted_over_the_batches_that_landed() {
    use ReadingKind::EjectedLandings as K;
    let desk = busy_queue();
    // B1 and B3 were ejected; B2 left with its group. B1 and B2 landed.
    assert_eq!(figure(&read(&desk.plan, &[]), K), Ok((1.0, 2)));

    let mut quiet = Desk::new(1, START - 30 * DAY);
    quiet.join(START - HOUR, "L1", &["B1"]);
    missing(&read(&quiet.plan, &[]), K, "no batch landed from the queue");
    quiet.land(START, "L1");
    assert_eq!(figure(&read(&quiet.plan, &[]), K), Ok((0.0, 1)));

    let mut young = Desk::new(1, START - DAY);
    young.join(START - 2 * HOUR, "L1", &["B1"]);
    young.land(START - HOUR, "L1");
    missing(&read(&young.plan, &[]), K, "the plan's records start");
}

fn commit(letter: char) -> CommitId {
    CommitId::new(letter.to_string().repeat(40)).unwrap()
}

/// The build `id` that tested `group` on the main head `base` with a head for each ticket.
fn tested(
    id: &str,
    at: i64,
    group: &str,
    base: Option<char>,
    heads: &[(&str, Option<char>)],
    outcome: BuildOutcome,
) -> Event {
    let mut subjects = vec![BuildSubject {
        kind: BuildSubjectKind::LandingGroup,
        id: ItemId::new(group).unwrap(),
        head: base.map(commit),
        base: base.map(commit),
    }];
    subjects.extend(heads.iter().map(|(ticket, head)| BuildSubject {
        kind: BuildSubjectKind::Ticket,
        id: ItemId::new(*ticket).unwrap(),
        head: head.map(commit),
        base: None,
    }));
    let time = Timestamp::from_millis(at * 1000).unwrap();
    let request = Subject::Build(BuildRef {
        store_id: StoreId::new("s").unwrap(),
        request_id: RequestId::new(id).unwrap(),
    });
    let ended = Payload::BuildEnded(Ended {
        subjects,
        outcome,
        ran: true,
        failure_code: None,
    });
    Event {
        fact: NewEvent::exact(id, time, request, ended).unwrap(),
        observed_time: time,
    }
}

#[test]
#[trace("FR-095-AC-11")]
fn a_test_is_repeated_when_nothing_changed_since_an_earlier_one_with_a_result() {
    use BuildOutcome::{Cancelled, Failed, Succeeded, TimedOut};
    use ReadingKind::RepeatedLandingTests as K;
    let desk = busy_queue();
    let one = [("T-1", Some('1'))];
    let both = [("T-1", Some('1')), ("T-2", Some('2'))];
    let hour = |n: i64| START - n * HOUR;
    let mut events = vec![
        // Before the window, and of a group of another plan.
        tested("0", START - 8 * DAY, "L1", Some('a'), &one, Succeeded),
        tested("1", hour(9), "L9", Some('a'), &one, Failed),
        tested("2", hour(9), "L9", Some('a'), &one, Failed),
        // No result: the next one is not a repeat of it.
        tested("3", hour(9), "L3", Some('a'), &both, TimedOut),
        tested("4", hour(9), "L3", Some('a'), &both, Cancelled),
        tested("5", hour(9), "L3", Some('a'), &both, Failed),
        // A member was fixed, one was taken out, and main moved.
        tested(
            "6",
            hour(8),
            "L3",
            Some('a'),
            &[("T-1", Some('3')), ("T-2", Some('2'))],
            Failed,
        ),
        tested("7", hour(7), "L3", Some('a'), &one, Succeeded),
        tested("8", hour(6), "L3", Some('b'), &one, Succeeded),
        // The group of another batch, on the same heads.
        tested("9", hour(6), "L4", Some('b'), &one, Succeeded),
    ];
    assert_eq!(figure(&read(&desk.plan, &events), K), Ok((0.0, 5)));
    events.push(tested("10", hour(5), "L3", Some('a'), &both, Succeeded));
    // The one before the window is what this one repeats.
    events.push(tested("11", hour(5), "L1", Some('a'), &one, Succeeded));
    let reading = read(&desk.plan, &events);
    assert_eq!(figure(&reading, K), Ok((0.2857, 7)));
    assert!(reading.render_text().contains("29%"));
}

#[test]
#[trace("FR-095-AC-11")]
fn landing_tests_that_are_not_wholly_recorded_give_no_share() {
    use BuildOutcome::Succeeded;
    use ReadingKind::RepeatedLandingTests as K;
    let desk = busy_queue();
    let one = [("T-1", Some('1'))];
    let old = tested("0", START - 8 * DAY, "L1", Some('a'), &one, Succeeded);
    let of = |id: &str, base, heads: &[(&str, Option<char>)]| {
        tested(id, START - 6 * HOUR, "L3", base, heads, Succeeded)
    };
    missing(&read(&desk.plan, &[]), K, "tests are empty");
    let first = of("1", Some('a'), &one);
    missing(
        &read(&desk.plan, std::slice::from_ref(&first)),
        K,
        "tests start at",
    );
    // L3 landed in the window and none of its tests is in the log.
    missing(
        &read(&desk.plan, std::slice::from_ref(&old)),
        K,
        "1 of 1 landing groups",
    );
    // The first test of a group repeats nothing whatever it recorded; the second cannot be told.
    let blind = [
        of("2", None, &one),
        of("2", Some('a'), &[("T-1", None)]),
        of("2", Some('a'), &[]),
    ];
    for unnamed in blind {
        let alone = read(&desk.plan, &[old.clone(), unnamed.clone()]);
        assert_eq!(figure(&alone, K), Ok((0.0, 1)));
        for pair in [[&first, &unnamed], [&unnamed, &first]] {
            let events = [old.clone(), pair[0].clone(), pair[1].clone()];
            missing(&read(&desk.plan, &events), K, "1 of 2 landing group tests");
        }
    }

    // The log says it does not read builds. A pack without the reading is not told.
    let gap = logged(
        "s1",
        START,
        1,
        Payload::LogSourceGap(SourceGap {
            source: Source::Build,
            since: Timestamp::from_millis(START * 1000).unwrap(),
            code: FactoryErrorCode::Payload,
        }),
    );
    let events = [old, first, gap];
    let reading = read(&desk.plan, &events);
    missing(&reading, K, "factory log: build not read");
    assert!(!reading.clean());
    let without = read_with(&desk.plan, &events, &declared(), None);
    assert!(without.unavailable.is_empty());
}

/// Pull request 1 merged before the time the window can hold and 6 too late for its follow-up to
/// be over. Of those between, 5 is of no planned ticket.
fn merges() -> Vec<Event> {
    let merged =
        |number, days: i64| pull_events(number, START - 40 * DAY, START - days * DAY, false);
    [
        merged(1, 22),
        merged(2, 20),
        merged(3, 18),
        merged(4, 14),
        unplanned(merged(5, 17)),
        merged(6, 13),
    ]
    .concat()
}

#[test]
#[trace("FR-095-AC-12")]
fn an_escaped_defect_names_a_merge_whose_follow_up_is_over() {
    use ReadingKind::EscapedDefects as K;
    let plan = plan(&week());
    let filed = |days: i64, number: Option<u64>| {
        let url = number.map(|number| format!("https://github.com/o/r/pull/{number}"));
        DefectCandidate::filed(START - days * DAY, url.as_deref())
    };
    let of = |defects: Vec<DefectCandidate>| {
        read_with(&plan, &merges(), &queue_metrics(), Some(Ok(defects)))
    };
    // Two defects of 2 count once. 3 was named after its 14 days, and 1, 5 and 6 are not in it.
    let defects = vec![
        filed(19, Some(2)),
        filed(10, Some(2)),
        filed(3, Some(3)),
        filed(12, Some(1)),
        filed(12, Some(5)),
        filed(12, Some(6)),
    ];
    let reading = of(defects.clone());
    assert_eq!(figure(&reading, K), Ok((0.3333, 3)));
    assert!(reading.clean());
    assert_eq!(figure(&of(vec![filed(12, Some(5))]), K), Ok((0.0, 3)));

    // One defect that names no merge could be of any of them.
    let mut partial = defects;
    partial.push(filed(11, None));
    missing(&of(partial), K, "6 of 7 defect issues");
    missing(&of(Vec::new()), K, "no defect was filed");
}

#[test]
#[trace("FR-095-AC-12")]
fn defects_that_were_not_read_or_merges_not_recorded_give_no_share() {
    use ReadingKind::EscapedDefects as K;
    let plan = plan(&week());
    let defect = || {
        let url = "https://github.com/o/r/pull/2";
        Ok(vec![DefectCandidate::filed(START - 19 * DAY, Some(url))])
    };
    let of = |events: &[Event], defects| read_with(&plan, events, &queue_metrics(), Some(defects));
    let unread = of(&merges(), Err("no credential".to_owned()));
    missing(&unread, K, "defect issues not read: no credential");
    assert!(!unread.clean());
    let late: Vec<Event> = merges().into_iter().skip(2).collect();
    missing(&of(&late, defect()), K, "merge records start at");
    missing(&of(&[], defect()), K, "merge records are empty");
    let old = pull_events(1, START - 40 * DAY, START - 22 * DAY, false);
    missing(&of(&old, defect()), K, "no pull request");
}

#[test]
#[trace("FR-095-AC-8")]
fn another_batch_state_starts_only_the_queue_over() {
    let desk = busy_queue();
    let mut metrics = queue_metrics();
    metrics["metrics"][3] =
        json!({"id": "KPI", "title": "t", "reading": "landed_tickets", "tolerance": 0.25});
    let mut before = read_with(&desk.plan, &[], &metrics, None);
    before.at = time_text(START - DAY);
    for index in [0, 3] {
        before.metrics[index].baseline = Some(Mark {
            value: 2.0,
            at: before.at.clone(),
        });
    }
    let baselines = |metrics: &Json| {
        let (report, extent) = report(&desk.plan, &[]);
        let declared = declaration(metrics).unwrap();
        let facts = Facts::new(&report, &extent, &desk.plan, &[], &declared);
        let before = std::slice::from_ref(&before);
        let reading = compute("p", &declared, &facts, before, START);
        [0, 3].map(|index: usize| reading.metrics[index].baseline.as_ref().map(|b| b.value))
    };
    assert_eq!(baselines(&metrics), [Some(2.0), Some(2.0)]);
    metrics["landed_batch_state"] = json!("Emptied");
    assert_eq!(baselines(&metrics), [None, Some(2.0)]);
}

#[test]
#[trace("FR-095-AC-7")]
fn a_line_written_before_the_batch_state_existed_reads_back() {
    let old = readings(ReadingKind::Builds, true, 0.25, &[(0, Some(8.0))]);
    let text = serde_json::to_string(&old[0]).unwrap();
    assert!(!text.contains("landed_batch_state"));
    assert_eq!(serde_json::from_str::<Reading>(&text).unwrap(), old[0]);
}
