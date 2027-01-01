// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use clap::{CommandFactory, Parser};
use ix_trace_rs::trace;

use super::cli::{Changed, Command, Write, show, show_with_events, write_plan};
use super::controller::Request;
use super::document::{Event, Kind, Plan, Radius, Risk};
use super::edit::{Editor, Hold, Place, RadiusEdit};
use super::observe::Observations;
use super::rules::{Fsl, PackDirs, RuleRunner, Rules};
use super::{PlanCode, PlanError, facts, queue, render};
use crate::flow::FlowError;
use crate::flow::evaluate::Subject;
use crate::flow::fsl::{Evaluation, Evaluator, Job, Verdict};
use crate::flow::pack::{FactValue, Pack};
use crate::program_registry;
use crate::program_review::ProgramScope;
use crate::program_store::{MemoryStore, ProgramStore, StoreError};
use crate::tracker::Completion;

mod delivery;
mod recorded_waits;

const PROGRAM: &str = "DEMO";
const REPO: &str = "example-org/parcels";
const LANE: &str = "host-a:demo:one";
const OTHER_LANE: &str = "host-a:demo:two";

fn packs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs")
}

fn dirs(root: &Path) -> PackDirs {
    PackDirs {
        change_pack: Some(root.join("change")),
        batch_pack: Some(root.join("batch")),
        landing_pack: Some(root.join("landing")),
        fsl: "fsl".into(),
    }
}

/// Answers every rule the same way, to test commands apart from the evaluator.
struct Always(Verdict);

impl RuleRunner for Always {
    fn run(&self, _: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        Ok(jobs
            .iter()
            .map(|_| Evaluation {
                verdict: self.0,
                witness: Vec::new(),
                cause: None,
            })
            .collect())
    }
}

fn rules() -> Rules {
    Rules::load(&dirs(&packs()), Box::new(Always(Verdict::Holds)))
        .unwrap()
        .with_observations(Box::new(Sources::at("aaa")))
}

/// The rules with the real `fsl`, or `None` after saying that the test is skipped.
fn fsl_rules(test: &str) -> Option<Rules> {
    let path = PathBuf::from(std::env::var_os("IX_BOARD_FSL").unwrap_or_else(|| "fsl".into()));
    if let Err(error) = Evaluator::open(&path) {
        eprintln!("SKIPPED {test}: {error}");
        return None;
    }
    Some(
        Rules::load(&dirs(&packs()), Box::new(Fsl(path)))
            .unwrap()
            .with_observations(Box::new(Sources::at("aaa"))),
    )
}

/// A plan with a clock that ticks one second for each command.
struct Desk {
    plan: Plan,
    rules: Rules,
    now_ms: i64,
}

impl Desk {
    fn new(rules: Rules) -> Self {
        Self {
            plan: Plan::default(),
            rules,
            now_ms: 1_767_225_600_000,
        }
    }

    /// Three jobs in the repository, in the start state.
    fn with_jobs(count: usize) -> Self {
        let mut desk = Self::new(rules());
        desk.add(count);
        desk
    }

    fn add(&mut self, count: usize) {
        let tickets = tickets(1..=count);
        self.done("add", |e| e.add(&tickets, REPO));
    }

    fn try_as(
        &mut self,
        command: &str,
        change: impl FnOnce(&mut Editor<'_>) -> Result<(), PlanError>,
    ) -> Result<Vec<Event>, PlanError> {
        self.now_ms += 1000;
        let mut editor = Editor::new(
            self.plan.clone(),
            &self.rules,
            command,
            "tester",
            self.now_ms,
        )
        .for_program("prog");
        change(&mut editor)?;
        let events = editor.events().to_vec();
        self.plan = editor.plan;
        Ok(events)
    }

    fn done(
        &mut self,
        command: &str,
        change: impl FnOnce(&mut Editor<'_>) -> Result<(), PlanError>,
    ) -> Vec<Event> {
        self.try_as(command, change).unwrap()
    }

    /// The error of a command that must change nothing.
    fn refused(
        &mut self,
        change: impl FnOnce(&mut Editor<'_>) -> Result<(), PlanError>,
    ) -> PlanError {
        let before = self.plan.clone();
        let error = self.try_as("refused", change).unwrap_err();
        assert_eq!(self.plan, before);
        error
    }

    fn moves(&mut self, item: &str, operations: &[&str]) {
        for operation in operations {
            self.done("move", |e| e.move_item(item, operation, None));
        }
    }

    fn state(&self, item: &str) -> &str {
        &self.plan.status(item).unwrap().state
    }

    fn queue(&self, lane: &str) -> Vec<String> {
        queue::next(&self.plan, &self.rules, lane)
            .unwrap()
            .queue
            .into_iter()
            .map(|item| item.item)
            .collect()
    }
}

fn tickets(numbers: impl IntoIterator<Item = usize>) -> Vec<String> {
    numbers.into_iter().map(|n| format!("EX-{n}")).collect()
}

fn waits(reason: &str) -> Hold {
    Hold {
        kind: None,
        reason: reason.to_owned(),
        on: Some("EX-99".to_owned()),
    }
}

#[test]
#[trace("FR-075-AC-2", "FR-075-AC-5")]
fn a_declared_move_changes_the_state_and_records_who_when_what_from_and_to() {
    let mut desk = Desk::with_jobs(1);
    assert_eq!(desk.state("EX-1"), "Listed");

    let events = desk.done("move", |e| e.move_item("EX-1", "clear", None));
    let expected = Event {
        at_ms: desk.now_ms,
        by: "tester".to_owned(),
        command: "move".to_owned(),
        item: "EX-1".to_owned(),
        operation: Some("clear".to_owned()),
        from: Some("Listed".to_owned()),
        to: Some("Cleared".to_owned()),
        ..Event::default()
    };
    assert_eq!(events, std::slice::from_ref(&expected));
    assert_eq!(desk.plan.history.last(), Some(&expected));
    let status = desk.plan.status("EX-1").unwrap();
    assert_eq!(
        (status.state.as_str(), status.since_ms),
        ("Cleared", desk.now_ms)
    );

    // A guarded move says that its guard was not checked.
    let events = desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    assert_eq!(
        events[0].guard_not_checked.as_deref(),
        Some("TakeOnlyCleared")
    );
    let text = render::changed(&Changed {
        deferred: None,
        format: "plan-change/1",
        satisfaction: None,
        program: PROGRAM.to_owned(),
        revision: 1,
        events,
        cannot_tell: Vec::new(),
        skipped: Vec::new(),
        requests: Vec::new(),
    });
    assert!(
        text.contains("GUARD NOT CHECKED: TakeOnlyCleared"),
        "{text}"
    );
}

#[test]
#[trace("FR-076-AC-1")]
fn a_change_move_made_by_hand_is_checked_when_the_pack_declares_its_operation() {
    for (verdict, wanted) in [
        (
            Verdict::Broken,
            "would leave EX-1 breaking FinishOnlyChecked",
        ),
        (
            Verdict::CannotTell,
            "needs FinishOnlyChecked to hold on EX-1",
        ),
    ] {
        let rules = Rules::load(&dirs(&packs()), Box::new(Always(verdict))).unwrap();
        let mut desk = Desk::new(rules);
        desk.add(1);
        desk.moves("EX-1", &["clear"]);
        desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
        desk.moves("EX-1", &["begin", "present"]);
        let error = desk.refused(|e| e.move_item("EX-1", "finish", None));
        assert!(error.message.contains(wanted), "{error}");
        assert_eq!(desk.state("EX-1"), "Checking");
    }
    let mut desk = Desk::with_jobs(1);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    let events = desk.done("move", |e| e.move_item("EX-1", "finish", None));
    assert_eq!(events[0].guard_not_checked, None);
}

#[test]
#[trace("FR-075-AC-3")]
fn an_undeclared_move_and_a_move_from_a_wrong_state_are_refused() {
    let mut desk = Desk::with_jobs(1);
    let error = desk.refused(|e| e.move_item("EX-1", "teleport", None));
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    assert_eq!(error.code.exit(), 2);
    assert_eq!(
        error.message,
        "lifecycle EXAMPLE-JOB declares no operation teleport; from Listed, the state of EX-1, \
         it declares clear, drop"
    );

    let error = desk.refused(|e| e.move_item("EX-1", "redo", None));
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    assert_eq!(
        error.message,
        "lifecycle EXAMPLE-JOB declares redo from Checking and not from Listed, the state of EX-1"
    );
    let error = desk.refused(|e| e.move_item("EX-1", "clear", Some("Done")));
    assert!(
        error.message.contains("to Cleared and not to Done"),
        "{error}"
    );

    let error = desk.refused(|e| e.move_item("EX-7", "clear", None));
    assert_eq!((error.code, error.code.exit()), (PlanCode::UnknownItem, 3));
}

#[test]
#[trace("FR-075-AC-4")]
fn a_malformed_or_foreign_lifecycle_is_an_error_and_a_missing_pack_is_named() {
    for (from, to, expected) in [
        ("lifecycle/1", "lifecycle/2", "format lifecycle/2"),
        ("\"title\"", "\"sets\": 1, \"title\"", "sets"),
        ("EXAMPLE-CRATE", "OTHER", "it is OTHER"),
        ("\"to\": \"Packing\"", "\"to\": \"Lost\"", "state Lost"),
        ("\"Emptied\"]", "\"Emptied\", \"Spare\"]", "Named, Spare"),
        ("\"to\": \"Emptied\"", "\"to\": \"Named\"", "Named, Emptied"),
    ] {
        let root = tempfile::tempdir().unwrap();
        for kind in ["change", "batch", "landing"] {
            std::fs::create_dir(root.path().join(kind)).unwrap();
            for entry in std::fs::read_dir(packs().join(kind)).unwrap() {
                let entry = entry.unwrap();
                let to = root.path().join(kind).join(entry.file_name());
                std::fs::copy(entry.path(), to).unwrap();
            }
        }
        let file = root.path().join("batch/lifecycle.json");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains(from), "{from}");
        std::fs::write(&file, text.replace(from, to)).unwrap();
        let error = Rules::load(&dirs(root.path()), Box::new(Always(Verdict::Holds)))
            .err()
            .unwrap_or_else(|| panic!("{to} was accepted"));
        assert_eq!((error.code, error.code.exit()), (PlanCode::Rules, 3));
        assert!(error.message.contains(expected), "{error}");
        assert!(error.message.contains("lifecycle.json"), "{error}");
    }

    let mut desk = Desk::with_jobs(1);
    desk.plan.changes[0].status.lifecycle = "OLD-JOB".to_owned();
    let error = desk.refused(|e| e.move_item("EX-1", "clear", None));
    assert_eq!(error.code, PlanCode::Rules);
    assert!(
        error.message.contains("OLD-JOB") && error.message.contains("EXAMPLE-JOB"),
        "{error}"
    );

    let unnamed = PackDirs {
        batch_pack: None,
        ..dirs(&packs())
    };
    let mut desk = Desk::new(Rules::load(&unnamed, Box::new(Always(Verdict::Holds))).unwrap());
    desk.add(1);
    let error = desk.refused(|e| e.batch_create("B1", &tickets([1]), None));
    assert_eq!(error.code, PlanCode::Rules);
    assert!(
        error.message.contains("IX_BOARD_PLAN_BATCH_PACK"),
        "{error}"
    );
}

#[test]
#[trace("FR-075-AC-6")]
fn a_hold_keeps_its_reason_and_returns_to_the_state_it_left_only() {
    let mut desk = Desk::with_jobs(1);
    let error = desk.refused(|e| e.hold("EX-1", None, waits("early")));
    assert_eq!(error.code, PlanCode::UndeclaredMove);

    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    let error = desk.refused(|e| e.move_item("EX-1", "pause", None));
    assert!(error.message.contains("plan hold EX-1"), "{error}");
    let error = desk.refused(|e| e.hold("EX-1", None, waits("which")));
    assert!(error.message.contains("(pause, ask)"), "{error}");
    let error = desk.refused(|e| e.hold("EX-1", Some("redo"), waits("no wait")));
    assert!(error.message.contains("not a wait"), "{error}");

    desk.done("hold", |e| {
        e.hold("EX-1", Some("pause"), waits("parts missing"))
    });
    let held_at = desk.now_ms;
    let wait = desk.plan.status("EX-1").unwrap().wait.clone().unwrap();
    assert_eq!(
        (
            wait.reason.as_str(),
            wait.on.as_deref(),
            wait.by.as_str(),
            wait.resumes_to.as_str(),
            wait.since_ms
        ),
        (
            "parts missing",
            Some("EX-99"),
            "tester",
            "Checking",
            held_at
        )
    );

    // A wait entered from a wait returns to where the first one began.
    desk.done("hold", |e| e.hold("EX-1", Some("ask"), waits("a decision")));
    assert_eq!(desk.state("EX-1"), "Asked");
    let error = desk.refused(|e| e.move_item("EX-1", "answer", Some("Making")));
    assert!(error.message.contains("it left Checking"), "{error}");
    let events = desk.done("release", |e| e.release("EX-1"));
    assert_eq!(events[0].operation.as_deref(), Some("answer"));
    assert_eq!(desk.state("EX-1"), "Checking");
    assert_eq!(desk.plan.status("EX-1").unwrap().wait, None);
    let error = desk.refused(|e| e.release("EX-1"));
    assert!(error.message.contains("does not wait"), "{error}");
}

/// Jobs 1 to 4 in batch B1.
fn batched() -> Desk {
    let mut desk = Desk::with_jobs(6);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=4), Some(LANE))
    });
    desk
}

#[test]
#[trace("FR-055-AC-8")]
fn planning_writes_require_reader_compatibility_acknowledgement() {
    let mut desk = batched();
    let before = desk.plan.clone();
    let error = desk
        .line("batch analysis B1 staffing --inputs rev1 --evidence note:1 --finding observed --owner lead --next reconcile --reason first")
        .unwrap_err();
    assert!(
        error.message.contains("--allow-incompatible-readers"),
        "{error}"
    );
    assert_eq!(desk.plan, before);
}

#[test]
#[trace("FR-075-AC-1", "FR-075-AC-16", "FR-090-AC-2", "FR-090-AC-4")]
fn planning_evidence_separates_demand_assignment_and_analysis_freshness() {
    use super::analysis::{Analysis, Progress, report};
    let mut desk = batched();
    let project = |plan: &Plan| {
        let view = report(plan, None, Err("no telemetry"), None, 100);
        view.batches["B1"].clone()
    };
    let blank = project(&desk.plan);
    assert_eq!(blank.analyses.len(), 4);
    assert!(
        blank
            .analyses
            .values()
            .all(|row| row.status == Progress::Missing)
    );
    assert_eq!(blank.lanes.requested, None);
    assert_eq!(blank.lanes.assigned.into_iter().collect::<Vec<_>>(), [LANE]);
    assert_eq!(blank.lanes.observed, None);
    let check = "batch analysis B1 staffing --inputs v1 --evidence note:1 --finding blocked --owner lead --next reconcile --reason review --allow-incompatible-readers";
    desk.line("batch demand B1 --lanes 3 --reason parallel --allow-incompatible-readers")
        .unwrap();
    desk.line(&format!("{check} --partial")).unwrap();
    assert_eq!(
        project(&desk.plan).analyses[&Analysis::Staffing].status,
        Progress::Partial
    );
    desk.line(check).unwrap();
    let row = project(&desk.plan);
    assert_eq!(row.analyses[&Analysis::Staffing].status, Progress::Done);
    assert_eq!(row.lanes.requested, Some(3));
    assert_eq!(row.lanes.assigned.len(), 1);
    assert!(row.lanes.observed.is_none());
    desk.line("batch demand B1 --lanes 0 --reason pause --allow-incompatible-readers")
        .unwrap();
    let report = project(&desk.plan);
    assert_eq!(report.lanes.requested, Some(0));
    assert_eq!(report.analyses[&Analysis::Staffing].status, Progress::Stale);
    assert_eq!(
        report.analyses[&Analysis::Staffing]
            .record
            .as_ref()
            .unwrap()
            .finding,
        "blocked"
    );
    assert_eq!(
        desk.plan.batches[0].planning.analyses[&Analysis::Staffing].len(),
        2
    );
    desk.line("batch demand B1 --clear --reason rethink")
        .unwrap();
    assert_eq!(project(&desk.plan).lanes.requested, None);
    desk.line("batch add B1 EX-5").unwrap();
    assert_eq!(
        project(&desk.plan).analyses[&Analysis::Staffing].status,
        Progress::Stale
    );
}

#[test]
#[trace("FR-075-AC-1", "FR-075-AC-16", "FR-090-AC-2")]
fn planning_evidence_expires_at_the_cut_and_survives_document_round_trip() {
    use super::analysis::{Analysis, PlanningReport, Progress, report};
    let mut desk = batched();
    let base = "batch analysis B1 impact --inputs base --evidence pr:7 --finding shared --owner coord --next verify --reason intake --allow-incompatible-readers";
    assert!(
        desk.line(&format!("{base} --valid-until 2001-01-01T00:00:00Z"))
            .is_err()
    );
    assert!(desk.plan.batch("B1").unwrap().planning.is_empty());
    let expiry = desk.now_ms + 5000;
    let pull = format!("{REPO}#42");
    desk.plan.batches[0]
        .heads
        .insert(pull.clone(), "original".into());
    let date = crate::factory::model::Timestamp::from_millis(expiry).unwrap();
    desk.line(&format!("{base} --valid-until {date}")).unwrap();
    let mut scope = ProgramScope::new(PROGRAM);
    scope.plan = desk.plan;
    let saved = scope.to_body().unwrap();
    let mut loaded = ProgramScope::from_body(PROGRAM, &saved).unwrap();
    let show = |plan: &Plan, time| report(plan, Some("B1"), Err("offline"), None, time);
    let progress =
        |plan: &Plan, time| show(plan, time).batches["B1"].analyses[&Analysis::Impact].status;
    assert_eq!(progress(&loaded.plan, expiry - 1), Progress::Done);
    assert_eq!(progress(&loaded.plan, expiry), Progress::Stale);
    loaded.plan.batches[0].planning.requested_lanes = Some(2);
    assert_eq!(progress(&loaded.plan, expiry - 1), Progress::Done);
    loaded.plan.batches[0].heads.insert(pull, "changed".into());
    assert_eq!(progress(&loaded.plan, expiry - 1), Progress::Stale);
    let report = show(&loaded.plan, expiry - 1);
    let program = crate::program_registry::ProgramDefinition::new(9, loaded);
    let single = super::cli::show(&program, Some("B1")).unwrap();
    assert!(single.planning.unplanned.is_none());
    assert_eq!(single.planning.batches.len(), 1);
    assert!(render::show(&single).contains("impact: stale"));
    assert!(render::show(&single).contains("evidence pr:7"));
    let json = serde_json::to_value(&single).unwrap();
    assert_eq!(
        json["planning"]["batches"]["B1"]["analyses"]["impact"]["status"],
        "stale"
    );
    let bytes = serde_json::to_vec(&report).unwrap();
    assert_eq!(
        serde_json::from_slice::<PlanningReport>(&bytes).unwrap(),
        report
    );
}

#[test]
#[trace("FR-055-AC-4", "FR-075-AC-16", "FR-090-AC-4")]
fn planning_evidence_includes_open_scope_and_loose_changes_once() {
    use super::unplanned::{Tracker, from_snapshot};
    use crate::work_scope::{Scope, ScopeRef, ScopeRefKind};
    let mut scope = ProgramScope::new(PROGRAM);
    scope.plan = batched().plan;
    scope.plan.changes[5].status.ended = true;
    scope.scope = Some(Scope::new(
        tickets([1, 5, 7, 8])
            .into_iter()
            .map(|id| ScopeRef {
                kind: ScopeRefKind::Ticket,
                id,
                label: None,
            })
            .collect(),
        None,
        "test",
    ));
    let program = crate::program_registry::ProgramDefinition::new(7, scope);
    let missing = from_snapshot(&program, Err("offline"));
    assert!(matches!(missing.tracker, Tracker::Unavailable { .. }));
    assert_eq!(missing.tickets.len(), 1);
    assert_eq!(missing.tickets[0].identifier, "EX-5");
    assert!(missing.tickets[0].plan_only);
    let mut snapshot = crate::WorkspaceSnapshot {
        fetched_at: 1,
        projects: vec![],
        issues: vec![],
    };
    for id in [1, 5, 7, 8, 9] {
        snapshot.issues.push(serde_json::from_value(serde_json::json!({
            "id": format!("id-{id}"), "identifier": format!("EX-{id}"), "title": "change",
            "description": null, "state": "Todo", "state_name": "Todo",
            "state_type": if id == 8 { "completed" } else { "unstarted" },
            "parent_id": null, "team_key": "EX", "assignee_id": null, "assignee_name": null,
            "project_id": null, "project_milestone_id": null, "priority": 0.0, "sort_order": 0.0,
            "blocked_by": [], "created_at": null, "updated_at": null, "attachment_urls": [],
            "attachments_complete": true
        })).unwrap());
    }
    let result = from_snapshot(&program, Ok(&snapshot));
    assert!(matches!(
        result.tracker,
        Tracker::Available { stale: true, .. }
    ));
    assert_eq!(
        result
            .tickets
            .iter()
            .map(|r| r.identifier.as_str())
            .collect::<Vec<_>>(),
        ["EX-5", "EX-7"]
    );
    assert!(result.tickets.iter().all(|row| !row.plan_only));
    assert!(super::unplanned::render(&result).contains("EX-7"));
}

#[test]
#[trace("FR-075-AC-11", "FR-075-AC-14", "FR-075-AC-16")]
fn planning_evidence_rejects_final_batch_edits_and_avoids_double_counting_reused_members() {
    let mut desk = batched();
    desk.moves("B1", &["empty"]);
    let before = desk.plan.clone();
    assert!(
        desk.line("batch demand B1 --lanes 1 --reason rejected --allow-incompatible-readers")
            .is_err()
    );
    assert!(desk.line("batch analysis B1 estimate --inputs v1 --evidence r:1 --finding ready --owner lead --next check --reason late --allow-incompatible-readers").is_err());
    assert_eq!(desk.plan, before);
    desk.done("batch create", |e| {
        e.batch_create("B2", &tickets([1]), Some(LANE))
    });
    let activity = BTreeMap::from([("EX-1".into(), BTreeMap::from([(LANE.into(), 7)]))]);
    let report = super::analysis::report(&desk.plan, None, Ok(&activity), None, 8);
    assert!(!report.batches.contains_key("B1"));
    assert_eq!(
        report.batches["B2"].lanes.observed.as_ref().unwrap()[0].lane,
        LANE
    );
}

fn members(desk: &Desk, name: &str) -> Vec<String> {
    desk.plan.batch(name).unwrap().members.clone()
}

#[test]
#[trace("FR-075-AC-7")]
fn batch_commands_keep_the_member_order_and_record_what_moved() {
    let mut desk = batched();
    assert_eq!(desk.plan.batch("B1").unwrap().repository, REPO);
    desk.done("batch add", |e| e.batch_add("B1", &tickets([6, 5])));
    assert_eq!(members(&desk, "B1"), tickets([1, 2, 3, 4, 6, 5]));
    desk.done("batch remove", |e| e.batch_remove("B1", &tickets([6])));

    // The order asked for does not matter: the batch's own order is kept on both sides.
    let events = desk.done("batch split", |e| {
        e.batch_split("B1", "B2", &tickets([4, 2]))
    });
    assert_eq!(members(&desk, "B1"), tickets([1, 3, 5]));
    assert_eq!(members(&desk, "B2"), tickets([2, 4]));
    assert_eq!(
        desk.plan.batch("B2").unwrap().status.lane.as_deref(),
        Some(LANE)
    );
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].item, "B1");
    assert_eq!(events[0].members, tickets([2, 4]));
    assert_eq!(events[0].other.as_deref(), Some("B2"));

    let before = desk.plan.history.clone();
    desk.done("batch merge", |e| e.batch_merge("B2", "B1"));
    assert_eq!(members(&desk, "B2"), tickets([2, 4, 1, 3, 5]));
    assert!(desk.plan.batch("B1").is_none());
    // The history of the removed batch stays, and its name is not used again.
    assert!(desk.plan.history.starts_with(&before));
    assert!(desk.plan.history.last().unwrap().names("B1"));
    let error = desk.refused(|e| e.batch_create("B1", &tickets([6]), None));
    assert!(error.message.contains("was used"), "{error}");

    let events = desk.done("eject", |e| e.eject("EX-1", "not ready"));
    assert_eq!(members(&desk, "B2"), tickets([2, 4, 3, 5]));
    assert_eq!(events[0].item, "B2");
    assert_eq!(events[0].members, tickets([1]));
    assert_eq!(events[0].reason.as_deref(), Some("not ready"));
    assert_eq!(desk.state("EX-1"), "Listed");
}

#[test]
#[trace("FR-075-AC-7")]
fn a_batch_refuses_taken_repeated_and_last_members() {
    let mut desk = batched();
    desk.moves("EX-6", &["drop"]);
    for (ticket, expected) in [
        (1, "already in batch B1"),
        (6, "final"),
        (9, "no item EX-9"),
    ] {
        let error = desk.refused(|e| e.batch_create("B2", &tickets([5, ticket]), None));
        assert!(error.message.contains(expected), "{error}");
        let error = desk.refused(|e| e.batch_add("B1", &tickets([ticket])));
        assert!(error.message.contains(expected), "{error}");
    }
    let error = desk.refused(|e| e.batch_create("B2", &tickets([5, 5]), None));
    assert!(error.message.contains("named twice"), "{error}");
    let error = desk.refused(|e| e.batch_remove("B1", &tickets([5])));
    assert!(error.message.contains("not in batch B1"), "{error}");
    let error = desk.refused(|e| e.batch_remove("B1", &tickets(1..=4)));
    assert!(error.message.contains("no ticket left"), "{error}");
    let error = desk.refused(|e| e.batch_create("EX-8", &tickets([5]), None));
    assert!(error.message.contains("not a name"), "{error}");
    desk.done("batch create", |e| e.batch_create("X", &tickets([5]), None));

    // A batch in a final state no longer holds its tickets.
    desk.moves("X", &["empty"]);
    desk.done("batch add", |e| e.batch_add("B1", &tickets([5])));
    assert_eq!(members(&desk, "B1"), tickets(1..=5));
}

