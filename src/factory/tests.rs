// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::Path;

use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::error::FactoryErrorCode;
use super::event::{
    BuildOutcome, BuildSubject, BuildSubjectKind, Ended, Event, EventId, InterventionOutcome,
    InterventionVerdict, Moved, NewEvent, Origin, Payload, PullMerged, PullOpened, Pushed, Queued,
    ReviewRecorded, ReviewVerdict,
};
use super::fold::{Cut, FoldKind, FoldRules, Replay, ReplayReport, replay};
use super::ingest::{Adapter, Facts, Unreadable, ingest};
use super::log::FactoryLog;
use super::model::{
    CommitId, InterventionId, ItemId, ProgramId, PullRequestRef, Repository, ReviewMethod, Source,
    Subject, Ticket, Timestamp,
};
use crate::flow::FlowError;
use crate::flow::fsl::{Evaluation, Job, Verdict};
use crate::flow::pack::{FactValue, Pack};
use crate::plan::document::Plan;
use crate::plan::lifecycle::Lifecycle;
use crate::plan::rules::{KindRules, RuleRunner};

mod advance_tests;
mod fold_perf;

type Move<'a> = (&'a str, &'a str, &'a str, Option<&'a str>);

/// Writes a pack and its lifecycle into `dir`, and loads them.
fn pack(
    dir: &Path,
    id: &str,
    states: &[&str],
    moves: &[Move<'_>],
    operations: &Value,
    late: &Value,
) -> KindRules {
    std::fs::create_dir_all(dir).unwrap();
    let write = |name: &str, value: &Value| {
        std::fs::write(dir.join(name), serde_json::to_string_pretty(value).unwrap()).unwrap();
    };
    write(
        "lifecycle.json",
        &json!({
            "format": "lifecycle/1",
            "id": id,
            "title": id,
            "states": states,
            "moves": moves.iter().map(|(from, to, operation, guard)| json!({
                "from": from, "to": to, "operation": operation, "guard": guard,
            })).collect::<Vec<_>>(),
        }),
    );
    write("limits.json", &json!({"source": "test", "values": {}}));
    std::fs::write(dir.join("model.fsl"), "").unwrap();
    std::fs::write(dir.join("rules.fsl"), "").unwrap();
    write(
        "pack.json",
        &json!({
            "format": "flow-rule-pack/2",
            "lifecycle": id,
            "lifecycle_file": "lifecycle.json",
            "process": "PROC",
            "domain": "test/domain",
            "model": "model.fsl",
            "rules_file": "rules.fsl",
            "limits_file": "limits.json",
            "limit_type": "Limit",
            "limit_population": "limits",
            "limit_field": "amount",
            "fact_types": {"boolean": "true or false"},
            "rules": [{
                "clause": "MergeNeedsReview",
                "title": "A merged change has a review with its findings resolved",
                "type": "MergeNeedsReviewFacts",
                "population": "mergeNeedsReview",
                "facts": {
                    "merged": "boolean",
                    "review_recorded": "boolean",
                    "findings_resolved": "boolean"
                }
            }],
            "operations": operations,
            "late_discovery": late,
        }),
    );
    let pack = Pack::load(dir).unwrap();
    let lifecycle = Lifecycle::load(&pack).unwrap();
    KindRules { pack, lifecycle }
}

fn change_rules(dir: &Path, with_late: bool) -> KindRules {
    let late = if with_late {
        json!([{
            "operation": "observe_merge",
            "from": ["Planned", "Ready", "Building", "InReview", "Fixing", "Blocked"],
            "to": "Merged",
            "on": ["repo.pull_merged", "controller.merge_observed"],
            "sets": {"merged": true}
        }])
    } else {
        json!([])
    };
    pack(
        dir,
        "T-CHANGE",
        &[
            "Planned", "Ready", "Building", "InReview", "Fixing", "Merged", "Closed", "Blocked",
        ],
        &[
            ("Planned", "Ready", "approve_queue", None),
            ("Ready", "Building", "start_build", None),
            ("Building", "InReview", "freeze_for_review", None),
            ("InReview", "Fixing", "record_findings", None),
            ("Fixing", "InReview", "refreeze", None),
            ("InReview", "Merged", "merge", Some("MergeNeedsReview")),
            ("Merged", "Closed", "close", None),
            ("Building", "Blocked", "block", None),
            ("InReview", "Blocked", "block", None),
            ("Blocked", "Building", "unblock", None),
            ("Blocked", "InReview", "unblock", None),
        ],
        &json!({
            "start_build": {"on": ["repo.pull_opened"]},
            "freeze_for_review": {"on": [{"event": "repo.draft_changed", "payload": {"draft": false}}]},
            "record_findings": {"on": [{"event": "review.review_recorded", "payload": {"verdict": "findings"}}]},
            "refreeze": {"on": ["repo.pushed"]},
            "merge": {"sets": {"merged": true}, "when": {"merged": true}, "on": ["repo.pull_merged"]},
            "close": {"when": {"merged": true, "closed": true}, "on": ["tracker.ticket_closed"]},
            "block": {"on": ["tracker.blocker_added"]},
            "unblock": {"returns_to_previous": true, "on": ["tracker.blocker_removed"]},
        }),
        &late,
    )
}

fn batch_rules(dir: &Path) -> KindRules {
    pack(
        dir,
        "T-BATCH",
        &["Planned", "Testing", "Landing", "Landed"],
        &[
            ("Planned", "Testing", "start_test", None),
            ("Testing", "Landing", "pass_test", None),
            ("Landing", "Landed", "land", None),
        ],
        &json!({
            "start_test": {"on": ["build.queued"]},
            "pass_test": {"on": [{"event": "build.ended", "payload": {"outcome": "succeeded"}}]},
            "land": {"when": {"all_members_merged": true}, "on": ["repo.pull_merged"]},
        }),
        &json!([{
            "operation": "observe_land",
            "from": ["Planned", "Testing", "Landing"],
            "to": "Landed",
            "when": {"all_members_merged": true},
            "on": ["repo.pull_merged"],
            "sets": {"landed": true}
        }]),
    )
}

fn group_rules(dir: &Path) -> KindRules {
    pack(
        dir,
        "T-GROUP",
        &["Forming", "Passed", "Landed"],
        &[
            ("Forming", "Passed", "pass_test", None),
            ("Passed", "Landed", "land", None),
        ],
        &json!({
            "pass_test": {"on": [{"event": "build.ended", "payload": {"outcome": "succeeded"}}]},
            "land": {"when": {"all_members_merged": true}, "on": ["repo.pull_merged"]},
        }),
        &json!([{
            "operation": "observe_land",
            "from": ["Forming", "Passed"],
            "to": "Landed",
            "when": {"all_members_merged": true},
            "on": ["repo.pull_merged"]
        }]),
    )
}

fn build_rules(dir: &Path) -> KindRules {
    pack(
        dir,
        "T-BUILD",
        &[
            "Queued",
            "Admitted",
            "Running",
            "Succeeded",
            "Failed",
            "TimedOut",
            "Abandoned",
            "Cancelled",
        ],
        &[
            ("Queued", "Admitted", "admit", None),
            ("Admitted", "Running", "start", None),
            ("Running", "Succeeded", "finish_success", None),
            ("Running", "Failed", "finish_failure", None),
            ("Running", "TimedOut", "finish_timeout", None),
            ("Queued", "Abandoned", "abandon", None),
            ("Admitted", "Abandoned", "abandon", None),
            ("Queued", "Cancelled", "cancel", None),
            ("Admitted", "Cancelled", "cancel", None),
            ("Running", "Cancelled", "cancel", None),
        ],
        &json!({
            "admit": {"on": ["build.admitted"]},
            "start": {"on": ["build.started"]},
            "finish_success": {"on": [{"event": "build.ended", "payload": {"outcome": "succeeded"}}]},
            "finish_failure": {"on": [{"event": "build.ended", "payload": {"outcome": "failed", "ran": true}}]},
            "finish_timeout": {"on": [{"event": "build.ended", "payload": {"outcome": "timed_out"}}]},
            "abandon": {"on": [{"event": "build.ended", "payload": {"outcome": "failed", "ran": false}}]},
            "cancel": {"on": [{"event": "build.ended", "payload": {"outcome": "cancelled"}}]},
        }),
        &json!([]),
    )
}

fn review_rules(dir: &Path) -> KindRules {
    pack(
        dir,
        "T-REVIEW",
        &[
            "Requested",
            "WithFindings",
            "Clean",
            "Disposed",
            "Superseded",
        ],
        &[
            ("Requested", "WithFindings", "record_with_findings", None),
            ("Requested", "Clean", "record_clean", None),
            ("WithFindings", "Disposed", "dispose", None),
            ("WithFindings", "Superseded", "supersede", None),
            ("Clean", "Superseded", "supersede", None),
        ],
        &json!({
            "record_with_findings": {"on": [{"event": "review.review_recorded", "payload": {"verdict": "findings"}}]},
            "record_clean": {"on": [{"event": "review.review_recorded", "payload": {"verdict": "clean"}}]},
            "dispose": {"on": ["review.disposition_recorded"]},
            "supersede": {"on": ["repo.pushed"]},
        }),
        &json!([]),
    )
}

fn intervention_rules(dir: &Path) -> KindRules {
    pack(
        dir,
        "T-INTERVENTION",
        &["Applied", "Helped", "DidNot", "NotYet"],
        &[
            ("Applied", "Helped", "judge_helped", None),
            ("Applied", "DidNot", "judge_not_helped", None),
            ("Applied", "NotYet", "judge_not_yet", None),
        ],
        &json!({
            "judge_helped": {"on": [{"event": "factory.intervention_outcome", "payload": {"verdict": "helped"}}]},
            "judge_not_helped": {"on": [{"event": "factory.intervention_outcome", "payload": {"verdict": "did_not"}}]},
            "judge_not_yet": {"on": [{"event": "factory.intervention_outcome", "payload": {"verdict": "not_yet_measurable"}}]},
        }),
        &json!([]),
    )
}

/// Answers the one rule the fixture packs have the way the real rule reads: a merged change has a
/// review with its findings resolved.
struct Guards;

impl RuleRunner for Guards {
    fn run(&self, _: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        let flag = |job: &Job<'_>, name: &str| {
            matches!(job.facts.get(name), Some(FactValue::Boolean(true)))
        };
        Ok(jobs
            .iter()
            .map(|job| {
                let holds = !flag(job, "merged")
                    || (flag(job, "review_recorded") && flag(job, "findings_resolved"));
                Evaluation {
                    verdict: if holds {
                        Verdict::Holds
                    } else {
                        Verdict::Broken
                    },
                    witness: Vec::new(),
                    cause: None,
                }
            })
            .collect())
    }
}

/// A plan: changes T-1 and T-2 in batch B-1, which is the only member of group G-1; and T-3
/// alone.
pub(crate) fn plan() -> Plan {
    let status = |lifecycle: &str, state: &str| json!({"lifecycle": lifecycle, "state": state, "since_ms": 0});
    serde_json::from_value(json!({
        "changes": [
            {"ticket": "T-1", "repository": "o/r", "status": status("T-CHANGE", "Planned")},
            {"ticket": "T-2", "repository": "o/r", "status": status("T-CHANGE", "Planned")},
            {"ticket": "T-3", "repository": "o/r", "status": status("T-CHANGE", "Planned")},
        ],
        "batches": [
            {"name": "B-1", "repository": "o/r", "members": ["T-1", "T-2"], "status": status("T-BATCH", "Planned")},
        ],
        "landing_groups": [
            {"name": "G-1", "repository": "o/r", "members": [{"batch": "B-1", "joined_ms": 0}],
             "status": status("T-GROUP", "Forming")},
        ],
    }))
    .unwrap()
}

struct World {
    _dir: tempfile::TempDir,
    rules: FoldRules,
    plan: Plan,
}

fn world_with(with_late: bool) -> World {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let rules = FoldRules::new()
        .with(
            FoldKind::Change,
            change_rules(&root.join("change"), with_late),
        )
        .with(FoldKind::Batch, batch_rules(&root.join("batch")))
        .with(FoldKind::LandingGroup, group_rules(&root.join("group")))
        .with(FoldKind::Build, build_rules(&root.join("build")))
        .with(FoldKind::Review, review_rules(&root.join("review")))
        .with(
            FoldKind::Intervention,
            intervention_rules(&root.join("intervention")),
        );
    World {
        _dir: dir,
        rules,
        plan: plan(),
    }
}

fn world() -> World {
    world_with(true)
}

