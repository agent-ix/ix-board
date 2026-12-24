// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser};
use ix_trace_rs::trace;

use super::cli::{Changed, Command, Write, show, write_plan};
use super::document::{Event, Kind, Plan};
use super::edit::{Editor, Hold, Place};
use super::rules::{Fsl, PackDirs, RuleRunner, Rules};
use super::{PlanCode, PlanError, facts, queue, render};
use crate::flow::FlowError;
use crate::flow::evaluate::Subject;
use crate::flow::fsl::{Evaluation, Evaluator, Job, Verdict};
use crate::flow::pack::{FactValue, Pack};
use crate::program_registry;
use crate::program_review::ProgramScope;
use crate::program_store::{MemoryStore, ProgramStore, StoreError};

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
    Rules::load(&dirs(&packs()), Box::new(Always(Verdict::Holds))).unwrap()
}

/// The rules with the real `fsl`, or `None` after saying that the test is skipped.
fn fsl_rules(test: &str) -> Option<Rules> {
    let path = PathBuf::from(std::env::var_os("IX_BOARD_FSL").unwrap_or_else(|| "fsl".into()));
    if let Err(error) = Evaluator::open(&path) {
        eprintln!("SKIPPED {test}: {error}");
        return None;
    }
    Some(Rules::load(&dirs(&packs()), Box::new(Fsl(path))).unwrap())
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
        );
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
        format: "plan-change/1",
        program: PROGRAM.to_owned(),
        revision: 1,
        events,
        cannot_tell: Vec::new(),
    });
    assert!(
        text.contains("GUARD NOT CHECKED: TakeOnlyCleared"),
        "{text}"
    );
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
fn a_batch_refuses_foreign_taken_repeated_and_last_members() {
    let mut desk = batched();
    desk.done("add", |e| e.add(&tickets([7]), "example-org/other"));
    desk.moves("EX-6", &["drop"]);
    for (ticket, expected) in [
        (7, "one repository"),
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
    desk.plan.batches[1].repository = "example-org/other".to_owned();
    let error = desk.refused(|e| e.batch_merge("B1", "X"));
    assert!(error.message.contains("one repository"), "{error}");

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
    assert_eq!(
        events[1].guard_not_checked.as_deref(),
        Some("LoadOnlySealed")
    );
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

fn write<'a>(command: &'a str, revision: Option<u64>) -> Write<'a> {
    Write {
        program: PROGRAM,
        command,
        by: "tester",
        revision,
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
    assert_eq!(plan.history, changed.events);
    assert_eq!(plan.batch("B1").unwrap().members, tickets([1, 2]));
    assert_eq!(plan.history[0].by, "tester");

    program_registry::edit(&mut store, PROGRAM, "other", |scope| {
        scope.linear_team = Some("EX".to_owned());
        Ok(())
    })
    .unwrap();
    assert_eq!(stored(&mut store), (3, plan));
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
    write_plan(&mut store, &rules, &write("add", None), add(1)).unwrap();
    let mut contended = Contended(store);
    let changed = write_plan(&mut contended, &rules, &write("add", None), add(2)).unwrap();
    assert_eq!((changed.revision, changed.events.len()), (4, 1));
    assert_eq!(stored(&mut contended.0).1.history.len(), 2);
}

#[test]
#[trace("FR-075-AC-16")]
fn show_gives_the_plan_or_one_item_with_its_events() {
    let mut store = store();
    write_plan(&mut store, &rules(), &write("batch create", None), |e| {
        e.add(&tickets([1, 2]), REPO)?;
        e.batch_create("B1", &tickets([1]), Some(LANE))?;
        e.move_item("EX-2", "clear", None)
    })
    .unwrap();
    let program = program_registry::fetch(&mut store, PROGRAM).unwrap();
    let all = show(&program, None).unwrap();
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

    let one = show(&program, Some("ex-1")).unwrap();
    assert_eq!(one.plan.ids(Kind::Change), ["EX-1"]);
    assert!(one.plan.batches.is_empty());
    let named = one
        .plan
        .history
        .iter()
        .map(|event| event.item.as_str())
        .collect::<Vec<_>>();
    assert_eq!(named, ["EX-1", "B1"]);
    let error = show(&program, Some("B9")).unwrap_err();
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
        hold(&long.repeat(2)),
    )
    .unwrap_err();
    assert_eq!(error.code, PlanCode::Refused);
    assert!(error.message.contains("over the 229376"), "{error}");
    assert_eq!(stored(&mut store).0, 1);
    write_plan(&mut store, &rules, &write("hold", None), hold(&long)).unwrap();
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