#[test]
#[trace("FR-075-AC-8")]
fn members_of_a_started_batch_change_only_by_a_declared_operation() {
    let mut desk = batched();
    // Named is the start state: the split changes the data and makes no move.
    let events = desk.done("batch split", |e| e.batch_split("B1", "B2", &tickets([4])));
    assert_eq!(events[0].operation, None);

    desk.moves("B1", &["pack"]);
    let events = desk.done("batch split", |e| e.batch_split("B1", "B3", &tickets([3])));
    assert_eq!(events[0].operation.as_deref(), Some("split"));
    let error = desk.refused(|e| e.batch_add("B1", &tickets([5])));
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    assert!(
        error.message.contains("declares no operation add"),
        "{error}"
    );
    assert!(error.message.contains("only in Named"), "{error}");
    let error = desk.refused(|e| e.batch_merge("B2", "B1"));
    assert_eq!(error.code, PlanCode::UndeclaredMove);

    desk.moves("B1", &["weigh"]);
    let error = desk.refused(|e| e.eject("EX-2", "late"));
    assert!(
        error
            .message
            .contains("declares split from Packing and not from Weighing"),
        "{error}"
    );

    desk.moves("B1", &["reject"]);
    let error = desk.refused(|e| e.move_item("B1", "split", None));
    assert!(error.message.contains("plan batch split"), "{error}");
    let error = desk.refused(|e| e.move_item("EX-5", "assign", None));
    assert!(error.message.contains("plan assign"), "{error}");
}

/// B1 (jobs 1, 2), B2 (3) and B3 (4), each sealed.
fn sealed(rules: Rules) -> Desk {
    let mut desk = Desk::new(rules);
    desk.add(4);
    for (name, jobs) in [("B1", vec![1, 2]), ("B2", vec![3]), ("B3", vec![4])] {
        desk.done("batch create", |e| {
            e.batch_create(name, &tickets(jobs), None)
        });
        desk.moves(name, &["pack", "weigh", "seal"]);
    }
    desk.done("landing create", |e| e.landing_create("L1", REPO, None));
    desk
}

fn landing(desk: &Desk) -> Vec<&str> {
    desk.plan
        .landing_group("L1")
        .unwrap()
        .members
        .iter()
        .map(|member| member.batch.as_str())
        .collect()
}

#[test]
#[trace("FR-075-AC-9", "FR-075-AC-8")]
fn landing_add_and_eject_move_the_group_and_the_batch_together() {
    let mut desk = sealed(rules());
    let events = desk.done("landing add", |e| e.landing_add("L1", "B1"));
    let made = events
        .iter()
        .map(|e| (e.item.as_str(), e.operation.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(made, [("L1", Some("add")), ("B1", Some("join_landing"))]);
    assert_eq!(events[1].guard_not_checked, None);
    assert_eq!(desk.state("B1"), "Loaded");
    desk.done("landing add", |e| e.landing_add("L1", "B2"));
    desk.done("landing add", |e| e.landing_add("L1", "B3"));
    assert_eq!(landing(&desk), ["B1", "B2", "B3"]);

    let error = desk.refused(|e| e.landing_add("L1", "B2"));
    assert!(
        error.message.contains("already in landing group L1"),
        "{error}"
    );
    let error = desk.refused(|e| e.move_item("B2", "leave_landing", None));
    assert!(error.message.contains("still holds B2"), "{error}");
    let error = desk.refused(|e| e.eject("EX-1", "in a lorry"));
    assert!(error.message.contains("plan eject B1"), "{error}");

    desk.done("eject", |e| e.eject("B2", "fell apart"));
    assert_eq!(landing(&desk), ["B1", "B3"]);
    assert_eq!(desk.state("B2"), "Packing");
    assert_eq!(desk.state("L1"), "Loading");

    // Inspecting declares neither: the group is as it was tested.
    desk.moves("L1", &["close"]);
    let error = desk.refused(|e| e.eject("B1", "late"));
    assert!(error.message.contains("eject from Refused"), "{error}");
    desk.moves("L1", &["refuse"]);
    let events = desk.done("eject", |e| e.eject("B1", "broke the group"));
    assert_eq!(events[0].operation.as_deref(), Some("eject"));
    assert_eq!(events[0].members, ["B1"]);

    // Once the group has ended its batches leave by their own move.
    desk.moves("L1", &["unload"]);
    desk.moves("B3", &["leave_landing"]);
    assert_eq!(desk.state("B3"), "Sealed");
}

#[test]
#[trace("FR-075-AC-9")]
fn a_batch_that_is_not_ready_or_of_another_repository_does_not_join() {
    let mut desk = sealed(rules());
    desk.done("batch create", |e| {
        e.add(&tickets([9]), REPO)?;
        e.batch_create("New", &tickets([9]), None)
    });
    let error = desk.refused(|e| e.landing_add("L1", "New"));
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    assert!(
        error
            .message
            .contains("join_landing from Sealed and not from Named"),
        "{error}"
    );
    desk.done("landing create", |e| {
        e.landing_create("L2", "example-org/other", None)
    });
    let error = desk.refused(|e| e.landing_add("L2", "B1"));
    assert!(error.message.contains("one repository"), "{error}");
}

#[test]
#[trace("FR-075-AC-10")]
fn order_moves_an_item_within_its_queue_only() {
    let mut desk = Desk::with_jobs(6);
    let place = |place: Place| move |e: &mut Editor<'_>| e.order("EX-4", &place);
    desk.moves("EX-2", &["clear"]);
    desk.done("order", place(Place::First));
    assert_eq!(desk.plan.ids(Kind::Change), tickets([4, 1, 2, 3, 5, 6]));
    desk.done("order", place(Place::After("EX-3".to_owned())));
    assert_eq!(desk.plan.ids(Kind::Change), tickets([1, 2, 3, 4, 5, 6]));
    desk.done("order", place(Place::Last));
    assert_eq!(desk.plan.ids(Kind::Change), tickets([1, 2, 3, 5, 6, 4]));
    let events = desk.done("order", place(Place::Before("EX-5".to_owned())));
    assert_eq!(desk.plan.ids(Kind::Change), tickets([1, 2, 3, 4, 5, 6]));
    assert_eq!(events[0].command, "order before");
    assert_eq!(events[0].other.as_deref(), Some("EX-5"));

    // EX-2 is in another state, so it is in another queue.
    let error = desk.refused(place(Place::Before("EX-2".to_owned())));
    assert!(
        error.message.contains("EX-1, EX-3, EX-4, EX-5, EX-6"),
        "{error}"
    );
    let error = desk.refused(|e| e.order("EX-2", &Place::First));
    assert!(error.message.contains("alone in its queue"), "{error}");

    // A member is ordered within its batch, a batch within its landing group.
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 3, 5]), None)
    });
    desk.done("order", |e| e.order("EX-5", &Place::First));
    assert_eq!(members(&desk, "B1"), tickets([5, 1, 3]));
    let error = desk.refused(place(Place::Before("EX-5".to_owned())));
    assert!(
        error.message.contains("queue of EX-4, which is EX-4, EX-6"),
        "{error}"
    );

    let mut desk = sealed(rules());
    for batch in ["B1", "B2", "B3"] {
        desk.done("landing add", |e| e.landing_add("L1", batch));
    }
    desk.done("order", |e| e.order("B3", &Place::Before("B2".to_owned())));
    assert_eq!(landing(&desk), ["B1", "B3", "B2"]);

    // The landing order spans repositories and states.
    desk.done("landing create", |e| {
        e.landing_create("L2", "example-org/other", None)
    });
    desk.moves("L1", &["close"]);
    desk.done("landing order", |e| e.order_landing("L2", &Place::First));
    assert_eq!(desk.plan.ids(Kind::LandingGroup), ["L2", "L1"]);
    let error = desk.refused(|e| e.order_landing("B1", &Place::First));
    assert!(error.message.contains("not a landing group"), "{error}");
}

#[test]
#[trace("FR-075-AC-11")]
fn next_follows_the_queues_and_skips_what_a_lane_cannot_take() {
    use crate::factory::fold::FoldRules;
    use crate::factory::view::{Evidence, why_not_moving};

    let mut desk = Desk::with_jobs(8);
    // Listed jobs cannot be assigned yet, so no lane is offered one.
    assert!(desk.queue(LANE).is_empty());
    for job in tickets(1..=6) {
        desk.moves(&job, &["clear"]);
    }
    desk.done("order", |e| e.order("EX-3", &Place::First));
    assert_eq!(desk.queue(LANE), tickets([3, 1, 2, 4, 5, 6]));

    for (job, lane) in [("EX-4", LANE), ("EX-5", LANE), ("EX-6", OTHER_LANE)] {
        desk.done("assign", |e| e.assign(job, Some(lane)));
    }
    // Own work first, the furthest along before the rest; the other lane's is not shown.
    desk.moves("EX-5", &["begin", "present"]);
    assert_eq!(desk.queue(LANE), tickets([5, 4, 3, 1, 2]));
    let holds = why_not_moving::explain(&desk.plan, &Evidence::default(), &FoldRules::new());
    assert!(!holds.contains_key("EX-4"));
    assert!(!holds.contains_key("EX-5"));

    desk.done("hold", |e| {
        e.hold("EX-5", Some("pause"), waits("parts missing"))
    });
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    assert_eq!(next.queue[0].item, "EX-4");
    assert_eq!(next.queue[0].operations, ["unassign", "begin"]);
    assert_eq!(next.waiting.len(), 1);
    assert_eq!(next.waiting[0].item, "EX-5");
    assert_eq!(
        next.waiting[0].wait.as_ref().unwrap().reason,
        "parts missing"
    );
    desk.done("release", |e| e.release("EX-5"));
    assert_eq!(desk.queue(LANE)[0], "EX-5");
    desk.moves("EX-5", &["finish"]);

    // A batch is offered as one unit, and its members are not. Batches go before changes.
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 3]), None)
    });
    assert_eq!(desk.queue(LANE), ["EX-4", "B1", "EX-2"]);
    desk.moves("B1", &["empty"]);
    // The members of an ended batch are left out, not offered as new work.
    assert_eq!(desk.queue(LANE), tickets([4, 2]));
}

#[test]
#[trace("FR-075-AC-12")]
fn a_command_over_a_limit_is_refused_naming_the_limit_and_its_source() {
    let Some(rules) = fsl_rules("a_command_over_a_limit") else {
        return;
    };
    let mut desk = Desk::new(rules);
    desk.add(6);
    let error = desk.refused(|e| e.batch_create("B1", &tickets(1..=5), None));
    assert_eq!((error.code, error.code.exit()), (PlanCode::Limit, 2));
    for part in [
        "CrateNotTooFull",
        "crate_jobs is 4",
        "EXAMPLE-PROCESS",
        "plan-packs/batch",
    ] {
        assert!(error.message.contains(part), "{error}");
    }
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=4), None)
    });
    let error = desk.refused(|e| e.batch_add("B1", &tickets([5])));
    assert_eq!(error.code, PlanCode::Limit);
    desk.done("batch create", |e| {
        e.batch_create("B2", &tickets([5]), None)
    });
    let error = desk.refused(|e| e.batch_merge("B1", "B2"));
    assert_eq!(error.code, PlanCode::Limit);
}

#[test]
#[trace("FR-075-AC-11")]
fn next_leaves_out_the_changes_of_an_ended_batch_and_lists_them_apart() {
    let mut desk = Desk::with_jobs(3);
    for job in tickets(1..=3) {
        desk.moves(&job, &["clear"]);
    }
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    assert!(desk.queue(LANE).contains(&"B1".to_owned()));
    desk.moves("B1", &["empty"]);
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let offered: Vec<_> = next.queue.iter().map(|t| t.item.as_str()).collect();
    assert_eq!(offered, ["EX-3"]);
    let ended: Vec<_> = next
        .ended
        .iter()
        .map(|e| (e.item.as_str(), e.batch.as_str(), e.batch_state.as_str()))
        .collect();
    assert_eq!(
        ended,
        [("EX-1", "B1", "Emptied"), ("EX-2", "B1", "Emptied")]
    );
}

#[test]
#[trace("FR-075-AC-11", "FR-088-AC-20")]
fn next_uses_persisted_batch_membership_after_the_plan_document_is_reloaded() {
    let mut store = store();
    let rules = rules();
    write_plan(&mut store, &rules, &with_events("add", None), |editor| {
        editor.add(&tickets([1, 2]), REPO)
    })
    .unwrap();
    for ticket in tickets([1, 2]) {
        write_plan(&mut store, &rules, &with_events("move", None), |editor| {
            editor.move_item(&ticket, "clear", None)
        })
        .unwrap();
    }
    write_plan(
        &mut store,
        &rules,
        &with_events("batch create", None),
        |editor| editor.batch_create("B1", &tickets([1]), None),
    )
    .unwrap();
    write_plan(&mut store, &rules, &with_events("move", None), |editor| {
        editor.move_item("B1", "empty", None)
    })
    .unwrap();

    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    assert!(program.scope().plan.history.is_empty());
    let events = plan_log(&mut store);
    let next = queue::next_with_factory_events(
        &program.scope().plan,
        &rules,
        LANE,
        &crate::factory::view::Evidence::default(),
        &events,
    )
    .unwrap();
    assert_eq!(
        next.ended
            .iter()
            .map(|ended| (ended.item.as_str(), ended.batch.as_str()))
            .collect::<Vec<_>>(),
        [("EX-1", "B1")]
    );
    assert!(!next.queue.iter().any(|takeable| takeable.item == "EX-1"));
}

#[test]
#[trace("FR-075-AC-11")]
fn a_change_that_went_on_to_a_later_batch_is_not_left_out_for_an_earlier_one() {
    let mut desk = Desk::with_jobs(3);
    for job in tickets(1..=3) {
        desk.moves(&job, &["clear"]);
    }
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    desk.moves("B1", &["empty"]);
    // The ended batch keeps its members, so EX-1 may join a new batch.
    desk.done("batch create", |e| {
        e.batch_create("B2", &tickets([1]), None)
    });
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let offered: Vec<_> = next.queue.iter().map(|t| t.item.as_str()).collect();
    assert_eq!(offered, ["B2", "EX-3"]);
    let ended: Vec<_> = next.ended.iter().map(|e| e.item.as_str()).collect();
    assert_eq!(ended, ["EX-2"]);
    // When that later batch ends too, EX-1 is left out for it.
    desk.moves("B2", &["empty"]);
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let ended: Vec<_> = next
        .ended
        .iter()
        .map(|e| (e.item.as_str(), e.batch.as_str()))
        .collect();
    assert_eq!(ended, [("EX-1", "B2"), ("EX-2", "B1")]);
}

#[test]
#[trace("FR-075-AC-11")]
fn an_older_ended_batch_does_not_hide_a_change_whose_later_batch_was_merged_away() {
    let mut desk = Desk::with_jobs(4);
    for job in tickets(1..=4) {
        desk.moves(&job, &["clear"]);
    }
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    desk.moves("B1", &["empty"]);
    desk.done("batch create", |e| {
        e.batch_create("B2", &tickets([1, 3]), None)
    });
    desk.done("batch create", |e| {
        e.batch_create("B3", &tickets([4]), None)
    });
    // EX-1 leaves B2 first, so it is in no batch and its last event names a batch that is gone.
    desk.done("batch remove", |e| e.batch_remove("B2", &tickets([1])));
    // B2 is removed by the merge: the last event that names EX-1 is of a batch that is gone.
    desk.done("batch merge", |e| e.batch_merge("B3", "B2"));
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let ended: Vec<_> = next.ended.iter().map(|e| e.item.as_str()).collect();
    let offered: Vec<_> = next.queue.iter().map(|t| t.item.as_str()).collect();
    assert!(offered.contains(&"EX-1"), "{offered:?}");
    assert_eq!(ended, ["EX-2"]);
}
#[test]
#[trace("FR-075-AC-11")]
fn a_change_taken_out_of_a_later_batch_is_offered_again() {
    for how in ["remove", "eject", "split", "merge"] {
        let mut desk = Desk::with_jobs(4);
        for job in tickets(1..=4) {
            desk.moves(&job, &["clear"]);
        }
        desk.done("batch create", |e| {
            e.batch_create("B1", &tickets([1, 2]), None)
        });
        desk.moves("B1", &["empty"]);
        desk.done("batch create", |e| {
            e.batch_create("B2", &tickets([1, 3]), None)
        });
        match how {
            "remove" => desk.done("batch remove", |e| e.batch_remove("B2", &tickets([1]))),
            "eject" => desk.done("eject", |e| e.eject("EX-1", "out")),
            "split" => desk.done("batch split", |e| e.batch_split("B2", "B3", &tickets([3]))),
            _ => {
                desk.done("batch create", |e| {
                    e.batch_create("B3", &tickets([4]), None)
                });
                desk.done("batch merge", |e| e.batch_merge("B3", "B2"))
            }
        };
        let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
        let offered: Vec<_> = next.queue.iter().map(|t| t.item.as_str()).collect();
        let ended: Vec<_> = next.ended.iter().map(|e| e.item.as_str()).collect();
        match how {
            // EX-1 left B2, which now holds EX-3 only: EX-1 is free work again.
            "remove" | "eject" => {
                assert!(offered.contains(&"EX-1"), "{how}: {offered:?}");
                assert_eq!(ended, ["EX-2"], "{how}");
            }
            // EX-1 stays in B2, and B3 holds EX-3 (split) or merged B2 in (merge).
            _ => {
                assert!(!offered.contains(&"EX-1"), "{how}: {offered:?}");
                assert_eq!(ended, ["EX-2"], "{how}");
            }
        }
    }
}

#[test]
#[trace("FR-075-AC-11")]
fn an_ended_landing_group_leaves_out_nothing() {
    let mut desk = sealed(rules());
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    desk.done("landing add", |e| e.landing_add("L1", "B3"));
    desk.moves("L1", &["close", "refuse", "unload"]);
    assert_eq!(desk.state("L1"), "Unloaded");
    // Its batches are still Loaded and still to land, so they and their changes are not hidden.
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let offered: Vec<_> = next.queue.iter().map(|t| t.item.as_str()).collect();
    assert!(
        offered.contains(&"B1") && offered.contains(&"B3"),
        "{offered:?}"
    );
    assert!(next.ended.is_empty(), "{:?}", next.ended);
}

#[test]
#[trace("FR-075-AC-12")]
fn a_landing_group_is_limited_in_size_and_in_waiting() {
    let Some(rules) = fsl_rules("a_landing_group_is_limited") else {
        return;
    };
    let mut desk = sealed(rules);
    let mut untold = Vec::new();
    desk.done("landing add", |e| {
        e.landing_add("L1", "B1")?;
        untold = std::mem::take(&mut e.untold);
        Ok(())
    });
    // The plan holds no driver, so that limit is told to be unknown and refuses nothing.
    assert_eq!(untold.len(), 1);
    assert_eq!(untold[0].rule, "LorryDriven");
    assert_eq!(untold[0].missing, ["driver_hours"]);

    let on_time = desk.now_ms;
    desk.now_ms += 601_000;
    let error = desk.refused(|e| e.landing_add("L1", "B2"));
    assert_eq!(error.code, PlanCode::Limit);
    assert!(error.message.contains("lorry_wait is 600"), "{error}");
    desk.now_ms = on_time;
    desk.done("landing add", |e| e.landing_add("L1", "B2"));
    let error = desk.refused(|e| e.landing_add("L1", "B3"));
    assert!(error.message.contains("lorry_crates is 2"), "{error}");
}

#[test]
#[trace("FR-075-AC-14")]
fn assign_makes_the_operation_a_lifecycle_declares_and_else_sets_the_lane() {
    let mut desk = batched();
    let error = desk.refused(|e| e.assign("EX-5", Some(LANE)));
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    desk.moves("EX-5", &["clear"]);
    let error = desk.refused(|e| e.assign("EX-5", Some("no address")));
    assert!(error.message.contains("server:workspace:tab"), "{error}");
    desk.done("assign", |e| e.assign("EX-5", Some(LANE)));
    assert_eq!(desk.state("EX-5"), "Taken");
    assert_eq!(
        desk.plan.status("EX-5").unwrap().lane.as_deref(),
        Some(LANE)
    );
    desk.done("assign", |e| e.assign("EX-5", None));
    assert_eq!(desk.state("EX-5"), "Cleared");
    assert_eq!(desk.plan.status("EX-5").unwrap().lane, None);

    let events = desk.done("assign", |e| e.assign("B1", Some(OTHER_LANE)));
    assert_eq!(events[0].operation, None);
    assert_eq!(desk.state("B1"), "Named");
    assert_eq!(
        desk.plan.status("B1").unwrap().lane.as_deref(),
        Some(OTHER_LANE)
    );
    desk.moves("B1", &["empty"]);
    let error = desk.refused(|e| e.assign("B1", Some(LANE)));
    assert!(error.message.contains("final"), "{error}");
}

fn subject(jobs: &[usize]) -> Subject {
    let mut subject = Subject {
        subject: "example-org/parcels#1".to_owned(),
        tickets: tickets(jobs.iter().copied()),
        ..Subject::default()
    };
    subject.leave_out("ticket_ready", "no source");
    subject.leave_out("assigned", "no lane scope");
    subject
}

#[test]
#[trace("FR-075-AC-15")]
fn the_plan_gives_ticket_ready_and_assigned_and_replaces_no_fact_that_was_read() {
    let mut desk = Desk::with_jobs(4);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin"]);
    desk.moves("EX-2", &["clear"]);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([4]), Some(LANE))
    });
    let pack = Pack::load(&packs().join("change")).unwrap();
    let facts_of = |plan: &Plan, pack: &Pack, mut one: Subject| {
        facts::supply(plan, pack, std::slice::from_mut(&mut one), 5);
        let value = |name: &str| match one.facts.get(name).map(|fact| fact.value) {
            Some(FactValue::Boolean(value)) => Ok(value),
            _ => Err(one.missing[name].clone()),
        };
        (value("ticket_ready"), value("assigned"))
    };
    let given = |jobs: &[usize]| facts_of(&desk.plan, &pack, subject(jobs));
    // EX-1 is past the ready state, and stays ready.
    assert_eq!(given(&[1]), (Ok(true), Ok(true)));
    assert_eq!(given(&[2]), (Ok(true), Ok(false)));
    assert_eq!(given(&[3]), (Ok(false), Ok(false)));
    assert_eq!(given(&[4]), (Ok(false), Ok(true)));
    assert_eq!(given(&[1, 2]), (Ok(true), Ok(true)));
    // One ticket that was not ready settles it, whatever the unplanned one is.
    assert_eq!(given(&[3, 9]).0, Ok(false));
    let (ready, assigned) = given(&[2, 9]);
    assert_eq!(ready, Err("no source; EX-9 is not in the plan".to_owned()));
    assert_eq!(
        assigned,
        Err("no lane scope; EX-9 is not in the plan".to_owned())
    );
    assert!(given(&[]).0.is_err());

    let mut read = subject(&[2]);
    read.observe("assigned", FactValue::Boolean(true), "relay", 1);
    facts::supply(&desk.plan, &pack, std::slice::from_mut(&mut read), 5);
    assert_eq!(read.facts["assigned"].source, "relay");
    assert_eq!(read.facts["ticket_ready"].source, "program plan");
    assert!(!read.missing.contains_key("ticket_ready"));

    let mut foreign = pack.clone();
    foreign.lifecycle = "OTHER".to_owned();
    let (ready, _) = facts_of(&desk.plan, &foreign, subject(&[1]));
    assert!(ready.unwrap_err().contains("the pack is for OTHER"));
}

fn store() -> MemoryStore {
    let mut store = MemoryStore::default();
    program_registry::create(&mut store, &ProgramScope::new(PROGRAM), "test").unwrap();
    store
}