#[test]
#[trace("FR-091-AC-13")]
fn forecast_excludes_a_batch_only_after_its_landing_is_known() {
    let fixture = world();
    let input = Replay {
        rules: &fixture.rules,
        plan: &fixture.plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    let facts = [
        opened("repo:o1", 1, 1, "T-1", "h1"),
        opened("repo:o2", 2, 2, "T-2", "h2"),
        merged("repo:m1", 3, 1),
        merged("repo:m2", 4, 2),
    ];
    let batch = ItemId::new("B-1").unwrap();
    let at =
        |t| super::forecast::forecast(&input, &[], &facts, secs(t), 17, 1000, (&[], None)).unwrap();
    assert!(at(3).items.contains_key(&batch));
    let issued = at(4);
    assert!(!issued.items.contains_key(&batch));
    assert!(issued.items.contains_key(&ItemId::new("T-1").unwrap()));
    assert!(!fixture.plan.status("B-1").unwrap().ended);
}

/// Neither ticket's end is in the plan yet: one was cancelled and brings nothing, one is done.
#[test]
#[trace("FR-100-AC-8")]
fn a_goal_counts_a_ticket_the_log_saw_cancelled_as_not_delivered() {
    use super::event::Empty;
    use super::forecast::{Finish, forecast};

    let fixture = world();
    let dir = tempfile::tempdir().unwrap();
    let change = pack(
        dir.path(),
        "T-CHANGE",
        &["Planned", "Closed", "Cancelled"],
        &[
            ("Planned", "Closed", "close", None),
            ("Planned", "Cancelled", "drop", None),
        ],
        &json!({
            "close": {"on": ["tracker.ticket_closed"]},
            "drop": {"cancels": true, "on": ["repo.pull_opened"]},
        }),
        &json!([]),
    );
    let rules = fixture.rules.with(FoldKind::Change, change);
    let mut plan = fixture.plan.clone();
    plan.batches.clear();
    plan.landing_groups.clear();
    plan.delivery = serde_json::from_value(json!({
        "deliverables":[
            {"name":"lost", "title":"Lost", "done_when":"it is there"},
            {"name":"made", "title":"Made", "done_when":"it is there"}
        ],
        "delivers":[
            {"ticket":"T-1", "deliverable":"lost"},
            {"ticket":"T-2", "deliverable":"made"}
        ],
        "milestones":[{"name":"both", "title":"Both",
            "contents":[{"deliverable":"lost"}, {"deliverable":"made"}],
            "release":{"version":"1.0", "ticket":"T-1"}}]
    }))
    .unwrap();
    let input = Replay {
        rules: &rules,
        plan: &plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    let facts = [
        opened("repo:o1", 1, 1, "T-1", "h1"),
        event(
            "tracker:c2",
            2,
            Subject::Change(ticket("T-2")),
            Payload::TrackerTicketClosed(Empty {}),
        ),
    ];
    let issued = forecast(&input, &[], &facts, secs(3), 17, 1000, (&[], None)).unwrap();
    assert!(!plan.status("T-1").unwrap().ended && !plan.status("T-2").unwrap().ended);
    let goals: Vec<_> = issued
        .goals
        .iter()
        .map(|goal| match &goal.finish {
            Finish::NoEstimate { reason, .. } => (goal.name.as_str(), reason.contains("lost")),
            other @ Finish::Range { .. } => panic!("{}: {other:?}", goal.name),
        })
        .collect();
    assert_eq!(goals, [("lost", true), ("both", true), ("both", true)]);

    // An earlier forecast of both is compared with the one that is done.
    let earlier = earlier_forecast("e", 0, ["T-1", "T-2"], [1000; 3]);
    let next = forecast_after(&input, &facts, secs(3000), &[earlier]);
    assert_eq!((next.track[0].items, next.track[0].inside), (1, 0));
}

/// A forecast of the past with one range for these items, in seconds.
fn earlier_forecast<'a>(
    id: &str,
    as_of: i64,
    items: impl IntoIterator<Item = &'a str>,
    [low, median, high]: [i64; 3],
) -> super::forecast::Issued {
    let range = json!({"low_ms":low * 1000, "median_ms":median * 1000, "high_ms":high * 1000});
    let finish = json!({"kind":"range", "range":range, "samples":3, "chain":[]});
    let items: std::collections::BTreeMap<_, _> =
        items.into_iter().map(|item| (item, &finish)).collect();
    serde_json::from_value(json!({
        "format":"forecast-issued/1", "id":id, "program":"P", "plan_revision":1,
        "cutoff":secs(as_of), "as_of":secs(as_of), "model_version":3, "seed":1, "runs":1000,
        "resources":[], "order":[], "items":items, "chain":[]
    }))
    .unwrap()
}

fn forecast_after(
    input: &Replay<'_>,
    facts: &[Event],
    as_of: Timestamp,
    earlier: &[super::forecast::Issued],
) -> super::forecast::Issued {
    let model = super::forecast::ForecastModel {
        order: &[],
        scenario: None,
        operations: false,
        added: None,
    };
    super::forecast::forecast_for_model(input, &[], facts, as_of, 17, 1000, model, earlier).unwrap()
}

/// Ten tickets took twice the time that they were given.
#[test]
#[trace("FR-103-AC-1", "FR-103-AC-4", "FR-103-AC-6", "FR-103-AC-8")]
fn a_forecast_and_what_follows_from_it_move_by_the_error_of_earlier_ones() {
    use super::forecast::{Finish, Issued};

    const SIDE: i64 = 20;
    const NOW: i64 = 20_000_000;
    let (mut fixture, mut facts) = open_tickets(3, None);
    let done: Vec<_> = (1..=11).map(|n| format!("D-{n}")).collect();
    for ticket in &done {
        let mut change = fixture.plan.changes[0].clone();
        change.ticket.clone_from(ticket);
        fixture.plan.changes.push(change);
        for (n, (op, from, to)) in [
            ("approve_queue", "Planned", "Ready"),
            ("start_build", "Ready", "Building"),
            ("freeze_for_review", "Building", "InReview"),
            ("merge", "InReview", "Merged"),
            ("close", "Merged", "Closed"),
        ]
        .into_iter()
        .enumerate()
        {
            let at = 1 + 4 * i64::try_from(n).unwrap();
            facts.push(plan_move(
                &format!("plan:P:{ticket}:{n}"),
                at,
                ticket,
                op,
                from,
                to,
            ));
        }
    }
    fixture.plan.delivery = serde_json::from_value(json!({
        "deliverables":[{"name":"base", "title":"Base", "done_when":"it is there"}],
        "delivers":[{"ticket":"W-1", "deliverable":"base"}, {"ticket":"W-2", "deliverable":"base"}],
        "targets":[
            {"name":"near", "title":"Near", "on":{"deliverable":"base"}, "by":"1970-01-01T08:03:20Z"},
            {"name":"twice", "title":"Twice", "on":{"deliverable":"base"}, "by":"1970-01-01T10:33:20Z"}
        ]
    }))
    .unwrap();
    // Closed at 17 seconds, sixteen after a forecast that gave them eight. One is still open.
    let names = || done.iter().map(String::as_str).chain(["W-3"]);
    let voided = super::event::ForecastVoided {
        item: ItemId::new("D-11").unwrap(),
    };
    let first = earlier_forecast("first", 1000, names(), [8000, 9000, 10_000]);
    let voided = Payload::FactoryForecastVoided(voided);
    facts.push(event(
        "void",
        18,
        Subject::Forecast(first.id.clone()),
        voided,
    ));
    let mut other = earlier_forecast("other", 0, names(), [1000; 3]);
    other.model_version = 2;
    let earlier = [
        other,
        earlier_forecast("again", 2000, names(), [17_000; 3]),
        first,
    ];

    // The events are seconds apart, which is too short to learn from.
    for fact in &mut facts {
        let later = |at: Timestamp| Timestamp::from_millis(at.millis() * 1000).unwrap();
        fact.observed_time = later(fact.observed_time);
        fact.fact.event_time = fact.fact.event_time.map(later);
    }
    let input = Replay {
        rules: &fixture.rules,
        plan: &fixture.plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    let before = forecast_after(&input, &facts, secs(20_000), &[]);
    let after = forecast_after(&input, &facts, secs(20_000), &earlier);
    // The slow tickets are among the samples since.
    let mut slower = earlier.clone();
    slower[2].pace_ms = before.pace_ms.map(|pace| pace / 2);
    let learned = forecast_after(&input, &facts, secs(20_000), &slower);
    assert_eq!(learned.track[0].items, 11);
    assert_eq!(learned.track[0].shift_basis_points, 10_000);
    assert!(before.uncorrected.is_empty());
    assert_eq!((before.track[0].items, before.track[0].needed), (0, 10));
    let track = after.track[0];
    assert_eq!((track.items, track.inside), (11, 0));
    assert_eq!(
        (track.shift_basis_points, track.widen_basis_points),
        (20_000, 10_000)
    );
    assert_eq!(after.track[1].items, 0);

    let twice = |ms: i64| NOW + 2 * (ms - NOW);
    let median = |finish: &Finish| match finish {
        Finish::Range { range, .. } => range.median_ms,
        other @ Finish::NoEstimate { .. } => panic!("{other:?}"),
    };
    for (item, finish) in &before.items {
        assert!(median(finish) > NOW, "{item}");
        assert_eq!(median(&after.items[item]), twice(median(finish)), "{item}");
        assert_eq!(after.uncorrected[item].median_ms, median(finish), "{item}");
        let start = |of: &Issued| of.starts[item].high_ms;
        assert_eq!(start(&after), twice(start(&before)), "{item}");
    }
    let goal = |of: &Issued| median(&of.goals[0].finish);
    // A range narrower than a tenth of its lead time is spread to that, so the later of two tickets is
    // a little later.
    let near = |ms: i64, other: i64| (0..=(other - NOW) / SIDE).contains(&(ms - other));
    assert!(
        near(goal(&after), twice(goal(&before))),
        "{:?}",
        after.goals
    );
    let chance = |of: &Issued, target: usize| of.targets[target].chance_basis_points.unwrap();
    assert!(
        chance(&before, 0) > 0 && chance(&before, 0) < 10_000,
        "{:?}",
        before.targets
    );
    assert!(chance(&after, 0) < chance(&before, 0));
    assert!(
        chance(&after, 1) > 0 && chance(&after, 1) < 10_000,
        "{:?}",
        after.targets
    );

    // A comparison moves the plan as it is, and every other, in the same way.
    let question =
        serde_json::from_value(json!({"about":{"deliverable":"base"}, "plans":[{"name":"Same"}]}))
            .unwrap();
    let ask = |earlier: &[Issued]| {
        super::forecast::compare(
            &input,
            &[],
            &facts,
            secs(20_000),
            (17, 1000),
            &question,
            false,
            earlier,
        )
        .unwrap()
    };
    let (plain, moved) = (ask(&[]), ask(&earlier));
    for (plain, moved) in plain.plans.iter().zip(&moved.plans) {
        assert!(near(median_of(moved), twice(median_of(plain))), "{moved:?}");
    }
}

#[test]
#[trace("FR-091-AC-1", "FR-091-AC-2", "FR-091-AC-6")]
fn forecast_duplicate_hosts_do_not_turn_two_journeys_into_three() {
    use super::forecast::{Finish, forecast};
    use super::model::HostName;

    let mut fixture = world();
    fixture.plan.batches.clear();
    fixture.plan.landing_groups.clear();
    let mut target = fixture.plan.changes[0].clone();
    target.ticket = "T-4".into();
    target.status.state = "Ready".into();
    fixture.plan.changes.push(target);
    let input = Replay {
        rules: &fixture.rules,
        plan: &fixture.plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    let mut facts = Vec::new();
    for i in 1..=3 {
        let ticket = format!("T-{i}");
        for (n, (op, from, to)) in [
            ("approve_queue", "Planned", "Ready"),
            ("start_build", "Ready", "Building"),
            ("freeze_for_review", "Building", "InReview"),
            ("merge", "InReview", "Merged"),
            ("close", "Merged", "Closed"),
        ]
        .into_iter()
        .enumerate()
        {
            let step = i64::try_from(n).unwrap();
            let mut fact = plan_move(
                &format!("plan:P:{i}:{n}"),
                1 + i * step,
                &ticket,
                op,
                from,
                to,
            );
            facts.push(fact.clone());
            fact.fact.host = Some(HostName::new("other").unwrap());
            facts.push(fact);
        }
        let output = forecast(&input, &[], &facts, secs(20), 17, 1000, (&[], None)).unwrap();
        let finish = &output.items[&ItemId::new("T-4").unwrap()];
        if i < 3 {
            assert!(
                matches!(finish,Finish::NoEstimate{found,needed:3,..} if *found==usize::try_from(i).unwrap()),
                "{finish:?}"
            );
        } else {
            let Finish::Range { range, samples, .. } = finish else {
                panic!("{finish:?}")
            };
            assert_eq!(*samples, 3);
            assert_eq!(
                (range.low_ms, range.median_ms, range.high_ms),
                (24000, 28000, 32000)
            );
        }
    }
}

/// Open tickets `W-1` to `W-n` in one lane, or none, and three finished ones that give durations.
fn open_tickets(count: usize, lane: Option<&str>) -> (World, Vec<Event>) {
    let mut fixture = world();
    fixture.plan.batches.clear();
    fixture.plan.landing_groups.clear();
    for number in 1..=count {
        let mut open = fixture.plan.changes[0].clone();
        open.ticket = format!("W-{number}");
        open.status.state = "Building".into();
        open.status.lane = lane.map(str::to_owned);
        fixture.plan.changes.push(open);
    }
    let mut facts = Vec::new();
    for i in 1..=3 {
        for (n, (op, from, to)) in [
            ("approve_queue", "Planned", "Ready"),
            ("start_build", "Ready", "Building"),
            ("freeze_for_review", "Building", "InReview"),
            ("merge", "InReview", "Merged"),
            ("close", "Merged", "Closed"),
        ]
        .into_iter()
        .enumerate()
        {
            let (at, id) = (1 + i * i64::try_from(n).unwrap(), format!("plan:P:{i}:{n}"));
            facts.push(plan_move(&id, at, &format!("T-{i}"), op, from, to));
        }
    }
    (fixture, facts)
}

fn asked(
    (world, facts): &(World, Vec<Event>),
    lanes: &serde_json::Value,
    question: &serde_json::Value,
) -> Result<super::forecast::Comparison, super::error::FactoryError> {
    let input = Replay {
        rules: &world.rules,
        plan: &world.plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    let lanes: Vec<crate::program_review::LaneRef> = serde_json::from_value(lanes.clone()).unwrap();
    let question = serde_json::from_value(question.clone()).unwrap();
    super::forecast::compare(
        &input,
        &lanes,
        facts,
        secs(20),
        (17, 1000),
        &question,
        false,
        &[],
    )
}

fn median_of(column: &super::forecast::Column) -> i64 {
    match &column.finish {
        super::forecast::Finish::Range { range, .. } => range.median_ms,
        other @ super::forecast::Finish::NoEstimate { .. } => panic!("{}: {other:?}", column.name),
    }
}

/// One worker has six open tickets, of which two wait for two others.
#[test]
#[trace("FR-101-AC-1", "FR-101-AC-3", "FR-101-AC-4", "FR-101-AC-5")]
fn a_comparison_says_what_more_workers_bring_and_where_needs_hold_the_work() {
    use super::forecast::Constraint;

    let mut fixture = open_tickets(6, None);
    fixture.0.plan.delivery = serde_json::from_value(json!({
        "deliverables":[
            {"name":"base", "title":"Base", "done_when":"it is there"},
            {"name":"top", "title":"Top", "done_when":"it is there"}
        ],
        "delivers":[
            {"ticket":"W-1", "deliverable":"base"}, {"ticket":"W-2", "deliverable":"base"},
            {"ticket":"W-3", "deliverable":"top"}, {"ticket":"W-4", "deliverable":"top"},
            {"ticket":"W-5", "deliverable":"top"}, {"ticket":"W-6", "deliverable":"top"}
        ],
        "needs":[
            {"ticket":"W-5", "deliverable":"base", "why":{"kind":"deliverable","kind_revision":1,"subject":{"deliverable":"base","level":"in_place"},"note":"it stands on it"}},
            {"ticket":"W-6", "deliverable":"base", "why":{"kind":"deliverable","kind_revision":1,"subject":{"deliverable":"base","level":"in_place"},"note":"it stands on it"}}
        ],
        "milestones":[{"name":"all", "title":"All", "contents":[{"deliverable":"base"}, {"deliverable":"top"}]}],
        "targets":[{"name":"fair", "title":"Fair", "on":{"milestone":"all"}, "by":"1970-01-01T00:00:37Z"}]
    }))
    .unwrap();
    let lanes = json!([{"address":"h:s:w", "slots":1}]);
    let ask = |question| asked(&fixture, &lanes, &question);
    let plans = json!([
        {"name":"The same"},
        {"name":"Two more", "add":{"workers":2}},
        {"name":"A faster worker", "lane_slots":{"h:s:w":3}},
        {"name":"Late start", "order":["W-3", "W-4", "W-1", "W-2"]}
    ]);
    let told = ask(json!({"about":{"target":"fair"}, "plans":plans})).unwrap();
    assert_eq!(
        told,
        ask(json!({"about":{"target":"fair"}, "plans":plans})).unwrap()
    );
    let [now, same, more, slots, late] = told.plans.as_slice() else {
        panic!("{:?}", told.plans);
    };
    // The same capacity and order give the same replays.
    assert_eq!((&same.finish, same.sooner_ms), (&now.finish, Some(0)));
    assert!(now.waits[&Constraint::Lane] > 9_000, "{now:?}");
    assert!(median_of(more) < median_of(now));
    assert_eq!(more.sooner_ms, Some(median_of(now) - median_of(more)));
    assert!(more.chance_basis_points > now.chance_basis_points);
    // Two workers beside one do what three slots do.
    assert_eq!(slots.finish, more.finish);
    assert!(late.sooner_ms.unwrap() <= 0, "{late:?}");
    assert!(median_of(&told.needs_only) <= median_of(more));

    let workers = &told.adding[0];
    let enough = workers.enough.unwrap();
    assert_eq!(workers.then, Some(Constraint::Dependency));
    // One fewer is not enough, and many more bring less than a fiftieth of the time left.
    let around = ask(json!({"about":{"target":"fair"}, "plans":[
        {"name":"fewer", "add":{"workers":enough - 1}},
        {"name":"enough", "add":{"workers":enough}},
        {"name":"many", "add":{"workers":50}}
    ]}))
    .unwrap();
    let [now, fewer, few, many] = around.plans.as_slice() else {
        panic!("{:?}", around.plans);
    };
    let little = (median_of(now) - 20_000) / 50;
    assert!(median_of(few) - median_of(many) <= little, "{around:?}");
    assert!(median_of(fewer) - median_of(many) > little, "{around:?}");
    assert_eq!(workers.sooner_ms, few.sooner_ms);
    for (row, reason) in told.adding[1..]
        .iter()
        .zip(["no build machine", "no reviewer"])
    {
        assert!(row.reason.as_deref().unwrap().contains(reason), "{row:?}");
    }
    assert_eq!(told.unknown, ["reviewers of o/r"]);
    let text = told.to_string();
    assert!(
        text.contains("Target fair of P, plan revision 10"),
        "{text}"
    );
    assert!(
        text.contains("what the tickets need from each other hold it"),
        "{text}"
    );

    assert_eq!(ask(json!({})).unwrap().plans.len(), 1);
    for (question, reason) in [
        (json!({"about":{"milestone":"none"}}), "none is not open"),
        (json!({"about":{"target":"none"}}), "no target none"),
        (
            json!({"plans":[{"name":"X", "lane_slots":{"nobody":2}}]}),
            "X: no worker nobody",
        ),
        (
            json!({"plans":[{"name":"X", "add":{"reviewers":1}}]}),
            "X: no reviewer",
        ),
        (
            json!({"plans":[{"name":"X", "add":{"workers":4_000_000}}]}),
            "at most 100",
        ),
    ] {
        let error = ask(question).unwrap_err();
        assert!(error.message.contains(reason), "{error:?}");
    }
}

#[test]
#[trace("FR-101-AC-6")]
fn a_resource_that_does_not_help_names_what_holds_the_work_instead() {
    use super::forecast::{Constraint, Finish};

    // Many workers and one reviewer.
    let roster = json!([
        {"address":"h:s:w", "slots":20},
        {"address":"h:s:r", "slots":1, "binding":{"domain":"o/r", "role":"reviewer"}}
    ]);
    let told = asked(&open_tickets(8, None), &roster, &json!({})).unwrap();
    let [workers, _, reviewers] = told.adding.as_slice() else {
        panic!("{:?}", told.adding);
    };
    assert_eq!(
        (workers.enough, workers.sooner_ms, workers.then),
        (Some(0), Some(0), Some(Constraint::Reviewer))
    );
    assert!(reviewers.enough.unwrap() > 1 && reviewers.sooner_ms.unwrap() > 0);
    assert_eq!(reviewers.then, Some(Constraint::Dependency));
    let text = told.to_string();
    assert!(
        text.contains("More workers bring little: reviewers hold it."),
        "{text}"
    );

    // One worker and one reviewer hold the work together, and more of one leaves the other.
    let both = json!([
        {"address":"h:s:w", "slots":1},
        {"address":"h:s:r", "slots":1, "binding":{"domain":"o/r", "role":"reviewer"}}
    ]);
    let told = asked(&open_tickets(8, None), &both, &json!({})).unwrap();
    assert_eq!(told.adding[0].then, Some(Constraint::Reviewer));
    assert_eq!(told.adding[2].then, Some(Constraint::Lane));

    // Every ticket is assigned to one worker, and no other may take it.
    let one = json!([{"address":"h:s:w", "slots":1}]);
    let told = asked(&open_tickets(8, Some("h:s:w")), &one, &json!({})).unwrap();
    assert_eq!(
        (told.adding[0].enough, told.adding[0].then),
        (Some(0), Some(Constraint::Lane))
    );
    let text = told.to_string();
    assert!(
        text.contains("the tickets wait for particular workers"),
        "{text}"
    );

    // Without history there is no finish, and nothing to say about more of anything.
    let (world, _) = open_tickets(2, None);
    let told = asked(&(world, Vec::new()), &one, &json!({"plans":[{"name":"X"}]})).unwrap();
    assert!(
        told.plans
            .iter()
            .all(|column| matches!(column.finish, Finish::NoEstimate { .. }))
    );
    assert!(told.adding.is_empty());
}

/// The same work with a worker that the schedule knows, and without one.
#[test]
#[trace("FR-102-AC-1", "FR-102-AC-5", "FR-102-AC-6")]
fn a_forecast_says_where_its_inputs_come_from_and_waits_once_for_a_worker() {
    use super::forecast::{Basis, Finish, Issued, forecast};
    use super::model::{Coverage, LaneName};

    let (mut fixture, mut facts) = open_tickets(1, None);
    fixture.plan.changes.last_mut().unwrap().status.state = "Ready".into();
    let input = Replay {
        rules: &fixture.rules,
        plan: &fixture.plan,
        program: "P",
        plan_revision: 10,
        runner: &Guards,
    };
    let lane = Subject::Lane(LaneName::new("h:s:w").unwrap());
    let quiet = Payload::LaneWentQuiet(super::event::Empty {});
    facts.push(event("lane:quiet", 19, lane, quiet));
    let lanes: Vec<crate::program_review::LaneRef> = serde_json::from_value(json!([
        {"address":"h:s:w", "slots":2}, {"address":"h:s:gone"}, {"address":"other:s:w"}
    ]))
    .unwrap();
    let run =
        |lanes: &[_]| forecast(&input, lanes, &facts, secs(20), 17, 1000, (&[], None)).unwrap();
    let end = |record: &Issued| match &record.items[&ItemId::new("W-1").unwrap()] {
        Finish::Range { range, .. } => range.median_ms,
        other @ Finish::NoEstimate { .. } => panic!("{other:?}"),
    };
    let (with, without) = (run(&lanes), run(&[]));
    // The samples waited one, two and three seconds before a worker took them.
    assert_eq!(end(&without) - end(&with), 2000);

    let workers = with.workers.as_ref().unwrap();
    assert_eq!((workers.roster, workers.seen), (3, 1));
    assert_eq!(workers.left_out, ["h:s:gone"]);
    assert_eq!(without.workers, None);
    let basis = |name: &str| {
        let row = with.resources.iter().find(|row| row.name == name);
        row.and_then(|row| row.basis)
    };
    assert_eq!(basis("h:s:w"), Some(Basis::Measured));
    assert_eq!(basis("other:s:w"), Some(Basis::Set));
    assert_eq!(basis("h:s:gone"), None);
    for row in with.resources.iter().chain(&without.resources) {
        let unknown = row.coverage == Coverage::Unknown;
        assert_eq!(row.basis == Some(Basis::Unknown), unknown, "{row:?}");
    }

    let mut old = serde_json::to_value(&with).unwrap();
    old.as_object_mut().unwrap().remove("workers");
    for row in old["resources"].as_array_mut().unwrap() {
        row.as_object_mut().unwrap().remove("basis");
    }
    let old: Issued = serde_json::from_value(old).unwrap();
    assert!(old.workers.is_none() && old.resources.iter().all(|row| row.basis.is_none()));
}

impl World {
    fn replay(&self, events: &[Event]) -> ReplayReport {
        self.replay_cut(events, Cut::default())
    }

    fn replay_cut(&self, events: &[Event], cut: Cut) -> ReplayReport {
        replay(
            &Replay {
                rules: &self.rules,
                plan: &self.plan,
                program: "p",
                plan_revision: 10,
                runner: &Guards,
            },
            events,
            cut,
        )
    }
}

fn secs(seconds: i64) -> Timestamp {
    Timestamp::from_millis(seconds * 1000).unwrap()
}

fn event(id: &str, at: i64, subject: Subject, payload: Payload) -> Event {
    let source = payload.kind().source();
    let id = id.strip_prefix(&format!("{source}:")).unwrap_or(id);
    Event {
        fact: NewEvent::exact(id, secs(at), subject, payload).unwrap(),
        observed_time: secs(at),
    }
}

fn pr(number: u64) -> PullRequestRef {
    PullRequestRef {
        repository: Repository::new("o/r").unwrap(),
        number,
    }
}

fn head(text: &str) -> CommitId {
    CommitId::new(text).unwrap()
}

fn ticket(text: &str) -> Ticket {
    Ticket::new(text).unwrap()
}

fn opened(id: &str, at: i64, number: u64, owner: &str, commit: &str) -> Event {
    event(
        id,
        at,
        Subject::PullRequest(pr(number)),
        Payload::RepoPullOpened(PullOpened {
            ticket: Some(ticket(owner)),
            head: head(commit),
            draft: true,
        }),
    )
}

fn pushed(id: &str, at: i64, number: u64, commit: &str) -> Event {
    event(
        id,
        at,
        Subject::PullRequest(pr(number)),
        Payload::RepoPushed(Pushed { head: head(commit) }),
    )
}

fn merged(id: &str, at: i64, number: u64) -> Event {
    event(
        id,
        at,
        Subject::PullRequest(pr(number)),
        Payload::RepoPullMerged(PullMerged {
            merge_commit: head("m"),
            head: head("h"),
        }),
    )
}

fn reviewed(id: &str, at: i64, number: u64, commit: &str, verdict: ReviewVerdict) -> Event {
    event(
        id,
        at,
        Subject::PullRequest(pr(number)),
        Payload::ReviewRecorded(ReviewRecorded {
            pull_request: pr(number),
            head: head(commit),
            method: ReviewMethod::new("code-review").unwrap(),
            verdict,
            findings: u32::from(verdict == ReviewVerdict::Findings),
        }),
    )
}

fn plan_move(id: &str, at: i64, item: &str, operation: &str, from: &str, to: &str) -> Event {
    event(
        id,
        at,
        Subject::Change(ticket(item)),
        Payload::PlanMoved(Moved {
            revision: 1,
            item: ItemId::new(item).unwrap(),
            operation: operation.to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
            guard_not_checked: None,
            r#final: false,
            origin: Origin::Command,
            source: None,
        }),
    )
}

fn subject_of(kind: BuildSubjectKind, id: &str, commit: Option<&str>) -> BuildSubject {
    BuildSubject {
        kind,
        id: ItemId::new(id).unwrap(),
        head: commit.map(head),
        base: None,
    }
}

fn build_ended(
    id: &str,
    at: i64,
    request: &str,
    subjects: Vec<BuildSubject>,
    outcome: BuildOutcome,
    ran: bool,
) -> Event {
    event(
        id,
        at,
        super::event::build_subject("store", request).unwrap(),
        Payload::BuildEnded(Ended {
            subjects,
            outcome,
            ran,
            failure_code: None,
        }),
    )
}

fn build_queued(id: &str, at: i64, request: &str, subjects: Vec<BuildSubject>) -> Event {
    event(
        id,
        at,
        super::event::build_subject("store", request).unwrap(),
        Payload::BuildQueued(Queued {
            subjects,
            class: None,
            units: 1,
            memory_bytes: Some(1),
            queue_position: 0,
        }),
    )
}

fn item<'a>(report: &'a ReplayReport, kind: FoldKind, id: &str) -> &'a super::fold::ItemReport {
    report
        .items
        .iter()
        .find(|item| item.kind == kind && item.id == id)
        .unwrap_or_else(|| panic!("no {kind:?} {id}"))
}

fn state(report: &ReplayReport, kind: FoldKind, id: &str) -> String {
    item(report, kind, id).state.clone()
}

/// The log of program `p` in a relay held in memory.
struct TestLog(std::cell::RefCell<crate::program_store::MemoryStore>);

/// A writer of [`TestLog`].
struct TestWriter<'a>(&'a TestLog);

impl TestLog {
    fn read(&self) -> Result<Vec<Event>, super::error::FactoryError> {
        FactoryLog::new(&mut *self.0.borrow_mut(), &ProgramId::new("p").unwrap()).read()
    }

    fn lock(&self) -> Result<TestWriter<'_>, super::error::FactoryError> {
        Ok(TestWriter(self))
    }
}

impl TestWriter<'_> {
    fn append(
        &mut self,
        facts: Vec<NewEvent>,
        observed: Timestamp,
    ) -> Result<super::log::Appended, super::error::FactoryError> {
        FactoryLog::new(&mut *self.0.0.borrow_mut(), &ProgramId::new("p").unwrap())
            .append(facts, observed)
    }

    fn append_lines(
        &mut self,
        lines: &[&str],
        observed: Timestamp,
    ) -> Result<super::log::Appended, super::error::FactoryError> {
        FactoryLog::new(&mut *self.0.0.borrow_mut(), &ProgramId::new("p").unwrap())
            .append_lines(lines, observed)
    }
}

fn log_in(_dir: &Path) -> TestLog {
    TestLog(std::cell::RefCell::new(
        crate::program_store::MemoryStore::default(),
    ))
}

fn run_ingest(
    log: &TestLog,
    program: &ProgramId,
    adapters: &[&dyn Adapter],
    since: Option<Timestamp>,
    now: Timestamp,
) -> Result<super::ingest::IngestReport, super::error::FactoryError> {
    ingest(
        &mut FactoryLog::new(&mut *log.0.borrow_mut(), program),
        program,
        adapters,
        since,
        now,
    )
}

fn valid_line(id: &str, at: &str) -> Value {
    json!({
        "format": "factory-event/1",
        "id": id,
        "source": "repo",
        "kind": "pushed",
        "subject": {"kind": "pull_request", "id": {"repository": "o/r", "number": 1}},
        "related": [],
        "event_time": at,
        "time_quality": "exact",
        "payload": {"head": "abc"}
    })
}

#[trace("FR-088-AC-1", "FR-089-AC-1", "FR-089-AC-4")]
#[test]
fn an_event_with_an_unknown_field_kind_format_or_payload_is_refused_with_its_code_and_line() {
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let mut unknown_field = valid_line("repo:a", "2026-01-01T00:00:00Z");
    unknown_field["extra"] = json!(1);
    let mut unknown_kind = valid_line("repo:b", "2026-01-01T00:00:00Z");
    unknown_kind["kind"] = json!("exploded");
    let mut unknown_source = valid_line("widget:c", "2026-01-01T00:00:00Z");
    unknown_source["source"] = json!("widget");
    let mut other_format = valid_line("repo:d", "2026-01-01T00:00:00Z");
    other_format["format"] = json!("factory-event/2");
    let mut other_payload = valid_line("repo:e", "2026-01-01T00:00:00Z");
    other_payload["payload"] = json!({"draft": true});
    let mut wrong_type = valid_line("repo:f", "2026-01-01T00:00:00Z");
    wrong_type["payload"] = json!({"head": 5});
    let mut observed = valid_line("repo:g", "2026-01-01T00:00:00Z");
    observed["observed_time"] = json!("2026-01-01T00:00:00Z");
    let mut unknown_subject = valid_line("repo:h", "2026-01-01T00:00:00Z");
    unknown_subject["subject"] = json!({"kind": "widget", "id": "x"});
    let mut too_large = valid_line("repo:i", "2026-01-01T00:00:00Z");
    too_large["payload"] = json!({"head": "x".repeat(70_000)});
    let good = valid_line("repo:ok", "2026-01-01T00:00:00Z");
    let lines: Vec<String> = [
        unknown_field,
        unknown_kind,
        unknown_source,
        other_format,
        other_payload,
        wrong_type,
        observed,
        unknown_subject,
        too_large,
        good,
    ]
    .iter()
    .map(Value::to_string)
    .collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut writer = log.lock().unwrap();
    let report = writer.append_lines(&refs, secs(5)).unwrap();
    let got: Vec<(usize, FactoryErrorCode)> =
        report.refused.iter().map(|r| (r.line, r.error)).collect();
    assert_eq!(
        got,
        vec![
            (1, FactoryErrorCode::UnknownField),
            (2, FactoryErrorCode::UnknownKind),
            (3, FactoryErrorCode::UnknownKind),
            (4, FactoryErrorCode::Format),
            (5, FactoryErrorCode::UnknownField),
            (6, FactoryErrorCode::Payload),
            (7, FactoryErrorCode::UnknownField),
            (8, FactoryErrorCode::UnknownKind),
            (9, FactoryErrorCode::TooLarge),
        ]
    );
    assert_eq!(report.appended.len(), 1, "only the good line is appended");
    let stored = log.read().unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].id.as_str(), "repo:ok");
}

#[trace("FR-088-AC-2")]
#[test]
fn a_fact_read_twice_is_one_event_and_the_same_id_with_another_payload_is_a_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let push = |id: &str, commit: &str, host: Option<&str>| {
        let mut fact = NewEvent::exact(
            id,
            secs(1),
            Subject::PullRequest(pr(1)),
            Payload::RepoPushed(Pushed { head: head(commit) }),
        )
        .unwrap();
        fact.host = host.map(|host| super::model::HostName::new(host).unwrap());
        fact
    };
    let mut writer = log.lock().unwrap();
    let first = writer
        .append(vec![push("o/r#1:pushed:a", "a", Some("titan"))], secs(2))
        .unwrap();
    assert_eq!(first.appended.len(), 1);
    // The same fact from another host and another run is a duplicate.
    let again = writer
        .append(
            vec![
                push("o/r#1:pushed:a", "a", Some("terra")),
                push("o/r#1:pushed:a", "a", None),
            ],
            secs(3),
        )
        .unwrap();
    assert_eq!((again.appended.len(), again.duplicates), (0, 2));
    // Two facts of one record that differ have two ids and are no conflict.
    let changed = writer
        .append(vec![push("o/r#1:pushed:b", "b", None)], secs(4))
        .unwrap();
    assert_eq!((changed.appended.len(), changed.conflicts.len()), (1, 0));
    // The same id with another payload leaves the first and names both.
    let conflict = writer
        .append(vec![push("o/r#1:pushed:a", "zzz", None)], secs(5))
        .unwrap();
    assert_eq!(conflict.conflicts.len(), 1);
    let repeated = writer
        .append(vec![push("o/r#1:pushed:a", "zzz", None)], secs(6))
        .unwrap();
    assert_eq!((repeated.appended.len(), repeated.duplicates), (0, 1));
    let events = log.read().unwrap();
    assert_eq!(events.len(), 3);
    let kept = events
        .iter()
        .find(|e| e.id.as_str() == "repo:o/r#1:pushed:a")
        .unwrap();
    assert_eq!(
        kept.payload,
        Payload::RepoPushed(Pushed { head: head("a") })
    );
    let Payload::LogSourceConflict(conflict) = &events[2].payload else {
        panic!("the third event is the conflict");
    };
    assert_eq!(conflict.first["head"], "a");
    assert_eq!(conflict.other["head"], "zzz");
}

#[trace("FR-088-AC-3")]
#[test]
fn observed_time_is_set_by_the_log_and_a_source_cannot_set_it() {
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let mut writer = log.lock().unwrap();
    let fact = NewEvent::exact(
        "a",
        secs(100),
        Subject::PullRequest(pr(1)),
        Payload::RepoPushed(Pushed { head: head("a") }),
    )
    .unwrap();
    writer.append(vec![fact], secs(500)).unwrap();
    let events = log.read().unwrap();
    assert_eq!(events[0].event_time, Some(secs(100)));
    assert_eq!(events[0].observed_time, secs(500));
    let mut line = valid_line("repo:x", "2026-01-01T00:00:00Z");
    line["observed_time"] = json!("2020-01-01T00:00:00Z");
    let error = NewEvent::parse(&line.to_string()).unwrap_err();
    assert_eq!(error.code, FactoryErrorCode::UnknownField);
}

/// The scenario most replay tests build on: T-1 opened, a clean review, and then a push.
fn story() -> Vec<Event> {
    vec![
        plan_move("plan:p:1:0", 10, "T-1", "approve_queue", "Planned", "Ready"),
        opened("repo:o1", 20, 1, "T-1", "h1"),
        event(
            "repo:d1",
            30,
            Subject::PullRequest(pr(1)),
            Payload::RepoDraftChanged(super::event::DraftChanged { draft: false }),
        ),
        reviewed("review:r1", 40, 1, "h1", ReviewVerdict::Clean),
    ]
}

#[trace("FR-088-AC-4", "FR-089-AC-8")]
#[test]
fn the_same_log_gives_the_same_bytes_and_at_and_known_at_give_the_state_as_known_then() {
    let world = world();
    let mut events = story();
    events.push(merged("repo:m1", 50, 1));
    let one = serde_json::to_string(&world.replay(&events)).unwrap();
    let two = serde_json::to_string(&world.replay(&events)).unwrap();
    assert_eq!(one, two, "the same log gives the same bytes");
    // Events are folded by their times, not by their place in the file.
    let mut reversed = events.clone();
    reversed.reverse();
    let (first, second) = (world.replay(&events), world.replay(&reversed));
    assert_eq!(first.items.len(), second.items.len());
    for (a, b) in first.items.iter().zip(&second.items) {
        assert_eq!((&a.state, &a.facts), (&b.state, &b.facts));
    }
    assert_eq!(first.moves, second.moves);
    let all = world.replay(&events);
    assert_eq!(state(&all, FoldKind::Change, "T-1"), "Merged");
    // As it was at second 35: reviewed not yet, merged not yet.
    let early = world.replay_cut(
        &events,
        Cut {
            at: Some(secs(35)),
            known_at: None,
        },
    );
    assert_eq!(state(&early, FoldKind::Change, "T-1"), "InReview");
    assert_eq!(
        item(&early, FoldKind::Change, "T-1").facts["review_recorded"],
        false
    );
    // The merge was dated 50 but appended at 90: known at 60 it did not exist yet.
    let mut late = events.clone();
    let last = late.last_mut().unwrap();
    last.observed_time = secs(90);
    let known = world.replay_cut(
        &late,
        Cut {
            at: None,
            known_at: Some(secs(60)),
        },
    );
    assert_eq!(state(&known, FoldKind::Change, "T-1"), "InReview");
    let now = world.replay(&late);
    assert_eq!(state(&now, FoldKind::Change, "T-1"), "Merged");
    // A replay writes and caches nothing: the log directory holds what it held.
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    log.lock()
        .unwrap()
        .append(vec![events[1].fact.clone()], secs(1))
        .unwrap();
    let before = std::fs::read_dir(dir.path()).unwrap().count();
    let _ = world.replay(&log.read().unwrap());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), before);
}

#[trace("FR-088-AC-5")]
#[test]
fn a_late_event_changes_the_replay_and_is_listed_with_its_delay() {
    let world = world();
    // Appended after the push at 60, though it happened at 40: the review of h1.
    let events = vec![
        opened("repo:o1", 20, 1, "T-1", "h1"),
        pushed("repo:p2", 60, 1, "h2"),
        reviewed("review:r1", 40, 1, "h1", ReviewVerdict::Clean),
    ];
    let report = world.replay(&events);
    // The review is a fact of h1, and h2 is the head: it covers nothing now.
    assert_eq!(
        item(&report, FoldKind::Change, "T-1").facts["review_recorded"],
        false
    );
    let ordinary = world.replay(&events[..2]);
    assert_eq!(
        item(&ordinary, FoldKind::Change, "T-1").facts["review_recorded"],
        false
    );
    let late_ids: Vec<(&str, i64)> = report
        .late_events
        .iter()
        .map(|late| (late.event.as_str(), late.delay_seconds))
        .collect();
    // The review changed no result, so it is not listed; a late event that does change one is.
    assert!(late_ids.is_empty(), "{late_ids:?}");
    let events = vec![
        plan_move("plan:p:1:0", 30, "T-1", "start_build", "Ready", "Building"),
        // Dated 20, appended after the move dated 30 of the same change: it takes T-1 to
        // Ready, which the move at 30 then leaves.
        plan_move("plan:p:1:1", 20, "T-1", "approve_queue", "Planned", "Ready"),
    ];
    let report = world.replay(&events);
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Building");
    let mut projected = report.clone();
    projected.late_events.clear();
    let input = Replay {
        rules: &world.rules,
        plan: &world.plan,
        program: "p",
        plan_revision: 10,
        runner: &Guards,
    };
    assert_eq!(
        super::fold::project(&input, &events, Cut::default()),
        projected
    );
    assert_eq!(
        report
            .late_events
            .iter()
            .map(|l| (l.event.as_str(), l.delay_seconds))
            .collect::<Vec<_>>(),
        vec![("plan:p:1:1", 10)]
    );
    // Without the late event the move at 30 finds no move from Planned.
    let without = world.replay(&events[..1]);
    assert_eq!(state(&without, FoldKind::Change, "T-1"), "Planned");
}