#[test]
#[trace("FR-075-AC-29", "FR-088-AC-20")]
fn ordinary_program_edits_preserve_inline_history_and_recovery_keeps_the_current_plan() {
    let legacy = Event {
        at_ms: 100,
        by: "earlier planner".to_owned(),
        item: "EX-1".to_owned(),
        command: "reconcile".to_owned(),
        reason: Some("observed before migration".to_owned()),
        ..Event::default()
    };
    let mut ordinary = store();
    let seeded = program_registry::edit(&mut ordinary, PROGRAM, "fixture", |scope| {
        scope.plan.history.push(legacy.clone());
        Ok(())
    })
    .unwrap();
    let edited = program_registry::edit(&mut ordinary, PROGRAM, "other", |scope| {
        scope.linear_team = Some("EX".to_owned());
        Ok(())
    })
    .unwrap();
    assert_eq!(edited.revision(), seeded.revision() + 1);
    assert_eq!(
        stored(&mut ordinary).1.history,
        std::slice::from_ref(&legacy)
    );
    write_plan(
        &mut ordinary,
        &rules(),
        &with_events("add", None),
        |editor| editor.add(&tickets([1]), REPO),
    )
    .unwrap();
    assert!(stored(&mut ordinary).1.history.is_empty());
    assert_eq!(
        super::events::activities(&plan_log(&mut ordinary))[0],
        legacy
    );

    let mut lost = store();
    let ready = write_plan(&mut lost, &rules(), &with_events("add", None), |editor| {
        editor.add(&tickets([2]), REPO)
    })
    .unwrap();
    let before = stored(&mut lost).1;
    let mut capture = super::cli::HistoryCapture {
        format: "plan-show/1".to_owned(),
        program: PROGRAM.to_owned(),
        revision: 1,
        full_plan: None,
        events: vec![legacy.clone()],
    };
    let stale = super::cli::restore_history(
        &mut lost,
        &with_events("restore-history", Some(ready.revision + 1)),
        &capture,
        1,
    )
    .err()
    .expect("stale recovery is refused");
    assert_eq!(stale.code, PlanCode::StaleRevision);
    capture.full_plan = Some(false);
    let filtered = super::cli::restore_history(
        &mut lost,
        &with_events("restore-history", Some(ready.revision)),
        &capture,
        1,
    )
    .err()
    .expect("filtered recovery is refused");
    assert_eq!(filtered.code, PlanCode::Refused);
    assert_eq!(stored(&mut lost), (ready.revision, before.clone()));
    assert_eq!(super::events::activities(&plan_log(&mut lost)).len(), 1);
    capture.full_plan = None;
    let report = super::cli::restore_history(
        &mut lost,
        &with_events("restore-history", Some(ready.revision)),
        &capture,
        1,
    )
    .unwrap();
    assert_eq!((report.revision, report.restored), (ready.revision + 1, 1));
    assert_eq!(stored(&mut lost), (report.revision, before));
    let log = plan_log(&mut lost);
    assert_eq!(super::events::activities(&log)[0], legacy);
    let retry = super::cli::restore_history(
        &mut lost,
        &with_events("restore-history", Some(report.revision)),
        &capture,
        1,
    )
    .unwrap();
    assert_eq!((retry.revision, retry.restored), (report.revision, 0));
    assert_eq!(plan_log(&mut lost), log);
}

fn write<'a>(command: &'a str, revision: Option<u64>) -> Write<'a> {
    Write {
        program: PROGRAM,
        command,
        by: "tester",
        revision,
        events: false,
    }
}

fn stored(store: &mut MemoryStore) -> (u64, Plan) {
    let program = program_registry::fetch(store, PROGRAM).unwrap();
    (program.revision(), program.scope().plan.clone())
}

#[test]
#[trace("FR-075-AC-1")]
fn the_plan_is_stored_in_the_program_document_and_kept_by_other_edits() {
    let mut store = store();
    assert!(
        store
            .get(PROGRAM)
            .unwrap()
            .unwrap()
            .body
            .get("plan")
            .is_none()
    );
    let rules = rules();
    let changed = write_plan(&mut store, &rules, &write("add", None), |e| {
        e.add(&tickets([1, 2]), REPO)?;
        e.batch_create("B1", &tickets([1, 2]), None)?;
        e.landing_create("L1", REPO, Some(LANE))
    })
    .unwrap();
    assert_eq!((changed.revision, changed.events.len()), (2, 4));
    let (revision, plan) = stored(&mut store);
    assert_eq!(revision, 2);
    assert!(plan.history.is_empty(), "legacy history was not stored");
    assert_eq!(plan.batch("B1").unwrap().members, tickets([1, 2]));
    assert!(
        store
            .get(PROGRAM)
            .unwrap()
            .unwrap()
            .body
            .get("plan")
            .and_then(|plan| plan.get("history"))
            .is_none(),
        "the plan document kept a history field"
    );

    program_registry::edit(&mut store, PROGRAM, "other", |scope| {
        scope.linear_team = Some("EX".to_owned());
        Ok(())
    })
    .unwrap();
    assert_eq!(stored(&mut store), (3, plan));
}

fn plan_log(store: &mut dyn ProgramStore) -> Vec<crate::factory::event::Event> {
    crate::factory::log::FactoryLog::new(
        store,
        &crate::factory::model::ProgramId::new(PROGRAM).unwrap(),
    )
    .read()
    .unwrap()
}

fn with_events<'a>(command: &'a str, revision: Option<u64>) -> Write<'a> {
    Write {
        events: true,
        ..write(command, revision)
    }
}

#[test]
#[trace("FR-088-AC-20")]
fn a_plan_command_appends_its_plan_events_naming_the_revision_it_writes() {
    use crate::factory::event::{Origin, Payload};
    let mut store = store();
    let rules = rules();
    let changed = write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.add(&tickets([1]), REPO)
    })
    .unwrap();
    let moved = write_plan(&mut store, &rules, &with_events("move", None), |e| {
        e.move_item("EX-1", "clear", None)
    })
    .unwrap();
    let events = plan_log(&mut store);
    assert!(
        matches!(&events[0].payload, Payload::PlanItemAdded(added) if added.revision == changed.revision)
    );
    let Some(event) = events
        .iter()
        .find(|event| matches!(event.payload, Payload::PlanMoved(_)))
    else {
        panic!("the log has no plan move: {events:?}");
    };
    let Payload::PlanMoved(made) = &event.payload else {
        unreachable!();
    };
    assert_eq!(
        (
            made.revision,
            made.operation.as_str(),
            made.to.as_str(),
            made.origin
        ),
        (moved.revision, "clear", "Cleared", Origin::Command)
    );
    assert_eq!(
        event.id.as_str(),
        format!("plan:{PROGRAM}:{}:0", moved.revision)
    );
    assert_eq!(super::events::activities(&events).len(), 2);

    // A refused command leaves the plan and the log as they were.
    let before = (stored(&mut store), events.len());
    let error = write_plan(&mut store, &rules, &with_events("move", None), |e| {
        e.move_item("EX-1", "finish", None)
    })
    .unwrap_err();
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    assert_eq!(stored(&mut store), before.0);
    assert_eq!(plan_log(&mut store).len(), before.1);
}

/// A store in which another writer changes the program between the read and the write.
struct Contended(MemoryStore);

impl ProgramStore for Contended {
    fn get(
        &mut self,
        name: &str,
    ) -> Result<Option<crate::program_store::ProgramRecord>, StoreError> {
        let record = self.0.get(name)?;
        if let Some(record) = &record
            && record.revision == 2
        {
            self.0.put(name, Some(2), &record.body, "other")?;
        }
        Ok(record)
    }

    fn list(&mut self) -> Result<crate::program_store::Listing, StoreError> {
        self.0.list()
    }

    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<crate::program_store::ProgramRecord, StoreError> {
        self.0.put(name, expected, body, updated_by)
    }

    fn put_with_events(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        events: &crate::factory::stream::EventBatch,
    ) -> Result<crate::program_store::ProgramRecord, StoreError> {
        self.0
            .put_with_events(name, expected, body, updated_by, events)
    }

    fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError> {
        self.0.event_lines(program)
    }

    fn put_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        self.0.put_flow_round(program, number, at, body)
    }

    fn get_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError> {
        self.0.get_flow_round(program, number, at)
    }

    fn append_events(
        &mut self,
        program: &str,
        events: &[crate::factory::stream::Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<crate::factory::stream::Answer>, StoreError> {
        self.0.append_events(program, events, read_len)
    }

    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        self.0.delete(name, expected)
    }

    fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError> {
        self.0.delete_undecodable(name)
    }
}

#[test]
#[trace("FR-075-AC-13", "FR-075-AC-3")]
fn a_stale_revision_is_refused_and_an_unnamed_one_is_applied_again() {
    let mut store = store();
    let rules = rules();
    let add = |number: usize| move |e: &mut Editor<'_>| e.add(&tickets([number]), REPO);
    write_plan(&mut store, &rules, &write("add", Some(1)), add(1)).unwrap();
    let error = write_plan(&mut store, &rules, &write("add", Some(1)), add(2)).unwrap_err();
    assert_eq!(
        (error.code, error.code.exit()),
        (PlanCode::StaleRevision, 2)
    );
    assert!(error.message.contains("at revision 2, not 1"), "{error}");
    assert_eq!(stored(&mut store).1.ids(Kind::Change), ["EX-1"]);

    // A refused command writes nothing, with its own code.
    let error = write_plan(&mut store, &rules, &write("move", None), |e| {
        e.move_item("EX-1", "finish", None)
    })
    .unwrap_err();
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    let error = write_plan(&mut store, &rules, &write("move", Some(2)), |e| {
        e.move_item("EX-1", "finish", None)
    })
    .unwrap_err();
    assert_eq!(error.code, PlanCode::UndeclaredMove);
    assert_eq!(stored(&mut store).0, 2);

    let mut contended = Contended(store);
    let error = write_plan(&mut contended, &rules, &write("add", Some(2)), add(2)).unwrap_err();
    assert_eq!(error.code, PlanCode::StaleRevision);
    assert!(error.message.contains("at revision 3"), "{error}");

    let mut store = self::store();
    write_plan(&mut store, &rules, &with_events("add", None), add(1)).unwrap();
    let mut contended = Contended(store);
    let changed = write_plan(&mut contended, &rules, &with_events("add", None), add(2)).unwrap();
    assert_eq!((changed.revision, changed.events.len()), (4, 1));
    assert!(stored(&mut contended.0).1.history.is_empty());
    let program = crate::factory::model::ProgramId::new(PROGRAM).unwrap();
    let events = crate::factory::log::FactoryLog::new(&mut contended.0, &program)
        .read()
        .unwrap();
    assert_eq!(super::events::activities(&events).len(), 2);
}

#[test]
#[trace("FR-075-AC-16")]
fn show_gives_the_plan_or_one_item_with_its_events() {
    let mut store = store();
    write_plan(
        &mut store,
        &rules(),
        &with_events("batch create", None),
        |e| {
            e.add(&tickets([1, 2]), REPO)?;
            e.batch_create("B1", &tickets([1]), Some(LANE))?;
            e.move_item("EX-2", "clear", None)
        },
    )
    .unwrap();
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let program_id = crate::factory::model::ProgramId::new(PROGRAM).unwrap();
    let events = crate::factory::log::FactoryLog::new(&mut store, &program_id)
        .read()
        .unwrap();
    let all = show_with_events(&program, None, &events).unwrap();
    assert_eq!(all.plan, program.scope().plan);
    let text = render::show(&all);
    for line in [
        "plan of program DEMO (revision 2)",
        "  B1 example-org/parcels: Named since",
        "lane host-a:demo:one [EX-1]",
        "tester batch create EX-2: clear, Listed to Cleared",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
    let json = serde_json::to_value(&all).unwrap();
    assert_eq!(json["format"], "plan-show/1");
    assert_eq!(json["plan"]["changes"][1]["status"]["state"], "Cleared");

    let one = show_with_events(&program, Some("ex-1"), &events).unwrap();
    assert_eq!(one.plan.ids(Kind::Change), ["EX-1"]);
    assert!(one.plan.batches.is_empty());
    let named = one
        .events
        .iter()
        .map(|event| event.item.as_str())
        .collect::<Vec<_>>();
    assert_eq!(named, ["EX-1", "B1"]);
    assert!(serde_json::to_value(&one).unwrap()["events"].is_array());
    let error = show_with_events(&program, Some("B9"), &events).unwrap_err();
    assert_eq!(error.code, PlanCode::UnknownItem);
}

#[test]
#[trace("FR-075-AC-17")]
fn a_plan_leaves_room_for_the_rest_of_the_program() {
    let mut store = store();
    let rules = rules();
    let long = "x".repeat(100_000);
    let hold = |reason: &str| {
        let reason = reason.to_owned();
        move |e: &mut Editor<'_>| {
            e.add(&tickets([1]), REPO)?;
            e.batch_create("B1", &tickets([1]), None)?;
            e.move_item("B1", "pack", None)?;
            e.hold("B1", None, waits(&reason))
        }
    };
    // The reason is stored twice: in the wait and in the event.
    let error = write_plan(
        &mut store,
        &rules,
        &write("hold", None),
        hold(&long.repeat(3)),
    )
    .unwrap_err();
    assert_eq!(error.code, PlanCode::Refused);
    assert!(error.message.contains("over the 229376"), "{error}");
    assert_eq!(stored(&mut store).0, 1);
    write_plan(&mut store, &rules, &write("hold", None), hold(&long)).unwrap();
}

#[test]
#[trace("FR-075-AC-27", "FR-075-AC-28", "FR-076-AC-26", "FR-088-AC-20")]
fn a_near_cap_plan_reconciles_and_preserves_superseded_analyses() {
    use super::analysis::{Analysis, Record};

    let (mut desk, _) = assign_desk(2);
    desk.done("batch create", |editor| {
        editor.batch_create("B1", &tickets([1, 2]), Some(LANE))
    });
    desk.line("batch analysis B1 staffing --inputs rev1 --evidence note:1 --finding observed --owner lead --next reconcile --reason first --allow-incompatible-readers")
        .unwrap();
    let records = desk.plan.batches[0]
        .planning
        .analyses
        .get_mut(&Analysis::Staffing)
        .unwrap();
    let current = records[0].clone();
    for index in 0..20 {
        let mut legacy = current.clone();
        legacy.inputs = format!("old-{index}");
        legacy.finding = if index == 0 {
            "漢\"".repeat(20_000)
        } else {
            "x".repeat(6_500)
        };
        records.insert(index, legacy);
    }
    let expected = records[..20].to_vec();
    let legacy_event = Event {
        item: "EX-1".to_owned(),
        command: "reconcile".to_owned(),
        by: "earlier planner".to_owned(),
        at_ms: 100,
        source: Some("earlier-observation".to_owned()),
        reason: Some("legacy evidence".to_owned()),
        ..Event::default()
    };
    desk.plan.history.clear();
    let mut store = store();
    let original = program_registry::edit(&mut store, PROGRAM, "fixture", |scope| {
        scope.plan = desk.plan.clone();
        Ok(())
    })
    .unwrap();
    let mut body = original.scope().to_body().unwrap();
    body["plan"]["history"] = serde_json::json!([legacy_event]);
    store
        .put(PROGRAM, Some(original.revision()), &body, "fixture")
        .unwrap();
    let original = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let original_bytes = show_with_events(&original, None, &[])
        .unwrap()
        .storage
        .bytes;
    assert!(serde_json::to_vec(&body).unwrap().len() > original_bytes);
    assert!(original_bytes > 200_000);

    let reconcile = |editor: &mut Editor<'_>| {
        editor.reconcile(
            "EX-1",
            "observe_done",
            Some("linear:EX-1"),
            "Done in Linear",
        )
    };
    let revision = original.revision();
    let refused = write_plan(
        &mut store,
        &desk.rules,
        &with_events("reconcile", Some(revision - 1)),
        reconcile,
    )
    .unwrap_err();
    assert_eq!(refused.code, PlanCode::StaleRevision);
    assert!(plan_log(&mut store).is_empty());
    assert_eq!(stored(&mut store).1, original.scope().plan);

    write_plan(
        &mut store,
        &desk.rules,
        &with_events("reconcile", Some(revision)),
        reconcile,
    )
    .unwrap();
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let log = plan_log(&mut store);
    let report = show_with_events(&program, None, &log).unwrap();
    assert_eq!(report.revision, revision + 1);
    assert_eq!(report.plan.status("EX-1").unwrap().state, "Done");
    assert!(report.events.contains(&legacy_event));
    let batch = report.plan.batch("B1").unwrap();
    assert_eq!(batch.status.lane.as_deref(), Some(LANE));
    assert_eq!(batch.planning.analyses[&Analysis::Staffing], [current]);
    assert!(report.storage.bytes < original_bytes - 200_000);
    assert_eq!(
        report.storage.plan_headroom_bytes - report.storage.analysis_headroom_bytes,
        8 * 1024
    );
    let archived = report
        .events
        .iter()
        .filter(|event| event.command == "batch analysis archive")
        .map(|event| {
            assert_eq!(event.item, "B1");
            let (kind, record): (Analysis, Record) =
                serde_json::from_str(event.reason.as_deref().unwrap()).unwrap();
            assert_eq!(kind, Analysis::Staffing);
            record
        })
        .collect::<Vec<_>>();
    assert_eq!(archived, expected);
    assert!(
        super::events::activities(&log).iter().any(|event| {
            event.command == "batch analysis archive" && event.operation.is_some()
        })
    );
    assert!(render::show(&report).contains("bytes of plan headroom"));
    assert!(
        write_plan(
            &mut store,
            &desk.rules,
            &with_events("reconcile", None),
            reconcile
        )
        .unwrap()
        .events
        .is_empty()
    );
    assert_eq!(plan_log(&mut store), log);
    assert!(
        write_plan(
            &mut store,
            &desk.rules,
            &with_events("reconcile", None),
            |editor| editor.reconcile("EX-1", "observe_done", Some("earlier-observation"), "retry"),
        )
        .unwrap()
        .events
        .is_empty()
    );
}

#[test]
#[trace("FR-075-AC-28")]
fn analysis_cannot_consume_the_reserved_outcome_space() {
    let (mut desk, _) = assign_desk(2);
    desk.done("batch create", |editor| {
        editor.batch_create("B1", &tickets([1, 2]), Some(LANE))
    });
    desk.line("batch analysis B1 staffing --inputs rev1 --evidence note:1 --finding observed --owner lead --next reconcile --reason first --allow-incompatible-readers")
        .unwrap();
    desk.plan.history.clear();
    let mut store = store();
    let original = program_registry::edit(&mut store, PROGRAM, "fixture", |scope| {
        scope.plan = desk.plan.clone();
        let base = serde_json::to_vec(&scope).unwrap().len();
        scope.plan.batches[0]
            .planning
            .analyses
            .get_mut(&super::analysis::Analysis::Staffing)
            .unwrap()[0]
            .inputs = "x".repeat(220_500 - base);
        Ok(())
    })
    .unwrap();
    let args = super::analysis::AnalysisArgs {
        allow_incompatible_readers: true,
        name: "B1".to_owned(),
        kind: super::analysis::Analysis::Impact,
        inputs: "y".repeat(2_000),
        evidence: "note:2".to_owned(),
        finding: "observed".to_owned(),
        owner: "lead".to_owned(),
        next: "reconcile".to_owned(),
        reason: "review".to_owned(),
        partial: false,
        valid_until: None,
    };
    let revision = original.revision();
    let refused = write_plan(
        &mut store,
        &desk.rules,
        &with_events("batch analysis", Some(revision)),
        |editor| editor.batch_analysis(&args),
    )
    .unwrap_err();
    assert_eq!(refused.code, PlanCode::Refused);
    assert!(refused.message.contains("over the 221184"), "{refused}");
    assert_eq!(
        stored(&mut store),
        (revision, original.scope().plan.clone())
    );
    assert!(plan_log(&mut store).is_empty());
    write_plan(
        &mut store,
        &desk.rules,
        &with_events("reconcile", Some(revision)),
        |editor| {
            editor.reconcile(
                "EX-1",
                "observe_done",
                Some("linear:EX-1"),
                "Done in Linear",
            )
        },
    )
    .unwrap();
    assert_eq!(stored(&mut store).1.status("EX-1").unwrap().state, "Done");
}

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    command: Command,
}

impl Desk {
    /// Runs one command line as the binary would.
    fn line(&mut self, line: &str) -> Result<Vec<Event>, PlanError> {
        let words = std::iter::once("plan").chain(line.split_whitespace());
        let command = Cli::try_parse_from(words).unwrap().command;
        self.try_as(command.action.name(), |editor| command.action.apply(editor))
    }
}

#[test]
#[trace("FR-075-AC-4", "FR-075-AC-13")]
fn the_packs_the_program_and_the_revision_are_named_by_the_caller() {
    Cli::command().debug_assert();
    let command = Cli::parse_from([
        "plan",
        "--batch-pack",
        "/b",
        "release",
        "EX-1",
        "--program",
        "P",
        "--revision",
        "7",
    ])
    .command;
    assert_eq!(command.target.program.as_deref(), Some("P"));
    assert_eq!(command.target.revision, Some(7));
    assert_eq!(command.packs.batch_pack, Some("/b".into()));
    for (argument, variable) in [
        ("change_pack", "IX_BOARD_PLAN_CHANGE_PACK"),
        ("batch_pack", "IX_BOARD_PLAN_BATCH_PACK"),
        ("landing_pack", "IX_BOARD_PLAN_LANDING_PACK"),
        ("fsl", "IX_BOARD_FSL"),
    ] {
        let cli = Cli::command();
        let found = cli
            .get_arguments()
            .find(|found| found.get_id() == argument)
            .and_then(clap::Arg::get_env);
        assert_eq!(found, Some(variable.as_ref()), "{argument}");
    }
    for refused in [
        "order EX-1",
        "order EX-1 --first --last",
        "assign EX-1",
        "assign EX-1 host-a:demo:one --none",
        "hold EX-1",
        "eject EX-1",
    ] {
        let words = std::iter::once("plan").chain(refused.split_whitespace());
        assert!(Cli::try_parse_from(words).is_err(), "{refused}");
    }
}

#[test]
#[trace(
    "FR-075-AC-2",
    "FR-075-AC-6",
    "FR-075-AC-7",
    "FR-075-AC-9",
    "FR-075-AC-10",
    "FR-075-AC-14"
)]
fn each_command_line_makes_its_change_and_is_recorded_under_its_name() {
    let mut desk = Desk::new(rules());
    let other = "example-org/other";
    for (line, command) in [
        (
            "add ex-1 EX-2 EX-3 EX-4 --repository example-org/parcels",
            "add",
        ),
        ("order ex-4 --before ex-1", "order before"),
        ("order EX-4 --after EX-3", "order after"),
        ("order EX-4 --first", "order first, before"),
        ("order EX-4 --last", "order last, after"),
        (
            "batch create B1 ex-1 EX-2 --lane host-a:demo:one",
            "batch create",
        ),
        ("batch add B1 EX-3 EX-4", "batch add"),
        ("batch remove B1 EX-4", "batch remove"),
        ("batch split B1 --into B2 EX-3", "batch split"),
        ("batch merge B1 B2", "batch merge"),
        ("eject EX-3 --reason late", "eject"),
        ("assign B1 host-a:demo:two", "assign"),
        ("assign B1 --none", "assign"),
        ("move B1 pack", "move"),
        ("hold B1 --reason stock --on EX-9", "hold"),
        ("release B1", "release"),
        ("move B1 weigh", "move"),
        ("move B1 seal", "move"),
        (
            "landing create L1 --repository example-org/parcels",
            "landing create",
        ),
        (
            "landing create L2 --repository example-org/other",
            "landing create",
        ),
        ("landing add L1 B1", "landing add"),
        ("landing order L2 --before L1", "landing order before"),
    ] {
        let events = desk
            .line(line)
            .unwrap_or_else(|error| panic!("{line}: {error}"));
        assert!(!events.is_empty(), "{line}");
        for event in events {
            assert_eq!(event.command, command, "{line}");
        }
    }
    assert_eq!(members(&desk, "B1"), tickets([1, 2]));
    assert_eq!(landing(&desk), ["B1"]);
    assert_eq!(desk.plan.ids(Kind::LandingGroup), ["L2", "L1"]);
    assert_eq!(desk.plan.landing_group("L2").unwrap().repository, other);
    assert_eq!(desk.plan.ids(Kind::Change), tickets([1, 2, 3, 4]));
}

/// Where the main branch points and what the sources say of each change; a test changes both
/// between commands.
#[derive(Clone, Default)]
struct Sources {
    head: Rc<RefCell<Option<String>>>,
    changes: Rc<RefCell<BTreeMap<String, BTreeMap<String, FactValue>>>>,
    pushed: Rc<RefCell<BTreeMap<String, String>>>,
    closed: Rc<RefCell<Vec<String>>>,
    already_closed: Rc<RefCell<Vec<String>>>,
    submitted: Rc<RefCell<Vec<Vec<String>>>>,
    no_builder: Rc<RefCell<bool>>,
    build_state: Rc<RefCell<String>>,
    builds_read: Rc<RefCell<Vec<Vec<String>>>>,
    merged_prs: Rc<RefCell<Vec<String>>>,
    no_tracker: Rc<RefCell<bool>>,
    refs_only: Rc<RefCell<Vec<String>>>,
    deferred: Rc<RefCell<Option<String>>>,
}

impl Sources {
    fn at(head: &str) -> Self {
        let sources = Self::default();
        sources.move_main(Some(head));
        sources
    }

    fn move_main(&self, head: Option<&str>) {
        *self.head.borrow_mut() = head.map(str::to_owned);
    }

    fn say(&self, ticket: &str, fact: &str, value: bool) {
        self.changes
            .borrow_mut()
            .entry(ticket.to_owned())
            .or_default()
            .insert(fact.to_owned(), FactValue::Boolean(value));
    }

    /// A push to the pull request of `ticket`.
    fn push(&self, ticket: &str, head: &str) {
        self.pushed
            .borrow_mut()
            .insert(ticket.to_owned(), head.to_owned());
    }
}

impl Observations for Sources {
    fn deferred(&self) -> Option<String> {
        self.deferred.borrow().clone()
    }

    fn main_head(&self, _: &str) -> Result<String, String> {
        self.head
            .borrow()
            .clone()
            .ok_or_else(|| "GitHub is not reachable".to_owned())
    }

    fn change_facts(&self, ticket: &str) -> Result<BTreeMap<String, FactValue>, String> {
        self.changes
            .borrow()
            .get(ticket)
            .cloned()
            .ok_or_else(|| format!("no pull request of {ticket} was read"))
    }

    fn has_observed_pull_request(&self, ticket: &str) -> Result<bool, String> {
        Ok(self.changes.borrow().contains_key(ticket))
    }

    fn closes_ticket(&self, ticket: &str) -> Result<bool, String> {
        Ok(!self.refs_only.borrow().iter().any(|other| other == ticket))
    }