#[trace("FR-088-AC-6", "FR-088-AC-27")]
#[test]
fn a_review_marker_without_run_leaves_one_gap_and_keeps_other_reviews() {
    use super::ingest::ReviewRecords;
    use crate::tracker::{GraphQl, LinearTracker};

    struct Comments(Option<&'static str>);
    impl GraphQl for Comments {
        fn call(&self, _: &str, variables: Value) -> Result<Value, String> {
            let ticket = variables["id"].as_str().unwrap();
            let mut comments = crate::review::tests::recorded_review(Some('b'));
            if ticket == "SWM-1180"
                && let Some(field) = self.0
            {
                comments[1].body = comments[1].body.replacen(field, "", 1);
            }
            comments.push(crate::MarkerComment {
                id: None,
                created_at: Some("1970-01-01T00:00:01Z".into()),
                body: "<!-- reviewer repo=example-org/example-repo id=SR-099 method=design-note pr=none head=none model=test run=design-1 -->\n\nDesign notes are prose.".into(),
            });
            let nodes = comments
                .into_iter()
                .enumerate()
                .map(|(index, comment)| {
                    json!({"id": format!("{ticket}-{index}"), "body": comment.body,
                       "createdAt": comment.created_at})
                })
                .collect::<Vec<_>>();
            Ok(json!({"issue": {
                "id": ticket, "identifier": ticket, "team": {"id": "team"},
                "labels": {"nodes": []},
                "comments": {"nodes": nodes, "pageInfo": {"hasNextPage": false}}
            }}))
        }
    }
    let tickets = ["SWM-1180".to_owned(), "SWM-1181".to_owned()];
    let read =
        |missing| ReviewRecords::from_tickets(&tickets, &LinearTracker(Comments(missing))).unwrap();
    let program = ProgramId::new("p").unwrap();
    let mut store = crate::program_store::MemoryStore::default();
    let mut log = FactoryLog::new(&mut store, &program);
    let partial = read(Some(" run=run-1"));
    let report = ingest(&mut log, &program, &[&partial], None, secs(100)).unwrap();
    assert!(report.refused.is_empty(), "{:?}", report.refused);
    assert_eq!(report.unread, [Source::Review]);
    assert_eq!(report.appended, 4, "three valid records and one gap");
    let retry = ingest(&mut log, &program, &[&partial], None, secs(110)).unwrap();
    assert_eq!((retry.appended, retry.duplicates), (0, 3));
    let clean = read(None);
    let resumed = ingest(&mut log, &program, &[&clean], None, secs(120)).unwrap();
    assert!(resumed.unread.is_empty());
    assert_eq!(
        resumed.appended, 2,
        "the repaired disposition and one resume"
    );
    let malformed = read(Some(" round=1"));
    let mut mixed_store = crate::program_store::MemoryStore::default();
    let mut mixed_log = FactoryLog::new(&mut mixed_store, &program);
    let ingest_mixed = |log: &mut FactoryLog<'_>, now| {
        let mixed = ingest(log, &program, &[&malformed], Some(secs(2)), secs(now)).unwrap();
        assert!(mixed.unread.is_empty());
        assert_eq!(mixed.refused.len(), 1);
        assert_eq!(mixed.refused[0].error, FactoryErrorCode::Payload);
        assert!(mixed.refused[0].message.contains("SWM-1180-1"));
        (mixed.appended, mixed.duplicates)
    };
    assert_eq!(ingest_mixed(&mut mixed_log, 130), (3, 0));
    let accepted = mixed_log.read().unwrap();
    let first = &accepted[0];
    assert_eq!(first.id.as_str(), "review:SWM-1180-0");
    assert!(matches!(first.payload, Payload::ReviewRecorded(_)));
    assert_eq!(
        first.event_time,
        Some(Timestamp::parse("2026-01-01T00:01:00Z").unwrap())
    );
    assert_eq!(first.time_quality, super::model::TimeQuality::Exact);
    assert!(
        accepted
            .iter()
            .all(|event| !event.id.as_str().ends_with("-2"))
    );
    let lines = |events: &[Event]| {
        events
            .iter()
            .map(|event| event.line().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(ingest_mixed(&mut mixed_log, 140), (0, 3));
    assert_eq!(lines(&mixed_log.read().unwrap()), lines(&accepted));
    let events = log.read().unwrap();
    assert!(
        events
            .iter()
            .all(|event| !event.id.as_str().ends_with("-2"))
    );
    assert_eq!(
        events
            .iter()
            .filter(
                |e| matches!(&e.payload, Payload::LogSourceGap(g) if g.source == Source::Review)
            )
            .count(),
        1
    );
    assert_eq!(
        events
            .iter()
            .filter(
                |e| matches!(&e.payload, Payload::LogSourceResumed(r) if r.source == Source::Review)
            )
            .count(),
        1
    );
}

/// An adapter that cannot be read until it is told it can.
struct Flaky {
    readable: std::cell::Cell<bool>,
}

impl Adapter for Flaky {
    fn source(&self) -> Source {
        Source::Build
    }

    fn read(&self, _: Option<Timestamp>) -> Result<Facts, Unreadable> {
        if self.readable.get() {
            Ok(Facts::default())
        } else {
            Err(Unreadable("down".to_owned()))
        }
    }
}

#[trace("FR-088-AC-6")]
#[test]
fn a_skewed_resume_does_not_suppress_the_next_recovery_in_replay_order() {
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let program = ProgramId::new("p").unwrap();
    let flaky = Flaky {
        readable: std::cell::Cell::new(false),
    };
    let adapters: [&dyn Adapter; 1] = [&flaky];
    run_ingest(&log, &program, &adapters, None, secs(100)).unwrap();
    flaky.readable.set(true);
    // A different host reports a successful read just before the gap in event time.
    run_ingest(&log, &program, &adapters, None, secs(99)).unwrap();
    let recovered = run_ingest(&log, &program, &adapters, None, secs(101)).unwrap();
    assert_eq!(recovered.appended, 1);
    let retry = run_ingest(&log, &program, &adapters, None, secs(102)).unwrap();
    assert_eq!(retry.appended, 0);
}

#[trace("FR-088-AC-6")]
#[test]
fn an_unreadable_source_gives_one_gap_and_one_resume_and_a_stay_over_the_gap_is_incomplete() {
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let program = ProgramId::new("p").unwrap();
    let flaky = Flaky {
        readable: std::cell::Cell::new(false),
    };
    let adapters: [&dyn Adapter; 1] = [&flaky];
    let first = run_ingest(&log, &program, &adapters, None, secs(100)).unwrap();
    assert_eq!(first.unread, vec![Source::Build]);
    run_ingest(&log, &program, &adapters, None, secs(110)).unwrap();
    flaky.readable.set(true);
    run_ingest(&log, &program, &adapters, None, secs(200)).unwrap();
    run_ingest(&log, &program, &adapters, None, secs(210)).unwrap();
    let events = log.read().unwrap();
    let gaps = events
        .iter()
        .filter(|e| matches!(e.payload, Payload::LogSourceGap(_)))
        .count();
    let resumes = events
        .iter()
        .filter(|e| matches!(e.payload, Payload::LogSourceResumed(_)))
        .count();
    assert_eq!((gaps, resumes), (1, 1));
    // A build queued at 50 and ended at 300: it overlaps the gap [100, 200) of the source that
    // could end it, so its running stay is incomplete and counts in no duration.
    let world = world();
    let mut all = events;
    let subjects = vec![subject_of(BuildSubjectKind::Ticket, "T-1", Some("h1"))];
    all.push(opened("repo:o1", 1, 1, "T-1", "h1"));
    all.push(build_queued("build:q", 50, "r1", subjects.clone()));
    all.push(event(
        "build:a",
        60,
        super::event::build_subject("store", "r1").unwrap(),
        Payload::BuildAdmitted(super::event::Admitted {
            subjects: subjects.clone(),
            wait_cause: None,
        }),
    ));
    all.push(event(
        "build:s",
        70,
        super::event::build_subject("store", "r1").unwrap(),
        Payload::BuildStarted(super::event::Started {
            subjects: subjects.clone(),
        }),
    ));
    all.push(build_ended(
        "build:e",
        300,
        "r1",
        subjects,
        BuildOutcome::Succeeded,
        true,
    ));
    let report = world.replay(&all);
    let build = item(&report, FoldKind::Build, "store/r1");
    assert_eq!(build.state, "Succeeded");
    let stay = |name: &str| build.stays.iter().find(|stay| stay.state == name).unwrap();
    assert!(stay("Running").incomplete);
    assert_eq!(stay("Running").seconds, None);
    // The wait before the gap began is a complete sample.
    assert!(!stay("Queued").incomplete);
    assert_eq!(stay("Queued").seconds, Some(10));
}

#[trace("FR-088-AC-7")]
#[test]
fn a_move_needs_a_declared_move_from_the_state_and_its_guard_or_the_reason_is_listed() {
    let world = world_with(false);
    // A draft change is not taken to review by a review record: nothing declared.
    let events = vec![
        plan_move("plan:p:1:0", 10, "T-1", "approve_queue", "Planned", "Ready"),
        reviewed("review:r0", 15, 1, "h1", ReviewVerdict::Findings),
        opened("repo:o1", 20, 1, "T-1", "h1"),
    ];
    let report = world.replay(&events);
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Building");
    // Reached through the pull request only once it is known; before it, no subject.
    assert!(
        report
            .no_moves
            .iter()
            .any(|n| n.event.as_str() == "review:r0"
                && n.code == FactoryErrorCode::NoMove
                && n.reason == "no subject"),
        "{:?}",
        report.no_moves
    );
    // In review, a merge without a review: the guard does not hold, so the state stays.
    let mut guarded = vec![
        plan_move("plan:p:1:0", 10, "T-1", "approve_queue", "Planned", "Ready"),
        opened("repo:o1", 20, 1, "T-1", "h1"),
        event(
            "repo:d1",
            30,
            Subject::PullRequest(pr(1)),
            Payload::RepoDraftChanged(super::event::DraftChanged { draft: false }),
        ),
    ];
    guarded.push(merged("repo:m1", 40, 1));
    let report = world.replay(&guarded);
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "InReview");
    let refused = report
        .no_moves
        .iter()
        .find(|n| n.event.as_str() == "repo:m1" && n.item.as_ref().is_some_and(|i| i.id == "T-1"))
        .unwrap();
    assert_eq!(refused.code, FactoryErrorCode::Guard);
    // With a clean review at the head it merges.
    guarded.insert(3, reviewed("review:r1", 35, 1, "h1", ReviewVerdict::Clean));
    let report = world.replay(&guarded);
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Merged");
}

#[trace("FR-088-AC-8")]
#[test]
fn a_merge_seen_while_planned_makes_the_one_late_discovery_or_is_listed_as_a_disagreement() {
    let world = world();
    let events = vec![opened_planned("repo:o1", 20), merged("repo:m1", 30, 1)];
    let report = world.replay(&events);
    assert_eq!(state(&report, FoldKind::Change, "T-3"), "Merged");
    let moves: Vec<_> = report.moves.iter().filter(|m| m.item.id == "T-3").collect();
    assert_eq!(moves.len(), 1, "no intermediate move: {moves:?}");
    assert_eq!(moves[0].operation, "observe_merge");
    assert!(moves[0].observed_after);
    assert_eq!(moves[0].from, "Planned");
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.item.id == "T-3" && f.rule == "MergeNeedsReview")
    );
    let bare = world_with(false);
    let report = bare.replay(&events);
    assert_eq!(state(&report, FoldKind::Change, "T-3"), "Planned");
    assert!(
        report
            .disagreements
            .iter()
            .any(|d| d.item.id == "T-3" && d.state == "Planned")
    );
}

#[trace("FR-088-AC-8", "FR-088-AC-18")]
#[test]
fn a_recorded_discovery_replays_only_the_declared_outcome_from_its_actual_state() {
    let world = world();
    let merged = plan_move(
        "plan:p:1:0",
        30,
        "T-3",
        "observe_merge",
        "Planned",
        "Merged",
    );
    let close = plan_move("plan:p:2:0", 40, "T-3", "close", "Merged", "Closed");
    let report = world.replay(&[merged.clone(), close]);
    assert_eq!(state(&report, FoldKind::Change, "T-3"), "Closed");
    assert_eq!(report.moves.len(), 2);
    assert_eq!(report.moves[0].event, merged.id);
    assert!(report.moves[0].observed_after);
    assert!(report.findings.iter().any(|f| f.rule == "MergeNeedsReview"));

    let mut wrong_from = merged.clone();
    let Payload::PlanMoved(moved) = &mut wrong_from.fact.payload else {
        unreachable!()
    };
    moved.from = "Building".into();
    let mut wrong_to = merged.clone();
    let Payload::PlanMoved(moved) = &mut wrong_to.fact.payload else {
        unreachable!()
    };
    moved.to = "Closed".into();
    let mut echo = merged.clone();
    let Payload::PlanMoved(moved) = &mut echo.fact.payload else {
        unreachable!()
    };
    moved.origin = Origin::Advance;
    for invalid in [wrong_from, wrong_to, echo] {
        assert!(world.replay(&[invalid]).moves.is_empty());
    }
    assert!(world_with(false).replay(&[merged]).moves.is_empty());
}

#[test]
#[trace("FR-088-AC-16")]
fn a_recorded_merge_and_a_repo_merge_together_cover_the_members_once() {
    let fixture = world();
    let mut events = vec![
        plan_move(
            "plan:p:1:0",
            10,
            "T-1",
            "observe_merge",
            "Planned",
            "Merged",
        ),
        opened("repo:o2", 20, 2, "T-2", "h2"),
    ];
    let before = fixture.replay(&events);
    assert_eq!(state(&before, FoldKind::Batch, "B-1"), "Planned");
    assert_eq!(state(&before, FoldKind::LandingGroup, "G-1"), "Forming");
    events.push(merged("repo:m2", 30, 2));
    let after = fixture.replay(&events);
    for (kind, id) in [(FoldKind::Batch, "B-1"), (FoldKind::LandingGroup, "G-1")] {
        assert_eq!(state(&after, kind, id), "Landed");
        assert_eq!(after.moves.iter().filter(|m| m.item.id == id).count(), 1);
    }
}

/// T-3 is in no batch; its pull request is opened while it is Planned.
fn opened_planned(id: &str, at: i64) -> Event {
    opened(id, at, 1, "T-3", "h1")
}

#[trace("FR-088-AC-9")]
#[test]
fn a_push_at_another_head_clears_the_review_before_a_later_merge_is_judged() {
    let world = world();
    let named = |h1: &str| {
        vec![
            subject_of(BuildSubjectKind::Batch, "B-1", None),
            subject_of(BuildSubjectKind::Ticket, "T-1", Some(h1)),
            subject_of(BuildSubjectKind::Ticket, "T-2", Some("h2")),
        ]
    };
    let mut before = vec![
        plan_move("plan:p:1:0", 10, "T-1", "approve_queue", "Planned", "Ready"),
        opened("repo:o1", 20, 1, "T-1", "h1"),
        opened("repo:o2", 21, 2, "T-2", "h2"),
        event(
            "repo:d1",
            30,
            Subject::PullRequest(pr(1)),
            Payload::RepoDraftChanged(super::event::DraftChanged { draft: false }),
        ),
        reviewed("review:r1", 40, 1, "h1", ReviewVerdict::Clean),
        reviewed("review:r2", 41, 2, "h2", ReviewVerdict::Clean),
        build_queued("build:q", 42, "r1", named("h1")),
        build_ended(
            "build:e",
            43,
            "r1",
            named("h1"),
            BuildOutcome::Succeeded,
            true,
        ),
    ];
    // Both members reviewed and tested at the heads they hold: the facts of the change and the
    // batch hold.
    let report = world.replay(&before);
    let change = item(&report, FoldKind::Change, "T-1");
    assert_eq!(change.facts["review_recorded"], true);
    let batch = item(&report, FoldKind::Batch, "B-1");
    assert_eq!(batch.facts["review_recorded"], true);
    assert_eq!(batch.facts["tested_head"], true);
    // A push of one member at another head clears the review and the test of the change and the
    // batch.
    let events = {
        before.push(pushed("repo:p2", 50, 1, "h1b"));
        before
    };
    let report = world.replay(&events);
    let change = item(&report, FoldKind::Change, "T-1");
    assert_eq!(change.facts["review_recorded"], false);
    assert_eq!(change.facts["findings_resolved"], false);
    let batch = item(&report, FoldKind::Batch, "B-1");
    assert_eq!(batch.facts["review_recorded"], false);
    assert_eq!(batch.facts["tested_head"], false);
    let mut with_merge = events;
    with_merge.push(merged("repo:m1", 60, 1));
    let report = world.replay(&with_merge);
    // The merge is judged on the cleared facts: no approval is inferred, and it is a finding.
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.item.id == "T-1" && f.rule == "MergeNeedsReview")
    );
    assert!(report.moves.iter().any(|m| m.operation == "observe_merge"));
    assert!(!report.moves.iter().any(|m| m.operation == "merge"));
}

#[trace("FR-088-AC-10")]
#[test]
fn an_event_with_no_time_is_used_for_state_and_for_no_duration() {
    let world = world();
    let mut untimed = plan_move("plan:p:1:1", 99, "T-1", "start_build", "Ready", "Building");
    untimed.fact.event_time = None;
    untimed.fact.time_quality = super::model::TimeQuality::Unknown;
    let timed = plan_move("plan:p:1:0", 10, "T-1", "approve_queue", "Planned", "Ready");
    let events = vec![untimed, timed];
    let report = world.replay(&events);
    let change = item(&report, FoldKind::Change, "T-1");
    assert_eq!(change.state, "Building");
    let ready = change
        .stays
        .iter()
        .find(|stay| stay.state == "Ready")
        .unwrap();
    // The untimed event is folded after the timed one of its subject, so it gives the state; the
    // stay it ends has no end time and the one it starts no start time.
    assert_eq!(ready.entered, Some(secs(10)));
    assert_eq!(ready.left, None);
    assert_eq!(ready.seconds, None);
    assert_eq!(change.stays.last().unwrap().entered, None);
    assert_eq!(change.stays.last().unwrap().seconds, None);
}

/// An adapter over a fixed set of facts, dated as given.
struct Fixed(Vec<NewEvent>);

impl Adapter for Fixed {
    fn source(&self) -> Source {
        Source::Build
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        Ok(Facts {
            gap: None,
            facts: self
                .0
                .iter()
                .filter(|fact| since.is_none_or(|since| fact.event_time >= Some(since)))
                .cloned()
                .collect(),
            refused: Vec::new(),
        })
    }
}