    fn close_ticket(&self, ticket: &str) -> Result<Completion, String> {
        if *self.no_tracker.borrow() {
            return Err("the tracker refused".to_owned());
        }
        self.closed.borrow_mut().push(ticket.to_owned());
        if self
            .already_closed
            .borrow()
            .iter()
            .any(|other| other == ticket)
        {
            return Ok(Completion::Already);
        }
        Ok(Completion::Now)
    }

    fn read_build(&self, command: &[String]) -> Result<String, String> {
        self.builds_read.borrow_mut().push(command.to_vec());
        match self.build_state.borrow().as_str() {
            "" => Ok("running".to_owned()),
            "unreadable" => Err("ix-build: not found".to_owned()),
            state => Ok(state.to_owned()),
        }
    }

    fn submit(&self, command: &[String]) -> Result<String, String> {
        if *self.no_builder.borrow() {
            return Err("build: not found".to_owned());
        }
        self.submitted.borrow_mut().push(command.to_vec());
        Ok(format!("req-{}", self.submitted.borrow().len()))
    }

    fn open_pull_request_heads(&self, ticket: &str) -> Result<BTreeMap<String, String>, String> {
        let mut heads = self.pull_request_heads(ticket)?;
        if self
            .merged_prs
            .borrow()
            .iter()
            .any(|merged| merged == ticket)
        {
            heads.clear();
        }
        Ok(heads)
    }

    fn pull_request_heads(&self, ticket: &str) -> Result<BTreeMap<String, String>, String> {
        let head = self
            .pushed
            .borrow()
            .get(ticket)
            .cloned()
            .unwrap_or_else(|| "h1".to_owned());
        Ok(BTreeMap::from([(format!("{REPO}#{ticket}"), head)]))
    }
}

/// Evaluates the fixture rules these tests lean on as FSL would: a fact a rule reads and the facts
/// lack is not told, and a rule that is not one of these holds.
struct Fixture;

impl RuleRunner for Fixture {
    fn run(&self, pack: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        let flag = |job: &Job<'_>, name: &str| match job.facts.get(name) {
            Some(FactValue::Boolean(value)) => Some(*value),
            _ => None,
        };
        Ok(jobs
            .iter()
            .map(|job| {
                let verdict = if job
                    .rule
                    .facts
                    .keys()
                    .any(|fact| !job.facts.contains_key(fact))
                {
                    Verdict::CannotTell
                } else {
                    let holds = match job.rule.clause.as_str() {
                        "LorryCleared" => {
                            !flag(job, "cleared").unwrap_or(false)
                                || (flag(job, "inspected").unwrap_or(false)
                                    && flag(job, "base_is_main").unwrap_or(false))
                        }
                        "ShipOnlyReviewed" => {
                            !flag(job, "shipped").unwrap_or(false)
                                || (flag(job, "checked").unwrap_or(false)
                                    && flag(job, "reviewed").unwrap_or(false))
                        }
                        "LoadOnlySealed" => {
                            !flag(job, "in_landing_group").unwrap_or(false)
                                || (flag(job, "checked").unwrap_or(false)
                                    && flag(job, "reviewed").unwrap_or(true))
                        }
                        "FinishOnlyChecked" => {
                            !flag(job, "done").unwrap_or(false)
                                || flag(job, "checked").unwrap_or(false)
                        }
                        "LorryCloses" => match (
                            job.facts.get("members"),
                            job.facts.get("observed_at"),
                            job.facts.get("first_member_at"),
                        ) {
                            (
                                Some(FactValue::Integer(members)),
                                Some(FactValue::Time(Some(now))),
                                Some(FactValue::Time(Some(first))),
                            ) => {
                                let wait = pack.limit(job.rule).map_or(i64::MAX, |l| l.amount);
                                !flag(job, "taking_members").unwrap_or(false)
                                    || *members < 1
                                    || now - first <= wait
                            }
                            _ => true,
                        },
                        "CrateNotTooFull" | "LorryNotTooFull" => match job.facts.get("members") {
                            Some(FactValue::Integer(members)) => {
                                *members <= pack.limit(job.rule).map_or(i64::MAX, |l| l.amount)
                            }
                            _ => true,
                        },
                        _ => true,
                    };
                    if holds {
                        Verdict::Holds
                    } else {
                        Verdict::Broken
                    }
                };
                Evaluation {
                    verdict,
                    witness: Vec::new(),
                    cause: None,
                }
            })
            .collect())
    }
}

fn rules_over(sources: &Sources) -> Rules {
    Rules::load(&dirs(&packs()), Box::new(Fixture))
        .unwrap()
        .with_observations(Box::new(sources.clone()))
}

fn facts_of(desk: &Desk) -> Vec<(&str, bool)> {
    desk.plan
        .landing_group("L1")
        .unwrap()
        .facts
        .iter()
        .map(|(name, value)| (name.as_str(), *value))
        .collect()
}

/// A group L1 holding B1, closed for its test on the main at `sources`.
fn closed(sources: &Sources) -> Desk {
    let mut desk = sealed(rules_over(sources));
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    desk.moves("L1", &["close"]);
    desk
}

#[test]
#[trace("FR-076-AC-1", "FR-076-AC-2")]
fn a_declared_operation_sets_facts_and_its_guard_is_checked_on_them() {
    let sources = Sources::at("aaa");
    let mut desk = closed(&sources);
    assert_eq!(facts_of(&desk), [("inspected", true)]);
    let events = desk.done("move", |e| e.move_item("L1", "clear", None));
    assert_eq!(events[0].guard_not_checked, None);
    assert_eq!(facts_of(&desk), [("cleared", true), ("inspected", true)]);
}

#[test]
#[trace("FR-076-AC-19")]
fn a_hand_join_runs_the_batch_guard_on_the_facts_the_plan_recorded() {
    let mut desk = sealed(rules());
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    let events = desk.done("landing add", |e| e.landing_add("L1", "B2"));
    assert_eq!(events[1].guard_not_checked, None);
}

#[test]
#[trace("FR-076-AC-5")]
fn a_group_cannot_land_on_a_main_that_moved_or_cannot_be_read() {
    let sources = Sources::at("aaa");
    let mut desk = closed(&sources);
    assert_eq!(
        desk.plan.landing_group("L1").unwrap().base.as_deref(),
        Some("aaa")
    );

    // Main took a merge after the test was asked for.
    sources.move_main(Some("bbb"));
    let error = desk.refused(|e| e.move_item("L1", "clear", None));
    assert!(error.message.contains("LorryCleared"), "{error}");

    // Main cannot be read: the guard cannot be told, so the move is refused too.
    sources.move_main(None);
    let error = desk.refused(|e| e.move_item("L1", "clear", None));
    assert!(error.message.contains("cannot be told"), "{error}");
    assert!(error.message.contains("base_is_main"), "{error}");

    // Back on the main it was tested on.
    sources.move_main(Some("aaa"));
    desk.done("move", |e| e.move_item("L1", "clear", None));

    // Closing records the main, so it is refused when main cannot be read.
    let unread = Sources::default();
    let mut other = sealed(rules_over(&unread));
    other.done("landing add", |e| e.landing_add("L1", "B1"));
    let error = other.refused(|e| e.move_item("L1", "close", None));
    assert!(error.message.contains("could not be read"), "{error}");
}

#[test]
#[trace("FR-076-AC-6")]
fn the_controller_forms_a_landing_group_closes_it_when_due_and_asks_for_its_test() {
    let sources = Sources::at("aaa");
    let mut desk = sealed(rules_over(&sources));
    desk.plan.batches.retain(|batch| batch.name == "B1");
    desk.plan
        .changes
        .retain(|change| change.ticket == "EX-1" || change.ticket == "EX-2");
    sources.say("EX-1", "checked", true);
    sources.say("EX-2", "checked", true);
    let events = desk.done("controller", |e| e.controller());
    let made = events
        .iter()
        // The changes read as merged while batched: the notes of FR-076-AC-23 are not moves.
        .filter(|e| e.operation.is_some())
        .map(|e| (e.item.as_str(), e.operation.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(made, [("L1", Some("add")), ("B1", Some("join_landing"))]);
    assert_eq!(landing(&desk), ["B1"]);

    // Nothing is due while the group is within its wait.
    assert!(desk.done("controller", |e| e.controller()).is_empty());

    desk.now_ms += 601_000;
    let mut requests = Vec::new();
    let events = desk.done("controller", |e| {
        e.controller()?;
        requests = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].operation.as_deref(), Some("close"));
    assert!(
        events[1]
            .reason
            .as_deref()
            .is_some_and(|r| r.contains("submitted the test"))
    );
    assert_eq!(events[0].command, "controller");
    assert_eq!(desk.state("L1"), "Inspecting");
    assert_eq!(
        requests,
        [Request {
            group: "L1".to_owned(),
            repository: REPO.to_owned(),
            base: "aaa".to_owned(),
            members: vec!["B1".to_owned()],
            submitted: Some("req-1".to_owned()),
            failed: None,
        }]
    );
    // The test is asked for again on every run while the group waits for its result, and the
    // text a schedule prints says which head to test.
    let mut again = Vec::new();
    let events = desk.done("controller", |e| {
        e.controller()?;
        again = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert!(events.is_empty());
    assert_eq!(again.len(), 1);
    assert_eq!(
        (&again[0].group, &again[0].base),
        (&requests[0].group, &requests[0].base)
    );
    assert_eq!(again[0].submitted, None);
    let text = render::changed(&Changed {
        deferred: None,
        format: "plan-change/1",
        satisfaction: None,
        program: PROGRAM.to_owned(),
        revision: 1,
        events,
        cannot_tell: Vec::new(),
        skipped: Vec::new(),
        requests: again,
    });
    assert!(text.contains("TEST ASKED for L1"), "{text}");
    assert!(text.contains("on main aaa"), "{text}");
}

#[test]
#[trace("FR-076-AC-6")]
fn a_due_close_whose_main_cannot_be_read_is_listed_and_changes_nothing() {
    let sources = Sources::at("aaa");
    let mut desk = sealed(rules_over(&sources));
    desk.plan.batches.retain(|batch| batch.name == "B1");
    sources.say("EX-1", "checked", true);
    sources.say("EX-2", "checked", true);
    desk.done("controller", |e| e.controller());
    desk.now_ms += 601_000;
    sources.move_main(None);
    let mut skipped = Vec::new();
    let events = desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(events.is_empty());
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].operation, "close");
    assert!(
        skipped[0].reason.contains("could not be read"),
        "{:?}",
        skipped[0]
    );
    assert_eq!(desk.state("L1"), "Loading");
}

#[test]
#[trace("FR-076-AC-7")]
fn the_controller_forms_a_batch_of_the_ready_changes() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(3);
    desk.moves("EX-1", &["clear"]);
    desk.moves("EX-2", &["clear"]);
    let events = desk.done("controller", |e| e.controller());
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].item, "crate-ex-1");
    assert_eq!(events[0].members, ["EX-1", "EX-2"]);
    assert_eq!(members(&desk, "crate-ex-1"), ["EX-1", "EX-2"]);
    // EX-3 is not ready and a batch holds its changes once.
    assert!(desk.done("controller", |e| e.controller()).is_empty());
}

#[test]
#[trace("FR-076-AC-8")]
fn the_controller_moves_a_change_the_sources_say_is_due_and_lists_one_it_cannot_read() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(2);
    for ticket in ["EX-1", "EX-2"] {
        desk.moves(ticket, &["clear"]);
        desk.done("assign", |e| e.assign(ticket, Some(LANE)));
        desk.moves(ticket, &["begin", "present"]);
    }
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "reviewed", true);
    sources.say("EX-1", "closed", true);
    let mut skipped = Vec::new();
    let events = desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    let finish = events
        .iter()
        .find(|e| e.operation.as_deref() == Some("finish"))
        .unwrap();
    assert_eq!(finish.item, "EX-1");
    assert_eq!(finish.guard_not_checked, None);
    assert_eq!(desk.state("EX-1"), "Done");
    // The sources know nothing of EX-2.
    assert_eq!(desk.state("EX-2"), "Checking");
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].item, "EX-2");
    // A fact the source read as false makes nothing due, and is no failure.
    sources.say("EX-2", "checked", false);
    assert!(desk.done("controller", |e| e.controller()).is_empty());
}

#[test]
#[trace("FR-076-AC-10")]
fn a_group_that_leaves_takes_its_batches_along_by_the_operation_the_pack_names() {
    let sources = Sources::at("aaa");
    let mut desk = closed(&sources);
    desk.moves("L1", &["clear", "leave"]);
    assert_eq!(desk.state("L1"), "Gone");
    assert_eq!(desk.state("B1"), "Sealed");
}

#[test]
#[trace("FR-076-AC-9")]
fn a_controller_run_that_makes_no_move_is_reported_without_a_write() {
    let sources = Sources::at("aaa");
    let rules = rules_over(&sources);
    let write = write("controller", None);
    let program = crate::program_registry::ProgramDefinition::new(7, ProgramScope::new(PROGRAM));
    let report = super::cli::idle_controller(&program, &rules, &write, &[])
        .unwrap()
        .expect("nothing is due, so nothing is written");
    assert!(report.events.is_empty());
    assert_eq!(report.revision, 7);
}

#[test]
#[trace("FR-031-AC-9", "FR-076-AC-30")]
fn a_controller_run_is_recorded_and_says_what_it_deferred() {
    let sources = Sources::at("aaa");
    let left = "review records of 12 pull request(s), cancel times of 3 ticket(s)";
    *sources.deferred.borrow_mut() = Some(left.to_owned());
    let rules = rules_over(&sources);
    let write = write("controller", None);
    let program = crate::program_registry::ProgramDefinition::new(7, ProgramScope::new(PROGRAM));
    let mut store = crate::program_store::MemoryStore::default();
    let dir = tempfile::tempdir().unwrap();
    let ledger = dir.path().join("cache.sqlite3");
    let report =
        super::cli::recorded_controller(&mut store, &program, &rules, &write, &[], Some(&ledger))
            .unwrap();
    assert_eq!(report.deferred.as_deref(), Some(left));
    let text = render::changed(&report);
    assert!(
        text.contains(&format!("DEFERRED to the next run: {left}")),
        "{text}"
    );
    // The run asked nothing, and is listed all the same.
    let runs = crate::request_runs::read(&ledger, 3_600, Some(PROGRAM))
        .unwrap()
        .runs;
    assert_eq!(runs.len(), 1);
    assert_eq!((runs[0].requests, runs[0].observation_limit), (0, Some(8)));
    assert_eq!(runs[0].deferred.as_deref(), Some(left));
    assert!(runs[0].finished_at.is_some());
}

#[test]
#[trace("FR-076-AC-12")]
fn a_batch_joins_only_while_the_pull_requests_are_at_the_head_it_was_tested_at() {
    let sources = Sources::at("aaa");
    let mut desk = sealed(rules_over(&sources));
    desk.plan.batches.retain(|batch| batch.name == "B1");
    sources.say("EX-1", "checked", true);
    sources.say("EX-2", "checked", true);
    // Sealing recorded the head of every pull request of the batch.
    assert_eq!(
        desk.plan.batch("B1").unwrap().heads,
        BTreeMap::from([
            (format!("{REPO}#EX-1"), "h1".to_owned()),
            (format!("{REPO}#EX-2"), "h1".to_owned()),
        ])
    );

    // A push after the test: the batch was not tested at that head, so it does not join.
    sources.push("EX-1", "h2");
    let mut skipped = Vec::new();
    let events = desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(
        events
            .iter()
            .all(|e| e.operation.as_deref() != Some("join_landing"))
    );
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].item, "B1");
    assert!(
        skipped[0].reason.contains("LoadOnlySealed"),
        "{:?}",
        skipped[0]
    );
    assert!(landing(&desk).is_empty());

    // The head is back where it was tested.
    sources.push("EX-1", "h1");
    desk.done("controller", |e| e.controller());
    assert_eq!(landing(&desk), ["B1"]);
}

#[test]
#[trace("FR-076-AC-13")]
fn a_refused_join_leaves_no_group_and_a_later_group_takes_a_free_name() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(2);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    desk.moves("B1", &["pack", "weigh", "seal"]);
    sources.say("EX-1", "checked", true);
    sources.say("EX-2", "checked", true);

    // Refused join: no empty group is left in the plan and no name is used up.
    sources.push("EX-1", "h2");
    desk.done("controller", |e| e.controller());
    assert!(desk.plan.landing_groups.is_empty());
    assert!(desk.plan.history.iter().all(|e| e.item != "lorry-B1"));

    sources.push("EX-1", "h1");
    desk.done("controller", |e| e.controller());
    assert_eq!(desk.plan.landing_groups[0].name, "lorry-B1");

    // The group closes, fails and ejects the batch, which is fixed and sealed again: the
    // controller forms a second group and does not run into the name of the first.
    desk.now_ms += 601_000;
    desk.done("controller", |e| e.controller());
    desk.moves("lorry-B1", &["refuse"]);
    desk.done("eject", |e| e.eject("B1", "broke the group"));
    desk.moves("B1", &["weigh", "seal"]);
    desk.done("controller", |e| e.controller());
    let names = desk
        .plan
        .landing_groups
        .iter()
        .map(|group| group.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, ["lorry-B1", "lorry-B1-2"]);
    assert_eq!(landing_of(&desk, "lorry-B1-2"), ["B1"]);
}

fn landing_of<'a>(desk: &'a Desk, group: &str) -> Vec<&'a str> {
    desk.plan
        .landing_group(group)
        .unwrap()
        .members
        .iter()
        .map(|member| member.batch.as_str())
        .collect()
}

#[test]
#[trace("FR-076-AC-14")]
fn the_pull_requests_of_a_ticket_must_agree_for_a_fact_to_be_the_tickets() {
    let fact = |value: bool| crate::flow::evaluate::Observed {
        value: FactValue::Boolean(value),
        source: "test".to_owned(),
        read_at: "2026-12-23T00:00:00Z".to_owned(),
        detail: None,
    };
    let part = |merged: bool, draft: bool| {
        BTreeMap::from([
            ("merged".to_owned(), fact(merged)),
            ("draft".to_owned(), fact(draft)),
        ])
    };
    let (merged, open) = (part(true, false), part(false, false));
    // One part merged and one open: the ticket is not merged and not open, so it has no `merged`.
    let both = super::observe::agree(&[&merged, &open]);
    assert!(!both.contains_key("merged"));
    assert_eq!(both.get("draft"), Some(&FactValue::Boolean(false)));
    // All merged: it is merged.
    let all = super::observe::agree(&[&merged, &part(true, false)]);
    assert_eq!(all.get("merged"), Some(&FactValue::Boolean(true)));
}

#[test]
#[trace("FR-076-AC-8")]
fn a_merged_change_whose_ticket_is_still_open_is_listed_and_not_closed() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(1);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    // Checked, but not reviewed: part of what makes `finish` due holds, and the rest does not.
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "reviewed", false);
    let mut skipped = Vec::new();
    let events = desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(events.is_empty());
    assert_eq!(desk.state("EX-1"), "Checking");
    assert_eq!(skipped.len(), 1);
    assert!(
        skipped[0].reason.contains("reviewed to be true"),
        "{:?}",
        skipped[0]
    );
}

#[test]
#[trace("FR-075-AC-18")]
fn a_change_in_a_state_no_move_leaves_is_stored_as_ended() {
    let mut desk = Desk::with_jobs(1);
    assert!(!desk.plan.status("EX-1").unwrap().ended);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present", "finish"]);
    assert_eq!(desk.state("EX-1"), "Done");
    assert!(desk.plan.status("EX-1").unwrap().ended);
}

#[test]
#[trace("FR-076-AC-17")]
fn the_controller_closes_the_ticket_of_a_change_once_and_then_makes_the_move_that_waits_for_it() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(2);
    for ticket in ["EX-1", "EX-2"] {
        desk.moves(ticket, &["clear"]);
        desk.done("assign", |e| e.assign(ticket, Some(LANE)));
        desk.moves(ticket, &["begin", "present"]);
        sources.say(ticket, "reviewed", true);
        sources.say(ticket, "closed", false);
    }
    sources.say("EX-1", "checked", true);
    sources.say("EX-2", "checked", false);
    let events = desk.done("controller", |e| e.controller());
    assert_eq!(*sources.closed.borrow(), ["EX-1"]);
    let closed = events
        .iter()
        .find(|e| {
            e.reason
                .as_deref()
                .is_some_and(|r| r.contains("closed EX-1"))
        })
        .unwrap();
    assert_eq!(closed.command, "controller");
    // The ticket reads as closed in the same run, so the move that waits for it is made.
    assert_eq!(desk.state("EX-1"), "Done");
    assert_eq!(desk.state("EX-2"), "Checking");
    // A ticket the tracker already shows closed is not closed again.
    sources.say("EX-2", "checked", true);
    sources.say("EX-2", "closed", true);
    desk.done("controller", |e| e.controller());
    assert_eq!(*sources.closed.borrow(), ["EX-1"]);
}

/// A desk whose controller has formed L1 of B1 and finds it due to close.
fn due_to_close(sources: &Sources) -> Desk {
    let mut desk = sealed(rules_over(sources));
    desk.plan.batches.retain(|batch| batch.name == "B1");
    desk.plan
        .changes
        .retain(|change| change.ticket == "EX-1" || change.ticket == "EX-2");
    sources.say("EX-1", "checked", true);
    sources.say("EX-2", "checked", true);
    desk.done("controller", |e| e.controller());
    desk.now_ms += 601_000;
    desk
}

#[test]
#[trace("FR-076-AC-18")]
fn the_controller_submits_the_declared_build_once_for_each_base() {
    let sources = Sources::at("aaa");
    let mut desk = due_to_close(&sources);
    let mut requests = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        requests = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(
        *sources.submitted.borrow(),
        [[
            "build", "prog", "L1", REPO, "aaa", "aaa", "B1", "--ticket", "EX-1", "--ticket",
            "EX-2", "--head", "EX-1=h1", "--head", "EX-2=h1",
        ]
        .map(str::to_owned)
        .to_vec()]
    );
    assert_eq!(requests[0].submitted.as_deref(), Some("req-1"));
    // The group still waits for its result: it is listed again, and not submitted again.
    desk.done("controller", |e| {
        e.controller()?;
        requests = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(sources.submitted.borrow().len(), 1);
    assert_eq!(requests[0].submitted, None);
}

#[test]
#[trace("FR-076-AC-18")]
fn a_build_that_could_not_be_submitted_is_listed_and_tried_again() {
    let sources = Sources::at("aaa");
    *sources.no_builder.borrow_mut() = true;
    let mut desk = due_to_close(&sources);
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(
        skipped
            .iter()
            .any(|s| s.item == "L1" && s.reason.contains("not found"))
    );
    *sources.no_builder.borrow_mut() = false;
    desk.done("controller", |e| e.controller());
    assert_eq!(sources.submitted.borrow().len(), 1);
}

#[test]
#[trace("FR-076-AC-17")]
fn a_ticket_that_cannot_be_closed_is_listed_and_tried_again_and_a_held_change_is_left_alone() {
    let sources = Sources::at("aaa");
    *sources.no_tracker.borrow_mut() = true;
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(2);
    for ticket in ["EX-1", "EX-2"] {
        desk.moves(ticket, &["clear"]);
        desk.done("assign", |e| e.assign(ticket, Some(LANE)));
        desk.moves(ticket, &["begin", "present"]);
        sources.say(ticket, "checked", true);
        sources.say(ticket, "reviewed", false);
        sources.say(ticket, "closed", false);
    }
    // A change on hold is left alone.
    desk.done("hold", |e| {
        e.hold(
            "EX-2",
            Some("pause"),
            Hold {
                kind: None,
                reason: "waits".to_owned(),
                on: None,
            },
        )
    });
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(sources.closed.borrow().is_empty());
    let refused = skipped
        .iter()
        .filter(|s| s.operation == "close ticket")
        .collect::<Vec<_>>();
    // Only the change that is not on hold is tried.
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].item, "EX-1");
    assert!(refused[0].reason.contains("refused"));
    // The move that follows the ticket was made on the facts as read: still open and not closed.
    *sources.no_tracker.borrow_mut() = false;
    desk.done("controller", |e| e.controller());
    assert_eq!(*sources.closed.borrow(), ["EX-1"]);
}

#[test]
#[trace("FR-076-AC-15")]
fn a_merged_change_whose_ticket_is_open_and_whose_pack_does_not_close_it_waits_for_the_ticket() {
    let sources = Sources::at("aaa");
    let mut layout = dirs(&packs());
    layout.change_pack = Some(packs().join("change-no-close"));
    let rules = Rules::load(&layout, Box::new(Fixture))
        .unwrap()
        .with_observations(Box::new(sources.clone()));
    let mut desk = Desk::new(rules);
    desk.add(1);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "reviewed", true);
    sources.say("EX-1", "closed", false);
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert_eq!(desk.state("EX-1"), "Checking");
    assert!(sources.closed.borrow().is_empty());
    assert!(
        skipped
            .iter()
            .any(|s| s.item == "EX-1" && s.reason.contains("closed to be true")),
        "{skipped:?}"
    );
}

/// Runs one recorded sequence of plan commands against the fixture packs and the facts it says
/// the sources give. A step names its command and may say what it expects: `refused` is words of
/// the refusal and `code` its stable code; a `controller` step lists what it expects not made
/// (`not_made`: item, operation, words of the reason, none when absent). The case ends with the states it expects, and may list
/// every batch of the plan with its members (`batches`) and the facts the plan gives for tickets
/// (`facts`).
fn replay_plan_case(case: &serde_json::Value) {
    let name = case["case"].as_str().unwrap();
    let sources = Sources::at("aaa");
    for (ticket, facts) in case["say"].as_object().into_iter().flatten() {
        for (fact, value) in facts.as_object().unwrap() {
            sources.say(ticket, fact, value.as_bool().unwrap());
        }
    }
    let mut layout = dirs(&packs());
    layout.batch_pack = Some(packs().join(case["batch_pack"].as_str().unwrap_or("batch")));
    let rules = Rules::load(&layout, Box::new(Fixture))
        .unwrap()
        .with_observations(Box::new(sources.clone()));
    let mut desk = Desk::new(rules);
    let left = std::cell::RefCell::new(Vec::new());
    for step in case["steps"].as_array().unwrap() {
        match step["cmd"].as_str().unwrap_or_default() {
            "say" => {
                for (ticket, facts) in step["facts"].as_object().unwrap() {
                    for (fact, value) in facts.as_object().unwrap() {
                        sources.say(ticket, fact, value.as_bool().unwrap());
                    }
                }
                continue;
            }
            "main" => {
                sources.move_main(step["head"].as_str());
                continue;
            }
            "advance" => {
                desk.now_ms += step["ms"].as_i64().unwrap();
                continue;
            }
            _ => {}
        }
        let text = |key: &str| step[key].as_str().unwrap_or_default().to_owned();
        let numbers = |key: &str| -> Vec<usize> {
            step[key]
                .as_array()
                .map(|all| all.iter().map(|n| n.as_u64().unwrap() as usize).collect())
                .unwrap_or_default()
        };
        let make = |e: &mut Editor<'_>| -> Result<(), PlanError> {
            match text("cmd").as_str() {
                "add" => {
                    let from = step["from"].as_u64().unwrap_or(1) as usize;
                    let count = step["count"].as_u64().unwrap() as usize;
                    let repository = step["repository"].as_str().unwrap_or(REPO);
                    e.add(&tickets(from..from + count), repository)
                }
                "batch create" => e.batch_create(
                    &text("name"),
                    &tickets(numbers("tickets")),
                    step["lane"].as_str(),
                ),
                "move" => step["operations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .try_for_each(|op| e.move_item(&text("item"), op.as_str().unwrap(), None)),
                "landing create" => e.landing_create(&text("group"), REPO, None),
                "landing add" => e.landing_add(&text("group"), &text("batch")),
                "assign" => e.assign(&text("item"), Some(step["lane"].as_str().unwrap_or(LANE))),
                "controller" => {
                    e.controller()?;
                    *left.borrow_mut() = std::mem::take(&mut e.skipped);
                    Ok(())
                }
                "radius set" => {
                    let strings = |key: &str| -> Vec<String> {
                        step[key]
                            .as_array()
                            .map(|all| all.iter().map(|s| s.as_str().unwrap().to_owned()).collect())
                            .unwrap_or_default()
                    };
                    e.radius_set(
                        &text("item"),
                        Radius {
                            depends_on: strings("depends_on"),
                            files: strings("files"),
                            ..Radius::default()
                        },
                    )
                }
                "say" | "advance" => Ok(()),

                other => panic!("{name}: no command {other}"),
            }
        };
        match step["expect"]["refused"].as_str() {
            Some(words) => {
                let error = desk.refused(make);
                assert!(error.message.contains(words), "{name}: {error}");
                if let Some(code) = step["expect"]["code"].as_str() {
                    assert_eq!(serde_json::to_value(error.code).unwrap(), code, "{name}");
                }
            }
            None => {
                left.borrow_mut().clear();
                desk.done(&text("cmd"), make);
                if text("cmd") == "controller" {
                    assert_not_made(name, &step["expect"]["not_made"], &left.borrow());
                }
            }
        }
    }
    if let Some(effects) = case["effects"].as_object() {
        let strings = |value: &serde_json::Value| -> Vec<Vec<String>> {
            value
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| match entry {
                    serde_json::Value::String(one) => vec![one.clone()],
                    all => all
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|part| part.as_str().unwrap().to_owned())
                        .collect(),
                })
                .collect()
        };
        if let Some(closed) = effects.get("closed") {
            let closed = strings(closed).concat();
            assert_eq!(*sources.closed.borrow(), closed, "{name}: closed tickets");
        }
        if let Some(submitted) = effects.get("submitted") {
            assert_eq!(
                *sources.submitted.borrow(),
                strings(submitted),
                "{name}: submitted builds"
            );
        }
    }
    if let Some(batches) = case["batches"].as_object() {
        let held = desk
            .plan
            .batches
            .iter()
            .map(|batch| (batch.name.clone(), serde_json::json!(batch.members)))
            .collect::<serde_json::Map<_, _>>();
        assert_eq!(&held, batches, "{name}: batches");
    }
    for (item, state) in case["state"].as_object().unwrap() {
        assert_eq!(desk.state(item), state.as_str().unwrap(), "{name}: {item}");
    }
    for (ticket, ended) in case["ended"].as_object().into_iter().flatten() {
        assert_eq!(
            desk.plan.status(ticket).unwrap().ended,
            ended.as_bool().unwrap(),
            "{name}: {ticket} ended"
        );
    }
    if let Some(next) = case["next"].as_object() {
        let lane = next
            .get("lane")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(LANE);
        let queue = queue::next(&desk.plan, &desk.rules, lane).unwrap();
        let offered = queue
            .queue
            .iter()
            .map(|t| t.item.clone())
            .collect::<Vec<_>>();
        let withheld = queue
            .withheld
            .iter()
            .map(|w| w.item.clone())
            .collect::<Vec<_>>();
        assert_eq!(serde_json::json!(offered), next["queue"], "{name}: queue");
        assert_eq!(
            serde_json::json!(withheld),
            next["withheld"],
            "{name}: withheld"
        );
    }
    replay_plan_facts(name, case, &desk);
}

/// The moves a controller step listed as not made against the case's `not_made`, absent for none:
/// each has the item, the operation and words of the reason, in order.
fn assert_not_made(name: &str, wanted: &serde_json::Value, listed: &[super::controller::Skipped]) {
    let wanted = wanted.as_array().map(Vec::as_slice).unwrap_or_default();
    assert_eq!(wanted.len(), listed.len(), "{name}: not made: {listed:?}");
    for (want, got) in wanted.iter().zip(listed) {
        assert_eq!(want["item"].as_str().unwrap(), got.item, "{name}: not made");
        assert_eq!(
            want["operation"].as_str().unwrap(),
            got.operation,
            "{name}: not made"
        );
        let words = want["reason"].as_str().unwrap();
        assert!(got.reason.contains(words), "{name}: not made: {got:?}");
    }
}

/// The facts the plan gives for a set of tickets, as a recorded case lists them: a boolean is the
/// fact, and a string is the reason it is not given.
fn replay_plan_facts(name: &str, case: &serde_json::Value, desk: &Desk) {
    let Some(wanted) = case["facts"].as_array() else {
        return;
    };
    let pack = Pack::load(&packs().join("change")).unwrap();
    for row in wanted {
        let jobs = row["tickets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_u64().unwrap() as usize)
            .collect::<Vec<_>>();
        let mut one = subject(&jobs);
        facts::supply(&desk.plan, &pack, std::slice::from_mut(&mut one), 5);
        for fact in ["ticket_ready", "assigned"] {
            let given = match one.facts.get(fact).map(|f| f.value) {
                Some(FactValue::Boolean(value)) => serde_json::json!(value),
                _ => serde_json::json!(one.missing[fact]),
            };
            assert_eq!(given, row[fact], "{name}: {fact} of {jobs:?}");
        }
    }
}

/// Runs one recorded sequence of writes to a stored plan, each at the revision it names (or at
/// whatever the program is at), and checks what the store holds at the end.
fn replay_store_case(case: &serde_json::Value) {
    let name = case["case"].as_str().unwrap();
    let mut store = store();
    let rules = rules();
    for step in case["steps"].as_array().unwrap() {
        let revision = step["revision"].as_u64();
        let number = step["ticket"].as_u64().unwrap() as usize;
        let result = write_plan(&mut store, &rules, &write("add", revision), |e| {
            e.add(&tickets([number]), REPO)
        });
        match step["expect"]["refused"].as_str() {
            Some(words) => {
                let error = result.unwrap_err();
                assert!(error.message.contains(words), "{name}: {error}");
                assert_eq!(
                    serde_json::to_value(error.code).unwrap(),
                    step["expect"]["code"],
                    "{name}"
                );
                assert_eq!(error.code.exit(), 2, "{name}");
            }
            None => {
                result.unwrap();
            }
        }
    }
    let (revision, plan) = stored(&mut store);
    assert_eq!(revision, case["revision"].as_u64().unwrap(), "{name}");
    let held: Vec<_> = plan.ids(Kind::Change);
    assert_eq!(serde_json::json!(held), case["changes"], "{name}");
}

#[test]
#[trace("FR-076-AC-20", "FR-081-AC-4")]
fn the_recorded_plan_cases_replay_as_they_expect() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-cases");
    let mut files = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect::<Vec<_>>();
    files.sort();
    assert!(!files.is_empty());
    for file in files {
        let case: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        if case["store"].as_bool().unwrap_or(false) {
            replay_store_case(&case);
        } else {
            replay_plan_case(&case);
        }
    }
}

#[test]
#[trace("FR-076-AC-17")]
fn a_ticket_that_its_pull_request_only_refers_to_is_not_closed() {
    let sources = Sources::at("aaa");
    sources.refs_only.borrow_mut().push("EX-1".to_owned());
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(1);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "reviewed", false);
    sources.say("EX-1", "closed", false);
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(sources.closed.borrow().is_empty());
    assert!(
        skipped
            .iter()
            .any(|s| s.operation == "close ticket" && s.reason.contains("Refs")),
        "{skipped:?}"
    );
}

#[test]
#[trace("FR-076-AC-22")]
fn a_build_that_failed_after_it_was_submitted_is_read_back_and_reported_on_every_run() {
    let sources = Sources::at("aaa");
    let mut desk = closed(&sources);
    let mut asked = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        asked = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(asked[0].submitted.as_deref(), Some("req-1"));
    assert_eq!(asked[0].failed, None);
    assert!(
        sources.builds_read.borrow().is_empty(),
        "a build just submitted is not read back"
    );
    assert_eq!(
        desk.plan.landing_group("L1").unwrap().submitted.as_deref(),
        Some("req-1")
    );

    // Still running: read back, not a failure.
    let mut again = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        again = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(again[0].failed, None);
    assert_eq!(
        sources.builds_read.borrow()[0],
        ["build-state".to_owned(), "req-1".to_owned()]
    );

    // A build that cannot be read back is listed, and does not stop the run.
    *sources.build_state.borrow_mut() = "unreadable".to_owned();
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(
        skipped
            .iter()
            .any(|s| s.operation == "read the build back" && s.reason.contains("not found")),
        "{skipped:?}"
    );

    // It failed: reported, not submitted again, and reported again on the next run.
    *sources.build_state.borrow_mut() = "failed failed, exit code 101".to_owned();
    for _ in 0..2 {
        let mut now = Vec::new();
        desk.done("controller", |e| {
            e.controller()?;
            now = std::mem::take(&mut e.requests);
            Ok(())
        });
        assert_eq!(
            now[0].failed.as_deref(),
            Some("build req-1 failed failed, exit code 101")
        );
        assert_eq!(sources.submitted.borrow().len(), 1);
    }
    let text = render::changed(&Changed {
        deferred: None,
        format: "plan-change/1",
        satisfaction: None,
        program: "P".to_owned(),
        revision: 1,
        events: Vec::new(),
        cannot_tell: Vec::new(),
        skipped: Vec::new(),
        requests: vec![Request {
            failed: Some("build req-1 failed failed, exit code 101".to_owned()),
            ..asked[0].clone()
        }],
    });
    assert!(
        text.contains("TEST BUILD FAILED for L1 on main aaa: build req-1 failed"),
        "{text}"
    );

    // The failure is kept on the group and in its history once, so it is still reported when
    // ix-build has pruned the finished request.
    assert_eq!(
        desk.plan.landing_group("L1").unwrap().failed.as_deref(),
        Some("build req-1 failed failed, exit code 101")
    );
    let recorded = desk
        .plan
        .history
        .iter()
        .filter(|e| {
            e.reason
                .as_deref()
                .is_some_and(|r| r.contains("the test build failed"))
        })
        .count();
    assert_eq!(recorded, 1);
    *sources.build_state.borrow_mut() = "unreadable".to_owned();
    let mut pruned = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        pruned = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(
        pruned[0].failed.as_deref(),
        Some("build req-1 failed failed, exit code 101")
    );

    // A move of the group, a retest, forgets the build: the test is submitted again and the
    // old failure is not reported for it.
    desk.moves("L1", &["refuse", "retry"]);
    *sources.build_state.borrow_mut() = String::new();
    let mut retested = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        retested = std::mem::take(&mut e.requests);
        Ok(())
    });
    assert_eq!(sources.submitted.borrow().len(), 2);
    assert_eq!(retested[0].submitted.as_deref(), Some("req-2"));
    assert_eq!(retested[0].failed, None);
}

#[test]
#[trace("FR-076-AC-22")]
fn a_pack_that_reads_a_build_back_without_asking_for_one_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let from = std::path::Path::new("tests/fixtures/plan-packs/landing");
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), dir.path().join(entry.file_name())).unwrap();
    }
    let pack = std::fs::read_to_string(dir.path().join("pack.json")).unwrap();
    let without = pack.replace(
        r#""asks": ["build", "{program}", "{group}", "{repository}", "{base}", "{group_head}", "{members}", "{member_tickets}", "{member_heads}"],"#,
        "",
    );
    assert_ne!(pack, without);
    std::fs::write(dir.path().join("pack.json"), without).unwrap();
    let error = crate::flow::pack::Pack::load(dir.path()).unwrap_err();
    assert!(error.message.contains("read a build back"), "{error}");
}

#[test]
#[trace("FR-076-AC-21")]
fn a_group_test_reads_the_pull_requests_of_its_batches_on_its_recorded_main() {
    let sources = Sources::at("aaa");
    let desk = closed(&sources);
    let tested = super::landing_test::heads(&desk.plan, &desk.rules, "L1").unwrap();
    assert_eq!(
        (tested.repository.as_str(), tested.base.as_str()),
        (REPO, "aaa")
    );
    let merges = tested.merges;
    let named = merges.iter().map(|(pr, _)| pr.as_str()).collect::<Vec<_>>();
    assert_eq!(named, [format!("{REPO}#EX-1"), format!("{REPO}#EX-2")]);

    // A pull request that is merged is on main already and is not merged again.
    sources.merged_prs.borrow_mut().push("EX-1".to_owned());
    let tested = super::landing_test::heads(&desk.plan, &desk.rules, "L1").unwrap();
    let open = tested
        .merges
        .iter()
        .map(|(pr, _)| pr.as_str())
        .collect::<Vec<_>>();
    assert_eq!(open, [format!("{REPO}#EX-2")]);
    sources.merged_prs.borrow_mut().push("EX-2".to_owned());
    let error = super::landing_test::heads(&desk.plan, &desk.rules, "L1").unwrap_err();
    assert!(error.message.contains("no open pull request"), "{error}");
    sources.merged_prs.borrow_mut().clear();

    // A group without a recorded main head, or one that does not exist, is refused.
    let loading = sealed(rules_over(&sources));
    let error = super::landing_test::heads(&loading.plan, &loading.rules, "L1").unwrap_err();
    assert!(error.message.contains("no recorded main head"), "{error}");
    let error = super::landing_test::heads(&desk.plan, &desk.rules, "L9").unwrap_err();
    assert!(error.message.contains("not a landing group"), "{error}");
}

#[test]
#[trace("FR-076-AC-21")]
fn a_group_test_result_is_recorded_with_its_reason_only_for_the_head_it_ran_on() {
    let sources = Sources::at("aaa");
    let mut desk = closed(&sources);
    // The group was rebased onto another head, or moved on, while the test ran.
    let error = desk.refused(|e| e.record_test("L1", "bbb", "Inspecting", "refuse", "failed"));
    assert!(
        error.message.contains("changed while its test ran"),
        "{error}"
    );
    let error = desk.refused(|e| e.record_test("L1", "aaa", "Cleared", "refuse", "failed"));
    assert!(
        error.message.contains("changed while its test ran"),
        "{error}"
    );
    assert_eq!(
        desk.plan.landing_group("L1").unwrap().status.state,
        "Inspecting"
    );

    let events = desk.done("landing test", |e| {
        e.record_test(
            "L1",
            "aaa",
            "Inspecting",
            "refuse",
            "PR EX-2 does not merge",
        )
    });
    assert_eq!(events[0].operation.as_deref(), Some("refuse"));
    assert_eq!(events[0].reason.as_deref(), Some("PR EX-2 does not merge"));
    assert_eq!(
        desk.plan.landing_group("L1").unwrap().status.state,
        "Refused"
    );
}

#[test]
#[trace("FR-076-AC-23")]
fn a_merge_outside_the_plan_is_noted_once_even_when_the_ticket_is_already_closed() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(2);
    // EX-1 was never walked through the plan: its pull requests merged and its ticket closed.
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "closed", true);
    // EX-2's pull request has not merged.
    sources.say("EX-2", "checked", false);
    sources.say("EX-2", "closed", false);
    let events = desk.done("controller", |e| e.controller());
    let noted = events
        .iter()
        .filter(|e| e.item == "EX-1" && e.reason.is_some())
        .collect::<Vec<_>>();
    assert_eq!(noted.len(), 1, "{events:?}");
    let reason = noted[0].reason.as_deref().unwrap();
    assert!(
        reason.contains("merged while the change is Listed"),
        "{reason}"
    );
    assert!(reason.contains("its ticket is already closed"), "{reason}");
    assert_eq!(noted[0].command, "controller");
    // No state is invented: the change stays where the lifecycle has it.
    assert_eq!(desk.state("EX-1"), "Listed");
    assert!(events.iter().all(|e| e.item != "EX-2"));
    // Said once.
    let again = desk.done("controller", |e| e.controller());
    assert!(again.iter().all(|e| e.item != "EX-1"), "{again:?}");
    // A change whose merge the lifecycle does make from its state is not noted, only moved or
    // left: EX-3 is in Checking, where `finish` is declared on the merged facts.
    desk.done("add", |e| e.add(&tickets(3..=3), REPO));
    desk.moves("EX-3", &["clear"]);
    desk.done("assign", |e| e.assign("EX-3", Some(LANE)));
    desk.moves("EX-3", &["begin", "present"]);
    sources.say("EX-3", "checked", true);
    sources.say("EX-3", "reviewed", false);
    sources.say("EX-3", "closed", false);
    let events = desk.done("controller", |e| e.controller());
    assert!(
        events.iter().all(|e| e.item != "EX-3"
            || e.reason
                .as_ref()
                .is_none_or(|r| !r.contains("merged while"))),
        "{events:?}"
    );
    // A held change that merged outside the plan is noted too, once, and stays held.
    desk.done("add", |e| e.add(&tickets(4..=4), REPO));
    desk.moves("EX-4", &["clear"]);
    desk.done("assign", |e| e.assign("EX-4", Some(LANE)));
    desk.moves("EX-4", &["begin"]);
    desk.done("hold", |e| e.hold("EX-4", Some("pause"), waits("someone")));
    sources.say("EX-4", "checked", true);
    sources.say("EX-4", "closed", false);
    let events = desk.done("controller", |e| e.controller());
    assert!(
        events.iter().any(|e| e.item == "EX-4"
            && e.reason
                .as_ref()
                .is_some_and(|r| r.contains("merged while"))),
        "{events:?}"
    );
    // When its ticket then reads closed, the note is not said again.
    sources.say("EX-4", "closed", true);
    let again = desk.done("controller", |e| e.controller());
    assert!(again.iter().all(|e| e.item != "EX-4"), "{again:?}");
}

#[test]
#[trace("FR-076-AC-21")]
fn a_recorded_test_failure_exits_one_and_prints_no_second_json_document() {
    use super::cli::finish;
    let failed = || {
        Err(PlanError::new(
            PlanCode::TestFailed,
            "the test of L1 failed and fail_test is recorded",
        ))
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(finish(failed(), true, &mut out, &mut err), 1);
    assert!(out.is_empty(), "the report was printed already");
    assert!(
        String::from_utf8(err)
            .unwrap()
            .contains("fail_test is recorded")
    );

    // A refusal is still one JSON error on stdout and exits 2.
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let refused = Err(PlanError::refused("no"));
    assert_eq!(finish(refused, true, &mut out, &mut err), 2);
    assert!(String::from_utf8(out).unwrap().contains("\"error\""));

    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(finish(Ok(()), true, &mut out, &mut err), 0);
    assert!(out.is_empty() && err.is_empty());
}

#[test]
#[trace("FR-076-AC-17")]
fn a_ticket_the_tracker_had_already_closed_is_recorded_as_already_closed() {
    let sources = Sources::at("aaa");
    // The cached read still shows the ticket open; the tracker, read fresh, has it completed.
    sources.already_closed.borrow_mut().push("EX-1".to_owned());
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(1);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "reviewed", true);
    sources.say("EX-1", "closed", false);
    let events = desk.done("controller", |e| e.controller());
    let reasons = events
        .iter()
        .filter_map(|e| e.reason.as_deref())
        .collect::<Vec<_>>();
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("EX-1 was already closed in the tracker")),
        "{reasons:?}"
    );
    assert!(
        !reasons
            .iter()
            .any(|r| r.contains("closed EX-1 in the tracker")),
        "{reasons:?}"
    );
    // The change still moves on: the ticket is closed, whoever closed it.
    assert_eq!(desk.state("EX-1"), "Done");
}

#[test]
#[trace("FR-076-AC-17")]
fn an_already_closed_ticket_is_recorded_once_even_when_the_facts_still_read_it_open() {
    let sources = Sources::at("aaa");
    // The pull request also names an open second ticket, so the facts keep reading `closed`
    // false, while the tracker, read fresh, has this ticket completed.
    sources.already_closed.borrow_mut().push("EX-1".to_owned());
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(1);
    desk.moves("EX-1", &["clear"]);
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "reviewed", false);
    sources.say("EX-1", "closed", false);
    let lines = |desk: &Desk| {
        desk.plan
            .history
            .iter()
            .filter(|e| {
                e.reason
                    .as_deref()
                    .is_some_and(|r| r.contains("EX-1 was already closed in the tracker"))
            })
            .count()
    };
    desk.done("controller", |e| e.controller());
    assert_eq!(lines(&desk), 1);
    let asked = sources.closed.borrow().len();
    for _ in 0..2 {
        desk.done("controller", |e| e.controller());
    }
    assert_eq!(lines(&desk), 1, "said once");
    assert_eq!(sources.closed.borrow().len(), asked, "not asked again");
}

#[test]
#[trace("FR-076-AC-23")]
fn the_note_of_a_merge_outside_the_plan_says_the_ticket_is_closed_when_the_tracker_has_it_closed() {
    let sources = Sources::at("aaa");
    sources.already_closed.borrow_mut().push("EX-1".to_owned());
    let mut desk = Desk::new(rules_over(&sources));
    desk.add(1);
    // Never walked through the plan; its facts read the ticket open (another ticket of its pull
    // request is open) but the tracker has it closed.
    sources.say("EX-1", "checked", true);
    sources.say("EX-1", "closed", false);
    let events = desk.done("controller", |e| e.controller());
    let note = events
        .iter()
        .filter_map(|e| e.reason.as_deref())
        .find(|r| r.contains("merged while the change is"))
        .expect("the merge is noted");
    assert!(note.contains("its ticket is already closed"), "{note}");
}

fn radius(files: &[&str]) -> Radius {
    Radius {
        files: files.iter().map(|file| (*file).to_owned()).collect(),
        ..Radius::default()
    }
}

fn wide(reason: &str) -> Radius {
    Radius {
        risk: Some(Risk {
            level: "wide".to_owned(),
            reason: reason.to_owned(),
        }),
        ..Radius::default()
    }
}

#[test]
#[trace("FR-081-AC-8")]
fn a_batch_gives_its_members_without_a_level_the_level_and_keeps_the_others() {
    let mut desk = Desk::with_jobs(3);
    desk.done("radius set", |e| {
        e.radius_set("EX-2", wide("it changes a stored format"))
    });
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=3), None)
    });
    let level = |desk: &Desk, number: usize| {
        desk.plan
            .change(&format!("EX-{number}"))
            .and_then(|change| change.radius.as_ref())
            .and_then(|radius| radius.risk.clone())
    };
    let routine = Risk {
        level: "routine".to_owned(),
        reason: "one repository".to_owned(),
    };
    let events = desk.done("batch risk", |e| e.batch_risk("B1", &routine));
    // One radius set event for each member that had none; EX-2 kept its level.
    let mut items: Vec<&str> = events.iter().map(|event| event.item.as_str()).collect();
    items.sort_unstable();
    assert_eq!(items, ["EX-1", "EX-3"]);
    assert_eq!(level(&desk, 1), Some(routine.clone()));
    assert_eq!(level(&desk, 3), Some(routine));
    assert_eq!(level(&desk, 2).unwrap().level, "wide");

    let error = desk.refused(|e| {
        e.batch_risk(
            "B1",
            &Risk {
                level: "enormous".to_owned(),
                reason: "x".to_owned(),
            },
        )
    });
    assert!(error.message.contains("is not a risk level"), "{error}");
    let routine = Risk {
        level: "routine".to_owned(),
        reason: "x".to_owned(),
    };
    let error = desk.refused(|e| e.batch_risk("B9", &routine));
    assert!(error.message.contains("no batch B9"), "{error}");
}