#[trace("FR-088-AC-11")]
#[test]
fn ingest_since_writes_dated_exact_facts_and_rebuilds_what_a_live_ingest_wrote() {
    let facts: Vec<NewEvent> = (1..=4)
        .map(|n| build_queued(&format!("build:q{n}"), n * 100, &format!("r{n}"), vec![]).fact)
        .collect();
    let adapter = Fixed(facts);
    let program = ProgramId::new("p").unwrap();
    let adapters: [&dyn Adapter; 1] = [&adapter];
    let live_dir = tempfile::tempdir().unwrap();
    let live = log_in(live_dir.path());
    run_ingest(&live, &program, &adapters, None, secs(1000)).unwrap();
    let rebuilt_dir = tempfile::tempdir().unwrap();
    let rebuilt = log_in(rebuilt_dir.path());
    run_ingest(&rebuilt, &program, &adapters, Some(secs(0)), secs(1000)).unwrap();
    assert_eq!(live.read().unwrap(), rebuilt.read().unwrap());
    for event in rebuilt.read().unwrap() {
        assert_eq!(event.time_quality, super::model::TimeQuality::Exact);
        assert!(event.event_time.is_some());
    }
    // A later live ingest reads the whole source and adds only what is new, by id.
    let again = run_ingest(&live, &program, &adapters, None, secs(2000)).unwrap();
    assert_eq!(
        (again.appended, again.duplicates),
        (0, 4),
        "every fact is read again and is a duplicate: {again:?}"
    );
}