#[test]
#[trace("FR-081-AC-8")]
fn batch_create_takes_a_risk_only_with_its_reason_and_records_it_on_the_members() {
    for refused in [
        "batch create B1 EX-1 --risk routine",
        "batch create B1 EX-1 --reason x",
    ] {
        let words = std::iter::once("plan").chain(refused.split_whitespace());
        assert!(Cli::try_parse_from(words).is_err(), "{refused}");
    }
    let mut desk = Desk::with_jobs(2);
    desk.line("batch create B1 EX-1 EX-2 --risk routine --reason one-repository")
        .unwrap();
    for ticket in ["EX-1", "EX-2"] {
        let risk = desk
            .plan
            .change(ticket)
            .and_then(|change| change.radius.as_ref())
            .and_then(|radius| radius.risk.clone())
            .unwrap();
        assert_eq!(risk.level, "routine");
        assert_eq!(risk.reason, "one-repository");
    }
}

#[test]
#[trace("FR-081-AC-2")]
fn radius_set_records_the_parts_named_and_keeps_the_earlier_radius_in_the_history() {
    let mut desk = Desk::with_jobs(2);
    let first = Radius {
        depends_on: tickets([2]),
        repositories: vec![REPO.to_owned()],
        files: vec!["src/a.rs".to_owned()],
        risk: Some(Risk {
            level: "routine".to_owned(),
            reason: "one repository".to_owned(),
        }),
        expected_builds: Some(2),
        ..Radius::default()
    };
    let events = desk.done("radius set", |e| e.radius_set("EX-1", first.clone()));
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].item, "EX-1");
    assert_eq!(events[0].from, None);
    let to: Radius = serde_json::from_str(events[0].to.as_deref().unwrap()).unwrap();
    assert_eq!(to, first);

    // A later set replaces what it names and keeps the rest; the event holds both.
    let events = desk.done("radius set", |e| {
        e.radius_set("EX-1", wide("it changes a stored format"))
    });
    let from: Radius = serde_json::from_str(events[0].from.as_deref().unwrap()).unwrap();
    let to: Radius = serde_json::from_str(events[0].to.as_deref().unwrap()).unwrap();
    assert_eq!(from, first);
    assert_eq!(to.files, first.files);
    assert_eq!(to.depends_on, first.depends_on);
    assert_eq!(to.risk.as_ref().unwrap().level, "wide");
    assert_eq!(desk.plan.change("EX-1").unwrap().radius.as_ref(), Some(&to));

    let enormous = Radius {
        risk: Some(Risk {
            level: "enormous".to_owned(),
            reason: "x".to_owned(),
        }),
        ..Radius::default()
    };
    for (given, expected) in [
        (
            enormous,
            "is not a risk level the change pack declares; it declares routine, wide",
        ),
        (Radius::default(), "name a part"),
        (
            Radius {
                depends_on: tickets([1]),
                ..Radius::default()
            },
            "EX-1 would depend on itself: EX-1 -> EX-1",
        ),
        (
            Radius {
                repositories: vec!["no-owner".to_owned()],
                ..Radius::default()
            },
            "owner/name",
        ),
        (radius(&["a", "a"]), "named twice"),
        (radius(&["src/a.rs"]), "already that"),
    ] {
        let error = desk.refused(|e| e.radius_set("EX-1", given));
        assert_eq!(error.code, PlanCode::Refused, "{error}");
        assert!(error.message.contains(expected), "{expected}: {error}");
    }
    let error = desk.refused(|e| e.radius_set("EX-9", radius(&["x"])));
    assert_eq!(error.code, PlanCode::UnknownItem);
    let error = desk.refused(|e| e.radius_set("EX-1", wide("")));
    assert!(error.message.contains("--reason"), "{error}");
}

#[test]
#[trace("FR-081-AC-2", "FR-081-AC-7")]
fn a_change_pack_without_a_risk_record_takes_no_risk_level() {
    let root = tempfile::tempdir().unwrap();
    for kind in ["change", "batch", "landing"] {
        let to = root.path().join(kind);
        std::fs::create_dir(&to).unwrap();
        for entry in std::fs::read_dir(packs().join(kind)).unwrap() {
            let path = entry.unwrap().path();
            std::fs::copy(&path, to.join(path.file_name().unwrap())).unwrap();
        }
    }
    let pack = root.path().join("change/pack.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&pack).unwrap()).unwrap();
    json.as_object_mut().unwrap().remove("risk_file");
    std::fs::write(&pack, json.to_string()).unwrap();
    let rules = Rules::load(&dirs(root.path()), Box::new(Always(Verdict::Holds))).unwrap();
    let mut desk = Desk::new(rules);
    desk.add(1);
    let error = desk.refused(|e| e.radius_set("EX-1", wide("x")));
    assert!(error.message.contains("names no risk record"), "{error}");
    let error = desk.line("radius set EX-1 --size files=2").unwrap_err();
    assert!(
        error
            .message
            .contains("names no risk record, so no size input can be named"),
        "{error}"
    );
    // The rest of a radius needs no risk record.
    desk.done("radius set", |e| e.radius_set("EX-1", radius(&["a"])));
}

#[test]
#[trace("FR-081-AC-2", "FR-081-AC-7")]
fn a_document_without_radius_or_other_repositories_writes_back_unchanged() {
    let text = concat!(
        r#"{"changes":[{"ticket":"EX-1","repository":"example-org/parcels","#,
        r#""status":{"lifecycle":"EXAMPLE-JOB","state":"Listed","since_ms":1}}],"#,
        r#""batches":[{"name":"B1","repository":"example-org/parcels","members":["EX-1"],"#,
        r#""status":{"lifecycle":"EXAMPLE-CRATE","state":"Named","since_ms":2,"lane":"host-a:demo:one"}}],"#,
        r#""landing_groups":[{"name":"L1","repository":"example-org/parcels","#,
        r#""members":[{"batch":"B1","joined_ms":3}],"#,
        r#""status":{"lifecycle":"EXAMPLE-DOCK","state":"Loading","since_ms":3}}],"#,
        r#""history":[{"at_ms":1,"by":"tester","command":"add","item":"EX-1","to":"Listed"}]}"#
    );
    let plan: Plan = serde_json::from_str(text).unwrap();
    let written = serde_json::to_value(&plan).unwrap();
    assert_eq!(
        written["history"],
        serde_json::from_str::<serde_json::Value>(text).unwrap()["history"]
    );
    assert_eq!(
        written["changes"],
        serde_json::from_str::<serde_json::Value>(text).unwrap()["changes"]
    );

    // A plan the commands build without a radius writes neither field either.
    let mut desk = batched();
    desk.done("batch split", |e| e.batch_split("B1", "B2", &tickets([4])));
    let written = serde_json::to_string(&desk.plan).unwrap();
    assert!(!written.contains("radius"), "{written}");
    assert!(!written.contains("other_repositories"), "{written}");
    // A radius with no size, complexity, consequence, estimate or actuals writes none of them.
    desk.done("radius set", |e| e.radius_set("EX-5", radius(&["a"])));
    let written = serde_json::to_string(&desk.plan.change("EX-5").unwrap().radius).unwrap();
    assert_eq!(written, r#"{"files":["a"]}"#);
}

#[test]
#[trace("FR-081-AC-3")]
fn show_prints_the_radius_and_flags_a_change_without_one() {
    let mut store = store();
    write_plan(&mut store, &rules(), &with_events("add", None), |e| {
        e.add(&tickets([1, 2]), REPO)?;
        e.radius_set(
            "EX-1",
            Radius {
                depends_on: tickets([2]),
                files: vec!["src/a.rs".to_owned()],
                expected_builds: Some(6),
                ..wide("a stored format")
            },
        )
    })
    .unwrap();
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let all = show_with_events(&program, None, &plan_log(&mut store)).unwrap();
    let text = render::show(&all);
    for line in [
        "radius: depends on EX-2; repositories none; files src/a.rs; risk wide (a stored \
         format); expected builds 6",
        "  EX-2 example-org/parcels: Listed since",
        "radius: not recorded; needs blast radius before coding",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
    let json = serde_json::to_value(&all).unwrap();
    assert_eq!(
        json["radius_not_recorded"],
        serde_json::json!([{
            "ticket": "EX-2",
            "radius": "not recorded; needs blast radius before coding"
        }])
    );
    assert_eq!(
        json["plan"]["changes"][0]["radius"]["risk"]["level"],
        "wide"
    );
    assert_eq!(json["plan"]["changes"][0]["radius"]["expected_builds"], 6);

    let report = super::cli::radius_with_events(&program, "ex-1", &plan_log(&mut store)).unwrap();
    assert_eq!(report.history.len(), 1);
    assert_eq!(report.history[0].from, None);
    assert_eq!(report.history[0].to.as_ref(), report.radius.as_ref());
    assert_eq!(report.note, None);
    let unplanned = super::cli::radius(&program, "EX-2").unwrap();
    assert_eq!(
        unplanned.note,
        Some("not recorded; needs blast radius before coding")
    );
    assert!(render::radius(&unplanned).contains("needs blast radius"));
    assert_eq!(
        super::cli::radius(&program, "EX-9").unwrap_err().code,
        PlanCode::UnknownItem
    );
}

#[test]
#[trace("FR-081-AC-4")]
fn next_withholds_open_dependencies_and_offers_batches_that_share_a_file_one_at_a_time() {
    let mut desk = Desk::with_jobs(5);
    for (ticket, files) in [
        ("EX-1", &["src/a.rs", "src/b.rs"][..]),
        ("EX-2", &["src/b.rs"][..]),
        ("EX-3", &["src/c.rs"][..]),
    ] {
        desk.done("radius set", |e| e.radius_set(ticket, radius(files)));
    }
    for (name, ticket) in [("B1", 1), ("B2", 2), ("B3", 3)] {
        desk.done("batch create", |e| {
            e.batch_create(name, &tickets([ticket]), None)
        });
    }
    // B1 and B2 share src/b.rs: one at a time. B3 shares nothing: side by side.
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let offered = next
        .queue
        .iter()
        .map(|t| t.item.as_str())
        .collect::<Vec<_>>();
    assert_eq!(offered, ["B1", "B3"]);
    assert_eq!(
        next.withheld,
        [queue::Withheld {
            item: "B2".to_owned(),
            why: queue::Withhold::SharedFiles {
                with: "B1".to_owned(),
                files: vec!["src/b.rs".to_owned()],
            },
        }]
    );
    // Once B1 is in progress at another lane, B2 still waits; when B1 ends, B2 is offered.
    desk.done("assign", |e| e.assign("B1", Some(OTHER_LANE)));
    assert_eq!(desk.queue(LANE), ["B3"]);
    desk.moves("B1", &["empty"]);
    assert_eq!(desk.queue(LANE), ["B2", "B3"]);

    // The same file in another repository is not shared.
    desk.done("add", |e| e.add(&tickets([6]), "example-org/other"));
    desk.done("radius set", |e| {
        e.radius_set("EX-6", radius(&["src/b.rs"]))
    });
    desk.done("batch create", |e| {
        e.batch_create("B6", &tickets([6]), None)
    });
    assert_eq!(desk.queue(LANE), ["B2", "B3", "B6"]);

    // A dependency the plan holds and that is not final withholds; one outside the plan does not.
    desk.done("radius set", |e| {
        e.radius_set(
            "EX-3",
            Radius {
                depends_on: vec!["EX-4".to_owned(), "EX-77".to_owned()],
                ..Radius::default()
            },
        )
    });
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    assert!(next.withheld.contains(&queue::Withheld {
        item: "B3".to_owned(),
        why: queue::Withhold::OpenDependency {
            ticket: "EX-4".to_owned(),
            state: "Listed".to_owned(),
        },
    }));
    let text = render::next(&super::cli::NextReport {
        format: "plan-next/1",
        program: PROGRAM.to_owned(),
        revision: 1,
        lane: LANE.to_owned(),
        next,
    });
    assert!(
        text.contains("withheld B3: it depends on EX-4, which is Listed"),
        "{text}"
    );
    desk.moves("EX-4", &["drop"]);
    assert_eq!(desk.queue(LANE), ["B2", "B3", "B6"]);
}

#[test]
#[trace("FR-081-AC-5")]
fn a_batch_spans_repositories_and_does_not_join_a_landing_group() {
    let mut desk = sealed(rules());
    desk.done("add", |e| e.add(&tickets([5]), REPO));
    desk.done("add", |e| e.add(&tickets([7, 8]), "example-org/other"));
    desk.done("batch create", |e| e.batch_create("X", &tickets([7]), None));
    desk.done("batch create", |e| {
        e.batch_create("Mixed", &tickets([5]), None)
    });
    desk.done("batch add", |e| e.batch_add("Mixed", &tickets([8])));
    let mixed = desk.plan.batch("Mixed").unwrap();
    assert_eq!(mixed.repository, REPO);
    assert_eq!(mixed.other_repositories, ["example-org/other"]);
    desk.done("batch merge", |e| e.batch_merge("Mixed", "X"));
    assert_eq!(members(&desk, "Mixed"), tickets([5, 8, 7]));
    desk.done("batch remove", |e| {
        e.batch_remove("Mixed", &tickets([7, 8]))
    });
    assert!(
        desk.plan
            .batch("Mixed")
            .unwrap()
            .other_repositories
            .is_empty()
    );
    desk.done("batch add", |e| e.batch_add("Mixed", &tickets([7])));
    desk.moves("Mixed", &["pack", "weigh", "seal"]);
    let error = desk.refused(|e| e.landing_add("L1", "Mixed"));
    assert!(
        error
            .message
            .contains("also has changes in example-org/other"),
        "{error}"
    );
    assert!(error.message.contains("one repository"), "{error}");
}

#[test]
#[trace("FR-081-AC-2")]
fn radius_set_refuses_a_chain_of_dependencies_back_to_the_ticket() {
    let mut desk = Desk::with_jobs(3);
    let on = |ticket: usize| Radius {
        depends_on: tickets([ticket]),
        ..Radius::default()
    };
    desk.done("radius set", |e| e.radius_set("EX-1", on(2)));
    desk.done("radius set", |e| e.radius_set("EX-2", on(3)));
    let error = desk.refused(|e| e.radius_set("EX-3", on(1)));
    assert!(
        error
            .message
            .contains("EX-3 would depend on itself: EX-3 -> EX-1 -> EX-2 -> EX-3"),
        "{error}"
    );
    // A dependency outside the chain is fine.
    desk.done("radius set", |e| e.radius_set("EX-3", radius(&["x"])));
}

#[test]
#[trace("FR-081-AC-2")]
fn radius_set_runs_from_the_command_line_and_clears_a_list() {
    let mut desk = Desk::with_jobs(2);
    let events = desk
        .line(
            "radius set ex-1 --depends-on ex-2 --repo example-org/parcels --repo example-org/other \
             --file src/a.rs --file src/b.rs --risk wide --reason format --builds 4",
        )
        .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].command, "radius set");
    let recorded = desk.plan.change("EX-1").unwrap().radius.clone().unwrap();
    assert_eq!(
        recorded,
        Radius {
            depends_on: tickets([2]),
            repositories: vec![REPO.to_owned(), "example-org/other".to_owned()],
            files: vec!["src/a.rs".to_owned(), "src/b.rs".to_owned()],
            risk: Some(Risk {
                level: "wide".to_owned(),
                reason: "format".to_owned(),
            }),
            expected_builds: Some(4),
            ..Radius::default()
        }
    );

    desk.line("radius set EX-1 --clear-depends-on --clear-files")
        .unwrap();
    let cleared = desk.plan.change("EX-1").unwrap().radius.clone().unwrap();
    assert!(cleared.depends_on.is_empty() && cleared.files.is_empty());
    assert_eq!(cleared.repositories, recorded.repositories);
    assert_eq!(cleared.risk, recorded.risk);
    desk.line("radius set EX-1 --clear-repo").unwrap();
    assert!(
        desk.plan
            .change("EX-1")
            .unwrap()
            .radius
            .as_ref()
            .unwrap()
            .repositories
            .is_empty()
    );
    let error = desk.line("radius set EX-1 --clear-repo").unwrap_err();
    assert!(error.message.contains("already that"), "{error}");
    let error = desk.line("radius set EX-1").unwrap_err();
    assert!(error.message.contains("name a part"), "{error}");

    // The command line refuses a risk without a reason, a reason without a risk, and a list
    // given and cleared at once.
    for refused in [
        "radius set EX-1 --risk wide",
        "radius set EX-1 --reason format",
        "radius set EX-1 --file a --clear-files",
        "radius set EX-1 --depends-on EX-2 --clear-depends-on",
        "radius set EX-1 --repo a/b --clear-repo",
        "radius show",
    ] {
        let words = std::iter::once("plan").chain(refused.split_whitespace());
        assert!(Cli::try_parse_from(words).is_err(), "{refused}");
    }

    // `radius show` changes nothing and reads the ticket as the plan spells it.
    let before = desk.plan.clone();
    let words = ["plan", "radius", "show", "ex-1"];
    let command = Cli::try_parse_from(words).unwrap().command;
    assert_eq!(command.action.name(), "radius show");
    assert!(desk.line("radius show ex-1").unwrap().is_empty());
    assert_eq!(desk.plan, before);
    let mut scope = ProgramScope::new(PROGRAM);
    scope.plan = desk.plan.clone();
    let program = program_registry::ProgramDefinition::new(3, scope);
    let super::cli::Action::Radius {
        action: super::cli::RadiusAction::Show { ticket },
    } = &command.action
    else {
        panic!("radius show parses as the show action");
    };
    let report = super::cli::radius(&program, ticket).unwrap();
    assert_eq!(report.ticket, "EX-1");
    assert_eq!(report.history.len(), 3);
    assert_eq!(report.history[0].to.as_ref(), Some(&recorded));
}

#[test]
#[trace("FR-081-AC-5")]
fn a_batch_takes_the_repository_of_its_first_remaining_member() {
    let mut desk = sealed(rules());
    desk.done("add", |e| e.add(&tickets([5]), REPO));
    desk.done("add", |e| e.add(&tickets([8]), "example-org/other"));
    desk.done("batch create", |e| {
        e.batch_create("Mixed", &tickets([5]), None)
    });
    desk.done("batch add", |e| e.batch_add("Mixed", &tickets([8])));
    desk.done("batch remove", |e| e.batch_remove("Mixed", &tickets([5])));
    let mixed = desk.plan.batch("Mixed").unwrap();
    assert_eq!(mixed.repository, "example-org/other");
    assert!(mixed.other_repositories.is_empty());
    desk.moves("Mixed", &["pack", "weigh", "seal"]);
    desk.done("landing create", |e| {
        e.landing_create("L2", "example-org/other", None)
    });
    desk.done("landing add", |e| e.landing_add("L2", "Mixed"));
    assert_eq!(desk.state("Mixed"), "Loaded");
}

#[test]
#[trace("FR-086-AC-7")]
fn radius_set_records_the_files_a_change_changed_and_replaces_the_list() {
    let mut desk = Desk::with_jobs(1);
    desk.line("radius set EX-1 --actual-file src/a.rs --actual-file src/b.rs")
        .unwrap();
    let files = |desk: &Desk| {
        desk.plan
            .change("EX-1")
            .unwrap()
            .radius
            .clone()
            .unwrap()
            .actuals
            .unwrap()
            .files
    };
    assert_eq!(files(&desk), ["src/a.rs", "src/b.rs"]);
    desk.line("radius set EX-1 --actual-file src/c.rs").unwrap();
    assert_eq!(files(&desk), ["src/c.rs"]);
}

#[test]
#[trace("FR-081-AC-7")]
fn radius_set_records_size_complexity_consequence_estimate_and_actuals_by_declared_names() {
    let mut desk = Desk::with_jobs(1);
    desk.line(
        "radius set EX-1 --size files=3 --size diff_lines=120 --complexity migration=true \
         --consequence parsers --file src/a.rs",
    )
    .unwrap();
    let radius = desk.plan.change("EX-1").unwrap().radius.clone().unwrap();
    assert_eq!(
        radius.size,
        BTreeMap::from([("diff_lines".to_owned(), 120), ("files".to_owned(), 3)])
    );
    assert_eq!(
        radius.complexity,
        BTreeMap::from([("migration".to_owned(), true)])
    );
    assert_eq!(radius.consequence.as_deref(), Some("parsers"));
    assert_eq!(radius.estimate, None);

    // Without an estimate there is no basis, and it says so.
    let mut scope = ProgramScope::new(PROGRAM);
    scope.plan = desk.plan.clone();
    let program = program_registry::ProgramDefinition::new(2, scope);
    let report = super::cli::radius(&program, "EX-1").unwrap();
    assert_eq!(report.estimate_note, Some("no basis"));
    assert_eq!(
        serde_json::to_value(&report).unwrap()["estimate_note"],
        "no basis"
    );
    let text = render::radius(&report);
    assert!(text.contains("; estimate no basis"), "{text}");

    // Named parts only: one size input changes, the other stays; the event keeps both radii.
    let events = desk
        .line(
            "radius set EX-1 --size files=4 --complexity concurrency=false --estimate-time \
             600,1800 --estimate-tokens 1000,5000",
        )
        .unwrap();
    let from: Radius = serde_json::from_str(events[0].from.as_deref().unwrap()).unwrap();
    assert_eq!(from, radius);
    let after = desk.plan.change("EX-1").unwrap().radius.clone().unwrap();
    assert_eq!(after.size["files"], 4);
    assert_eq!(after.size["diff_lines"], 120);
    assert_eq!(after.complexity.len(), 2);
    assert_eq!(
        after.estimate,
        Some(super::document::Estimate {
            time_likely_s: Some(600),
            time_high_s: Some(1800),
            tokens_likely: Some(1000),
            tokens_high: Some(5000),
        })
    );
    desk.line("radius set EX-1 --actual-time 900 --actual-tokens 2000")
        .unwrap();
    let actuals = desk
        .plan
        .change("EX-1")
        .unwrap()
        .radius
        .clone()
        .unwrap()
        .actuals
        .unwrap();
    assert_eq!((actuals.time_s, actuals.tokens), (Some(900), Some(2000)));
    desk.line("radius set EX-1 --clear-estimate").unwrap();
    assert_eq!(
        desk.plan
            .change("EX-1")
            .unwrap()
            .radius
            .as_ref()
            .unwrap()
            .estimate,
        None
    );

    // A name the risk record does not declare is refused, naming the declared ones.
    let error = desk.line("radius set EX-1 --size modules=2").unwrap_err();
    assert!(
        error.message.contains(
            "modules is not a size input the change pack's risk record declares; it declares \
             files, diff_lines"
        ),
        "{error}"
    );
    let error = desk
        .line("radius set EX-1 --complexity unknown=true")
        .unwrap_err();
    assert!(
        error.message.contains("declares migration, concurrency"),
        "{error}"
    );
    let error = desk
        .line("radius set EX-1 --estimate-time 900,600")
        .unwrap_err();
    assert!(error.message.contains("likely amount is above"), "{error}");
    for refused in [
        "radius set EX-1 --size files",
        "radius set EX-1 --size files=many",
        "radius set EX-1 --complexity migration=maybe",
        "radius set EX-1 --estimate-time 600",
        "radius set EX-1 --estimate-tokens 1,x",
        "radius set EX-1 --clear-estimate --estimate-time 1,2",
    ] {
        let words = std::iter::once("plan").chain(refused.split_whitespace());
        assert!(Cli::try_parse_from(words).is_err(), "{refused}");
    }
}

#[test]
#[trace("FR-081-AC-2", "FR-081-AC-3")]
fn a_radius_emptied_of_every_part_is_not_recorded_again() {
    let mut desk = Desk::with_jobs(1);
    desk.line("radius set EX-1 --file a").unwrap();
    let events = desk.line("radius set EX-1 --clear-files").unwrap();
    assert_eq!(desk.plan.change("EX-1").unwrap().radius, None);
    assert!(events[0].from.is_some());
    assert_eq!(events[0].to, None);
    let mut scope = ProgramScope::new(PROGRAM);
    scope.plan = desk.plan.clone();
    let program = program_registry::ProgramDefinition::new(2, scope);
    let shown = show(&program, None).unwrap();
    assert_eq!(
        shown.radius_not_recorded,
        [super::cli::Unrecorded {
            ticket: "EX-1".to_owned(),
            radius: "not recorded; needs blast radius before coding",
        }]
    );
    let report = super::cli::radius(&program, "EX-1").unwrap();
    assert_eq!(report.history.len(), 2);
    assert_eq!(report.history[1].to, None);
}

#[test]
#[trace("FR-081-AC-7")]
fn a_size_or_complexity_name_given_twice_is_refused() {
    let mut desk = Desk::with_jobs(1);
    let error = desk
        .line("radius set EX-1 --size files=1 --size files=2")
        .unwrap_err();
    assert_eq!(error.code, PlanCode::Refused);
    assert!(
        error.message.contains("--size files is named twice"),
        "{error}"
    );
    let error = desk
        .line("radius set EX-1 --complexity migration=true --complexity migration=false")
        .unwrap_err();
    assert!(
        error
            .message
            .contains("--complexity migration is named twice"),
        "{error}"
    );
    assert_eq!(desk.plan.change("EX-1").unwrap().radius, None);
}

fn assign_rules(sources: &Sources) -> Rules {
    let root = packs();
    let dirs = PackDirs {
        change_pack: Some(root.join("change-assign")),
        batch_pack: Some(root.join("batch-settle")),
        landing_pack: Some(root.join("landing")),
        fsl: "fsl".into(),
    };
    Rules::load(&dirs, Box::new(Always(Verdict::Holds)))
        .unwrap()
        .with_observations(Box::new(sources.clone()))
}

fn assign_desk(count: usize) -> (Desk, Sources) {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(assign_rules(&sources));
    desk.add(count);
    (desk, sources)
}

#[test]
#[trace("FR-075-AC-23")]
fn giving_an_item_to_a_lane_makes_the_moves_the_pack_marks_one_after_another() {
    let (mut desk, _) = assign_desk(2);
    // Assignment approves nothing: a change that is not cleared is recorded, stays where it is
    // and takes no lane.
    desk.done("fleet assign", |e| e.assign_on("EX-2", LANE));
    assert_eq!(desk.state("EX-2"), "Listed");
    assert_eq!(desk.plan.status("EX-2").unwrap().lane, None);
    // Once cleared, `assign` and `begin` are marked; the lifecycle allows them in that order only.
    desk.moves("EX-1", &["clear"]);
    desk.done("fleet assign", |e| e.assign_on("EX-1", LANE));
    assert_eq!(desk.state("EX-1"), "Making");
    assert_eq!(
        desk.plan.status("EX-1").unwrap().lane.as_deref(),
        Some(LANE)
    );
    let made = desk
        .plan
        .history
        .iter()
        .filter(|e| e.item == "EX-1" && e.operation.is_some())
        .map(|e| e.operation.as_deref().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(made, ["clear", "assign", "begin"]);
    let marked = desk
        .plan
        .history
        .iter()
        .filter(|e| e.item == "EX-1" && e.command == "fleet assign" && e.operation.is_some())
        .count();
    assert_eq!(marked, 2);
    // Giving it to the same lane again moves and records nothing.
    assert!(
        desk.done("fleet assign", |e| e.assign_on("EX-1", LANE))
            .is_empty()
    );
    // A batch whose lifecycle declares no assign takes the lane and the marked move.
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(2..=2), None)
    });
    desk.done("fleet assign", |e| e.assign_on("B1", LANE));
    assert_eq!(desk.state("B1"), "Packing");
    assert_eq!(desk.plan.status("B1").unwrap().lane.as_deref(), Some(LANE));
}