#[trace("FR-088-AC-13")]
#[test]
fn concurrent_writers_append_each_event_once_and_leave_whole_lines() {
    let relay = crate::program_store::SharedMemoryStore::default();
    let handles: Vec<_> = (0..4)
        .map(|writer| {
            let mut store = relay.clone();
            std::thread::spawn(move || {
                let program = ProgramId::new("p").unwrap();
                for n in 0..25 {
                    // Every writer also writes the shared facts 0..10.
                    let id = if n < 10 {
                        format!("s{n}")
                    } else {
                        format!("w{writer}-{n}")
                    };
                    let fact = NewEvent::exact(
                        &id,
                        secs(i64::from(n)),
                        Subject::PullRequest(pr(1)),
                        Payload::RepoPushed(Pushed { head: head("a") }),
                    )
                    .unwrap();
                    FactoryLog::new(&mut store, &program)
                        .append(vec![fact], secs(1))
                        .unwrap();
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let mut store = relay;
    let events = FactoryLog::new(&mut store, &ProgramId::new("p").unwrap())
        .read()
        .unwrap();
    let ids: std::collections::BTreeSet<&EventId> = events.iter().map(|e| &e.id).collect();
    assert_eq!(ids.len(), events.len(), "no event twice");
    assert_eq!(events.len(), 10 + 4 * 15);
}

#[trace("FR-088-AC-14")]
#[test]
fn an_end_of_a_build_a_review_and_an_outcome_each_make_the_one_move_their_value_names() {
    let world = world();
    let run = |outcome: BuildOutcome, ran: bool| {
        let subjects: Vec<BuildSubject> = Vec::new();
        let mut events = vec![
            build_queued("build:q", 1, "r", subjects.clone()),
            event(
                "build:a",
                2,
                super::event::build_subject("store", "r").unwrap(),
                Payload::BuildAdmitted(super::event::Admitted {
                    subjects: subjects.clone(),
                    wait_cause: None,
                }),
            ),
        ];
        if ran {
            events.push(event(
                "build:s",
                3,
                super::event::build_subject("store", "r").unwrap(),
                Payload::BuildStarted(super::event::Started {
                    subjects: subjects.clone(),
                }),
            ));
        }
        events.push(build_ended("build:e", 4, "r", subjects, outcome, ran));
        state(&world.replay(&events), FoldKind::Build, "store/r")
    };
    assert_eq!(run(BuildOutcome::Succeeded, true), "Succeeded");
    assert_eq!(run(BuildOutcome::Failed, true), "Failed");
    assert_eq!(run(BuildOutcome::TimedOut, true), "TimedOut");
    assert_eq!(run(BuildOutcome::Failed, false), "Abandoned");
    assert_eq!(run(BuildOutcome::Cancelled, true), "Cancelled");
    let review = |verdict: ReviewVerdict| {
        let reference = super::model::ReviewRef {
            repository: Repository::new("o/r").unwrap(),
            number: 1,
            head: head("h1"),
            method: ReviewMethod::new("code-review").unwrap(),
            record_id: super::model::RecordId::new("rec").unwrap(),
        };
        let recorded = event(
            "review:r",
            5,
            Subject::Review(reference),
            Payload::ReviewRecorded(ReviewRecorded {
                pull_request: pr(1),
                head: head("h1"),
                method: ReviewMethod::new("code-review").unwrap(),
                verdict,
                findings: 0,
            }),
        );
        let report = world.replay(&[recorded]);
        state(&report, FoldKind::Review, "o/r#1@h1:code-review:rec")
    };
    assert_eq!(review(ReviewVerdict::Clean), "Clean");
    assert_eq!(review(ReviewVerdict::Findings), "WithFindings");
    let intervention = |verdict: InterventionVerdict| {
        let outcome = event(
            "factory:i:outcome:1",
            6,
            Subject::Intervention(InterventionId::new("i").unwrap()),
            Payload::FactoryInterventionOutcome(InterventionOutcome { round: 1, verdict }),
        );
        state(&world.replay(&[outcome]), FoldKind::Intervention, "i")
    };
    assert_eq!(intervention(InterventionVerdict::Helped), "Helped");
    assert_eq!(intervention(InterventionVerdict::DidNot), "DidNot");
    assert_eq!(
        intervention(InterventionVerdict::NotYetMeasurable),
        "NotYet"
    );
}

/// T-1 and T-2 of batch B-1 of group G-1, each with a pull request at a head.
fn two_open() -> Vec<Event> {
    vec![
        opened("repo:o1", 20, 1, "T-1", "h1"),
        opened("repo:o2", 21, 2, "T-2", "h2"),
    ]
}

#[trace("FR-088-AC-15", "FR-088-AC-16")]
#[test]
fn a_merge_reaches_its_change_batch_and_group_and_the_second_member_makes_the_move() {
    let world = world();
    let mut events = two_open();
    events.push(merged("repo:m1", 30, 1));
    let report = world.replay(&events);
    // One merged pull request of two makes no move of the batch or the group, and no late
    // discovery.
    assert_eq!(state(&report, FoldKind::Batch, "B-1"), "Planned");
    assert_eq!(state(&report, FoldKind::LandingGroup, "G-1"), "Forming");
    assert!(!report.moves.iter().any(|m| m.item.kind != FoldKind::Change));
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Merged");
    events.push(merged("repo:m2", 40, 2));
    let report = world.replay(&events);
    for (kind, id) in [
        (FoldKind::Change, "T-1"),
        (FoldKind::Change, "T-2"),
        (FoldKind::Batch, "B-1"),
        (FoldKind::LandingGroup, "G-1"),
    ] {
        assert_eq!(
            state(&report, kind, id),
            if kind == FoldKind::Change {
                "Merged"
            } else {
                "Landed"
            },
            "{id}"
        );
    }
    let reached: Vec<_> = report
        .moves
        .iter()
        .filter(|m| m.event.as_str() == "repo:m2")
        .map(|m| m.item.id.as_str())
        .collect();
    assert_eq!(reached, vec!["T-2", "B-1", "G-1"]);
    // An event that reaches no subject is recorded with its reason.
    events.push(merged("repo:m9", 50, 9));
    let report = world.replay(&events);
    assert!(
        report
            .no_moves
            .iter()
            .any(|n| n.event.as_str() == "repo:m9" && n.item.is_none() && n.reason == "no subject")
    );
}

#[trace("FR-088-AC-15", "FR-088-AC-17")]
#[test]
fn a_build_reaches_each_subject_it_names_and_passes_a_test_only_at_the_head_now() {
    let mut world = world();
    world.plan.landing_groups[0].base = Some("base1".into());
    let named = |h1: Option<&str>, h2: Option<&str>| {
        let mut group = subject_of(BuildSubjectKind::LandingGroup, "G-1", Some("g"));
        group.base = Some(head("base1"));
        vec![
            group,
            subject_of(BuildSubjectKind::Batch, "B-1", Some("g")),
            subject_of(BuildSubjectKind::Ticket, "T-1", h1),
            subject_of(BuildSubjectKind::Ticket, "T-2", h2),
        ]
    };
    let queued = |request: &str| {
        build_queued(
            &format!("build:q-{request}"),
            25,
            request,
            named(Some("h1"), Some("h2")),
        )
    };
    let mut events = two_open();
    events.push(queued("r1"));
    events.push(build_ended(
        "build:e1",
        30,
        "r1",
        named(Some("h1"), Some("h2")),
        BuildOutcome::Succeeded,
        true,
    ));
    let report = world.replay(&events);
    assert_eq!(state(&report, FoldKind::Batch, "B-1"), "Landing");
    assert_eq!(state(&report, FoldKind::LandingGroup, "G-1"), "Passed");
    assert_eq!(
        item(&report, FoldKind::Batch, "B-1").facts["tested_head"],
        true
    );
    // Each subject it names was reached: the changes have no move on a build, and say so.
    for ticket in ["T-1", "T-2"] {
        assert!(
            report
                .no_moves
                .iter()
                .any(|n| n.event.as_str() == "build:e1"
                    && n.item.as_ref().is_some_and(|i| i.id == ticket))
        );
    }
    // A later push at another head clears the pass.
    let mut pushed_after = events.clone();
    pushed_after.push(pushed("repo:p3", 40, 1, "h1b"));
    let report = world.replay(&pushed_after);
    assert_eq!(
        item(&report, FoldKind::Batch, "B-1").facts["tested_head"],
        false
    );
    // A build that names a head that is not the head now, or none, passes no test.
    for (h1, h2) in [
        (Some("old"), Some("h2")),
        (None, Some("h2")),
        (Some("h1"), None),
    ] {
        let mut stale = two_open();
        stale.push(queued("r1"));
        stale.push(build_ended(
            "build:e1",
            30,
            "r1",
            named(h1, h2),
            BuildOutcome::Succeeded,
            true,
        ));
        let report = world.replay(&stale);
        assert_eq!(
            state(&report, FoldKind::Batch, "B-1"),
            "Testing",
            "{h1:?} {h2:?}"
        );
        assert_eq!(state(&report, FoldKind::LandingGroup, "G-1"), "Forming");
        assert_eq!(
            item(&report, FoldKind::Batch, "B-1").facts["tested_head"],
            false
        );
    }
}

#[test]
fn a_plan_move_that_advance_made_triggers_no_move() {
    let world = world();
    let mut advanced = plan_move("plan:p:1:0", 10, "T-1", "approve_queue", "Planned", "Ready");
    if let Payload::PlanMoved(moved) = &mut advanced.fact.payload {
        moved.origin = Origin::Advance;
    }
    let report = world.replay(&[advanced]);
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Planned");
    assert!(report.moves.is_empty());
}

#[test]
fn a_plan_event_naming_a_revision_the_plan_never_reached_is_unapplied_and_moves_nothing() {
    let world = world();
    let mut ahead = plan_move(
        "plan:p:11:0",
        10,
        "T-1",
        "approve_queue",
        "Planned",
        "Ready",
    );
    if let Payload::PlanMoved(moved) = &mut ahead.fact.payload {
        moved.revision = 11;
    }
    let report = world.replay(&[ahead]);
    assert_eq!(report.unapplied.len(), 1);
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Planned");
}

fn build_file(dir: &Path, lines: &[String]) -> super::ingest::BuildEvents {
    let path = dir.join("build-events.jsonl");
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).unwrap();
    super::ingest::BuildEvents::new(path)
}

fn build_line(request: &str, at_ms: i64) -> String {
    format!(
        r#"{{"format":"build-event/1","event_id":"s:{request}:queued","store_id":"s","request_id":"{request}","phase":"queued","at_ms":{at_ms},"subjects":[{{"kind":"ticket","id":"T-1","head":"h1"}}],"units":1,"memory_bytes":2,"queue_position":0}}"#
    )
}

#[trace("FR-088-AC-1", "FR-088-AC-2", "FR-088-AC-3")]
#[test]
fn queued_build_memory_may_be_absent_without_losing_the_fact() {
    // Derived from the pre-change BuildLine projection and Wire field order at 1ec24edd.
    const LEGACY_NUMERIC_QUEUED: &str = concat!(
        r#"{"format":"factory-event/1","id":"build:s:numeric:queued","source":"build","kind":"queued","#,
        r#""subject":{"kind":"build","id":{"store_id":"s","request_id":"numeric"}},"#,
        r#""related":[{"kind":"change","id":"T-1"}],"event_time":"1970-01-01T00:00:01.000Z","#,
        r#""time_quality":"exact","observed_time":"1970-01-01T00:00:10.000Z","#,
        r#""payload":{"subjects":[{"kind":"ticket","id":"T-1","head":"h1"}],"class":null,"#,
        r#""units":1,"memory_bytes":2,"queue_position":0}}"#,
    );
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let program = ProgramId::new("p").unwrap();
    let numeric = build_line("numeric", 1_000);
    let omitted = build_line("omitted", 1_000).replace(r#","memory_bytes":2"#, "");
    let ended = omitted
        .replace(":queued", ":ended")
        .replace(r#""phase":"queued""#, r#""phase":"ended""#)
        .replace(
            r#""at_ms":1000"#,
            r#""at_ms":2000,"outcome":"succeeded","ran":false"#,
        );
    let unknown =
        build_line("invalid", 3_000).replace(r#""memory_bytes":2"#, r#""unrecognized":2"#);
    let adapter = build_file(dir.path(), &[numeric, omitted, ended, unknown]);
    let adapters: [&dyn Adapter; 1] = [&adapter];
    let report = run_ingest(&log, &program, &adapters, None, secs(10)).unwrap();
    assert!(report.unread.is_empty());
    assert_eq!(report.appended, 3);
    assert_eq!(report.refused.len(), 1);
    assert_eq!(report.refused[0].line, 4);
    assert_eq!(report.refused[0].error, FactoryErrorCode::UnknownField);
    let report = run_ingest(&log, &program, &adapters, None, secs(11)).unwrap();
    assert_eq!((report.appended, report.duplicates), (0, 3));

    let events = log.read().unwrap();
    let legacy = Event::parse(LEGACY_NUMERIC_QUEUED).unwrap();
    assert_eq!(legacy.line().unwrap(), LEGACY_NUMERIC_QUEUED);
    assert_eq!(events[0], legacy);
    let line = events[0].line().unwrap();
    assert_eq!(line, LEGACY_NUMERIC_QUEUED);
    let omitted_line = events[1].line().unwrap();
    assert_eq!(
        omitted_line.replace("omitted", "numeric").replace(
            r#""queue_position":0"#,
            r#""memory_bytes":2,"queue_position":0"#,
        ),
        line
    );
    assert_eq!(events[1].id.as_str(), "build:s:omitted:queued");
    assert_eq!(events[1].event_time, Some(secs(1)));
    assert_eq!(events[1].observed_time, secs(10));
    let refs = events.iter().collect::<Vec<_>>();
    let builds = super::view::builds::builds(&Plan::default(), &refs);
    let missing = builds
        .requests
        .iter()
        .find(|b| b.request.request_id.as_str() == "omitted")
        .unwrap();
    assert_eq!(missing.memory_bytes, None);
    assert_eq!(missing.units, Some(1));
    assert_eq!(missing.ended, Some(secs(2)));
}

#[trace("FR-088-AC-1")]
#[test]
fn a_time_that_cannot_be_written_is_refused_with_its_line_and_the_log_stays_readable() {
    assert!(Timestamp::from_millis(i64::MAX).is_err());
    assert!(Timestamp::from_millis(0).is_ok());
    let dir = tempfile::tempdir().unwrap();
    let adapter = build_file(
        dir.path(),
        &[
            build_line("r1", 1_000),
            build_line("r2", 9_000_000_000_000_000_000),
        ],
    );
    let log = log_in(dir.path());
    let program = ProgramId::new("p").unwrap();
    let adapters: [&dyn Adapter; 1] = [&adapter];
    let report = run_ingest(&log, &program, &adapters, None, secs(10)).unwrap();
    assert_eq!(report.appended, 1);
    assert_eq!(
        report
            .refused
            .iter()
            .map(|r| (r.line, r.error))
            .collect::<Vec<_>>(),
        [(2, FactoryErrorCode::Payload)]
    );
    // Every later read and ingest still works.
    assert_eq!(log.read().unwrap().len(), 1);
    run_ingest(&log, &program, &adapters, None, secs(11)).unwrap();
}

#[trace("FR-088-AC-5")]
#[test]
fn a_live_ingest_appends_a_fact_dated_before_the_newest_one_in_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let program = ProgramId::new("p").unwrap();
    let first = build_file(dir.path(), &[build_line("r1", 9_000)]);
    let adapters: [&dyn Adapter; 1] = [&first];
    run_ingest(&log, &program, &adapters, None, secs(10)).unwrap();
    // Another host's clock dated the next fact earlier than the first.
    let both = build_file(
        dir.path(),
        &[build_line("r1", 9_000), build_line("r2", 5_000)],
    );
    let adapters: [&dyn Adapter; 1] = [&both];
    let report = run_ingest(&log, &program, &adapters, None, secs(11)).unwrap();
    assert_eq!((report.appended, report.duplicates), (1, 1));
    let ids: Vec<String> = log
        .read()
        .unwrap()
        .iter()
        .map(|event| event.id.as_str().to_owned())
        .collect();
    assert_eq!(ids, ["build:s:r1:queued", "build:s:r2:queued"]);
}

#[trace("FR-088-AC-19")]
#[test]
fn two_facts_of_one_record_get_two_ids_and_one_fact_read_twice_gets_one() {
    let pull = pr(1);
    // A draft changed twice and checks that changed: each is a new fact with a new id.
    let first = EventId::draft_changed(&pull, false, secs(10)).unwrap();
    let second = EventId::draft_changed(&pull, true, secs(20)).unwrap();
    assert_ne!(first, second);
    assert_eq!(
        first.as_str(),
        "repo:o/r#1:draft_changed:false:1970-01-01T00:00:10.000Z"
    );
    let red = EventId::checks_changed(&pull, &head("a"), "failure", secs(5)).unwrap();
    let green = EventId::checks_changed(&pull, &head("a"), "success", secs(9)).unwrap();
    assert_ne!(red, green);
    // One fact read twice gets one id.
    assert_eq!(
        red,
        EventId::checks_changed(&pull, &head("a"), "failure", secs(5)).unwrap()
    );
    let forecast = super::model::ForecastId::new("f1").unwrap();
    let intervention = InterventionId::new("i1").unwrap();
    assert_eq!(
        EventId::forecast_voided(&forecast, &ItemId::new("T-1").unwrap())
            .unwrap()
            .as_str(),
        "factory:f1:voided:T-1"
    );
    assert_ne!(
        EventId::intervention_outcome(&intervention, "r3").unwrap(),
        EventId::intervention_outcome(&intervention, "r4").unwrap()
    );
    // Written to the log, the two draft changes are two events and no conflict.
    let dir = tempfile::tempdir().unwrap();
    let log = log_in(dir.path());
    let draft = |id: &EventId, draft: bool, at: i64| {
        let mut fact = NewEvent::exact(
            "x",
            secs(at),
            Subject::PullRequest(pull.clone()),
            Payload::RepoDraftChanged(super::event::DraftChanged { draft }),
        )
        .unwrap();
        fact.id = id.clone();
        fact
    };
    let mut writer = log.lock().unwrap();
    let report = writer
        .append(
            vec![
                draft(&first, false, 10),
                draft(&second, true, 20),
                draft(&first, false, 10),
            ],
            secs(30),
        )
        .unwrap();
    assert_eq!(
        (
            report.appended.len(),
            report.duplicates,
            report.conflicts.len()
        ),
        (2, 1, 0)
    );
}

#[trace("FR-088-AC-14", "FR-088-AC-21")]
#[test]
fn a_pack_whose_operations_from_one_state_can_match_one_event_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let states = ["Queued", "Failed", "Cancelled"];
    let moves: [Move<'_>; 2] = [
        ("Queued", "Failed", "fail", None),
        ("Queued", "Cancelled", "cancel", None),
    ];
    let ambiguous = pack(
        &dir.path().join("ambiguous"),
        "T-AMBIGUOUS",
        &states,
        &moves,
        &json!({
            "fail": {"on": ["build.ended"]},
            "cancel": {"on": [{"event": "build.ended", "payload": {"outcome": "cancelled"}}]},
        }),
        &json!([]),
    );
    let error = super::fold::check_unambiguous(&ambiguous).unwrap_err();
    assert!(
        error.contains("fail") && error.contains("cancel"),
        "{error}"
    );
    // Told apart by the payload, they are accepted, and so are the packs of the other tests.
    let apart = pack(
        &dir.path().join("apart"),
        "T-APART",
        &states,
        &moves,
        &json!({
            "fail": {"on": [{"event": "build.ended", "payload": {"outcome": ["failed", "timed_out"]}}]},
            "cancel": {"on": [{"event": "build.ended", "payload": {"outcome": "cancelled"}}]},
        }),
        &json!([]),
    );
    super::fold::check_unambiguous(&apart).unwrap();
    super::fold::check_unambiguous(&build_rules(&dir.path().join("build"))).unwrap();
    super::fold::check_unambiguous(&change_rules(&dir.path().join("change"), true)).unwrap();
}

#[trace("FR-089-AC-2")]
#[test]
fn the_identities_of_a_build_and_a_review_are_checked_newtypes() {
    use super::model::{RecordId, RequestId, StoreId};
    assert!(StoreId::new("").is_err());
    assert!(RequestId::new("a\nb").is_err());
    assert!(RecordId::new("x".repeat(100_000)).is_err());
    assert!(super::event::build_subject("", "r").is_err());
    let line = build_line("r1", 1_000).replace(r#""store_id":"s""#, r#""store_id":"""#);
    let dir = tempfile::tempdir().unwrap();
    let adapter = build_file(dir.path(), &[line]);
    let read = adapter.read(None).unwrap();
    assert_eq!(read.facts.len(), 0);
    assert_eq!(read.refused.len(), 1);
}

#[trace("FR-089-AC-1")]
#[test]
fn the_replay_output_is_one_type_that_refuses_an_unknown_field_or_format() {
    let report = world().replay(&[]);
    assert_eq!(report.format, "factory-replay/1");
    let text = serde_json::to_string(&report).unwrap();
    assert_eq!(super::fold::ReplayReport::parse(&text).unwrap(), report);
    let mut value: Value = serde_json::from_str(&text).unwrap();
    value["extra"] = json!(1);
    let error = super::fold::ReplayReport::parse(&value.to_string()).unwrap_err();
    assert_eq!(error.code, FactoryErrorCode::UnknownField);
    let mut value: Value = serde_json::from_str(&text).unwrap();
    value["format"] = json!("factory-replay/2");
    let error = super::fold::ReplayReport::parse(&value.to_string()).unwrap_err();
    assert_eq!(error.code, FactoryErrorCode::Format);
}

#[trace("FR-088-AC-21")]
#[test]
fn an_operation_with_triggers_and_several_targets_must_return_to_the_previous_state() {
    let dir = tempfile::tempdir().unwrap();
    let states = ["Queued", "Failed", "Cancelled"];
    let moves: [Move<'_>; 2] = [
        ("Queued", "Failed", "split", None),
        ("Queued", "Cancelled", "split", None),
    ];
    let make = |name: &str, operation: Value| {
        pack(
            &dir.path().join(name),
            "T-SPLIT",
            &states,
            &moves,
            &json!({ "split": operation }),
            &json!([]),
        )
    };
    let error = super::fold::check_unambiguous(&make("triggered", json!({"on": ["build.ended"]})))
        .unwrap_err();
    assert!(
        error.contains("split") && error.contains("returns_to_previous"),
        "{error}"
    );
    // Only a command makes an operation with no triggers, so several targets are fine.
    super::fold::check_unambiguous(&make("commanded", json!({}))).unwrap();
    super::fold::check_unambiguous(&make(
        "returning",
        json!({"on": ["build.ended"], "returns_to_previous": true}),
    ))
    .unwrap();
}

#[test]
#[trace("FR-088-AC-6", "FR-088-AC-13")]
fn simultaneous_ingests_recompute_the_gap_and_resume_after_another_host_writes() {
    use super::ingest::source_changes;
    use std::sync::{Arc, Barrier};

    let mut relay = crate::program_store::SharedMemoryStore::default();
    let program = ProgramId::new("p").unwrap();
    for (down, at) in [(true, 100), (false, 200)] {
        let barrier = Arc::new(Barrier::new(2));
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..2)
                .map(|host| {
                    let mut store = relay.clone();
                    let program = &program;
                    let barrier = Arc::clone(&barrier);
                    scope.spawn(move || {
                        let mut first = true;
                        let now = secs(at + host);
                        FactoryLog::new(&mut store, program)
                            .append_derived(&[], now, |held| {
                                let source = &[Source::Build];
                                let (unread, read) = if down {
                                    (&source[..], &[][..])
                                } else {
                                    (&[][..], &source[..])
                                };
                                let changes =
                                    source_changes(held, program, now, unread, read, None)?;
                                // Both hosts have decided on a marker from the same snapshot.
                                if first {
                                    first = false;
                                    barrier.wait();
                                }
                                Ok(changes)
                            })
                            .unwrap()
                            .appended
                            .len()
                    })
                })
                .collect();
            let count = handles
                .into_iter()
                .map(|handle| handle.join().unwrap())
                .sum::<usize>();
            assert_eq!(count, 1);
        });
    }
    let events = FactoryLog::new(&mut relay, &program).read().unwrap();
    assert_eq!(events.len(), 2);
    assert!(matches!(events[0].payload, Payload::LogSourceGap(_)));
    assert!(matches!(events[1].payload, Payload::LogSourceResumed(_)));
}

mod view_tests {
    use super::*;
    use crate::factory::event::{SourceGap, VerifySet};
    use crate::factory::model::BatchName;
    use crate::factory::view::{FactoryView, Hold, Section, SectionResult, derive};
    use crate::plan::document::{Dispatch, Radius, Verification};

    mod landing_base;

    #[test]
    #[trace("FR-088-AC-32")]
    fn prospective_repo_replay_preserves_historical_event_and_knowledge_cuts() {
        use crate::factory::event::{RepoBaseline, RepoDisposition, SourceResumed};
        let p = Subject::Program(ProgramId::new("p").unwrap());
        let gap = event(
            "repo:source_gap:1000",
            1,
            p.clone(),
            Payload::LogSourceGap(SourceGap {
                repo: None,
                source: Source::Repo,
                since: secs(1),
                code: FactoryErrorCode::SourceUnreadable,
            }),
        );
        let disposition = event(
            "operator",
            2,
            p.clone(),
            Payload::LogRepoDisposition(RepoDisposition {
                marker: gap.id.clone(),
                actor: "operator".into(),
                grant: "grant".into(),
                instance: "instance".into(),
                at: secs(2),
                reason: "missing scope".into(),
            }),
        );
        let mut publication = event(
            "repo:source_resumed:5000",
            5,
            p,
            Payload::LogSourceResumed(SourceResumed {
                source: Source::Repo,
                receipts: vec![],
                prospective: Some(RepoBaseline {
                    instance: "instance".into(),
                    cut: "fresh".into(),
                    taken: secs(3),
                    start: secs(3),
                    through: secs(4),
                    seal: "sealed".into(),
                    dispositions: vec![disposition.id.clone()],
                }),
            }),
        );
        publication.observed_time = secs(6);
        let events = [gap, disposition, publication];
        let verify_missing = |log: &[Event]| {
            let report = view(&world(), log, Cut::default(), &[]);
            let health = &data(&report.coverage).sources[&Source::Repo];
            assert_eq!(health.gaps.len(), 1);
            assert!(health.latest.is_none());
            assert!(crate::factory::ingest::gap_open(log, Source::Repo));
        };
        verify_missing(&[events[0].clone(), events[2].clone()]);
        let mut wrong = events.clone();
        let Payload::LogRepoDisposition(action) = &mut wrong[1].fact.payload else {
            unreachable!()
        };
        action.marker = events[2].id.clone();
        verify_missing(&wrong);
        let mut delayed = events.clone();
        delayed[1].observed_time = secs(9);
        let selected = view(
            &world(),
            &delayed,
            Cut {
                known_at: Some(secs(7)),
                at: Some(secs(7)),
            },
            &[],
        );
        assert_eq!(
            data(&selected.coverage).sources[&Source::Repo].gaps.len(),
            1
        );
        verify_missing(&delayed);
        let mut mixed = events.to_vec();
        mixed[2].fact.event_time = Some(secs(9));
        mixed[2].observed_time = secs(9);
        let Payload::LogSourceResumed(publication) = &mut mixed[2].fact.payload else {
            unreachable!()
        };
        publication.receipts.push("scoped".into());
        let boundary = publication.prospective.as_mut().unwrap();
        boundary.start = secs(6);
        boundary.through = secs(8);
        mixed.insert(
            2,
            event(
                "scoped",
                7,
                events[0].subject.clone(),
                Payload::LogSourceGap(SourceGap {
                    repo: Some(crate::factory::event::RepoGap {
                        revision: 1,
                        repositories: vec![crate::factory::model::Repository::new("a/b").unwrap()],
                        since: Some(secs(3)),
                        through: secs(7),
                    }),
                    source: Source::Repo,
                    since: secs(7),
                    code: FactoryErrorCode::SourceUnreadable,
                }),
            ),
        );
        let history = crate::factory::fold::RepoHistory::read(&mixed);
        assert_eq!(
            history.intervals,
            vec![(&mixed[0], Some(secs(6))), (&mixed[2], Some(secs(9)))]
        );
        assert!(!history.unresolved);
        let world = world();
        for (at, known, missing) in [
            (2, 7, true),
            (4, 7, true),
            (7, 5, true),
            (5, 6, false),
            (7, 7, false),
        ] {
            let report = view(
                &world,
                &events,
                Cut {
                    at: Some(secs(at)),
                    known_at: Some(secs(known)),
                },
                &[],
            );
            let health = &data(&report.coverage).sources[&Source::Repo];
            assert_eq!(health.gaps.len(), usize::from(missing));
            assert_eq!(health.latest, (!missing).then_some(secs(4)));
        }
    }

    #[test]
    #[trace("FR-090-AC-2", "FR-090-AC-5", "FR-090-AC-7")]
    fn a_lane_gap_only_holds_assigned_work_and_a_lane_conflict_names_its_owner() {
        use crate::factory::event::{LaneAssigned, SourceResumed};
        use crate::factory::model::LaneName;
        use crate::factory::view::dispatch_evidence;
        use crate::factory::view::why_not_moving::eligibility;
        let mut world = world();
        world.plan.changes[0].status.lane = Some("worker".into());
        let gap = event(
            "lane-offline",
            10,
            Subject::Program(ProgramId::new("p").unwrap()),
            Payload::LogSourceGap(SourceGap {
                repo: None,
                source: Source::Lane,
                since: secs(2),
                code: FactoryErrorCode::SourceUnreadable,
            }),
        );
        let log = [gap];
        let evidence = dispatch_evidence(&world.plan, &log, 10);
        let report = view(&world, &log, Cut::default(), &[]);
        let rows = data(&report.why_not_moving);
        assert!(rows["T-1"].contains(&Hold::SourceMissing {
            source: Source::Lane
        }));
        assert!(!rows.contains_key("T-3"));
        assert!(eligibility(&world.plan, "T-3", &[], &evidence).is_empty());
        world.plan.changes[2].status.lane = Some("worker".into());
        let report = view(&world, &log, Cut::default(), &[]);
        let row = &data(&report.timeline).loose[0];
        assert!(
            row.holds
                .iter()
                .any(|h| matches!(h, Hold::LaneBusy { with, .. } if with == "T-1"))
        );
        assert_eq!(row.wait_owner.as_deref(), Some("worker"));

        world.plan.changes[2].status.lane = None;
        let mut recovered = log.to_vec();
        recovered.push(event(
            "assigned",
            11,
            Subject::Lane(LaneName::new("worker").unwrap()),
            Payload::LaneAssigned(LaneAssigned {
                item: ItemId::new("T-1").unwrap(),
            }),
        ));
        recovered.push(event(
            "lane-resumed",
            12,
            Subject::Program(ProgramId::new("p").unwrap()),
            Payload::LogSourceResumed(SourceResumed {
                prospective: None,
                receipts: Vec::new(),
                source: Source::Lane,
            }),
        ));
        let fresh = view(&world, &recovered, Cut::default(), &[]);
        let rows = data(&fresh.why_not_moving);
        assert!(!rows.contains_key("T-1"));
        assert!(!rows.contains_key("T-3"));
        let evidence = dispatch_evidence(&world.plan, &recovered, 10);
        assert!(eligibility(&world.plan, "T-1", &[], &evidence).is_empty());
        assert!(eligibility(&world.plan, "T-3", &[], &evidence).is_empty());
    }

    #[test]
    #[trace("FR-090-AC-2", "FR-090-AC-4", "FR-090-AC-13")]
    fn planning_evidence_counts_linked_turns_once_and_never_infers_activity_from_ownership() {
        use crate::factory::event::{LaneAssigned, TurnEnded};
        use crate::factory::model::LaneName;
        use crate::factory::view::lane_turns;
        let lane = Subject::Lane(LaneName::new("worker").unwrap());
        let assignment = event(
            "assigned",
            1,
            lane.clone(),
            Payload::LaneAssigned(LaneAssigned {
                item: ItemId::new("T-1").unwrap(),
            }),
        );
        let hook = |id: &str, at| {
            event(
                id,
                at,
                lane.clone(),
                Payload::LaneTurnEnded(TurnEnded { branch: None }),
            )
        };
        let mut log = vec![assignment];
        assert!(lane_turns(&[], 10, 1_000).is_err());
        assert!(lane_turns(&log, 10, 1_000).unwrap().is_empty());
        log.extend([hook("early", 2), hook("later", 4)]);
        let turns = lane_turns(&log, 10, 4_000).unwrap();
        assert_eq!(turns["T-1"]["worker"], 4000);
        assert_eq!(turns["T-1"].len(), 1);
        assert!(lane_turns(&log, 10, 9_000_000_000).is_err());
        log.push(event(
            "gap",
            5,
            Subject::Program(ProgramId::new("p").unwrap()),
            Payload::LogSourceGap(SourceGap {
                repo: None,
                source: Source::Lane,
                since: secs(5),
                code: FactoryErrorCode::SourceUnreadable,
            }),
        ));
        assert!(lane_turns(&log, 10, 5_000).is_err());
    }

    #[test]
    #[trace("FR-090-AC-2", "FR-090-AC-12")]
    fn linked_lane_turns_respect_takeover_membership_and_recorded_release() {
        use crate::factory::event::{Assigned, LaneAssigned, TurnEnded};
        use crate::factory::model::LaneName;
        let world = world();
        let lane = || LaneName::new("worker").unwrap();
        let assignment = |at, id| {
            event(
                &format!("assign-{at}"),
                at,
                Subject::Lane(lane()),
                Payload::LaneAssigned(LaneAssigned {
                    item: ItemId::new(id).unwrap(),
                }),
            )
        };
        let hook = |at, ids: &[&str]| {
            let mut turn = event(
                &format!("turn-{at}"),
                at,
                Subject::Lane(lane()),
                Payload::LaneTurnEnded(TurnEnded { branch: None }),
            );
            turn.fact
                .related
                .extend(ids.iter().map(|id| Subject::Change(ticket(id))));
            turn
        };
        let release = |at, owner| {
            event(
                &format!("release-{at}"),
                at,
                Subject::Change(ticket("T-2")),
                Payload::PlanAssigned(Assigned {
                    revision: u64::try_from(at).unwrap(),
                    item: ItemId::new("T-2").unwrap(),
                    lane: owner,
                }),
            )
        };
        let log = [
            assignment(1, "T-1"),
            hook(2, &["T-1"]),
            assignment(3, "T-2"),
            hook(4, &["T-2", "T-3"]),
            release(5, Some(LaneName::new("another").unwrap())),
            hook(6, &["T-2"]),
            release(7, None),
            hook(8, &["T-2"]),
        ];
        let report = view(&world, &log, Cut::default(), &[]);
        let timeline = data(&report.timeline);
        let observed = |row: &crate::factory::view::timeline::Row| {
            row.last_activity.as_ref().map(|a| a.observed)
        };
        let batch = &timeline.batches[0];
        assert_eq!(observed(&batch.tickets[0]), Some(secs(2)));
        assert_eq!(observed(&batch.tickets[1]), Some(secs(4)));
        assert_eq!(observed(&timeline.loose[0]), Some(secs(4)));
        assert_eq!(observed(batch), Some(secs(4)));
    }

    #[test]
    #[trace("FR-090-AC-2", "FR-090-AC-12")]
    fn timeline_attributes_lane_hooks_only_during_the_recorded_assignment() {
        use crate::factory::event::{Assigned, Empty, TurnEnded};
        use crate::factory::model::LaneName;
        let mut world = world();
        // A current owner alone is not evidence of who held an earlier turn.
        world.plan.changes[0].status.lane = Some("a".into());
        let assign = |at, lane: Option<&str>| {
            event(
                &format!("assign-{at}"),
                at,
                Subject::Change(ticket("T-1")),
                Payload::PlanAssigned(Assigned {
                    revision: at as u64,
                    item: ItemId::new("T-1").unwrap(),
                    lane: lane.map(|name| LaneName::new(name).unwrap()),
                }),
            )
        };
        let hook = |at, lane: &str, payload| {
            event(
                &format!("hook-{at}"),
                at,
                Subject::Lane(LaneName::new(lane).unwrap()),
                payload,
            )
        };
        let stop = || Payload::LaneTurnEnded(TurnEnded { branch: None });
        let quiet = || Payload::LaneWentQuiet(Empty {});
        let log = [
            hook(1, "a", stop()),
            assign(2, Some("a")),
            hook(3, "a", stop()),
            hook(4, "a", quiet()),
            assign(5, Some("b")),
            hook(6, "a", stop()),
            hook(7, "b", quiet()),
            assign(8, None),
            hook(9, "b", stop()),
        ];
        for (cut, expected) in [(2, None), (3, Some(3)), (6, Some(4)), (9, Some(7))] {
            let report = view(
                &world,
                &log,
                Cut {
                    at: Some(secs(cut)),
                    known_at: None,
                },
                &[Section::Timeline],
            );
            let batch = &data(&report.timeline).batches[0];
            let seen = batch.tickets[0].last_activity.as_ref().map(|a| a.observed);
            assert_eq!(seen, expected.map(secs));
            assert_eq!(batch.last_activity, batch.tickets[0].last_activity);
            assert!(batch.tickets[1].last_activity.is_none());
        }
    }

    #[test]
    #[trace("FR-090-AC-5", "FR-090-AC-7")]
    fn never_seen_sources_only_hold_work_that_needs_the_observation() {
        use crate::factory::view::dispatch_evidence;
        use crate::factory::view::why_not_moving::eligibility;
        use crate::plan::document::BatchBuild;
        let mut world = world();
        world.plan.batches[0].builds.push(BatchBuild {
            purpose: "merge test".into(),
            targets: Vec::new(),
            request: Some("req".into()),
            failed: None,
        });
        world.plan.changes[0].status.lane = Some("worker".into());
        world.plan.changes[0].radius = Some(Radius {
            depends_on: vec!["T-99".into()],
            ..Radius::default()
        });
        let first = [opened("open", 1, 3, "T-1", "h")];
        let report = view(&world, &first, Cut::default(), &[]);
        let rows = data(&report.why_not_moving);
        let missing = |source| Hold::SourceMissing { source };
        let evidence = dispatch_evidence(&world.plan, &first, 10);
        assert_eq!(rows["T-1"], eligibility(&world.plan, "T-1", &[], &evidence));
        assert_eq!(
            rows["T-1"],
            [
                missing(Source::Tracker),
                missing(Source::Review),
                missing(Source::Lane)
            ]
        );
        assert!(rows["B-1"].contains(&missing(Source::Build)));
        assert!(!rows.contains_key("T-2"));
        assert!(!rows.contains_key("T-3"));
        let mut later = first.to_vec();
        later.push(reviewed("clean", 2, 3, "h", ReviewVerdict::Clean));
        let resumed = view(&world, &later, Cut::default(), &[]);
        let holds = &data(&resumed.why_not_moving)["T-1"];
        assert!(!holds.contains(&missing(Source::Review)));
        assert!(holds.contains(&missing(Source::Lane)));
    }

    fn dispatch_queue(world: &World, log: &[Event]) -> crate::plan::queue::Queue {
        use crate::plan::document::Kind;
        use crate::plan::rules::Rules;

        let rules = Rules::from_kinds(
            [
                (Kind::Change, FoldKind::Change),
                (Kind::Batch, FoldKind::Batch),
                (Kind::LandingGroup, FoldKind::LandingGroup),
            ]
            .into_iter()
            .map(|(kind, fold)| (kind, world.rules.of(fold).unwrap().clone()))
            .collect(),
            Box::new(Guards),
        );
        let evidence = crate::factory::view::dispatch_evidence(&world.plan, log, 10);
        crate::plan::queue::next_with_evidence(&world.plan, &rules, "worker", &evidence).unwrap()
    }

    #[test]
    #[trace("FR-090-AC-5", "FR-090-AC-7", "FR-090-AC-18")]
    fn repo_gap_holds_only_an_unread_pull_prerequisite_and_stays_in_coverage() {
        use crate::factory::event::{LaneAssigned, RepoGap};
        use crate::factory::model::LaneName;
        use crate::factory::view::coverage::Freshness;
        use crate::plan::queue::Withhold;

        let mut world = world();
        world.plan.landing_groups.clear();
        let mut assigned = world.plan.batches[0].clone();
        assigned.name = "B-2".into();
        assigned.members = vec!["T-3".into()];
        assigned.status.state = "Testing".into();
        assigned.status.lane = Some("worker".into());
        world.plan.batches.push(assigned);
        let assignment = event(
            "assigned",
            2,
            Subject::Lane(LaneName::new("worker").unwrap()),
            Payload::LaneAssigned(LaneAssigned {
                item: ItemId::new("B-2").unwrap(),
            }),
        );
        let open = opened("open", 1, 3, "T-1", "h");
        let gap = |repository: Option<&str>| {
            event(
                "repo-gap",
                3,
                Subject::Program(ProgramId::new("p").unwrap()),
                Payload::LogSourceGap(SourceGap {
                    repo: repository.map(|repository| RepoGap {
                        revision: 10,
                        repositories: vec![Repository::new(repository).unwrap()],
                        since: None,
                        through: secs(3),
                    }),
                    source: Source::Repo,
                    since: secs(3),
                    code: FactoryErrorCode::SourceUnreadable,
                }),
            )
        };
        let hold = Hold::SourceMissing {
            source: Source::Repo,
        };
        for (repository, holds_b1) in [(Some("O/R"), true), (None, true), (Some("o/other"), false)]
        {
            let facts = [open.clone(), assignment.clone(), gap(repository)];
            let queue = dispatch_queue(&world, &facts);
            let report = view(&world, &facts, Cut::default(), &[]);
            let health = &data(&report.coverage).sources[&Source::Repo];
            assert_eq!(health.freshness, Freshness::Unavailable);
            assert_eq!(health.gaps.len(), 1);
            assert_eq!(
                data(&report.why_not_moving)
                    .get("B-1")
                    .is_some_and(|holds| holds.contains(&hold)),
                holds_b1,
            );
            assert_eq!(
                queue
                    .withheld
                    .iter()
                    .any(|row| row.item == "B-1"
                        && row.why == Withhold::Evidence { hold: hold.clone() }),
                holds_b1,
            );
            assert!(
                queue
                    .queue
                    .iter()
                    .any(|row| row.item == "B-2" && row.assigned)
            );
            assert!(!data(&report.why_not_moving).contains_key("B-2"));
        }

        // A frozen head is an exact prerequisite even without an observed ticket-to-pull link.
        world.plan.batches[1]
            .heads
            .insert("o/r#4".into(), "other-head".into());
        let facts = [open, assignment, gap(Some("o/other"))];
        let queue = dispatch_queue(&world, &facts);
        assert!(
            queue.withheld.iter().any(
                |row| row.item == "B-2" && row.why == Withhold::Evidence { hold: hold.clone() }
            )
        );
        let report = view(&world, &facts, Cut::default(), &[]);
        assert_eq!(data(&report.why_not_moving)["B-2"], [hold]);
    }

    #[test]
    #[trace("FR-081-AC-4", "FR-090-AC-5", "FR-090-AC-19")]
    fn overlap_uses_open_members_and_exact_landings_without_hiding_new_work() {
        use crate::factory::event::{Assigned, LaneAssigned};
        use crate::factory::model::LaneName;
        use crate::plan::queue::Withhold;

        let mut world = world();
        world.plan.landing_groups.clear();
        for (change, path) in world.plan.changes.iter_mut().zip(["a.rs", "b.rs", "a.rs"]) {
            change.radius = Some(Radius {
                files: vec![path.into()],
                ..Radius::default()
            });
        }
        world.plan.changes[0].status.state = "Merged".into();
        world.plan.changes[1].status.state = "Building".into();
        for change in &mut world.plan.changes[..2] {
            change.status.lane = Some("another".into());
        }
        world.plan.batches[0].status.state = "Testing".into();
        world.plan.batches[0].status.lane = Some("another".into());

        let offered = |world: &World, events: &[Event]| {
            let queue = dispatch_queue(world, events);
            assert!(queue.queue.iter().any(|row| row.item == "T-3"));
            let report = view(world, events, Cut::default(), &[]);
            assert!(!data(&report.why_not_moving).contains_key("T-3"));
        };
        let held = |world: &World, events: &[Event], blocker: &str, file: &str| {
            let queue = dispatch_queue(world, events);
            assert!(!queue.queue.iter().any(|row| row.item == "T-3"));
            let files = vec![file.to_owned()];
            assert!(queue.withheld.iter().any(|row| row.item == "T-3"
                && row.why
                    == Withhold::SharedFiles {
                        with: blocker.into(),
                        files: files.clone()
                    }));
            let report = view(world, events, Cut::default(), &[]);
            assert!(
                data(&report.why_not_moving)["T-3"].contains(&Hold::FileConflict {
                    with: blocker.into(),
                    files,
                })
            );
        };
        // A merged change still awaits tracker closure while the open member reserves only b.rs.
        offered(&world, &[]);
        let lane_reassigned = event(
            "lane-reassigned",
            11,
            Subject::Lane(LaneName::new("another").unwrap()),
            Payload::LaneAssigned(LaneAssigned {
                item: ItemId::new("T-1").unwrap(),
            }),
        );
        held(&world, &[lane_reassigned], "B-1", "a.rs");
        world.plan.changes[2].radius.as_mut().unwrap().files = vec!["b.rs".into()];
        held(&world, &[], "B-1", "b.rs");

        // An older final batch may have neither today's ended bit nor a member lane.
        world.plan.batches[0].status.state = "Landed".into();
        world.plan.batches[0].status.since_ms = secs(10).millis();
        world.plan.batches[0].facts.insert("landed".into(), true);
        world.plan.changes[1].status.lane = None;
        assert!(!world.plan.batches[0].status.ended);
        offered(&world, &[]);
        assert_eq!(world.plan.changes[1].status.state, "Building");
        world.plan.changes[1].status.lane = Some("another".into());

        let reassigned = event(
            "reassigned",
            11,
            Subject::Change(ticket("T-2")),
            Payload::PlanAssigned(Assigned {
                revision: 10,
                item: ItemId::new("T-2").unwrap(),
                lane: Some(LaneName::new("another").unwrap()),
            }),
        );
        held(&world, &[reassigned], "T-2", "b.rs");

        let mut newer = world.plan.batches[0].clone();
        newer.name = "B-2".into();
        newer.members = vec!["T-2".into()];
        newer.status.state = "Testing".into();
        newer.status.ended = false;
        newer.facts.clear();
        world.plan.batches.push(newer);
        held(&world, &[], "B-2", "b.rs");
    }

    #[test]
    #[trace("FR-090-AC-5", "FR-090-AC-19")]
    fn an_ordinary_ingress_into_a_merge_destination_keeps_its_file_reservation() {
        use crate::plan::queue::Withhold;

        let mut world = world();
        world.rules = world.rules.with(
            FoldKind::Change,
            pack(
                &world._dir.path().join("ambiguous"),
                "T-CHANGE",
                &["Planned", "Merged", "Closed"],
                &[
                    ("Planned", "Merged", "merge", None),
                    ("Planned", "Merged", "check", None),
                    ("Merged", "Closed", "close", None),
                ],
                &json!({"merge": {"sets": {"merged": true}}}),
                &json!([]),
            ),
        );
        world.plan.batches.clear();
        world.plan.landing_groups.clear();
        world.plan.changes[0].status.state = "Merged".into();
        world.plan.changes[0].status.lane = Some("another".into());
        let files = vec!["a.rs".to_owned()];
        for n in [0, 2] {
            world.plan.changes[n].radius = Some(Radius {
                files: files.clone(),
                ..Radius::default()
            });
        }
        let queue = dispatch_queue(&world, &[]);
        assert!(queue.withheld.iter().any(|row| row.item == "T-3"
            && row.why
                == Withhold::SharedFiles {
                    with: "T-1".into(),
                    files: files.clone()
                }));
        let report = view(&world, &[], Cut::default(), &[]);
        assert_eq!(
            data(&report.why_not_moving)["T-3"],
            [Hold::FileConflict {
                with: "T-1".into(),
                files,
            }]
        );
    }

    #[test]
    #[trace("FR-090-AC-5", "FR-090-AC-7")]
    fn review_without_repo_cannot_establish_current_head_and_failed_request_needs_no_poll() {
        use crate::plan::document::BatchBuild;
        let mut world = world();
        world.plan.batches[0].builds.push(BatchBuild {
            purpose: "merge test".into(),
            targets: Vec::new(),
            request: Some("old".into()),
            failed: Some("compile failed".into()),
        });
        let mut review = reviewed("findings", 2, 3, "h", ReviewVerdict::Findings);
        review.fact.related.push(Subject::Change(ticket("T-1")));
        let report = view(&world, &[review], Cut::default(), &[]);
        let rows = data(&report.why_not_moving);
        assert!(matches!(
            rows["T-1"].as_slice(),
            [
                Hold::FindingsOpen { .. },
                Hold::SourceMissing {
                    source: Source::Repo
                }
            ]
        ));
        assert!(!rows["B-1"].contains(&Hold::SourceMissing {
            source: Source::Build
        }));
        assert!(!rows.contains_key("T-2"));
    }

    #[trace("FR-090-AC-5", "FR-090-AC-6")]
    #[test]
    fn independent_member_of_blocked_batch_has_no_dependency_hold() {
        let mut world = world();
        world.plan.changes[0].radius = Some(Radius {
            depends_on: vec!["T-3".into()],
            ..Radius::default()
        });
        let report = view(&world, &[], Cut::default(), &[]);
        let rows = data(&report.why_not_moving);
        assert!(
            rows["T-1"]
                .iter()
                .any(|h| matches!(h,Hold::DependencyOpen{ticket,..} if ticket=="T-3"))
        );
        assert!(!rows.contains_key("T-2"));
        assert!(crate::factory::view::Evidence::default().partial_batch(&world.plan, "B-1"));
    }

    #[test]
    #[trace("FR-090-AC-4")]
    fn forecast_uses_only_the_revision_in_the_issued_record() {
        use crate::factory::event::ForecastIssued;
        use crate::factory::forecast::forecast;
        use crate::factory::view::derive_with_history;
        let world = world();
        let input = Replay {
            rules: &world.rules,
            plan: &world.plan,
            program: "p",
            plan_revision: 9,
            runner: &Guards,
        };
        let record = forecast(&input, &[], &[], secs(10), 17, 1000, (&[], None)).unwrap();
        let log = [
            plan_move("plan:p:1", 1, "T-1", "approve_queue", "Planned", "Ready"),
            event(
                "issued",
                10,
                Subject::Forecast(record.id.clone()),
                Payload::FactoryForecastIssued(ForecastIssued {
                    items: record.items.keys().cloned().collect(),
                }),
            ),
        ];
        let current = Replay {
            plan_revision: 10,
            ..input
        };
        let read = |history| {
            derive_with_history(
                &current,
                &log,
                Cut::default(),
                &[
                    Section::Timeline,
                    Section::Scoreboard,
                    Section::ForecastScores,
                ],
                history,
            )
        };
        let unknown = read(Ok(&[]));
        assert!(
            data(&unknown.timeline).batches[0]
                .forecast
                .contains("revision not recorded")
        );
        assert!(matches!(
            unknown.forecast_scores,
            Some(SectionResult::Unavailable {
                code: FactoryErrorCode::NoEstimate,
                ..
            })
        ));
        let mut partial_log = log.to_vec();
        partial_log.push(event(
            "issued-unmatched",
            11,
            Subject::Forecast(crate::factory::model::ForecastId::new("missing").unwrap()),
            Payload::FactoryForecastIssued(ForecastIssued {
                items: record.items.keys().cloned().collect(),
            }),
        ));
        let partial = derive_with_history(
            &current,
            &partial_log,
            Cut::default(),
            &[Section::ForecastScores],
            Ok(std::slice::from_ref(&record)),
        );
        assert!(matches!(
            partial.forecast_scores,
            Some(SectionResult::Unavailable {
                code: FactoryErrorCode::NoEstimate,
                ..
            })
        ));
        let mismatch = read(Ok(std::slice::from_ref(&record)));
        assert!(
            data(&mismatch.timeline).batches[0]
                .forecast
                .contains("forecast revision 9, plan revision 10")
        );
        assert_eq!(
            data(&mismatch.scoreboard).as_slice(),
            std::slice::from_ref(&record)
        );
        assert!(data(&mismatch.forecast_scores).scores.is_empty());
        let failed = read(Err("offline"));
        assert!(
            data(&failed.timeline).batches[0]
                .forecast
                .contains("offline")
        );
        assert!(matches!(
            failed.scoreboard,
            Some(SectionResult::Unavailable { .. })
        ));
    }

    #[test]
    #[trace("FR-100-AC-6")]
    fn the_delivery_report_carries_the_newest_forecast_of_its_plan_revision() {
        use crate::factory::event::ForecastIssued;
        use crate::factory::forecast::{GoalKind, forecast};
        use crate::factory::view::derive_with_history;
        let world = world();
        let mut plan = world.plan.clone();
        plan.delivery = serde_json::from_value(json!({
            "deliverables":[{"name":"base", "title":"Base", "done_when":"it is there"}],
            "delivers":[{"ticket":"T-1", "deliverable":"base"}],
            "targets":[{"name":"fair", "title":"Fair", "on":{"deliverable":"base"}, "by":"2026-01-02T00:00:00Z"}]
        }))
        .unwrap();
        let input = Replay {
            rules: &world.rules,
            plan: &plan,
            program: "p",
            plan_revision: 9,
            runner: &Guards,
        };
        let records =
            [10, 20].map(|at| forecast(&input, &[], &[], secs(at), 17, 1000, (&[], None)).unwrap());
        let log: Vec<_> = records
            .iter()
            .zip([10, 20])
            .map(|(record, at)| {
                event(
                    &format!("issued-{at}"),
                    at,
                    Subject::Forecast(record.id.clone()),
                    Payload::FactoryForecastIssued(ForecastIssued {
                        items: record.items.keys().cloned().collect(),
                    }),
                )
            })
            .collect();
        let read = |plan_revision, history: Result<&[crate::factory::forecast::Issued], &str>| {
            let input = Replay {
                plan_revision,
                ..input
            };
            let view =
                derive_with_history(&input, &log, Cut::default(), &[Section::Delivery], history);
            let report = data(&view.delivery);
            report.forecast.clone().ok_or(report.no_forecast.clone())
        };
        let found = read(9, Ok(&records)).expect("the forecast of this revision");
        assert_eq!((found.id, found.as_of), (records[1].id.clone(), secs(20)));
        assert_eq!(found.goals, records[1].goals);
        assert_eq!(found.goals[0].kind, GoalKind::Deliverable);
        assert_eq!(found.targets[0].name, "fair");
        assert_eq!((found.track.len(), &found.track), (3, &records[1].track));
        let without = |plan_revision, history| read(plan_revision, history).unwrap_err().unwrap();
        assert!(without(10, Ok(&records)).contains("plan revision 9"));
        assert!(without(9, Ok(&records[..1])).contains("not in the forecast history"));
        assert!(without(9, Err("offline")).contains("offline"));
        // The record keeps its goals on the way to and from the history.
        let line = serde_json::to_string(&records[1]).unwrap();
        let back: crate::factory::forecast::Issued = serde_json::from_str(&line).unwrap();
        assert_eq!(back, records[1]);
    }

    #[test]
    #[trace("FR-091-AC-9", "FR-091-AC-10", "FR-091-AC-11")]
    fn forecast_scores_only_an_exact_post_cutoff_final_stay() {
        use crate::factory::event::ForecastIssued;
        use crate::factory::forecast::archive::Span;
        use crate::factory::forecast::{Finish, forecast};
        use crate::factory::view::derive_with_history;

        let world = world();
        let input = Replay {
            rules: &world.rules,
            plan: &world.plan,
            program: "p",
            plan_revision: 9,
            runner: &Guards,
        };
        let observed = plan_move("plan:p:1", 10, "T-1", "approve_queue", "Planned", "Ready");
        let mut record = forecast(
            &input,
            &[],
            std::slice::from_ref(&observed),
            secs(11),
            17,
            1000,
            (&[], None),
        )
        .unwrap();
        let item = ItemId::new("T-1").unwrap();
        let cancelled = ItemId::new("T-2").unwrap();
        let range = Span {
            low_ms: 40_000,
            median_ms: 45_000,
            high_ms: 60_000,
        };
        record.items.insert(
            item.clone(),
            Finish::Range {
                range,
                samples: 3,
                chain: Vec::new(),
            },
        );
        record.items.insert(
            cancelled.clone(),
            Finish::Range {
                range,
                samples: 3,
                chain: Vec::new(),
            },
        );
        let log = [
            observed,
            event(
                "issued",
                11,
                Subject::Forecast(record.id.clone()),
                Payload::FactoryForecastIssued(ForecastIssued {
                    items: record.items.keys().cloned().collect(),
                }),
            ),
            plan_move("plan:p:2", 20, "T-1", "start_build", "Ready", "Building"),
            plan_move(
                "plan:p:3",
                30,
                "T-1",
                "freeze_for_review",
                "Building",
                "InReview",
            ),
            plan_move("plan:p:4", 40, "T-1", "merge", "InReview", "Merged"),
            plan_move("plan:p:5", 50, "T-1", "close", "Merged", "Closed"),
            plan_move("plan:p:6", 20, "T-2", "approve_queue", "Planned", "Ready"),
            plan_move("plan:p:7", 30, "T-2", "start_build", "Ready", "Building"),
            plan_move(
                "plan:p:8",
                40,
                "T-2",
                "freeze_for_review",
                "Building",
                "InReview",
            ),
            plan_move("plan:p:9", 50, "T-2", "merge", "InReview", "Merged"),
            plan_move("plan:p:10", 60, "T-2", "close", "Merged", "Closed"),
            event(
                "voided",
                61,
                Subject::Forecast(record.id.clone()),
                Payload::FactoryForecastVoided(crate::factory::event::ForecastVoided {
                    item: cancelled,
                }),
            ),
        ];
        let view = derive_with_history(
            &input,
            &log,
            Cut::default(),
            &[Section::ForecastScores],
            Ok(std::slice::from_ref(&record)),
        );
        let board = data(&view.forecast_scores);
        assert_eq!(board.scores.len(), 1);
        assert_eq!(board.scores[0].item, item);
        assert_eq!(board.scores[0].cutoff, secs(10));
        assert_eq!(board.scores[0].actual_ms, 50_000);
    }

    #[test]
    #[trace("FR-090-AC-12")]
    fn excluded_release_and_reorder_restore_the_recorded_hold_and_order() {
        use crate::factory::event::{HoldReleased, HoldSet, OrderSet};
        let mut world = world();
        world.plan.batches[0].members.reverse();
        let batch = |id, at, payload| {
            event(
                id,
                at,
                Subject::Batch(BatchName::new("B-1").unwrap()),
                payload,
            )
        };
        let order = |revision, first, second| {
            Payload::PlanOrderSet(OrderSet {
                revision,
                item: ItemId::new("B-1").unwrap(),
                order: vec![ItemId::new(first).unwrap(), ItemId::new(second).unwrap()],
            })
        };
        let mut log = [
            batch("first", 1, order(1, "T-1", "T-2")),
            batch(
                "held",
                2,
                Payload::PlanHoldSet(HoldSet {
                    kind: None,
                    revision: 2,
                    item: ItemId::new("B-1").unwrap(),
                    reason: "review".into(),
                    on: Some("lead".into()),
                }),
            ),
            batch(
                "released",
                4,
                Payload::PlanHoldReleased(HoldReleased {
                    revision: 3,
                    item: ItemId::new("B-1").unwrap(),
                }),
            ),
            batch("second", 5, order(4, "T-2", "T-1")),
        ];
        log[2].observed_time = secs(7);
        log[3].observed_time = secs(8);
        for cut in [
            Cut {
                at: Some(secs(3)),
                known_at: None,
            },
            Cut {
                at: None,
                known_at: Some(secs(6)),
            },
        ] {
            let report = view(&world, &log, cut, &[Section::Timeline]);
            let row = &data(&report.timeline).batches[0];
            assert_eq!(report.revision, Some(2));
            assert_eq!(row.wait_owner.as_deref(), Some("lead"));
            assert_eq!(row.tickets[0].item, "T-1");
            assert_eq!(row.tickets[1].item, "T-2");
        }
    }

    fn view(world: &World, events: &[Event], cut: Cut, sections: &[Section]) -> FactoryView {
        derive(
            &Replay {
                rules: &world.rules,
                plan: &world.plan,
                program: "p",
                plan_revision: 10,
                runner: &Guards,
            },
            events,
            cut,
            sections,
        )
    }

    fn data<T>(section: &Option<SectionResult<T>>) -> &T {
        match section.as_ref().expect("selected section") {
            SectionResult::Available { data, .. } => data,
            SectionResult::Unavailable { reason, .. } => panic!("{reason}"),
        }
    }

    #[test]
    #[trace(
        "FR-090-AC-1",
        "FR-090-AC-2",
        "FR-090-AC-3",
        "FR-090-AC-12",
        "FR-090-AC-14",
        "FR-089-AC-8"
    )]
    fn view_is_a_stable_read_only_cut_with_the_merge_evidence() {
        let world = world();
        let before = world.plan.clone();
        let mut merge = merged("later", 20, 3);
        merge.observed_time = secs(45);
        let events = [
            opened("open", 10, 3, "T-1", "h"),
            pushed("newer", 30, 3, "h"),
            merge,
        ];
        let report = view(&world, &events, Cut::default(), &[]);
        let bytes = serde_json::to_string(&report).unwrap();
        assert_eq!(FactoryView::parse(&bytes).unwrap(), report);
        assert_eq!(
            serde_json::to_string(&view(&world, &events, Cut::default(), &[])).unwrap(),
            bytes
        );
        assert!(FactoryView::parse(&bytes.replace("factory-view/1", "factory-view/3")).is_err());
        assert!(FactoryView::parse(&bytes.replacen('{', "{\"unexpected\":true,", 1)).is_err());
        let batch = &data(&report.timeline).batches[0];
        assert_eq!(batch.item, "B-1");
        assert_eq!(batch.tickets[0].item, "T-1");
        assert_eq!(batch.tickets[1].item, "T-2");
        assert_eq!(batch.tickets[0].pull_requests, [pr(3)]);
        assert_eq!(
            batch.tickets[0].disagreements[0].message,
            "merge observed, plan still Planned"
        );
        assert_eq!(
            batch.tickets[0].disagreements[0]
                .evidence
                .as_ref()
                .unwrap()
                .at,
            Some(secs(20))
        );
        assert_eq!(batch.tickets[0].late_events.len(), 1);
        assert!(batch.forecast.contains("no estimate"));
        assert_eq!(world.plan, before);
        for cut in [
            Cut {
                at: Some(secs(19)),
                known_at: None,
            },
            Cut {
                at: None,
                known_at: Some(secs(44)),
            },
        ] {
            let partial = view(&world, &events, cut, &[Section::Timeline]);
            assert!(partial.waves.is_none());
            assert!(
                !data(&partial.timeline).batches[0].tickets[0]
                    .disagreements
                    .iter()
                    .any(|d| d.message.contains("merge observed"))
            );
        }
    }

    #[test]
    #[trace("FR-090-AC-4", "FR-090-AC-7", "FR-090-AC-13", "FR-089-AC-5")]
    fn empty_program_failure_and_a_source_gap_are_distinct() {
        let mut world = world();
        let gap = event(
            "log:gap",
            10,
            Subject::Program(ProgramId::new("p").unwrap()),
            Payload::LogSourceGap(SourceGap {
                repo: None,
                source: Source::Build,
                since: secs(2),
                code: FactoryErrorCode::SourceUnreadable,
            }),
        );
        use crate::factory::event::{CapacitySampled, SourceResumed};
        use crate::factory::model::HostName;
        use crate::factory::view::coverage::Freshness;
        let sample = |id, at| {
            event(
                id,
                at,
                Subject::Host(HostName::new("worker").unwrap()),
                Payload::BuildCapacitySampled(CapacitySampled {
                    units_total: 4,
                    units_used: 1,
                    memory_total: Some(1024),
                    memory_used: Some(512),
                }),
            )
        };
        let mut log = vec![
            sample("first", 1),
            build_queued(
                "queued",
                2,
                "req",
                vec![subject_of(BuildSubjectKind::Batch, "B-1", None)],
            ),
            gap,
        ];
        let report = view(&world, &log, Cut::default(), &[]);
        assert!(
            data(&report.why_not_moving)["T-1"]
                .iter()
                .any(|hold| matches!(hold, Hold::HostCapacity { hosts, .. } if hosts.is_empty()))
        );
        log.push(event(
            "resumed",
            11,
            Subject::Program(ProgramId::new("p").unwrap()),
            Payload::LogSourceResumed(SourceResumed {
                prospective: None,
                receipts: Vec::new(),
                source: Source::Build,
            }),
        ));
        log.push(sample("second", 12));
        let sections = [Section::Coverage, Section::Builds];
        let fresh = view(&world, &log, Cut::default(), &sections);
        assert!(
            data(&fresh.coverage).sources[&Source::Build]
                .gaps
                .is_empty()
        );
        assert_eq!(data(&fresh.builds).hosts.len(), 1);
        assert!(
            matches!(&fresh.builds, Some(SectionResult::Available { sources, .. })
            if !sources.contains_key(&Source::Build))
        );
        let stale = view(
            &world,
            &log,
            Cut {
                at: Some(secs(1_000_000)),
                known_at: None,
            },
            &sections,
        );
        assert!(data(&stale.builds).hosts.is_empty());
        assert!(
            matches!(&stale.builds, Some(SectionResult::Available { sources, .. })
            if sources.get(&Source::Build) == Some(&Freshness::Stale))
        );
        assert!(stale.timeline.is_none());
        assert_eq!(data(&report.coverage).sources[&Source::Build].gaps.len(), 1);
        assert!(
            data(&report.why_not_moving)["T-1"]
                .iter()
                .any(|hold| matches!(
                    hold,
                    Hold::SourceMissing {
                        source: Source::Build
                    }
                ))
        );
        assert_eq!(data(&report.timeline).batches.len(), 1);
        assert!(data(&report.builds).hosts.is_empty());
        assert!(matches!(
            report.scoreboard,
            Some(SectionResult::Unavailable { .. })
        ));
        world.plan = Plan::default();
        assert_eq!(
            view(&world, &[], Cut::default(), &[]).status,
            "no plan recorded"
        );
        let failed = FactoryView::failed(
            "p",
            &[],
            &crate::factory::error::FactoryError::store("offline"),
        );
        assert_eq!(failed.status, "unavailable");
        assert!(matches!(
            failed.timeline,
            Some(SectionResult::Unavailable {
                code: FactoryErrorCode::Store,
                ..
            })
        ));
    }

    #[test]
    #[trace("FR-090-AC-8", "FR-090-AC-10")]
    fn waves_show_independent_chains_and_keep_merge_slots_separate() {
        let mut world = world();
        let mut more = world.plan.batches[0].clone();
        more.members.clear();
        for (id, needs) in [
            ("B-2", "B-1"),
            ("B-3", ""),
            ("B-4", "B-3"),
            ("B-5", "B-5"),
            ("B-6", "B-7"),
            ("B-7", "B-6"),
        ] {
            more.name = id.into();
            more.waits_on = (!needs.is_empty())
                .then(|| needs.to_owned())
                .into_iter()
                .collect();
            world.plan.batches.push(more.clone());
        }
        world.plan.changes[0].radius = Some(Radius {
            depends_on: vec!["T-99".into()],
            ..Radius::default()
        });
        let view = view(&world, &[], Cut::default(), &[]);
        let schedule = data(&view.waves);
        assert_eq!(schedule.plan.waves[0].batches[..2], ["B-1", "B-3"]);
        assert!(schedule.plan.cyclic.contains(&"B-6".into()));
        assert!(schedule.plan.cyclic.contains(&"B-5".into()));
        assert!(
            schedule
                .overlap
                .iter()
                .any(|pair| pair.left == "B-2" && pair.right == "B-3")
        );
        assert!(
            !schedule
                .overlap
                .iter()
                .any(|pair| pair.left == "B-1" && pair.right == "B-2")
        );
        assert!(!schedule.plan.external.is_empty());
        assert!(
            schedule
                .overlap
                .iter()
                .any(|pair| pair.could_overlap && !pair.unknown.is_empty())
        );
        assert_eq!(
            schedule.prerequisites["B-4"],
            std::collections::BTreeSet::from(["B-3".to_owned()])
        );
        let queue = data(&view.merge_queue);
        assert_eq!(queue.groups[0].position, 1);
        assert_eq!(queue.groups[0].batches, ["B-1"]);
        assert!(!queue.eligible.contains(&"B-3".into()));
        assert!(!queue.eligible.contains(&"B-1".into()));
    }

    #[test]
    #[trace("FR-090-AC-9", "FR-090-AC-11")]
    fn shared_test_is_one_request_and_dispatch_freezes_verification() {
        let mut world = world();
        world.plan.batches[0].dispatch = Some(Dispatch {
            lane: "code".into(),
            assignment_ms: 3000,
            plan_revision: 2,
            members: vec!["T-1".into(), "T-2".into()],
        });
        let verify = |revision, target: &str| {
            event(
                target,
                revision,
                Subject::Batch(BatchName::new("B-1").unwrap()),
                Payload::PlanVerifySet(VerifySet {
                    revision: u64::try_from(revision).unwrap(),
                    item: ItemId::new("B-1").unwrap(),
                    verification: Verification {
                        targets: vec![target.into()],
                        ..Verification::default()
                    },
                }),
            )
        };
        let queue = build_queued(
            "q",
            5,
            "req",
            vec![subject_of(BuildSubjectKind::LandingGroup, "G-1", None)],
        );
        use crate::factory::event::RadiusSet;
        use crate::factory::view::reports::Figure;
        use crate::plan::document::Actuals;
        let actual = |revision, path: &str| {
            event(
                path,
                revision,
                Subject::Change(ticket("T-1")),
                Payload::PlanRadiusSet(Box::new(RadiusSet {
                    revision: u64::try_from(revision).unwrap(),
                    ticket: ticket("T-1"),
                    radius: Radius {
                        actuals: Some(Actuals {
                            files: vec![path.into()],
                            ..Actuals::default()
                        }),
                        ..Radius::default()
                    },
                })),
            )
        };
        let usage = |id: &str, at, input_tokens| {
            event(
                id,
                at,
                Subject::Change(ticket("T-1")),
                Payload::TokenUsageRecorded(crate::factory::event::UsageRecorded {
                    series: crate::factory::model::TokenSeries::new(id).unwrap(),
                    role: "code".into(),
                    model: "test".into(),
                    input_tokens,
                    output_tokens: 1,
                    tickets: vec![ticket("T-1")],
                }),
            )
        };
        let events = [
            verify(1, "frozen"),
            verify(4, "changed"),
            queue,
            usage("old-usage", 2, 100),
            usage("new-usage", 5, 12),
            build_queued(
                "old",
                1,
                "previous",
                vec![subject_of(BuildSubjectKind::Batch, "B-1", None)],
            ),
            opened("open", 1, 3, "T-1", "h"),
            reviewed("prior", 2, 3, "h", ReviewVerdict::Findings),
            reviewed("current", 5, 3, "h", ReviewVerdict::Clean),
            actual(2, "previous.rs"),
            actual(6, "current.rs"),
        ];
        let early = view(
            &world,
            &events,
            Cut {
                at: Some(secs(4)),
                known_at: None,
            },
            &[Section::Reports],
        );
        let before = &data(&early.reports)[0];
        assert!(matches!(before.files, Figure::NotRecorded { .. }));
        assert!(matches!(before.builds, Figure::NotRecorded { .. }));
        assert!(matches!(before.reviews, Figure::NotRecorded { .. }));
        assert!(matches!(before.tokens, Figure::NotRecorded { .. }));
        let report = view(&world, &events, Cut::default(), &[]);
        let builds = data(&report.builds);
        assert_eq!(builds.total, 2);
        assert_eq!(builds.by_ticket["T-1"], builds.by_ticket["T-2"]);
        assert_eq!(builds.by_ticket["T-1"].len(), 2);
        let row = &data(&report.reports)[0];
        assert!(
            matches!(&row.builds, Figure::Recorded { value } if value.len() == 1 && value[0].request_id.as_str() == "req")
        );
        assert!(
            matches!(&row.files, Figure::Recorded { value } if value.len() == 1 && value.contains("current.rs"))
        );
        assert!(matches!(&row.reviews, Figure::Recorded { value } if value.len() == 1));
        assert!(matches!(row.findings, Figure::Recorded { value: 0 }));
        assert!(
            matches!(&row.verification,crate::factory::view::reports::Figure::Recorded{value} if value.targets==["frozen"])
        );
        assert!(
            matches!(&row.tokens, Figure::Recorded { value } if value.len() == 1 && value[0].input == 12)
        );
    }
}