#[test]
#[trace("FR-076-AC-24", "FR-076-AC-25")]
fn a_batch_advances_from_its_members_events_and_a_caught_up_batch_is_marked() {
    let (mut desk, sources) = assign_desk(2);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    for ticket in ["EX-1", "EX-2"] {
        sources.say(ticket, "has_pull_request", true);
        sources.say(ticket, "merged", false);
    }
    // Only the move the members' facts make due is made, and a single move is not marked.
    let events = desk.done("controller", |e| e.controller());
    let batch = events.iter().filter(|e| e.item == "B1").collect::<Vec<_>>();
    assert_eq!(batch.len(), 1, "{events:?}");
    assert_eq!(batch[0].operation.as_deref(), Some("pack"));
    assert!(!batch[0].reached_before_recording);
    assert_eq!(desk.state("B1"), "Packing");

    // One member merged is not the whole batch: nothing more is due.
    sources.say("EX-1", "merged", true);
    assert!(
        desk.done("controller", |e| e.controller())
            .iter()
            .all(|e| e.item != "B1")
    );

    // Every member merged: the batch is carried to its end by the move the pack declares for it,
    // and it is marked as reached before recording, as the change moves are.
    sources.say("EX-2", "merged", true);
    let events = desk.done("controller", |e| e.controller());
    let moved = events
        .iter()
        .filter(|e| e.item == "B1" && e.operation.is_some())
        .collect::<Vec<_>>();
    assert_eq!(moved.len(), 1, "{events:?}");
    assert_eq!(moved[0].operation.as_deref(), Some("observe_ship"));
    assert!(moved[0].reached_before_recording);
    assert!(desk.plan.status("B1").unwrap().ended);
    let changes = events
        .iter()
        .filter(|e| e.item.starts_with("EX-") && e.operation.is_some())
        .collect::<Vec<_>>();
    assert_eq!(changes.len(), 1);
    assert!(changes.iter().all(|e| e.reached_before_recording));
}

#[test]
#[trace("FR-076-AC-25")]
fn several_moves_in_one_run_are_all_marked_as_reached_before_recording() {
    let (mut desk, sources) = assign_desk(2);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    for ticket in ["EX-1", "EX-2"] {
        sources.say(ticket, "has_pull_request", true);
        sources.say(ticket, "merged", true);
    }
    let events = desk.done("controller", |e| e.controller());
    let moved = events
        .iter()
        .filter(|e| e.item == "B1" && e.operation.is_some())
        .collect::<Vec<_>>();
    assert_eq!(moved.len(), 2, "{events:?}");
    assert!(moved.iter().all(|e| e.reached_before_recording));
    assert_eq!(desk.state("B1"), "Shipped");
}

#[test]
#[trace("FR-076-AC-26")]
fn reconcile_makes_one_declared_move_marks_it_and_records_a_source_once() {
    let (mut desk, _) = assign_desk(1);
    let events = desk.done("reconcile", |e| {
        e.reconcile(
            "EX-1",
            "observe_done",
            Some("pr:o/r#1"),
            "its pull request merged",
        )
    });
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].to.as_deref(), Some("Done"));
    assert!(events[0].reached_before_recording);
    assert_eq!(events[0].source.as_deref(), Some("pr:o/r#1"));
    assert_eq!(events[0].reason.as_deref(), Some("its pull request merged"));
    assert_eq!(desk.state("EX-1"), "Done");

    // The same source again records nothing, also on an item that has since ended.
    let again = desk.done("reconcile", |e| {
        e.reconcile("EX-1", "observe_done", Some("pr:o/r#1"), "seen again")
    });
    assert!(again.is_empty());

    // No intermediate move is made: an outcome whose move is not declared from the state is
    // refused and changes nothing.
    desk.done("add", |e| e.add(&tickets(2..=2), REPO));
    let error = desk.refused(|e| e.reconcile("EX-2", "finish", None, "x"));
    assert_eq!(error.code, PlanCode::UndeclaredMove);
}

#[test]
#[trace("FR-076-AC-26", "FR-076-AC-28")]
fn reconcile_many_checks_all_entries_before_committing_and_keeps_each_receipt() {
    let (mut desk, _) = assign_desk(2);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("reconciles.json");
    let entries = serde_json::json!([
        {"item":"EX-1", "operation":"observe_done", "evidence":"merged 1", "source":"pr:1"},
        {"item":"EX-2", "operation":"observe_done", "evidence":"merged 2", "source":"pr:2"}
    ]);
    std::fs::write(&file, serde_json::to_vec(&entries).unwrap()).unwrap();
    let before = desk.plan.clone();
    let invalid = serde_json::json!([
        {"item":"EX-1", "operation":"observe_done", "evidence":"merged 1", "source":"pr:1"},
        {"item":"EX-2", "operation":"undeclared", "evidence":"bad"}
    ]);
    std::fs::write(&file, serde_json::to_vec(&invalid).unwrap()).unwrap();
    assert!(
        desk.line(&format!("reconcile-many --file {}", file.display()))
            .is_err()
    );
    assert_eq!(desk.plan, before);

    std::fs::write(&file, serde_json::to_vec(&entries).unwrap()).unwrap();
    let events = desk
        .line(&format!("reconcile-many --file {}", file.display()))
        .unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].source.as_deref(), Some("pr:1"));
    assert_eq!(events[1].source.as_deref(), Some("pr:2"));
    assert_eq!(desk.state("EX-1"), "Done");
    assert_eq!(desk.state("EX-2"), "Done");
}

#[test]
#[trace("FR-075-AC-19")]
fn waves_are_derived_from_waits_and_dependencies_and_a_cycle_is_flagged() {
    use super::waves::waves;
    let mut desk = Desk::with_jobs(3);
    for (name, ticket) in [("B1", 1), ("B2", 2), ("B3", 3)] {
        desk.done("batch create", |e| {
            e.batch_create(name, &tickets(ticket..=ticket), None)
        });
    }
    desk.done("waits", |e| e.batch_waits_on("B2", &["B1".to_owned()]));
    desk.done("waits", |e| {
        e.batch_waits_on("B3", &["B1".to_owned(), "B2".to_owned()])
    });
    let found = waves(&desk.plan);
    let shape = found
        .waves
        .iter()
        .map(|wave| (wave.wave, wave.batches.clone(), wave.waits_on.clone()))
        .collect::<Vec<_>>();
    assert_eq!(
        shape,
        [
            (1, vec!["B1".to_owned()], Vec::<String>::new()),
            (2, vec!["B2".to_owned()], vec!["B1".to_owned()]),
            (
                3,
                vec!["B3".to_owned()],
                vec!["B1".to_owned(), "B2".to_owned()]
            ),
        ]
    );

    // Refused: unknown, itself, twice and a cycle; nothing is written.
    assert_eq!(
        desk.refused(|e| e.batch_waits_on("B1", &["B9".to_owned()]))
            .code,
        PlanCode::UnknownItem
    );
    desk.refused(|e| e.batch_waits_on("B1", &["B1".to_owned()]));
    desk.refused(|e| e.batch_waits_on("B1", &["B2".to_owned(), "B2".to_owned()]));
    let cycle = desk.refused(|e| e.batch_waits_on("B1", &["B3".to_owned()]));
    assert!(cycle.message.contains("would wait on itself"), "{cycle}");

    // A dependency of a change on a ticket of another batch is one wait of its batch; a
    // dependency the plan does not hold is listed and holds nothing.
    desk.done("radius", |e| {
        e.radius_set(
            "EX-1",
            RadiusEdit {
                depends_on: Some(vec!["EX-3".to_owned(), "EX-99".to_owned()]),
                ..RadiusEdit::default()
            },
        )
    });
    let found = waves(&desk.plan);
    assert_eq!(found.waves.len(), 0, "{found:?}");
    assert_eq!(found.cyclic, ["B1", "B2", "B3"]);
    assert_eq!(found.external, ["B1 waits on EX-99"]);

    // A batch that ended holds nothing back.
    desk.done("radius", |e| {
        e.radius_set(
            "EX-1",
            RadiusEdit {
                depends_on: Some(Vec::new()),
                ..RadiusEdit::default()
            },
        )
    });
    desk.plan.batches[0].status.ended = true;
    let found = waves(&desk.plan);
    assert_eq!(found.waves[0].batches, ["B2"]);
}

#[test]
#[trace("FR-075-AC-20", "FR-075-AC-26")]
fn builds_and_the_merge_queue_are_listed_with_their_state() {
    use super::waves::queue;
    let mut desk = sealed(rules());
    desk.done("build", |e| {
        e.batch_build("B1", "merge test", &["pkg-a".to_owned()], None)
    });
    desk.refused(|e| e.batch_build("B1", "merge test", &[], None));
    desk.done("build", |e| {
        e.batch_build("B1", "merge test", &[], Some("request=r7"))
    });
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    let read = |request: &str| {
        if request == "request=r7" {
            Ok("running".to_owned())
        } else {
            Err("unknown".to_owned())
        }
    };
    let report = queue(&desk.plan, PROGRAM, 4, &read);
    assert_eq!(report.landing.len(), 1);
    assert_eq!(report.landing[0].members[0].batch, "B1");
    assert_eq!(report.landing[0].members[0].order, 1);
    // B2 and B3 are in no group: they wait to merge.
    assert_eq!(report.waiting.len(), 2);
    assert_eq!(report.waiting[0].batch, "B2");
    let build = &report.builds[0];
    assert_eq!(
        (
            build.owner.as_str(),
            build.purpose.as_str(),
            build.state.as_deref()
        ),
        ("B1", "merge test", Some("running"))
    );
    assert_eq!(desk.plan.batch("B1").unwrap().builds[0].targets, ["pkg-a"]);
    desk.refused(|e| e.batch_verify("B1", super::document::Verification::default()));
    desk.done("verify", |e| {
        e.batch_verify(
            "B1",
            super::document::Verification {
                targets: vec!["pkg-a".to_owned()],
                review_methods: vec!["code-review".to_owned()],
                review_scope: None,
                review_rounds: Some(2),
            },
        )
    });
    let verification = desk.plan.batch("B1").unwrap().verification.clone().unwrap();
    assert_eq!(
        (verification.review_rounds, verification.targets),
        (Some(2), vec!["pkg-a".to_owned()])
    );
    // A build ix-build cannot say anything of gives the reason.
    desk.done("build", |e| {
        e.batch_build("B1", "merge test", &[], Some("request=r8"))
    });
    let report = queue(&desk.plan, PROGRAM, 4, &read);
    assert_eq!(report.builds[0].unread.as_deref(), Some("unknown"));
}

fn wanted(tickets: &[&str], repository: Option<&str>) -> super::assign::Wanted {
    super::assign::Wanted {
        tickets: tickets.iter().map(|t| (*t).to_owned()).collect(),
        lane: LANE.to_owned(),
        repository: repository.map(str::to_owned),
        ..super::assign::Wanted::default()
    }
}

#[test]
#[trace("FR-075-AC-21", "FR-075-AC-22", "FR-075-AC-24")]
fn an_assignment_is_recorded_once_undone_when_refused_and_linked_when_sent() {
    use super::assign::{dispatched, record_with, undo};
    let sources = Sources::at("aaa");
    let rules = assign_rules(&sources);
    let mut store = store();

    // A ticket outside the plan needs a repository, and nothing is written without one.
    let error = record_with(
        &mut store,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-1"], None),
        false,
    )
    .unwrap_err();
    assert_eq!(error.code, PlanCode::Refused);
    assert!(error.message.contains("--repository"), "{error}");
    assert!(stored(&mut store).1.is_empty());

    let mut ask = wanted(&["EX-1", "EX-2"], Some(REPO));
    ask.waits_on = Vec::new();
    ask.risk = None;
    let recorded = record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    let (revision, plan) = stored(&mut store);
    assert_eq!(recorded.batch, "batch-ex-1");
    assert_eq!(recorded.revision, revision);
    assert_eq!(plan.batch("batch-ex-1").unwrap().members, ["EX-1", "EX-2"]);
    assert_eq!(
        plan.status("batch-ex-1").unwrap().lane.as_deref(),
        Some(LANE)
    );
    assert_eq!(plan.status("EX-1").unwrap().state, "Listed");

    // The same assignment again adds neither tickets nor a batch.
    let again = record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    assert_eq!(again.batch, "batch-ex-1");
    let (_, plan_again) = stored(&mut store);
    assert_eq!((plan_again.changes.len(), plan_again.batches.len()), (2, 1));

    // Tickets that are in different batches are refused.
    let mut store2 = store_with_two_batches(&rules);
    let error = record_with(
        &mut store2,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-1", "EX-2"], None),
        false,
    )
    .unwrap_err();
    assert!(error.message.contains("different batches"), "{error}");

    // The link records the lane, the relay's commit time and the revision it was sent from.
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let dirs = PackDirs {
        change_pack: Some(packs().join("change-assign")),
        batch_pack: Some(packs().join("batch-settle")),
        landing_pack: Some(packs().join("landing")),
        fsl: "fsl".into(),
    };
    dispatched(
        &mut store, &program, &dirs, "tester", &recorded, LANE, 1_000,
    )
    .unwrap();
    let batch = stored(&mut store)
        .1
        .batch("batch-ex-1")
        .unwrap()
        .dispatch
        .clone()
        .unwrap();
    assert_eq!(
        (
            batch.lane.as_str(),
            batch.assignment_ms,
            batch.plan_revision
        ),
        (LANE, 1_000, recorded.revision)
    );

    // A retry of the same send keeps the first dispatch, and another lane cannot replace it.
    dispatched(
        &mut store, &program, &dirs, "tester", &recorded, LANE, 2_000,
    )
    .unwrap();
    let kept = stored(&mut store)
        .1
        .batch("batch-ex-1")
        .unwrap()
        .dispatch
        .clone()
        .unwrap();
    assert_eq!(
        (kept.assignment_ms, kept.members),
        (1_000, vec!["EX-1".to_owned(), "EX-2".to_owned()])
    );
    let other = dispatched(
        &mut store, &program, &dirs, "tester", &recorded, OTHER_LANE, 3_000,
    );
    assert!(other.unwrap_err().message.contains("baseline is kept"));

    // Refused after it was recorded: taken back when the plan is as the record left it, and left
    // when something else changed it since.
    let mut fresh = store_empty();
    let first = record_with(
        &mut fresh,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-7"], Some(REPO)),
        false,
    )
    .unwrap();
    undo(&mut fresh, "tester", &first).unwrap();
    assert!(stored(&mut fresh).1.is_empty());
    let second = record_with(
        &mut fresh,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-8"], Some(REPO)),
        false,
    )
    .unwrap();
    write_plan(&mut fresh, &rules, &write("add", None), |e| {
        e.add(&["EX-9".to_owned()], REPO)
    })
    .unwrap();
    let refused = undo(&mut fresh, "tester", &second).unwrap_err();
    assert!(refused.message.contains("left as it is"), "{refused}");
    assert!(stored(&mut fresh).1.change("EX-8").is_some());
}

fn store_empty() -> MemoryStore {
    store()
}

fn store_with_two_batches(rules: &Rules) -> MemoryStore {
    let mut store = store();
    write_plan(&mut store, rules, &write("setup", None), |e| {
        e.add(&tickets(1..=2), REPO)?;
        e.batch_create("B1", &tickets(1..=1), None)?;
        e.batch_create("B2", &tickets(2..=2), None)
    })
    .unwrap();
    store
}

#[test]
#[trace("FR-075-AC-22")]
fn recording_defaults_leave_what_the_plan_already_holds() {
    use super::assign::record_with;
    let sources = Sources::at("aaa");
    let rules = assign_rules(&sources);
    let mut store = store();
    let mut ask = wanted(&["EX-1"], Some(REPO));
    ask.waits_on = Vec::new();
    record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    write_plan(&mut store, &rules, &write("setup", None), |e| {
        e.add(&["EX-5".to_owned()], REPO)?;
        e.batch_create("other", &["EX-5".to_owned()], None)?;
        e.batch_waits_on("batch-ex-1", &["other".to_owned()])
    })
    .unwrap();
    // A later assignment names another wait: the batch keeps the one it has.
    ask.waits_on = vec!["batch-ex-1".to_owned()];
    ask.batch = Some("batch-ex-1".to_owned());
    record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    assert_eq!(
        stored(&mut store).1.batch("batch-ex-1").unwrap().waits_on,
        ["other"]
    );
}

fn assign_dirs() -> PackDirs {
    PackDirs {
        change_pack: Some(packs().join("change-assign")),
        batch_pack: Some(packs().join("batch-settle")),
        landing_pack: Some(packs().join("landing")),
        fsl: "fsl".into(),
    }
}

fn assign_rules_saying(sources: &Sources, verdict: Verdict) -> Rules {
    Rules::load(&assign_dirs(), Box::new(Always(verdict)))
        .unwrap()
        .with_observations(Box::new(sources.clone()))
}

#[test]
#[trace("FR-075-AC-21")]
fn a_recorded_assignment_carries_its_waits_dependencies_and_risk() {
    use super::assign::record_with;
    let sources = Sources::at("aaa");
    let rules = assign_rules(&sources);
    let mut store = store();
    write_plan(&mut store, &rules, &write("setup", None), |e| {
        e.add(&["EX-5".to_owned()], REPO)?;
        e.batch_create("base", &["EX-5".to_owned()], None)
    })
    .unwrap();
    let mut ask = wanted(&["EX-1", "EX-2"], Some(REPO));
    ask.waits_on = vec!["base".to_owned()];
    ask.depends_on = vec!["EX-5".to_owned()];
    ask.risk = Some(super::document::Risk {
        level: "wide".to_owned(),
        reason: "a format another tool reads".to_owned(),
    });
    let recorded = record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    assert!(
        recorded
            .notes
            .iter()
            .any(|note| note.contains("EX-1 stays Listed")),
        "{:?}",
        recorded.notes
    );
    let plan = stored(&mut store).1;
    let batch = plan.batch(&recorded.batch).unwrap();
    assert_eq!(batch.members, ["EX-1", "EX-2"]);
    assert_eq!(batch.waits_on, ["base"]);
    for ticket in ["EX-1", "EX-2"] {
        let radius = plan.change(ticket).unwrap().radius.as_ref().unwrap();
        assert_eq!(radius.depends_on, ["EX-5"]);
        assert_eq!(radius.risk.as_ref().unwrap().level, "wide");
        assert_eq!(plan.status(ticket).unwrap().lane, None);
        assert_eq!(plan.status(ticket).unwrap().state, "Listed");
    }
    assert_eq!(
        plan.status(&recorded.batch).unwrap().lane.as_deref(),
        Some(LANE)
    );
}

#[test]
#[trace("FR-075-AC-22")]
fn an_assignment_that_cannot_be_recorded_warns_or_with_require_plan_refuses() {
    use super::assign::{Observed, observe};
    assert!(matches!(
        observe(Err("no pack".to_owned()), false),
        Ok(Observed::NotRecorded(why)) if why == "no pack"
    ));
    assert_eq!(
        observe(Err("no pack".to_owned()), true).unwrap_err(),
        "no pack"
    );
    let sources = Sources::at("aaa");
    let rules = assign_rules(&sources);
    let mut store = store();
    let recorded = super::assign::record_with(
        &mut store,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-1"], Some(REPO)),
        false,
    );
    assert!(matches!(
        observe(recorded.map_err(|e| e.message), true),
        Ok(Observed::Recorded(_))
    ));
}

#[test]
#[trace("FR-075-AC-22", "FR-075-AC-24")]
fn a_refused_send_takes_the_record_back_a_committed_one_links_it_and_an_unknown_one_keeps_it() {
    use super::assign::{Sent, record_with, settle};
    let sources = Sources::at("aaa");
    let rules = assign_rules(&sources);
    let dirs = assign_dirs();
    let ask = wanted(&["EX-1"], Some(REPO));

    // Refused: the plan is as it was before the record.
    let mut store = store();
    let recorded = record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    assert!(!stored(&mut store).1.is_empty());
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    settle(
        &mut store,
        &program,
        &dirs,
        "tester",
        &recorded,
        Sent::Refused,
    )
    .unwrap();
    assert!(stored(&mut store).1.is_empty());

    // Refused after the plan was changed by someone else: left, with the reason.
    let recorded = record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    write_plan(&mut store, &rules, &write("other", None), |e| {
        e.add(&["EX-7".to_owned()], REPO)
    })
    .unwrap();
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let error = settle(
        &mut store,
        &program,
        &dirs,
        "tester",
        &recorded,
        Sent::Refused,
    )
    .unwrap_err();
    assert!(error.message.contains("changed after"), "{error}");
    assert!(stored(&mut store).1.change("EX-7").is_some());

    // Unknown outcome: the record stays and no link is made.
    let mut store = self::store();
    let recorded = record_with(&mut store, PROGRAM, &rules, "tester", &ask, false).unwrap();
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    settle(
        &mut store,
        &program,
        &dirs,
        "tester",
        &recorded,
        Sent::Unknown,
    )
    .unwrap();
    assert!(
        stored(&mut store)
            .1
            .batch(&recorded.batch)
            .unwrap()
            .dispatch
            .is_none()
    );

    // Committed: the lane, the relay time and the revision are on the batch.
    settle(
        &mut store,
        &program,
        &dirs,
        "tester",
        &recorded,
        Sent::Committed(4_000),
    )
    .unwrap();
    let dispatch = stored(&mut store)
        .1
        .batch(&recorded.batch)
        .unwrap()
        .dispatch
        .clone()
        .unwrap();
    assert_eq!(
        (
            dispatch.lane.as_str(),
            dispatch.assignment_ms,
            dispatch.plan_revision
        ),
        (LANE, 4_000, recorded.revision)
    );
}

#[test]
#[trace("FR-075-AC-23")]
fn a_guard_that_refuses_an_assignment_move_refuses_the_assignment() {
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(assign_rules_saying(&sources, Verdict::Broken));
    desk.add(1);
    desk.moves("EX-1", &["clear"]);
    let error = desk.refused(|e| e.assign_on("EX-1", LANE));
    assert!(error.message.contains("TakeOnlyCleared"), "{error}");
    assert_eq!(desk.state("EX-1"), "Cleared");
    assert_eq!(desk.plan.status("EX-1").unwrap().lane, None);
}

#[test]
#[trace("FR-076-AC-24")]
fn a_batch_whose_members_cannot_be_read_or_whose_guard_refuses_is_listed_as_not_made() {
    // The sources know nothing of the members: every due move is listed with the reason.
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(assign_rules_saying(&sources, Verdict::Holds));
    desk.add(2);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    assert!(skipped.iter().any(|s| s.item == "B1"), "{skipped:?}");
    assert_eq!(desk.state("B1"), "Named");

    // The facts say the move is due and its guard refuses it: nothing moves, and it is listed.
    let sources = Sources::at("aaa");
    let mut desk = Desk::new(assign_rules_saying(&sources, Verdict::Holds));
    desk.add(2);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    desk.rules = assign_rules_saying(&sources, Verdict::Broken);
    for ticket in ["EX-1", "EX-2"] {
        sources.say(ticket, "has_pull_request", true);
        sources.say(ticket, "merged", false);
    }
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped = std::mem::take(&mut e.skipped);
        Ok(())
    });
    let held = skipped.iter().find(|s| s.item == "B1").unwrap();
    assert_eq!(held.operation, "pack");
    assert_eq!(desk.state("B1"), "Named");
}

#[test]
#[trace("FR-076-AC-26")]
fn reconcile_refuses_the_operations_that_also_change_the_plans_data_as_move_does() {
    let (mut desk, _) = assign_desk(2);
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    // `assign` and the landing operations change data and have their own commands.
    let by_move = desk.refused(|e| e.move_item("EX-1", "assign", None));
    let by_reconcile = desk.refused(|e| e.reconcile("EX-1", "assign", Some("s-1"), "seen"));
    assert_eq!(by_reconcile.message, by_move.message);
    assert_eq!(by_reconcile.code, PlanCode::Refused);
}

#[test]
#[trace("FR-075-AC-19")]
fn merging_batches_whose_waits_would_close_a_cycle_is_refused() {
    let mut desk = Desk::with_jobs(3);
    for (name, ticket) in [("B1", 1), ("B2", 2), ("B3", 3)] {
        desk.done("batch create", |e| {
            e.batch_create(name, &tickets(ticket..=ticket), None)
        });
    }
    // B1 waits on B2 and B2 on B3: merging B3 into B1 makes B1 wait on B2 which waits on B1.
    desk.done("waits", |e| e.batch_waits_on("B1", &["B2".to_owned()]));
    desk.done("waits", |e| e.batch_waits_on("B2", &["B3".to_owned()]));
    let error = desk.refused(|e| e.batch_merge("B1", "B3"));
    assert!(error.message.contains("wait on itself"), "{error}");
    // A merge that leaves the waits acyclic goes through.
    desk.done("merge", |e| e.batch_merge("B2", "B3"));
    assert_eq!(desk.plan.batch("B1").unwrap().waits_on, ["B2"]);
}

fn fixture_packs() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for pack in ["change", "batch", "landing"] {
        std::fs::create_dir(dir.path().join(pack)).unwrap();
        for entry in std::fs::read_dir(packs().join(pack)).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), dir.path().join(pack).join(entry.file_name())).unwrap();
        }
    }
    dir
}

/// The three fixture packs, with the landing group's `deliver` due once every member has merged.
fn rules_due_when_all_members_merged(sources: &Sources) -> (tempfile::TempDir, Rules) {
    let dir = fixture_packs();
    let path = dir.path().join("landing/pack.json");
    let text = std::fs::read_to_string(&path).unwrap();
    let edited = text.replace(
        r#""deliver": { "members_make": "ship" }"#,
        r#""deliver": { "members_make": "ship", "when": { "all_members_merged": true } }"#,
    );
    assert_ne!(text, edited);
    std::fs::write(&path, edited).unwrap();
    let rules = Rules::load(&dirs(dir.path()), Box::new(Fixture))
        .unwrap()
        .with_observations(Box::new(sources.clone()));
    (dir, rules)
}

fn discovery_rules(sources: &Sources) -> Rules {
    let dir = fixture_packs();
    let edit = |kind: &str, entries: serde_json::Value| {
        let path = dir.path().join(kind).join("pack.json");
        let mut pack: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        pack["late_discovery"] = entries;
        std::fs::write(path, serde_json::to_vec(&pack).unwrap()).unwrap();
    };
    edit(
        "change",
        serde_json::json!([
            {"operation":"observe_merge", "from":["Checking"], "to":"Done",
             "on":["repo.pull_merged"], "sets":{"merged":true}},
            {"operation":"confirm_merge", "from":["Listed"], "to":"Done",
             "on":["repo.pull_merged"], "when":{"merged":true}, "sets":{"merged":true}},
            {"operation":"clear", "from":["Listed"], "to":"Done", "on":["repo.pull_merged"]},
            {"operation":"bad_target", "from":["Listed"], "to":"Missing", "on":["repo.pull_merged"]}
        ]),
    );
    edit(
        "batch",
        serde_json::json!([
            {"operation":"observe_land", "from":["Sealed"], "to":"Shipped",
             "on":["repo.pull_merged"], "when":{"all_members_merged":true}, "sets":{"landed":true}},
            {"operation":"merge", "from":["Sealed"], "to":"Shipped", "on":["repo.pull_merged"]}
        ]),
    );
    edit(
        "landing",
        serde_json::json!([
            {"operation":"observe_land", "from":["Loading"], "to":"Gone",
             "on":["repo.pull_merged"], "when":{"all_members_merged":true}, "sets":{"landed":true}}
        ]),
    );
    Rules::load(&dirs(dir.path()), Box::new(Fixture))
        .unwrap()
        .with_observations(Box::new(sources.clone()))
}

#[test]
#[trace("FR-076-AC-26")]
fn reconcile_uses_a_late_discovery_only_from_its_state_after_lifecycle_moves() {
    let mut desk = Desk::new(discovery_rules(&Sources::default()));
    desk.add(1);
    desk.refused(|e| e.reconcile("EX-1", "observe_merge", None, "too early"));
    desk.refused(|e| e.reconcile("EX-1", "bad_target", None, "unknown state"));
    desk.done("reconcile", |e| e.reconcile("EX-1", "clear", None, "ready"));
    assert_eq!(desk.state("EX-1"), "Cleared");
    desk.done("assign", |e| e.assign("EX-1", Some(LANE)));
    desk.moves("EX-1", &["begin", "present"]);
    desk.refused(|e| e.move_item("EX-1", "observe_merge", None));
    let events = desk.done("reconcile", |e| {
        e.reconcile("EX-1", "observe_merge", Some("pr:o/r#1"), "merged")
    });
    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.from.as_deref(), Some("Checking"));
    assert_eq!(event.to.as_deref(), Some("Done"));
    assert_eq!(event.operation.as_deref(), Some("observe_merge"));
    assert_eq!(event.source.as_deref(), Some("pr:o/r#1"));
    assert_eq!(event.reason.as_deref(), Some("merged"));
    assert!(event.reached_before_recording);
    assert!(desk.plan.status("EX-1").unwrap().ended);
    assert_eq!(desk.state("EX-1"), "Done");
    let again = desk.done("reconcile", |e| {
        e.reconcile("EX-1", "observe_merge", Some("pr:o/r#1"), "again")
    });
    assert!(again.is_empty());
}

#[test]
#[trace("FR-076-AC-26")]
fn reconcile_checks_a_changes_observed_facts_before_recording_a_late_merge() {
    let sources = Sources::default();
    let mut desk = Desk::new(discovery_rules(&sources));
    desk.add(1);
    let observe =
        |e: &mut Editor<'_>| e.reconcile("EX-1", "confirm_merge", Some("pr:o/r#1"), "merged=true");
    desk.refused(observe);
    sources.say("EX-1", "has_pull_request", true);
    desk.refused(observe);
    sources.say("EX-1", "merged", false);
    desk.refused(observe);

    sources.say("EX-1", "merged", true);
    let events = desk.done("reconcile", observe);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].source.as_deref(), Some("pr:o/r#1"));
    assert_eq!(events[0].reason.as_deref(), Some("merged=true"));
    assert_eq!(desk.state("EX-1"), "Done");
    sources.say("EX-1", "merged", false);
    assert!(desk.done("reconcile", observe).is_empty());
}

#[test]
#[trace("FR-076-AC-26")]
fn reconcile_requires_every_member_to_merge_before_recording_a_late_landing() {
    let sources = Sources::at("aaa");
    let mut desk = sealed(discovery_rules(&sources));
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    desk.done("landing add", |e| e.landing_add("L1", "B2"));
    desk.refused(|e| e.reconcile("B3", "merge", None, "structural"));
    sources.say("EX-1", "merged", true);
    sources.say("EX-3", "merged", true);
    for id in ["L1", "B3"] {
        let observe = |e: &mut Editor<'_>| {
            e.reconcile(
                id,
                "observe_land",
                Some("merged"),
                "all_members_merged=true",
            )
        };
        desk.refused(observe);
        let missing = if id == "L1" { "EX-2" } else { "EX-4" };
        // A member cannot speak for the whole batch when its own merge is unknown.
        if id == "B3" {
            sources.say(missing, "all_members_merged", true);
            desk.refused(observe);
        }
        sources.say(missing, "merged", false);
        desk.refused(observe);
        sources.say(missing, "merged", true);
        let events = desk.done("reconcile", observe);
        assert_eq!(events.len(), 1);
        assert!(events[0].reached_before_recording);
    }
    assert_eq!(desk.state("L1"), "Gone");
    assert_eq!(desk.state("B1"), "Loaded");
    assert_eq!(desk.state("B3"), "Shipped");
    assert_eq!(facts_of(&desk), [("landed", true)]);
    let batch = desk.plan.batch("B3").unwrap();
    assert!(batch.facts["checked"]);
    assert!(batch.facts["landed"]);
}

#[test]
#[trace("FR-076-AC-24")]
fn a_batch_and_a_group_supply_all_members_merged_only_when_every_member_has_merged() {
    let sources = Sources::at("aaa");
    let (_dir, rules) = rules_due_when_all_members_merged(&sources);
    let mut desk = sealed(rules);
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    let all_merged = |desk: &mut Desk| {
        let mut seen = None;
        desk.done("read", |e| {
            let batch = e.batch_facts("B1").unwrap();
            let group = e
                .group_facts(
                    "L1",
                    "Forming",
                    &BTreeMap::new(),
                    None,
                    &mut BTreeMap::new(),
                )
                .unwrap();
            seen = Some((
                batch.get("all_members_merged").cloned(),
                group.get("all_members_merged").cloned(),
            ));
            Ok(())
        });
        seen.unwrap()
    };
    let yes = Some(FactValue::Boolean(true));
    let no = Some(FactValue::Boolean(false));
    for ticket in ["EX-1", "EX-2"] {
        sources.say(ticket, "merged", false);
    }
    assert_eq!(all_merged(&mut desk), (no, no));
    sources.say("EX-1", "merged", true);
    assert_eq!(all_merged(&mut desk), (no, no));
    sources.say("EX-2", "merged", true);
    assert_eq!(all_merged(&mut desk), (yes, yes));
}

#[test]
#[trace("FR-076-AC-24")]
fn a_group_is_not_all_merged_while_one_of_its_batches_is_open() {
    let sources = Sources::at("aaa");
    let (_dir, rules) = rules_due_when_all_members_merged(&sources);
    let mut desk = sealed(rules);
    desk.done("landing add", |e| e.landing_add("L1", "B1"));
    desk.done("landing add", |e| e.landing_add("L1", "B2"));
    for (ticket, merged) in [("EX-1", true), ("EX-2", true), ("EX-3", false)] {
        sources.say(ticket, "merged", merged);
    }
    let mut seen = None;
    desk.done("read", |e| {
        seen = Some((
            e.batch_facts("B1")
                .unwrap()
                .get("all_members_merged")
                .copied(),
            e.group_facts(
                "L1",
                "Forming",
                &BTreeMap::new(),
                None,
                &mut BTreeMap::new(),
            )
            .unwrap()
            .get("all_members_merged")
            .copied(),
        ));
        Ok(())
    });
    assert_eq!(
        seen,
        Some((
            Some(FactValue::Boolean(true)),
            Some(FactValue::Boolean(false))
        ))
    );
}

#[test]
#[trace("FR-076-AC-18")]
fn the_asked_build_names_each_open_ticket_at_its_own_head_and_skips_a_merged_one() {
    let sources = Sources::at("aaa");
    let mut desk = due_to_close(&sources);
    sources.push("EX-2", "h2");
    sources.merged_prs.borrow_mut().push("EX-1".to_owned());
    desk.done("controller", |e| e.controller());
    let submitted = sources.submitted.borrow();
    assert_eq!(
        submitted[0][7..],
        ["--ticket", "EX-2", "--head", "EX-2=h2"].map(str::to_owned)
    );
}

#[test]
#[trace("FR-076-AC-18")]
fn a_group_with_no_open_pull_request_asks_for_no_build_and_says_why() {
    let sources = Sources::at("aaa");
    let mut desk = due_to_close(&sources);
    sources
        .merged_prs
        .borrow_mut()
        .extend(["EX-1".to_owned(), "EX-2".to_owned()]);
    let mut skipped = Vec::new();
    desk.done("controller", |e| {
        e.controller()?;
        skipped.clone_from(&e.skipped);
        Ok(())
    });
    assert!(sources.submitted.borrow().is_empty());
    assert!(
        skipped
            .iter()
            .any(|s| s.reason.contains("no open pull request")),
        "{skipped:?}"
    );
}

fn plan_ids(store: &mut dyn ProgramStore) -> Vec<String> {
    plan_log(store)
        .iter()
        .map(|event| event.id.as_str().to_owned())
        .collect()
}

#[test]
#[trace("FR-088-AC-20")]
fn a_write_that_meets_another_writer_is_applied_again_and_keeps_only_the_events_it_wrote() {
    let rules = rules();
    let mut store = store();
    write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.add(&tickets([1]), REPO)
    })
    .unwrap();
    // Another writer changes the program between the read and the write, once.
    let mut contended = Contended(store);
    let changed = write_plan(&mut contended, &rules, &with_events("add", None), |e| {
        e.add(&tickets([2]), REPO)
    })
    .unwrap();
    assert_eq!(changed.revision, 4);
    // The refused attempt appended nothing: the second command has one event, at the revision it
    // reached.
    assert_eq!(
        plan_ids(&mut contended.0),
        [
            format!("plan:{PROGRAM}:2:0"),
            format!("plan:{PROGRAM}:2:1"),
            format!("plan:{PROGRAM}:4:0"),
            format!("plan:{PROGRAM}:4:1")
        ]
    );
}

/// A store that commits a step and then loses the reply.
struct LostReply(MemoryStore);

impl ProgramStore for LostReply {
    fn get(
        &mut self,
        name: &str,
    ) -> Result<Option<crate::program_store::ProgramRecord>, StoreError> {
        self.0.get(name)
    }

    fn list(&mut self) -> Result<crate::program_store::Listing, StoreError> {
        self.0.list()
    }

    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<crate::program_store::ProgramRecord, StoreError> {
        self.0.put(name, expected, body, updated_by)
    }

    fn put_with_events(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        events: &crate::factory::stream::EventBatch,
    ) -> Result<crate::program_store::ProgramRecord, StoreError> {
        self.0
            .put_with_events(name, expected, body, updated_by, events)?;
        Err(StoreError::Relay("the reply was lost".to_owned()))
    }

    fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError> {
        self.0.event_lines(program)
    }

    fn put_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        self.0.put_flow_round(program, number, at, body)
    }

    fn get_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError> {
        self.0.get_flow_round(program, number, at)
    }

    fn append_events(
        &mut self,
        program: &str,
        events: &[crate::factory::stream::Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<crate::factory::stream::Answer>, StoreError> {
        self.0.append_events(program, events, read_len)
    }

    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        self.0.delete(name, expected)
    }

    fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError> {
        self.0.delete_undecodable(name)
    }
}

#[test]
#[trace("FR-088-AC-20")]
fn a_step_that_was_committed_but_not_acknowledged_keeps_its_document_and_its_events_together() {
    let rules = rules();
    let mut lost = LostReply(store());
    // The command is told it failed, but the relay committed it.
    let error = write_plan(&mut lost, &rules, &with_events("add", None), |e| {
        e.add(&tickets([1]), REPO)
    })
    .unwrap_err();
    assert_eq!(error.code, PlanCode::Store);
    let (revision, plan) = stored(&mut lost.0);
    assert_eq!(revision, 2);
    assert_eq!(plan.ids(Kind::Change), ["EX-1"]);
    // No event is above the document, and none is missing: the next command is not wedged.
    assert_eq!(
        plan_ids(&mut lost.0),
        [format!("plan:{PROGRAM}:2:0"), format!("plan:{PROGRAM}:2:1")]
    );
    let mut store = lost.0;
    let next = write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.add(&tickets([2]), REPO)
    })
    .unwrap();
    assert_eq!(next.revision, 3);
    assert_eq!(plan_ids(&mut store).len(), 4);
}

#[test]
#[trace("FR-088-AC-20")]
fn a_plan_event_id_already_in_the_stream_refuses_the_whole_step() {
    use crate::factory::event::{HoldReleased, NewEvent, Payload};
    use crate::factory::model::{ItemId, Subject, Ticket, Timestamp};
    let mut store = store();
    // The stream of a program deleted and made again would hold the id of the next write; a
    // stale event stands in for it.
    let stale = NewEvent::exact(
        &format!("{PROGRAM}:2:0"),
        Timestamp::from_millis(1).unwrap(),
        Subject::Change(Ticket::new("EX-9").unwrap()),
        Payload::PlanHoldReleased(HoldReleased {
            revision: 2,
            item: ItemId::new("EX-9").unwrap(),
        }),
    )
    .unwrap();
    let candidate =
        crate::factory::log::candidate(&stale, Timestamp::from_millis(2).unwrap()).unwrap();
    store.append_events(PROGRAM, &[candidate], None).unwrap();
    let before = (stored(&mut store), plan_ids(&mut store));
    let error = write_plan(&mut store, &rules(), &with_events("add", None), |e| {
        e.add(&tickets([1]), REPO)
    })
    .unwrap_err();
    assert_eq!(error.code, PlanCode::Store);
    assert!(error.message.contains("FE_CONFLICT"), "{error}");
    assert_eq!(stored(&mut store), before.0, "the plan is unchanged");
    assert_eq!(plan_ids(&mut store), before.1, "no event was appended");
}

#[test]
#[trace("FR-088-AC-20")]
fn an_event_over_the_size_limit_is_refused_before_the_step() {
    use crate::factory::event::{NewEvent, OrderSet, Payload};
    use crate::factory::model::{ItemId, Subject, Ticket, Timestamp};
    let big = NewEvent::exact(
        "plan:x",
        Timestamp::from_millis(1).unwrap(),
        Subject::Change(Ticket::new("EX-1").unwrap()),
        Payload::PlanOrderSet(OrderSet {
            revision: 2,
            item: ItemId::new("EX-1").unwrap(),
            order: (0..200)
                .map(|n| ItemId::new(format!("{n}{}", "x".repeat(500))).unwrap())
                .collect(),
        }),
    )
    .unwrap();
    let error =
        crate::factory::log::candidate(&big, Timestamp::from_millis(2).unwrap()).unwrap_err();
    assert_eq!(
        error.code,
        crate::factory::error::FactoryErrorCode::TooLarge
    );
}

#[test]
#[trace("FR-088-AC-13", "FR-088-AC-22")]
fn an_ingest_on_one_host_and_a_plan_command_on_another_land_in_one_log() {
    use crate::factory::event::{NewEvent, Payload, Pushed};
    use crate::factory::model::{
        CommitId, ProgramId, PullRequestRef, Repository, Subject, Timestamp,
    };
    let relay = crate::program_store::SharedMemoryStore::default();
    let mut setup = relay.clone();
    program_registry::create(&mut setup, &ProgramScope::new(PROGRAM), "test").unwrap();
    let mut host_b = relay.clone();
    let ingester = std::thread::spawn(move || {
        let program = ProgramId::new(PROGRAM).unwrap();
        for n in 0..40 {
            let fact = NewEvent::exact(
                &format!("o/r#1:pushed:{n}"),
                Timestamp::from_millis(n).unwrap(),
                Subject::PullRequest(PullRequestRef {
                    repository: Repository::new(REPO).unwrap(),
                    number: 1,
                }),
                Payload::RepoPushed(Pushed {
                    head: CommitId::new(format!("c{n}")).unwrap(),
                }),
            )
            .unwrap();
            crate::factory::log::FactoryLog::new(&mut host_b, &program)
                .append(vec![fact], Timestamp::from_millis(1).unwrap())
                .unwrap();
        }
    });
    let mut host_a = relay.clone();
    let rules = rules();
    for number in 1..=20 {
        write_plan(&mut host_a, &rules, &with_events("add", None), |e| {
            e.add(&tickets([number]), REPO)
        })
        .unwrap();
    }
    ingester.join().unwrap();
    let ids = plan_ids(&mut host_a);
    let mut unique = ids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "each event is once");
    assert_eq!(ids.len(), 80, "the events of both hosts are in one log");
}

#[test]
#[trace("FR-088-AC-21", "FR-1696-AC-3")]
fn a_plan_command_records_the_move_without_voiding_open_forecasts() {
    use crate::factory::event::{ForecastIssued, NewEvent, Payload};
    use crate::factory::model::{ForecastId, ItemId, Subject, Timestamp};
    // The pack marks `clear` as cancelling, in a copy of the fixture.
    let dir = tempfile::tempdir().unwrap();
    for name in ["change", "batch", "landing"] {
        let target = dir.path().join(name);
        std::fs::create_dir_all(&target).unwrap();
        for file in std::fs::read_dir(packs().join(name)).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), target.join(file.file_name())).unwrap();
        }
    }
    let pack_file = dir.path().join("change/pack.json");
    let mut pack: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&pack_file).unwrap()).unwrap();
    pack["operations"]["clear"] = serde_json::json!({"cancels": true});
    std::fs::write(&pack_file, pack.to_string()).unwrap();
    let rules = Rules::load(&dirs(dir.path()), Box::new(Always(Verdict::Holds)))
        .unwrap()
        .with_observations(Box::new(Sources::at("aaa")));
    let mut store = store();
    write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.add(&tickets([1, 2]), REPO)
    })
    .unwrap();
    // Two open forecasts name EX-1; one names only EX-2.
    for (id, items) in [
        ("f1", vec!["EX-1"]),
        ("f2", vec!["EX-1", "EX-2"]),
        ("f3", vec!["EX-2"]),
    ] {
        let fact = NewEvent::exact(
            id,
            Timestamp::from_millis(1).unwrap(),
            Subject::Forecast(ForecastId::new(id).unwrap()),
            Payload::FactoryForecastIssued(ForecastIssued {
                items: items.iter().map(|i| ItemId::new(*i).unwrap()).collect(),
            }),
        )
        .unwrap();
        let candidate =
            crate::factory::log::candidate(&fact, Timestamp::from_millis(2).unwrap()).unwrap();
        store.append_events(PROGRAM, &[candidate], None).unwrap();
    }
    write_plan(&mut store, &rules, &with_events("move", None), |e| {
        e.move_item("EX-1", "clear", None)
    })
    .unwrap();
    let lines = store.event_lines(PROGRAM).unwrap();
    assert!(!lines.iter().any(|line| line.contains(":voided:")));
    assert!(lines.iter().any(|line| {
        let event = crate::factory::event::Event::parse(line).unwrap();
        matches!(&event.payload, Payload::PlanMoved(move_event)
            if move_event.item.as_str() == "EX-1" && move_event.operation == "clear")
    }));
}

#[test]
#[trace("FR-088-AC-20")]
fn the_assignment_of_a_batch_its_dispatch_and_its_taking_back_are_plan_events() {
    use super::assign::{dispatched, record_with, undo};
    use crate::factory::event::Payload;
    let sources = Sources::at("aaa");
    let rules = assign_rules(&sources);
    let mut store = store();
    let recorded = record_with(
        &mut store,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-1"], Some(REPO)),
        true,
    )
    .unwrap();
    let kinds = |store: &mut MemoryStore| {
        plan_log(store)
            .iter()
            .map(|event| event.kind().as_str())
            .collect::<Vec<_>>()
    };
    let recorded_kinds = kinds(&mut store);
    assert!(
        recorded_kinds.contains(&"assigned") && recorded_kinds.contains(&"item_added"),
        "the assignment is an event: {recorded_kinds:?}"
    );
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let dirs = PackDirs {
        change_pack: Some(packs().join("change-assign")),
        batch_pack: Some(packs().join("batch-settle")),
        landing_pack: Some(packs().join("landing")),
        fsl: "fsl".into(),
    };
    dispatched(
        &mut store, &program, &dirs, "tester", &recorded, LANE, 1_000,
    )
    .unwrap();
    let events = plan_log(&mut store);
    let dispatch = events
        .iter()
        .find_map(|event| match &event.payload {
            Payload::PlanDispatchRecorded(dispatch) => Some(dispatch),
            _ => None,
        })
        .expect("the dispatch is an event");
    assert_eq!(dispatch.lane.as_str(), LANE);
    assert_eq!(dispatch.revision, stored(&mut store).0);

    let mut other = store_empty();
    let second = record_with(
        &mut other,
        PROGRAM,
        &rules,
        "tester",
        &wanted(&["EX-8"], Some(REPO)),
        true,
    )
    .unwrap();
    undo(&mut other, "tester", &second).unwrap();
    assert!(
        kinds(&mut other).contains(&"record_taken_back"),
        "the taking back is an event"
    );
}

/// The queue and the view both apply the same dependency to the member that names it.
#[test]
#[trace("FR-090-AC-5", "FR-090-AC-6")]
fn factory_dispatch_and_view_offer_the_independent_member() {
    use crate::factory::fold::FoldRules;
    use crate::factory::view::{Evidence, Hold, why_not_moving};
    let mut desk = Desk::with_jobs(3);
    for ticket in tickets(1..=3) {
        desk.moves(&ticket, &["clear"]);
    }
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets(1..=2), None)
    });
    desk.done("radius set", |e| {
        e.radius_set(
            "EX-1",
            Radius {
                depends_on: vec!["EX-3".to_owned()],
                ..Radius::default()
            },
        )
    });
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    assert!(next.queue.iter().any(|row| row.item == "EX-2"));
    assert!(!next.queue.iter().any(|row| row.item == "EX-1"));
    let holds = why_not_moving::explain(&desk.plan, &Evidence::default(), &FoldRules::new());
    assert!(!holds.contains_key("EX-2"));
    assert!(
        holds["EX-1"]
            .iter()
            .any(|h| matches!(h,Hold::DependencyOpen{ticket,..} if ticket=="EX-3"))
    );
    assert!(next.withheld.iter().any(|item| item.item == "EX-1"
        && matches!(&item.why,queue::Withhold::OpenDependency{ticket,..} if ticket=="EX-3")));
    desk.done("radius set", |e| {
        e.radius_set(
            "EX-1",
            RadiusEdit {
                depends_on: Some(Vec::new()),
                ..RadiusEdit::default()
            },
        )
    });
    assert!(desk.queue(LANE).contains(&"B1".to_string()));
    assert!(
        !why_not_moving::explain(&desk.plan, &Evidence::default(), &FoldRules::new())
            .contains_key("EX-1")
    );
}
