// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Coordinator guard state-machine tests with controlled clocks and isolated SQLite stores.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

use ix_trace_rs::trace;
use rusqlite::Connection;

use super::store::Store;
use super::{Binding, ConditionKind, Finding, Observation, Program, Report, ResultKind};
use super::{Inventory, LaneObservation};
use crate::WorkflowStateType;
use crate::fleet::ClassKind;

const MINUTE: i64 = 60_000;
const START: i64 = 1_000_000;
const PROGRAM: &str = "qsl";
const REVISION: &str = "scope-revision";
const LANE: &str = "draco:qsl:code";
const COORDINATOR: &str = "draco:qsl:plan";

fn open_test_store(path: &Path) -> Result<Store, super::GuardError> {
    Store::open(path)
}

fn entry(enforce: bool) -> Program {
    Program {
        coordinator: COORDINATOR.into(),
        scope: Box::new(crate::program_review::ProgramScope::new("qsl")),
        enforce,
    }
}

fn binding(at: i64) -> Binding {
    Binding {
        session_id: "coordinator-session".into(),
        pane: "pane-verified-for-coordinator".into(),
        verified_at_ms: at,
    }
}

fn lane(class: ClassKind, ticket: Option<&str>) -> LaneObservation {
    LaneObservation {
        signals: None,
        lane: LANE.into(),
        class,
        observed: None,
        assignments: Some(ticket.into_iter().map(str::to_owned).collect()),
        unavailable: None,
        idle_epoch: Some("closed-turn-1".into()),
        idle_proven_since_ms: None,
        pause: None,
        scope: None,
        out_of_scope: None,
    }
}

fn observation(at: i64, lanes: Vec<LaneObservation>, ready: &[&str]) -> Observation {
    let member_tickets = lanes
        .iter()
        .flat_map(|lane| lane.assignments.iter().flatten().cloned())
        .chain(ready.iter().map(|ticket| (*ticket).to_owned()))
        .collect::<BTreeSet<_>>();
    Observation {
        observed_ms: at,
        scope_revision: REVISION.into(),
        binding: Some(binding(at)),
        lanes,
        inventory: Inventory {
            observed_ms: at,
            actionable_tickets: member_tickets.clone(),
            member_tickets,
            membership_read: false,
            ready: ready.iter().map(|ticket| (*ticket).to_owned()).collect(),
            open_tickets: ready
                .iter()
                .map(|ticket| ((*ticket).to_owned(), "Coding".into()))
                .collect(),
            terminal_tickets: BTreeMap::new(),
            evidence_complete: true,
            unavailable: Vec::new(),
        },
        faults: BTreeMap::new(),
        assignment: Default::default(),
    }
}

fn observe_idle(store: &mut Store, program: &str, at: i64, ticket: Option<&str>) -> Report {
    store
        .observe(
            program,
            &entry(true),
            observation(at, vec![lane(ClassKind::Idle, ticket)], &["SWM-99"]),
        )
        .expect("isolated observation must persist")
}

fn mature(store: &mut Store, program: &str, ticket: Option<&str>) -> Report {
    observe_idle(store, program, START, ticket);
    observe_idle(store, program, START + 5 * MINUTE, ticket);
    observe_idle(store, program, START + 10 * MINUTE, ticket)
}

fn claim(store: &mut Store, program: &str, at: i64) -> Option<String> {
    store
        .claim(program, &entry(true), &binding(at), REVISION, at)
        .expect("isolated reminder claim must succeed")
}

fn advance_idle(store: &mut Store, from: i64, to: i64, ticket: Option<&str>) -> Report {
    let mut at = from + 5 * MINUTE;
    let mut report = None;
    while at <= to {
        report = Some(observe_idle(store, PROGRAM, at, ticket));
        at += 5 * MINUTE;
    }
    report.expect("test interval must include an observation")
}

#[test]
#[trace("FR-054-AC-1", "FR-054-AC-3")]
fn idle_threshold_uses_contiguous_observations_and_resets_on_clock_reversal() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let first = observe_idle(&mut store, PROGRAM, START, Some("SWM-1"));
    assert_eq!(first.result, ResultKind::Clear);
    assert_eq!(first.findings[0].idle_since_ms, Some(START));
    assert!(
        !first.findings[0].eligible,
        "a first idle reading cannot establish ten idle minutes"
    );
    assert!(claim(&mut store, PROGRAM, START).is_none());
    let before = observe_idle(&mut store, PROGRAM, START + 5 * MINUTE, Some("SWM-1"));
    assert!(!before.findings[0].eligible);
    let overdue = observe_idle(&mut store, PROGRAM, START + 10 * MINUTE, Some("SWM-1"));
    assert_eq!(overdue.result, ResultKind::ActionRequired);
    assert!(overdue.findings[0].eligible);
    assert_eq!(overdue.findings[0].idle_since_ms, Some(START));
    let reversed = observe_idle(&mut store, PROGRAM, START + MINUTE, Some("SWM-1"));
    assert_eq!(reversed.findings[0].idle_since_ms, Some(START + MINUTE));
    assert!(
        !reversed.findings[0].eligible,
        "reversed clock must not mature an idle run"
    );
}

#[test]
#[trace("FR-054-AC-3", "FR-054-AC-5", "FR-054-AC-6")]
fn missing_or_unknown_observations_break_idle_without_erasing_reminder_history() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    let initial = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = initial.findings[0].id.clone();
    let first_prompt = START + 10 * MINUTE;
    assert!(claim(&mut store, PROGRAM, first_prompt).is_some());
    let after_gap = observe_idle(&mut store, PROGRAM, START + 25 * MINUTE, Some("SWM-1"));
    assert_eq!(after_gap.findings[0].id, id);
    assert_eq!(after_gap.findings[0].reminders, 1);
    assert_eq!(
        after_gap.findings[0].idle_since_ms,
        Some(START + 25 * MINUTE)
    );
    assert!(
        !after_gap.findings[0].eligible,
        "a missed sampling interval resets continuous idle"
    );
    assert!(claim(&mut store, PROGRAM, START + 25 * MINUTE).is_none());
    let mut unknown = observation(
        START + 30 * MINUTE,
        vec![lane(ClassKind::Unknown, Some("SWM-1"))],
        &[],
    );
    unknown.lanes[0].unavailable = Some("owned-worker source unavailable".into());
    unknown.inventory.evidence_complete = false;
    unknown.inventory.unavailable.push("worker source".into());
    let report = store
        .observe(PROGRAM, &entry(true), unknown)
        .expect("persist unknown observation");
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("unresolved assigned work retained");
    assert_eq!(finding.reminders, 1);
    assert_eq!(finding.idle_since_ms, None);
    assert!(
        !finding.eligible,
        "unknown evidence cannot authorize a reminder to push work"
    );
    drop(store);
    let mut reopened = open_test_store(&path).expect("reopen durable history");
    let resumed = observe_idle(&mut reopened, PROGRAM, START + 35 * MINUTE, Some("SWM-1"));
    assert_eq!(resumed.findings[0].id, id);
    assert_eq!(resumed.findings[0].reminders, 1);
    assert_eq!(resumed.findings[0].idle_since_ms, Some(START + 35 * MINUTE));
    assert!(!resumed.findings[0].eligible);
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-6")]
fn cooldown_survives_reopen_and_program_switch_without_hiding_obligations() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    mature(&mut store, "other-program", Some("SWM-2"));
    let prompted_at = START + 10 * MINUTE;
    assert!(claim(&mut store, PROGRAM, prompted_at).is_some());
    drop(store);
    let mut reopened = open_test_store(&path).expect("reopen durable cooldown");
    assert!(claim(&mut reopened, PROGRAM, prompted_at).is_none());
    assert!(
        claim(&mut reopened, "other-program", prompted_at).is_none(),
        "switching programs cannot bypass the coordinator-wide budget"
    );
    let same = reopened
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("cached report");
    assert_eq!(same.result, ResultKind::ActionRequired);
    assert_eq!(same.findings[0].reminders, 1);
    assert_eq!(
        same.findings[0].next_prompt_ms,
        Some(prompted_at + 15 * MINUTE)
    );
    advance_idle(
        &mut reopened,
        prompted_at,
        prompted_at + 15 * MINUTE,
        Some("SWM-1"),
    );
    assert!(claim(&mut reopened, PROGRAM, prompted_at + 15 * MINUTE).is_some());
}

#[test]
#[trace("FR-054-AC-4")]
fn a_finite_shared_ready_pool_caps_staffing_claims_without_spending_omitted_budgets() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let lanes = (0..4)
        .map(|index| {
            let mut worker = lane(ClassKind::Idle, None);
            worker.lane = format!("draco:qsl:code-{index}");
            worker
        })
        .collect::<Vec<_>>();
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        store
            .observe(
                PROGRAM,
                &entry(true),
                observation(at, lanes.clone(), &["SWM-99"]),
            )
            .expect("shared ready pool observation");
    }
    let prompt = claim(&mut store, PROGRAM, START + 10 * MINUTE).expect("one staffing reminder");
    assert!(prompt.contains("shared and finite"));
    let report = store
        .read(COORDINATOR, PROGRAM)
        .expect("report read")
        .expect("report");
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|finding| finding.reminders == 1)
            .count(),
        1
    );
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|finding| finding.reminders == 0)
            .count(),
        3
    );
    let exhausted = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START + 30 * MINUTE, lanes, &[]),
        )
        .expect("fresh complete exhausted pool");
    assert_eq!(exhausted.result, ResultKind::NoReadyWork);
    assert!(claim(&mut store, PROGRAM, START + 30 * MINUTE).is_none());
}

#[test]
#[trace("FR-054-AC-4")]
fn complete_no_ready_work_suppresses_empty_staffing_but_keeps_assigned_idle_work() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let empty = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START, vec![lane(ClassKind::Idle, None)], &[]),
        )
        .expect("complete empty scoped observation");
    assert_eq!(empty.result, ResultKind::NoReadyWork);
    assert!(empty.findings.is_empty());
    assert!(
        claim(&mut store, PROGRAM, START).is_none(),
        "exhausted work cannot create staffing prompts"
    );
    for at in [START + 5 * MINUTE, START + 10 * MINUTE, START + 15 * MINUTE] {
        store
            .observe(
                PROGRAM,
                &entry(true),
                observation(at, vec![lane(ClassKind::Idle, Some("SWM-1"))], &[]),
            )
            .expect("assigned work observation");
    }
    let assigned = store
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("cached report");
    assert_eq!(assigned.result, ResultKind::ActionRequired);
    assert!(
        assigned
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::AssignedIdle && finding.eligible)
    );
    assert!(
        claim(&mut store, PROGRAM, START + 15 * MINUTE).is_some(),
        "empty ready queue cannot excuse unfinished assigned work"
    );
}

#[test]
#[trace("FR-054-AC-1", "FR-054-AC-4")]
fn partial_empty_inventory_is_unknown_and_does_not_resolve_staffing_condition() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let initial = mature(&mut store, PROGRAM, None);
    let id = initial.findings[0].id.clone();
    let mut partial = observation(START + 15 * MINUTE, vec![lane(ClassKind::Idle, None)], &[]);
    partial.inventory.evidence_complete = false;
    partial
        .inventory
        .unavailable
        .push("PR ownership unavailable".into());
    let report = store
        .observe(PROGRAM, &entry(true), partial)
        .expect("partial observation");
    assert!(!report.evidence_complete);
    assert!(!matches!(
        report.result,
        ResultKind::Clear | ResultKind::NoReadyWork
    ));
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("staffing condition retained");
    assert!(
        !finding.eligible,
        "partial ownership cannot authorize assignment"
    );
    assert!(claim(&mut store, PROGRAM, START + 15 * MINUTE).is_none());
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-6")]
#[trace("FR-054-AC-25")]
fn three_reminders_escalate_once_and_unknown_or_restart_cannot_reset_budget() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    let first = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = first.findings[0].id.clone();
    let mut at = START + 10 * MINUTE;
    for reminder in 1..=3 {
        if reminder > 1 {
            advance_idle(&mut store, at, at + 15 * MINUTE, Some("SWM-1"));
            at += 15 * MINUTE;
        }
        assert!(
            claim(&mut store, PROGRAM, at).is_some(),
            "eligible reminder {reminder} must be claimed once"
        );
        let report = store
            .read(COORDINATOR, PROGRAM)
            .expect("read report")
            .expect("cached report");
        assert_eq!(report.findings[0].reminders, reminder);
        assert_eq!(report.findings[0].escalated, reminder == 3);
        assert!(report.completion_hold(at).unwrap().contains("SWM-1"));
    }
    drop(store);
    let mut reopened = open_test_store(&path).expect("reopen persistent escalation");
    let mut unknown = observation(
        at + 5 * MINUTE,
        vec![lane(ClassKind::Unknown, Some("SWM-1"))],
        &[],
    );
    unknown.lanes[0].unavailable = Some("probe temporarily unreadable".into());
    unknown.inventory.evidence_complete = false;
    let report = reopened
        .observe(PROGRAM, &entry(true), unknown)
        .expect("unknown sample");
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("persistent escalation retained");
    assert_eq!(finding.reminders, 3);
    assert!(finding.escalated);
    assert!(claim(&mut reopened, PROGRAM, at + 5 * MINUTE).is_none());
    let resumed = at + 10 * MINUTE;
    observe_idle(&mut reopened, PROGRAM, resumed, Some("SWM-1"));
    advance_idle(&mut reopened, resumed, resumed + 15 * MINUTE, Some("SWM-1"));
    assert!(
        claim(&mut reopened, PROGRAM, resumed + 15 * MINUTE).is_none(),
        "elapsed cooldown cannot reopen an exhausted condition"
    );
    assert!(
        reopened
            .read(COORDINATOR, PROGRAM)
            .unwrap()
            .unwrap()
            .completion_hold(resumed + 15 * MINUTE)
            .unwrap()
            .contains("SWM-1")
    );
    reopened
        .retry(COORDINATOR, PROGRAM, &id)
        .expect("explicit operator retry");
    assert!(claim(&mut reopened, PROGRAM, resumed + 15 * MINUTE).is_some());
}

#[test]
#[trace("FR-054-AC-6")]
fn only_fresh_work_on_expected_ticket_confirms_recovery() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let initial = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = initial.findings[0].id.clone();
    assert!(claim(&mut store, PROGRAM, START + 10 * MINUTE).is_some());
    let mut wrong_scope = lane(ClassKind::Working, Some("SWM-1"));
    wrong_scope.observed = Some("SWM-2".into());
    let wrong = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START + 15 * MINUTE, vec![wrong_scope], &[]),
        )
        .expect("wrong scope observation");
    assert!(
        wrong
            .findings
            .iter()
            .any(|finding| finding.id == id && finding.reminders == 1),
        "work on another ticket cannot confirm this assignment"
    );
    let ack_only = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(
                START + 20 * MINUTE,
                vec![lane(ClassKind::Idle, Some("SWM-1"))],
                &[],
            ),
        )
        .expect("assignment still idle after acknowledgement");
    assert!(
        ack_only
            .findings
            .iter()
            .any(|finding| finding.id == id && finding.reminders == 1)
    );
    let mut expected = lane(ClassKind::Waiting, Some("SWM-1"));
    expected.observed = Some("SWM-1".into());
    let recovered = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START + 25 * MINUTE, vec![expected], &[]),
        )
        .expect("owned build on expected ticket");
    assert_eq!(recovered.result, ResultKind::Waiting);
    assert!(recovered.findings.iter().all(|finding| finding.id != id));
}

#[test]
#[trace("FR-054-AC-7")]
fn observation_mode_and_mismatched_or_stale_cache_do_not_spend_claims() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    let at = START + 10 * MINUTE;
    assert!(
        store
            .claim(PROGRAM, &entry(false), &binding(at), REVISION, at)
            .expect("observation mode")
            .is_none()
    );
    let mut other_binding = binding(at);
    other_binding.session_id = "different-session".into();
    assert!(
        store
            .claim(PROGRAM, &entry(true), &other_binding, REVISION, at)
            .expect("mismatched session")
            .is_none()
    );
    assert!(
        store
            .claim(PROGRAM, &entry(true), &binding(at), "changed-scope", at)
            .expect("changed scope")
            .is_none()
    );
    assert!(
        claim(&mut store, PROGRAM, at - 1).is_none(),
        "a future cache cannot prompt"
    );
    assert!(
        claim(&mut store, PROGRAM, at + 120_001).is_none(),
        "a stale cache cannot prompt"
    );
    let report = store
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("cached report");
    assert_eq!(report.findings[0].reminders, 0);
    assert!(
        claim(&mut store, PROGRAM, at).is_some(),
        "safe refusals must not spend the durable budget"
    );
}

fn child_command(path: &Path, at: i64) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("test binary"));
    command
        .args([
            "--exact",
            "coordinator::tests::claim_process_child",
            "--ignored",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("IX_COORDINATOR_TEST_STORE", path)
        .env("IX_COORDINATOR_TEST_TIME", at.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

#[test]
#[ignore = "helper invoked only by concurrent_processes_claim_one_reminder"]
#[trace("FR-054-AC-5")]
fn claim_process_child() {
    let path =
        std::env::var_os("IX_COORDINATOR_TEST_STORE").expect("parent supplies isolated store");
    let at: i64 = std::env::var("IX_COORDINATOR_TEST_TIME")
        .expect("parent supplies clock")
        .parse()
        .expect("controlled integer clock");
    let mut store = open_test_store(Path::new(&path)).expect("open shared scratch store");
    println!(
        "COORDINATOR_CLAIM={}",
        claim(&mut store, PROGRAM, at).is_some()
    );
}

#[test]
#[trace("FR-054-AC-5")]
fn concurrent_processes_claim_one_reminder() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    drop(store);
    let first = child_command(&path, START + 10 * MINUTE)
        .spawn()
        .expect("first claimant process");
    let second = child_command(&path, START + 10 * MINUTE)
        .spawn()
        .expect("second claimant process");
    let outputs = [
        first.wait_with_output().expect("first claimant output"),
        second.wait_with_output().expect("second claimant output"),
    ];
    let mut claimed = 0;
    for output in outputs {
        assert!(
            output.status.success(),
            "claimant failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("test harness output is UTF-8");
        assert!(
            stdout.contains("COORDINATOR_CLAIM="),
            "child must execute the intended claimant test"
        );
        claimed += usize::from(stdout.contains("COORDINATOR_CLAIM=true"));
    }
    assert_eq!(
        claimed, 1,
        "one atomic SQLite transaction may spend the reminder budget"
    );
    let reopened = open_test_store(&path).expect("reopen shared scratch store");
    let report = reopened
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("cached report");
    assert_eq!(report.findings[0].reminders, 1);
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-8")]
fn long_unicode_source_diagnostics_produce_a_bounded_valid_prompt() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut faulty = observation(START, vec![lane(ClassKind::Unknown, None)], &[]);
    faulty.inventory.evidence_complete = false;
    for index in 0..4 {
        faulty
            .faults
            .insert(format!("source-{index}"), "界🙂é".repeat(1500));
    }
    let report = store
        .observe(PROGRAM, &entry(true), faulty)
        .expect("fault observation");
    assert_eq!(report.result, ResultKind::Unknown);
    let prompt = claim(&mut store, PROGRAM, START).expect("fault notification can be claimed once");
    assert!(
        prompt.len() <= 12_000,
        "long diagnostics must respect the prompt byte budget"
    );
    assert!(prompt.contains("Investigate source"));
    let persisted = store
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("cached report");
    assert!(
        persisted
            .findings
            .iter()
            .all(|finding| finding.reminders == 1)
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8")]
fn a_locked_state_write_cannot_emit_or_spend_a_reminder() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    let lock = Connection::open(&path).expect("independent writer connection");
    lock.execute_batch("BEGIN IMMEDIATE")
        .expect("hold independent write transaction");
    let result = store.claim(
        PROGRAM,
        &entry(true),
        &binding(START + 10 * MINUTE),
        REVISION,
        START + 10 * MINUTE,
    );
    assert!(
        matches!(result, Err(super::GuardError::State(_))),
        "a failed durable claim must remain a tool fault"
    );
    lock.execute_batch("ROLLBACK")
        .expect("release test transaction");
    let report = store
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("cached report");
    assert_eq!(report.findings[0].reminders, 0);
    assert!(claim(&mut store, PROGRAM, START + 10 * MINUTE).is_some());
}

#[test]
#[trace("FR-054-AC-3", "FR-054-AC-5", "FR-054-AC-6")]
fn scope_revision_changes_reset_idle_continuity_without_resetting_reminder_history() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let initial = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = initial.findings[0].id.clone();
    assert!(claim(&mut store, PROGRAM, START + 10 * MINUTE).is_some());
    let at = START + 15 * MINUTE;
    let mut changed = observation(at, vec![lane(ClassKind::Idle, Some("SWM-1"))], &[]);
    changed.scope_revision = "changed-scope-membership".into();
    let report = store
        .observe(PROGRAM, &entry(true), changed)
        .expect("changed scoped observation");
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("same unresolved obligation identity");
    assert_eq!(finding.reminders, 1);
    assert_eq!(finding.idle_since_ms, Some(at));
    assert!(
        !finding.eligible,
        "changed membership cannot inherit continuous idle evidence"
    );
    assert!(
        store
            .claim(
                PROGRAM,
                &entry(true),
                &binding(at),
                "changed-scope-membership",
                at
            )
            .expect("cooldown check")
            .is_none()
    );
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-8")]
fn refresh_attempt_invalidates_old_cache_even_when_sqlite_is_locked() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    let lock = Connection::open(&path).expect("independent writer");
    lock.execute_batch("BEGIN IMMEDIATE")
        .expect("hold SQL writer");
    let attempt = Store::begin_refresh(&path, COORDINATOR, PROGRAM)
        .expect("refresh marker does not depend on SQL writer lock");
    lock.execute_batch("ROLLBACK").expect("release writer");
    assert!(
        claim(&mut store, PROGRAM, START + 10 * MINUTE).is_none(),
        "failed refresh cannot leave an old fresh actionable cache"
    );
    store
        .observe_attempt(
            PROGRAM,
            &entry(true),
            observation(
                START + 11 * MINUTE,
                vec![lane(ClassKind::Idle, Some("SWM-1"))],
                &["SWM-99"],
            ),
            &attempt,
        )
        .expect("latest successful refresh");
    assert!(claim(&mut store, PROGRAM, START + 11 * MINUTE).is_some());
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-8")]
fn superseded_refresh_cannot_publish_or_claim_a_report() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    let first = Store::begin_refresh(&path, COORDINATOR, PROGRAM).expect("first refresh");
    let second = Store::begin_refresh(&path, COORDINATOR, PROGRAM).expect("newer refresh");
    assert_ne!(first, second);
    assert!(
        store
            .observe_attempt(
                PROGRAM,
                &entry(true),
                observation(
                    START,
                    vec![lane(ClassKind::Idle, Some("SWM-1"))],
                    &["SWM-99"]
                ),
                &first
            )
            .is_err(),
        "an older collector must not overwrite the newer collector's attempt"
    );
    store
        .observe_attempt(
            PROGRAM,
            &entry(true),
            observation(
                START,
                vec![lane(ClassKind::Idle, Some("SWM-1"))],
                &["SWM-99"],
            ),
            &second,
        )
        .expect("latest attempt remains publishable");
    assert_eq!(
        store
            .read(COORDINATOR, PROGRAM)
            .expect("read")
            .expect("report")
            .generation
            .as_deref(),
        Some(second.as_str())
    );
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-6")]
fn fresh_terminal_evidence_resolves_escalated_work_that_finished_between_polls() {
    for terminal in [
        WorkflowStateType::Completed,
        WorkflowStateType::Canceled,
        WorkflowStateType::Duplicate,
    ] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let mut store =
            open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
        let initial = mature(&mut store, PROGRAM, Some("SWM-1"));
        let id = initial.findings[0].id.clone();
        let mut at = START + 10 * MINUTE;
        for reminder in 0..3 {
            if reminder > 0 {
                advance_idle(&mut store, at, at + 15 * MINUTE, Some("SWM-1"));
                at += 15 * MINUTE;
            }
            assert!(claim(&mut store, PROGRAM, at).is_some());
        }
        let absent = store
            .observe(
                PROGRAM,
                &entry(true),
                observation(at + 5 * MINUTE, vec![lane(ClassKind::Idle, None)], &[]),
            )
            .expect("assignment absent without completion evidence");
        assert!(
            absent
                .findings
                .iter()
                .any(|finding| finding.id == id && finding.escalated),
            "dropping an assignment alone cannot clear an escalation"
        );
        let mut completed = observation(at + 10 * MINUTE, vec![lane(ClassKind::Idle, None)], &[]);
        completed
            .inventory
            .terminal_tickets
            .insert("SWM-1".into(), terminal);
        completed.inventory.member_tickets.insert("SWM-1".into());
        let resolved = store
            .observe(PROGRAM, &entry(true), completed)
            .expect("fresh terminal snapshot");
        assert_eq!(resolved.result, ResultKind::NoReadyWork);
        assert!(
            resolved.findings.iter().all(|finding| finding.id != id),
            "explicit fresh terminal state resolves work completed between polls"
        );
    }
}

#[test]
#[trace("FR-054-AC-3", "FR-054-AC-5", "FR-054-AC-6")]
fn a_new_native_idle_epoch_resets_continuity_without_resetting_reminder_count() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let initial = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = initial.findings[0].id.clone();
    assert!(claim(&mut store, PROGRAM, START + 10 * MINUTE).is_some());
    let at = START + 15 * MINUTE;
    let mut changed = lane(ClassKind::Idle, Some("SWM-1"));
    changed.idle_epoch = Some("closed-turn-2".into());
    let report = store
        .observe(PROGRAM, &entry(true), observation(at, vec![changed], &[]))
        .expect("native turn changed between samples");
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("same ticket obligation retained");
    assert_eq!(finding.reminders, 1);
    assert_eq!(finding.idle_since_ms, Some(at));
    assert!(
        !finding.eligible,
        "a new closed turn cannot inherit idle time from the previous turn"
    );
    assert!(claim(&mut store, PROGRAM, at).is_none());
}

#[test]
#[trace("FR-054-AC-1", "FR-054-AC-2", "FR-054-AC-4")]
fn a_foreign_assignment_head_is_a_source_fault_and_never_an_idle_push() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut report = None;
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        let mut sample = observation(
            at,
            vec![lane(ClassKind::Idle, Some("SWM-FOREIGN"))],
            &["SWM-99"],
        );
        sample.inventory.member_tickets.remove("SWM-FOREIGN");
        report = Some(
            store
                .observe(PROGRAM, &entry(true), sample)
                .expect("foreign head observation"),
        );
    }
    let report = report.expect("foreign head checked through idle threshold");
    assert_eq!(report.result, ResultKind::Unknown);
    assert!(!report.evidence_complete);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::SourceFault)
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.kind != ConditionKind::AssignedIdle),
        "an out-of-scope queue head cannot authorize resuming a ticket"
    );
}

#[test]
#[trace("FR-054-AC-1", "FR-054-AC-2")]
fn nonworking_undetermined_or_stalled_classes_cannot_fall_through_to_settled_no_work() {
    for class in [
        ClassKind::Unknown,
        ClassKind::Unreachable,
        ClassKind::Dead,
        ClassKind::Blocked,
        ClassKind::Loop,
        ClassKind::Stuck,
    ] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let mut store =
            open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
        let report = store
            .observe(
                PROGRAM,
                &entry(true),
                observation(START, vec![lane(class, None)], &[]),
            )
            .expect("named investigation observation");
        assert_eq!(
            report.result,
            ResultKind::Unknown,
            "{class:?} cannot be reported as settled"
        );
        assert!(!report.evidence_complete);
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.kind == ConditionKind::SourceFault)
        );
    }
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-6")]
fn fresh_terminal_evidence_resolves_assigned_work_despite_unrelated_readiness_failure() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    let mut completed = observation(
        START + 15 * MINUTE,
        vec![lane(ClassKind::Idle, Some("SWM-1"))],
        &[],
    );
    completed.inventory.evidence_complete = false;
    completed
        .inventory
        .terminal_tickets
        .insert("SWM-1".into(), crate::WorkflowStateType::Completed);
    completed
        .inventory
        .unavailable
        .push("unrelated GitHub ownership source unavailable".into());
    completed
        .faults
        .insert("github".into(), "unavailable".into());
    let report = store
        .observe(PROGRAM, &entry(true), completed)
        .expect("positive terminal and source fault coexist");
    assert_eq!(report.result, ResultKind::Unknown);
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.kind != ConditionKind::AssignedIdle),
        "a source fault cannot authorize resuming a ticket proven complete"
    );
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::SourceFault)
    );
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-6")]
fn explicit_retry_resets_only_condition_budget_and_preserves_global_cooldown() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let initial = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = initial.findings[0].id.clone();
    let at = START + 10 * MINUTE;
    assert!(claim(&mut store, PROGRAM, at).is_some());
    store
        .retry(COORDINATOR, PROGRAM, &id)
        .expect("explicit operator retry");
    let report = store
        .read(COORDINATOR, PROGRAM)
        .expect("read state")
        .expect("report");
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("condition retained");
    assert_eq!(finding.reminders, 0);
    assert!(!finding.escalated);
    assert!(
        claim(&mut store, PROGRAM, at).is_none(),
        "retry cannot bypass coordinator-wide cooldown"
    );
    advance_idle(&mut store, at, at + 15 * MINUTE, Some("SWM-1"));
    assert!(claim(&mut store, PROGRAM, at + 15 * MINUTE).is_some());
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-6")]
fn a_fresh_terminal_queue_prefix_exposes_the_next_assigned_ticket() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut report = None;
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        let mut queued = lane(ClassKind::Idle, Some("SWM-1"));
        queued.assignments = Some(vec!["SWM-1".into(), "SWM-2".into()]);
        let mut sample = observation(at, vec![queued], &[]);
        sample
            .inventory
            .terminal_tickets
            .insert("SWM-1".into(), WorkflowStateType::Completed);
        report = Some(
            store
                .observe(PROGRAM, &entry(true), sample)
                .expect("completed prefix observation"),
        );
    }
    let report = report.expect("mature remaining assignment");
    assert_eq!(report.result, ResultKind::ActionRequired);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::AssignedIdle
                && finding.ticket.as_deref() == Some("SWM-2")
                && finding.eligible)
    );
    assert_eq!(
        report.lanes[0].assignments.as_deref(),
        Some([String::from("SWM-1"), String::from("SWM-2")].as_slice()),
        "effective remaining work must not rewrite the observed relay list"
    );
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-6")]
fn a_terminal_only_queue_can_request_new_scoped_ready_work() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut report = None;
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        let mut sample = observation(at, vec![lane(ClassKind::Idle, Some("SWM-1"))], &["SWM-99"]);
        sample
            .inventory
            .terminal_tickets
            .insert("SWM-1".into(), WorkflowStateType::Completed);
        report = Some(
            store
                .observe(PROGRAM, &entry(true), sample)
                .expect("completed queue with ready work"),
        );
    }
    let report = report.expect("mature empty effective queue");
    assert_eq!(report.result, ResultKind::ActionRequired);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::NeedsAssignment && finding.eligible)
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.kind != ConditionKind::AssignedIdle),
        "a verified completed ticket is not unfinished assigned work"
    );
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-6")]
fn an_actionable_assignment_prefix_is_not_skipped_without_explicit_terminal_evidence() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut report = None;
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        let mut queued = lane(ClassKind::Idle, Some("SWM-1"));
        queued.assignments = Some(vec!["SWM-1".into(), "SWM-2".into()]);
        report = Some(
            store
                .observe(PROGRAM, &entry(true), observation(at, vec![queued], &[]))
                .expect("queue without terminal evidence"),
        );
    }
    let report = report.expect("mature original queue head");
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::AssignedIdle
                && finding.ticket.as_deref() == Some("SWM-1")
                && finding.eligible)
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.ticket.as_deref() != Some("SWM-2")),
        "absence from another source cannot silently advance the ordered assignment"
    );
}

#[test]
#[trace("FR-054-AC-22")]
fn legacy_cached_finding_without_delivery_evidence_cannot_claim() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("scratch store");
    let report = mature(&mut store, PROGRAM, Some("SWM-1"));
    assert!(report.findings[0].eligible);
    let mut legacy = serde_json::to_value(&report).expect("report json");
    legacy["inventory"]
        .as_object_mut()
        .expect("inventory")
        .remove("actionable_tickets");
    let connection = rusqlite::Connection::open(&path).expect("second connection");
    assert_eq!(
        connection
            .execute("UPDATE guard_reports SET report=?1", [legacy.to_string()])
            .expect("legacy report"),
        1
    );
    assert!(claim(&mut store, PROGRAM, report.observed_ms).is_none());
}

#[test]
#[trace("FR-054-AC-22")]
fn blocked_work_reserves_the_lane_and_only_an_actionable_successor_is_prompted() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    for step in 0..6 {
        let mut queued = lane(ClassKind::Idle, Some("SWM-1"));
        queued.assignments = Some(vec!["SWM-1".into(), "SWM-2".into()]);
        let mut sample = observation(START + step * 5 * MINUTE, vec![queued], &["SWM-3"]);
        sample.inventory.actionable_tickets.remove("SWM-1");
        if step < 3 {
            sample.inventory.actionable_tickets.remove("SWM-2");
        }
        let report = store
            .observe(PROGRAM, &entry(true), sample)
            .expect("guard observation");
        if step < 3 {
            assert!(
                report.findings.is_empty(),
                "open assignments reserve the lane"
            );
        } else if step == 5 {
            assert_eq!(report.findings.len(), 1);
            assert_eq!(report.findings[0].ticket.as_deref(), Some("SWM-2"));
            assert!(report.findings[0].eligible);
        }
    }
}

#[test]
#[trace("FR-054-AC-3", "FR-054-AC-10")]
fn fresh_authoritative_idle_proof_survives_the_existing_thirty_minute_cadence() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    observe_idle(&mut store, PROGRAM, START, Some("SWM-1"));
    let mut current = lane(ClassKind::Idle, Some("SWM-1"));
    current.idle_proven_since_ms = Some(START);
    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START + 30 * MINUTE, vec![current], &[]),
        )
        .expect("fresh authoritative proof");
    assert_eq!(report.result, ResultKind::ActionRequired);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::AssignedIdle && finding.eligible)
    );
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-10")]
fn inventory_expiry_at_parallel_collection_completion_never_promotes_a_staffing_action() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    let at = START + 30 * MINUTE;
    let mut current = lane(ClassKind::Idle, None);
    current.idle_proven_since_ms = Some(START);
    let mut expired = observation(at, vec![current], &["SWM-99"]);
    expired.inventory.observed_ms = at - 121_000;
    let report = store
        .observe(PROGRAM, &entry(true), expired)
        .expect("expired proof");
    assert_eq!(report.result, ResultKind::Unknown);
    assert!(report.inventory.ready.is_empty());
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.kind != ConditionKind::NeedsAssignment || !finding.eligible)
    );
}

#[test]
#[trace("FR-054-AC-4", "FR-054-AC-10")]
fn known_ready_candidate_remains_actionable_when_an_unrelated_candidate_is_unknown() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    let at = START + 30 * MINUTE;
    let mut current = lane(ClassKind::Idle, None);
    current.idle_proven_since_ms = Some(START);
    let mut partial = observation(at, vec![current], &["SWM-99"]);
    partial.inventory.evidence_complete = false;
    partial.faults.insert(
        "scope_inventory".into(),
        "SWM-OTHER candidate ownership unknown".into(),
    );
    let report = store
        .observe(PROGRAM, &entry(true), partial)
        .expect("positive and unknown evidence");
    assert!(!report.evidence_complete);
    assert_eq!(report.result, ResultKind::ActionRequired);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.kind == ConditionKind::NeedsAssignment && finding.eligible)
    );
}

const GONE: &str = "draco:qsl:gone";

fn source_faults(report: &Report) -> Vec<&Finding> {
    report
        .findings
        .iter()
        .filter(|finding| finding.kind == ConditionKind::SourceFault)
        .collect()
}

fn stored_lanes(path: &Path) -> Vec<String> {
    let connection = Connection::open(path).expect("inspect stored conditions");
    let mut statement = connection
        .prepare("SELECT finding FROM guard_conditions WHERE coordinator=?1 AND program=?2")
        .expect("conditions query");
    statement
        .query_map(rusqlite::params![COORDINATOR, PROGRAM], |row| {
            row.get::<_, String>(0)
        })
        .expect("conditions rows")
        .map(|row| {
            let finding: Finding =
                serde_json::from_str(&row.expect("condition row")).expect("typed condition");
            finding.lane
        })
        .collect()
}

fn insert_legacy_fault(path: &Path, id: &str, source: &str, reminders: u32) {
    let finding = Finding {
        id: id.into(),
        lane: source.into(),
        kind: ConditionKind::SourceFault,
        ticket: None,
        action: format!("Investigate source {source}: legacy"),
        idle_since_ms: None,
        reminders,
        next_prompt_ms: None,
        escalated: false,
        eligible: true,
        suppressed: None,
    };
    Connection::open(path)
        .expect("legacy writer")
        .execute(
            "INSERT INTO guard_conditions(coordinator,program,id,finding) VALUES(?1,?2,?3,?4)",
            rusqlite::params![
                COORDINATOR,
                PROGRAM,
                id,
                serde_json::to_string(&finding).expect("legacy finding")
            ],
        )
        .expect("insert legacy condition");
}

fn dead_lane_observation(at: i64) -> Observation {
    let mut dead = lane(ClassKind::Unknown, None);
    dead.unavailable = Some("pane exited 40 minutes ago".into());
    let mut sample = observation(at, vec![dead], &[]);
    sample.inventory.evidence_complete = false;
    for (source, reason) in [
        ("lane", "pane exited 40 minutes ago"),
        ("fleet.activity", "activity source unreadable"),
        ("relay.activity", "relay heartbeat missing"),
    ] {
        sample
            .faults
            .insert(format!("{source}:{LANE}"), reason.into());
    }
    sample
        .faults
        .insert("probe:workers:draco".into(), "worker probe failed".into());
    sample
}

#[test]
#[trace("FR-054-AC-2", "FR-054-AC-13")]
fn missing_inventory_does_not_replace_a_dead_lane_diagnostic() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    let mut sample = dead_lane_observation(START);
    sample.lanes[0].class = ClassKind::Dead;
    sample.lanes[0].assignments = Some(vec!["SWM-5".into()]);
    sample
        .faults
        .insert("inventory".into(), "local allocation hold".into());
    let report = store
        .observe(PROGRAM, &entry(true), sample)
        .expect("dead lane and source failure observation");
    assert_eq!(report.result, ResultKind::Unknown);
    assert!(
        report.lanes[0]
            .unavailable
            .as_deref()
            .unwrap()
            .contains("pane exited")
    );
    assert!(source_faults(&report).iter().any(|fault| {
        fault.lane == "inventory" && fault.action.contains("local allocation hold")
    }));
}

#[test]
#[trace("FR-054-AC-13")]
fn one_lane_condition_groups_every_lane_fault_and_keeps_the_fleet_reason() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    let report = store
        .observe(PROGRAM, &entry(true), dead_lane_observation(START))
        .expect("dead lane observation");
    let faults = source_faults(&report);
    assert_eq!(
        faults.len(),
        2,
        "one lane condition and one host probe condition: {faults:?}"
    );
    let lane_fault = faults
        .iter()
        .find(|finding| finding.lane == LANE)
        .expect("grouped lane condition");
    assert!(
        lane_fault
            .action
            .starts_with(&format!("Investigate lane {LANE}: ")),
        "{}",
        lane_fault.action
    );
    for expected in [
        format!("fleet.activity:{LANE}: activity source unreadable"),
        format!("relay.activity:{LANE}: relay heartbeat missing"),
        format!("lane:{LANE}: lane requires investigation: Unknown (pane exited 40 minutes ago)"),
    ] {
        assert!(
            lane_fault.action.contains(&expected),
            "{}",
            lane_fault.action
        );
    }
    assert!(
        lane_fault
            .action
            .ends_with("; do not push work using unavailable evidence")
    );
    assert!(
        faults
            .iter()
            .any(|finding| finding.lane == "probe:workers:draco")
    );
}

#[test]
#[trace("FR-054-AC-13")]
fn the_lane_unavailable_detail_is_kept_when_no_fleet_fault_was_recorded() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    let mut dead = lane(ClassKind::Dead, None);
    dead.unavailable = Some("session ended".into());
    let report = store
        .observe(PROGRAM, &entry(true), observation(START, vec![dead], &[]))
        .expect("dead lane observation");
    let lane_fault = source_faults(&report)
        .into_iter()
        .find(|finding| finding.lane == LANE)
        .expect("lane condition");
    assert!(
        lane_fault
            .action
            .contains("lane requires investigation: Dead (session ended)"),
        "{}",
        lane_fault.action
    );
}

#[test]
#[trace("FR-054-AC-13")]
fn legacy_per_source_rows_for_a_scoped_lane_are_deleted() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("store");
    let legacy = format!("fleet.activity:{LANE}");
    insert_legacy_fault(&path, "legacy-per-source", &legacy, 2);
    let report = store
        .observe(PROGRAM, &entry(true), dead_lane_observation(START))
        .expect("dead lane observation");
    assert!(
        report.findings.iter().all(|finding| finding.lane != legacy),
        "legacy per-source condition must not be reported"
    );
    let lanes = stored_lanes(&path);
    assert!(!lanes.contains(&legacy), "{lanes:?}");
    let grouped = source_faults(&report)
        .into_iter()
        .find(|finding| finding.lane == LANE)
        .expect("grouped condition");
    assert_eq!(
        grouped.reminders, 0,
        "the grouped condition has one new budget"
    );
}

#[test]
#[trace("FR-054-AC-6", "FR-054-AC-13")]
fn a_source_fault_escalates_after_one_claim_and_is_not_prompted_again() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    store
        .observe(PROGRAM, &entry(true), dead_lane_observation(START))
        .expect("dead lane observation");
    let prompt = claim(&mut store, PROGRAM, START).expect("first source-fault prompt");
    assert!(prompt.contains("reported once; it stays open in `ix-board coordinator check`"));
    assert!(prompt.contains(
        "These are evidence faults: route each once to its owner; do not push work on them."
    ));
    assert!(!prompt.contains("Take one bounded action"));
    let later = START + 20 * MINUTE;
    let report = store
        .observe(PROGRAM, &entry(true), dead_lane_observation(later))
        .expect("fault persists");
    for finding in source_faults(&report) {
        assert_eq!(finding.reminders, 1);
        assert!(finding.escalated);
        assert_eq!(finding.suppressed.as_deref(), Some("escalated"));
    }
    assert!(
        claim(&mut store, PROGRAM, later).is_none(),
        "an escalated source fault is not prompted again"
    );
}

#[test]
#[trace("FR-054-AC-6")]
fn staffing_prompts_keep_the_bounded_action_sentence_and_budget() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    mature(&mut store, PROGRAM, Some("SWM-1"));
    let prompt = claim(&mut store, PROGRAM, START + 10 * MINUTE).expect("staffing prompt");
    assert!(prompt.contains("Take one bounded action for these findings"));
    assert!(!prompt.contains("These are evidence faults"));
    let report = store
        .read(COORDINATOR, PROGRAM)
        .expect("read")
        .expect("report");
    assert!(
        report.findings.iter().all(|finding| !finding.escalated),
        "staffing findings keep the three-reminder budget"
    );
}

#[test]
#[trace("FR-054-AC-13")]
fn conditions_for_lanes_that_left_the_scope_are_pruned() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("store");
    let mut gone = lane(ClassKind::Unknown, None);
    gone.lane = GONE.into();
    let mut before = observation(START, vec![lane(ClassKind::Working, None), gone], &[]);
    before
        .faults
        .insert("probe:workers:draco".into(), "worker probe failed".into());
    let report = store
        .observe(PROGRAM, &entry(true), before)
        .expect("two-lane observation");
    assert!(
        source_faults(&report)
            .iter()
            .any(|finding| finding.lane == GONE)
    );
    insert_legacy_fault(&path, "legacy-gone", &format!("relay.activity:{GONE}"), 3);
    let mut after = observation(
        START + 5 * MINUTE,
        vec![lane(ClassKind::Working, None)],
        &[],
    );
    after.inventory.evidence_complete = false;
    let report = store
        .observe(PROGRAM, &entry(true), after)
        .expect("narrowed scope observation");
    assert!(
        report
            .findings
            .iter()
            .all(|finding| !finding.lane.ends_with(GONE)),
        "{:?}",
        report.findings
    );
    let lanes = stored_lanes(&path);
    assert!(lanes.iter().all(|lane| !lane.ends_with(GONE)), "{lanes:?}");
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.lane == "probe:workers:draco"
                && finding.suppressed.as_deref() == Some("recovery_unverified")),
        "a non-lane source condition is not pruned"
    );
}

#[test]
#[trace("FR-054-AC-13")]
fn staffing_conditions_for_an_unrelated_lane_that_left_the_scope_are_pruned() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let path = directory.path().join("guard.sqlite3");
    let mut store = open_test_store(&path).expect("store");
    let foreign = "titan:fsl:code";
    let mut dropped = lane(ClassKind::Idle, Some("SWM-1"));
    dropped.lane = foreign.into();
    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START, vec![lane(ClassKind::Working, None), dropped], &[]),
        )
        .expect("two-lane observation");
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.lane == foreign && finding.kind == ConditionKind::AssignedIdle)
    );
    let mut after = observation(
        START + 5 * MINUTE,
        vec![lane(ClassKind::Working, None)],
        &[],
    );
    after.inventory.evidence_complete = false;
    let report = store
        .observe(PROGRAM, &entry(true), after)
        .expect("narrowed scope observation");
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.lane != foreign),
        "{:?}",
        report.findings
    );
    assert!(!stored_lanes(&path).iter().any(|lane| lane == foreign));
}

#[test]
#[trace("FR-054-AC-6", "FR-054-AC-13")]
fn an_escalated_lane_group_survives_changing_member_sources() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    store
        .observe(PROGRAM, &entry(true), dead_lane_observation(START))
        .expect("dead lane observation");
    assert!(claim(&mut store, PROGRAM, START).is_some());
    let later = START + 20 * MINUTE;
    let mut changed = observation(later, vec![lane(ClassKind::Working, None)], &[]);
    changed.inventory.evidence_complete = false;
    changed.faults.insert(
        format!("relay.activity:{LANE}"),
        "relay heartbeat missing".into(),
    );
    changed.faults.insert(
        format!("IDLE_EPOCH:{}", LANE.to_uppercase()),
        "native idle epoch unavailable".into(),
    );
    let report = store
        .observe(PROGRAM, &entry(true), changed)
        .expect("changed member sources");
    let lane_faults = source_faults(&report)
        .into_iter()
        .filter(|finding| finding.lane.to_lowercase().ends_with(LANE))
        .collect::<Vec<_>>();
    assert_eq!(lane_faults.len(), 1, "{lane_faults:?}");
    let group = lane_faults[0];
    assert_eq!(group.lane, LANE);
    assert_eq!(group.reminders, 1);
    assert!(group.escalated);
    assert_eq!(group.suppressed.as_deref(), Some("escalated"));
    assert!(group.action.contains(&format!(
        "IDLE_EPOCH:{}: native idle epoch unavailable",
        LANE.to_uppercase()
    )));
    assert!(!group.action.contains("lane requires investigation"));
    assert!(claim(&mut store, PROGRAM, later).is_none());
}

const OTHER_LANE: &str = "draco:qsl:review";

fn pause(lane: &str) -> relay_work_wire::LanePauseRecord {
    relay_work_wire::LanePauseRecord {
        lane: lane.into(),
        until_ms: Some(START + 600 * MINUTE),
        reason: Some("quota resets at 18:00".into()),
        by: COORDINATOR.into(),
        at_ms: START,
    }
}

fn paused_lane(ticket: Option<&str>) -> LaneObservation {
    LaneObservation {
        class: ClassKind::Paused,
        pause: Some(pause(LANE)),
        idle_epoch: None,
        ..lane(ClassKind::Paused, ticket)
    }
}

fn working_other() -> LaneObservation {
    LaneObservation {
        lane: OTHER_LANE.into(),
        ..lane(ClassKind::Working, Some("SWM-2"))
    }
}

#[test]
#[trace("FR-054-AC-16")]
fn a_paused_lane_is_parked_with_no_findings_and_left_out_of_completeness_and_waiting() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut sample = observation(
        START,
        vec![paused_lane(Some("SWM-1")), working_other()],
        &[],
    );
    for source in ["lane", "relay.receipts", "probe:turn"] {
        sample
            .faults
            .insert(format!("{source}:{LANE}"), "paused lane evidence".into());
    }
    let report = store
        .observe(PROGRAM, &entry(true), sample)
        .expect("paused observation");
    assert!(report.findings.is_empty(), "{:?}", report.findings);
    assert!(report.evidence_complete);
    assert_eq!(report.result, ResultKind::Waiting);
    assert_eq!(report.parked, vec![pause(LANE)]);
    assert_eq!(
        report.scope_revision, REVISION,
        "pausing does not change the scope"
    );
    let parked = report
        .lanes
        .iter()
        .find(|observed| observed.lane == LANE)
        .expect("parked lane still listed");
    assert_eq!(parked.assignments, Some(vec!["SWM-1".to_owned()]));
    assert!(parked.unavailable.is_none());
}

#[test]
#[trace("FR-054-AC-16")]
fn a_finding_held_while_its_lane_is_paused_keeps_its_reminder_budget() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let matured = mature(&mut store, PROGRAM, Some("SWM-1"));
    let id = matured.findings[0].id.clone();
    let at = START + 10 * MINUTE;
    assert!(claim(&mut store, PROGRAM, at).is_some());
    let paused = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(
                at + 5 * MINUTE,
                vec![paused_lane(Some("SWM-1"))],
                &["SWM-99"],
            ),
        )
        .expect("paused observation");
    assert!(paused.findings.is_empty());
    assert!(claim(&mut store, PROGRAM, at + 30 * MINUTE).is_none());
    let resumed = observe_idle(&mut store, PROGRAM, at + 35 * MINUTE, Some("SWM-1"));
    let finding = resumed
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .expect("held finding returns after the pause");
    assert_eq!(finding.reminders, 1);
}

#[test]
#[trace("FR-054-AC-17", "FR-055-AC-7")]
fn an_out_of_scope_observed_ticket_is_named_in_the_finding_without_new_blocking() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let check = "out_of_scope: observed ticket SWM-7 is outside the lane scope ticket:SWM-1";
    let outside = |at: i64| {
        let mut idle = lane(ClassKind::Idle, Some("SWM-1"));
        idle.out_of_scope = Some(check.to_owned());
        observation(at, vec![idle], &["SWM-99"])
    };
    store
        .observe(PROGRAM, &entry(true), outside(START))
        .expect("first");
    let report = store
        .observe(PROGRAM, &entry(true), outside(START + 10 * MINUTE))
        .expect("mature");
    assert_eq!(report.lanes[0].out_of_scope.as_deref(), Some(check));
    assert_eq!(report.findings.len(), 1);
    assert!(report.findings[0].action.ends_with(check));
    assert_eq!(report.result, ResultKind::ActionRequired);

    let inside = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(
                START + 15 * MINUTE,
                vec![lane(ClassKind::Idle, Some("SWM-1"))],
                &["SWM-99"],
            ),
        )
        .expect("inside");
    assert!(!inside.findings[0].action.contains("out_of_scope"));
}

#[test]
#[trace("FR-054-AC-19", "FR-019-AC-8")]
fn guard_reads_its_program_from_the_relay_and_refuses_program_tables() {
    let directory = tempfile::tempdir().unwrap();
    let program: crate::program_review::ProgramScope = serde_json::from_value(serde_json::json!({
        "version": 1,
        "program": "QSL",
        "enforce": true,
        "coordinator": "host-a:QSL:Arch",
        "lanes": [{"address": "host-b:QSL:lane-1"}]
    }))
    .unwrap();
    let programs = crate::program_registry::Programs::of([program.clone()]);
    let state = directory.path().join("guard.sqlite3");
    let text = format!(
        "[coordinator]\nstate_path = {:?}\n",
        state.display().to_string()
    );
    let file: toml::Value = toml::from_str(&text).unwrap();
    let (config, name, entry) = super::load_from(Some(&file), &programs, "QSL").unwrap();
    assert_eq!(config.state_path, state);
    assert_eq!(name, "qsl");
    assert_eq!(entry.coordinator, "host-a:qsl:arch");
    assert_eq!(entry.scope.report_revision(), program.report_revision());
    assert!(entry.enforce);
    for table in [
        "[coordinator.programs.QSL]\ncoordinator = \"host-a:QSL:arch\"\n",
        "[programs.QSL]\nscope = \"/x.toml\"\n",
    ] {
        let old: toml::Value = toml::from_str(&format!("{text}{table}")).unwrap();
        let message = super::load_from(Some(&old), &programs, "QSL")
            .unwrap_err()
            .to_string();
        assert!(
            message.contains("was removed") && message.contains("programs live in the relay"),
            "{message}"
        );
    }
    let bare =
        crate::program_registry::Programs::of([crate::program_review::ProgramScope::new("QSL")]);
    let message = super::load_from(Some(&file), &bare, "QSL")
        .unwrap_err()
        .to_string();
    assert!(message.contains("`coordinator`"), "{message}");
}

#[test]
#[trace("FR-054-AC-20", "FR-057-AC-7")]
fn binding_edits_invalidate_cached_findings_without_changing_membership() {
    use crate::program_review::{DutyBinding, DutyRole, LaneRef, ProgramScope, ServiceRequest};
    let mut scope = ProgramScope::new("qsl");
    for address in [LANE, "draco:qsl:test"] {
        scope.lanes.push(LaneRef {
            address: address.into(),
            slots: None,
            binding: None,
        });
    }
    let guard = scope.guard_revision();
    let membership = scope.membership_revision();
    let unbound = scope.report_revision();
    scope.lanes[0].binding = Some(DutyBinding {
        domain: "agent-ix/example".into(),
        role: DutyRole::CodeLead,
        request: Some(ServiceRequest {
            id: "driver".into(),
            ticket: "QSL-4419".into(),
            scope_set_at_ms: START,
            pr: Some(5655),
        }),
    });
    let original = scope.report_revision();
    assert_ne!(original, unbound);
    scope.lanes.reverse();
    assert_eq!(original, scope.report_revision());
    scope.lanes[1]
        .binding
        .as_mut()
        .unwrap()
        .request
        .as_mut()
        .unwrap()
        .pr = Some(5697);
    let replacement = scope.report_revision();
    assert_ne!(original, replacement);
    scope.lanes[1].binding.as_mut().unwrap().request = None;
    let withdrawn = scope.report_revision();
    assert_ne!(withdrawn, replacement);
    assert_ne!(withdrawn, unbound);
    assert_eq!(guard, scope.guard_revision());
    assert_eq!(membership, scope.membership_revision());

    let dir = tempfile::tempdir().unwrap();
    let mut store = open_test_store(&dir.path().join("guard.sqlite3")).unwrap();
    let at = START + 15 * MINUTE;
    for time in [START, START + 5 * MINUTE, START + 10 * MINUTE, at] {
        let mut observed = observation(time, vec![lane(ClassKind::Idle, Some("QSL-4419"))], &[]);
        observed.scope_revision = replacement.clone();
        store.observe(PROGRAM, &entry(true), observed).unwrap();
    }
    assert!(
        store
            .claim(PROGRAM, &entry(true), &binding(at), &withdrawn, at)
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .claim(PROGRAM, &entry(true), &binding(at), &replacement, at)
            .unwrap()
            .is_some()
    );
}

#[test]
#[trace("FR-054-AC-20", "FR-054-AC-18")]
fn membership_edits_reset_the_cached_report_and_idle_runs() {
    use crate::program_review::ProgramScope;
    let scope = |extra: &str| -> ProgramScope {
        toml::from_str(&format!(
            "version = 1\nprogram = \"EXAMPLE\"\nlinear_team = \"EX\"\ncoordinator = \"host-a:team:lead\"\n\
             [[repos]]\n\
             name = \"example-org/example\"\npurpose = \"example\"\n\n[[lanes]]\n\
             address = \"host-b:team:lane-1\"\n\
             [scope]\nset_by = \"a:b:c\"\nset_at_ms = 0\n\
             [[scope.refs]]\nkind = \"project\"\nid = \"p-1\"\n{extra}"
        ))
        .expect("example scope")
    };
    let before = scope("");
    let after = scope("[[scope.refs]]\nkind = \"project\"\nid = \"p-2\"\n");
    assert_eq!(before.guard_revision(), after.guard_revision());
    assert_ne!(before.report_revision(), after.report_revision());

    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let at_revision = |at: i64, revision: &str| {
        let mut observed = observation(at, vec![lane(ClassKind::Idle, Some("SWM-1"))], &[]);
        observed.scope_revision = revision.to_owned();
        observed
    };
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        store
            .observe(
                PROGRAM,
                &entry(true),
                at_revision(at, &before.report_revision()),
            )
            .expect("scoped observation");
    }
    let at = START + 15 * MINUTE;
    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            at_revision(at, &after.report_revision()),
        )
        .expect("observation after a membership edit");
    let finding = &report.findings[0];
    assert_eq!(finding.idle_since_ms, Some(at));
    assert!(!finding.eligible, "a membership edit restarts the idle run");
    assert!(
        store
            .claim(
                PROGRAM,
                &entry(true),
                &binding(at),
                &before.report_revision(),
                at
            )
            .expect("claim check")
            .is_none(),
        "a report cached under the old membership is not valid for the new one"
    );
}

#[test]
#[trace("FR-059-AC-5", "FR-054-AC-22")]
fn fleet_signals_coordinator_respects_duty_request_and_relay_backlog() {
    use crate::fleet::signals::{Continuation, RelayInput, Signals};
    let directory = tempfile::tempdir().unwrap();
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).unwrap();
    let mut worker = lane(ClassKind::Idle, None);
    worker.idle_proven_since_ms = Some(START);
    let mut signals = Signals {
        turn_open: Some(false),
        request_only: true,
        relay_input: Some(RelayInput {
            queued: 0,
            in_flight: 0,
            oldest_sent_at_ms: None,
        }),
        continuation: Some(Continuation {
            worker_reconciliation: vec![],
            status: "AVAILABLE".into(),
            ticket: None,
            action: None,
            subject: None,
            gaps: vec![],
            ..Default::default()
        }),
        ..Default::default()
    };
    worker.signals = Some(signals.clone());
    let mut observe = |at, worker| {
        store
            .observe(
                PROGRAM,
                &entry(true),
                observation(at, vec![worker], &["SWM-99"]),
            )
            .unwrap()
    };
    let at = START + 30 * MINUTE;
    assert!(observe(at, worker.clone()).findings.is_empty());
    worker.assignments = Some(vec!["QSL-4419".into(), "QSL-4462".into()]);
    signals.continuation = Some(Continuation {
        worker_reconciliation: vec![],
        status: "CONTINUE".into(),
        ticket: Some("QSL-4462".into()),
        action: Some("REVIEW".into()),
        subject: Some("5702".into()),
        gaps: vec![],
        ..Default::default()
    });
    signals.relay_input.as_mut().unwrap().queued = 1;
    worker.signals = Some(signals.clone());
    assert!(observe(at + MINUTE, worker.clone()).findings.is_empty());
    signals.relay_input.as_mut().unwrap().queued = 0;
    worker.signals = Some(signals);
    let result = observe(at + 2 * MINUTE, worker);
    assert_eq!(result.findings[0].ticket.as_deref(), Some("QSL-4462"));
    assert!(result.findings[0].action.contains("REVIEW"));
}

fn blocks_lane(class: ClassKind, ticket: Option<&str>) -> LaneObservation {
    LaneObservation {
        lane: "host-a:prog:lane-1".into(),
        ..lane(class, ticket)
    }
}

fn blocks_observation(at: i64, lane: LaneObservation) -> Observation {
    Observation {
        assignment: crate::program_review::AssignmentMode::Blocks,
        ..observation(at, vec![lane], &[])
    }
}

#[test]
#[trace("FR-054-AC-23")]
fn blocks_mode_staffs_an_idle_unassigned_lane_without_a_ready_queue() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let mut report = None;
    for at in [START, START + 5 * MINUTE, START + 10 * MINUTE] {
        report = Some(
            store
                .observe(
                    PROGRAM,
                    &entry(true),
                    blocks_observation(at, blocks_lane(ClassKind::Idle, None)),
                )
                .expect("blocks observation"),
        );
    }
    let report = report.expect("observed");
    assert_ne!(report.result, ResultKind::NoReadyWork);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.kind == ConditionKind::NeedsAssignment)
        .expect("an idle unassigned lane needs a Block");
    assert!(finding.eligible, "suppressed: {:?}", finding.suppressed);
    assert!(finding.action.contains("--block"), "{}", finding.action);
    assert!(!finding.action.contains("ready candidates"));
    let prompt = claim(&mut store, PROGRAM, START + 10 * MINUTE)
        .expect("the staffing finding is delivered with an empty ready queue");
    assert!(prompt.contains("host-a:prog:lane-1"), "{prompt}");

    let assigned = store
        .observe(
            PROGRAM,
            &entry(true),
            blocks_observation(
                START + 15 * MINUTE,
                blocks_lane(ClassKind::Idle, Some("PROG-1")),
            ),
        )
        .expect("assigned observation");
    assert!(
        assigned
            .findings
            .iter()
            .all(|finding| finding.kind != ConditionKind::NeedsAssignment),
        "a lane holding a scope no longer needs assignment"
    );
}

#[test]
#[trace("FR-054-AC-23")]
fn ready_queue_mode_keeps_no_ready_work_for_the_same_lane() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store =
        open_test_store(&directory.path().join("guard.sqlite3")).expect("scratch store");
    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(START, vec![blocks_lane(ClassKind::Idle, None)], &[]),
        )
        .expect("ready queue observation");
    assert_eq!(report.result, ResultKind::NoReadyWork);
    assert!(report.findings.is_empty());
}

#[test]
#[trace("FR-054-AC-24")]
fn a_lane_is_judged_on_its_own_evidence_and_unknown_needs_an_unparked_gap_with_nothing_actionable()
{
    let directory = tempfile::tempdir().expect("scratch directory");
    let mut store = open_test_store(&directory.path().join("guard.sqlite3")).expect("store");
    let at = START + 30 * MINUTE;
    let other = |class, paused: bool| {
        let mut other = lane(class, Some("SWM-2"));
        other.lane = "host-b:qsl:code".into();
        other.unavailable = Some("host-b probe failed".into());
        other.pause = paused.then(|| pause("host-b:qsl:code"));
        other
    };

    let mut idle = lane(ClassKind::Idle, None);
    idle.lane = "host-a:qsl:code".into();
    idle.idle_proven_since_ms = Some(START);
    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(
                at,
                vec![idle, other(ClassKind::Working, false)],
                &["SWM-99"],
            ),
        )
        .expect("another host's gap");
    assert_eq!(report.result, ResultKind::ActionRequired);
    assert!(report.findings.iter().any(|finding| {
        finding.kind == ConditionKind::NeedsAssignment
            && finding.eligible
            && finding.lane == "host-a:qsl:code"
    }));

    let mut working = lane(ClassKind::Working, Some("SWM-1"));
    working.lane = "host-a:qsl:code".into();
    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(
                at + MINUTE,
                vec![working.clone(), other(ClassKind::Working, false)],
                &[],
            ),
        )
        .expect("an unparked gap, nothing actionable");
    assert_eq!(report.result, ResultKind::Unknown);

    let report = store
        .observe(
            PROGRAM,
            &entry(true),
            observation(
                at + 2 * MINUTE,
                vec![working, other(ClassKind::Working, true)],
                &[],
            ),
        )
        .expect("a parked gap");
    assert_ne!(report.result, ResultKind::Unknown);
}

fn scoped_collection() -> Program {
    let mut program = entry(true);
    program
        .scope
        .lanes
        .push(serde_json::from_value(serde_json::json!({"address":LANE,"slots":1})).unwrap());
    program
}
fn scoped_cut(program: &Program, at: i64) -> Observation {
    let mut cut = observation(at, vec![lane(ClassKind::Idle, None)], &[]);
    cut.scope_revision = program.scope.report_revision();
    cut
}

#[test]
#[trace("FR-054-AC-8", "FR-054-AC-25")]
fn observation_join_has_one_worker_and_one_immutable_cut() {
    use super::store::Collection;
    use std::time::Duration;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("guard.db");
    let mut owner = Store::open(&path).unwrap();
    let mut other = Store::open(&path).unwrap();
    let program = scoped_collection();
    let bound = Duration::from_secs(10);
    let Collection::Start(id) = owner.collection(&program, PROGRAM, "check", bound).unwrap() else {
        panic!()
    };
    assert_eq!(
        other.collection(&program, PROGRAM, "check", bound).unwrap(),
        Collection::Join(id.clone())
    );
    owner.collecting(&id, &program, PROGRAM).unwrap();
    assert!(other.collecting(&id, &program, PROGRAM).is_err());
    let cut = scoped_cut(&program, super::now_ms());
    let mut partial = cut.clone();
    partial.lanes.clear();
    assert!(owner.seal(&id, &program, PROGRAM, &partial).is_err());
    owner.seal(&id, &program, PROGRAM, &cut).unwrap();
    assert!(other.seal(&id, &program, PROGRAM, &cut).is_err());
    assert!(
        owner
            .observe_attempt(PROGRAM, &program, partial, &id)
            .is_err()
    );
    let report = owner.observe_attempt(PROGRAM, &program, cut, &id).unwrap();
    let joined = other.joined(&id, bound).unwrap();
    assert_eq!(
        serde_json::to_value(&report).unwrap(),
        serde_json::to_value(joined).unwrap()
    );
    assert_eq!(
        other
            .read_current(COORDINATOR, PROGRAM)
            .unwrap()
            .unwrap()
            .generation,
        Some(id)
    );
}

#[test]
#[trace("FR-054-AC-8", "FR-054-AC-25")]
fn observation_distinct_deadline_or_kind_keeps_older_result_without_overwrite() {
    use super::store::Collection;
    use std::time::Duration;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("guard.db");
    let mut store = Store::open(&path).unwrap();
    let program = scoped_collection();
    let bound = Duration::from_secs(10);
    let Collection::Start(old) = store.collection(&program, PROGRAM, "check", bound).unwrap()
    else {
        panic!()
    };
    let Collection::Start(early) = store
        .collection(&program, PROGRAM, "check", bound / 2)
        .unwrap()
    else {
        panic!()
    };
    store.failed(&early).unwrap();
    assert!(store.joined(&early, bound).is_err());
    let Collection::Start(new) = store.collection(&program, PROGRAM, "hook", bound).unwrap() else {
        panic!()
    };
    let now = super::now_ms();
    for (id, at) in [(&new, now), (&old, now - 1)] {
        store.collecting(id, &program, PROGRAM).unwrap();
        let cut = scoped_cut(&program, at);
        store.seal(id, &program, PROGRAM, &cut).unwrap();
        let report = store.observe_attempt(PROGRAM, &program, cut, id).unwrap();
        assert_eq!(report.observed_ms, at);
        assert_eq!(store.joined(id, bound).unwrap().observed_ms, at);
    }
    assert_eq!(
        store
            .read_current(COORDINATOR, PROGRAM)
            .unwrap()
            .unwrap()
            .generation,
        Some(new)
    );
}

#[test]
#[trace("FR-054-AC-8")]
fn observation_publication_failure_preserves_caller_result_and_old_pointer() {
    use super::store::Collection;
    use std::time::Duration;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("guard.db");
    let mut store = Store::open(&path).unwrap();
    let program = scoped_collection();
    let now = super::now_ms();
    store
        .observe(PROGRAM, &program, scoped_cut(&program, now - 1))
        .unwrap();
    let bound = Duration::from_secs(10);
    let Collection::Start(id) = store.collection(&program, PROGRAM, "check", bound).unwrap() else {
        panic!()
    };
    store.collecting(&id, &program, PROGRAM).unwrap();
    let prior = now - 1;
    let now = super::now_ms();
    let cut = scoped_cut(&program, now);
    store.seal(&id, &program, PROGRAM, &cut).unwrap();
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TRIGGER deny_publish BEFORE UPDATE ON guard_reports BEGIN SELECT RAISE(ABORT,'publication unavailable'); END;").unwrap();
    assert_eq!(
        store
            .observe_attempt(PROGRAM, &program, cut, &id)
            .unwrap()
            .observed_ms,
        now
    );
    assert_eq!(store.joined(&id, bound).unwrap().observed_ms, now);
    assert_eq!(
        store
            .read(COORDINATOR, PROGRAM)
            .unwrap()
            .unwrap()
            .observed_ms,
        prior
    );
    assert_eq!(
        db.query_row(
            "SELECT decision FROM guard_collections WHERE generation=?1",
            [id],
            |row| row.get::<_, String>(0)
        )
        .unwrap(),
        "failed"
    );
}

#[test]
#[trace("FR-054-AC-29", "FR-1570-AC-4")]
fn governed_lost_roster_is_sealed_but_foreign_lanes_are_refused() {
    use super::store::Collection;
    let directory = tempfile::tempdir().unwrap();
    let mut store = Store::open(&directory.path().join("guard.db")).unwrap();
    let mut program = scoped_collection();
    program.scope.owner_tip = Some("protected".into());
    let Collection::Start(id) = store
        .collection(
            &program,
            PROGRAM,
            "check",
            std::time::Duration::from_secs(10),
        )
        .unwrap()
    else {
        panic!()
    };
    store.collecting(&id, &program, PROGRAM).unwrap();
    let mut cut = scoped_cut(&program, super::now_ms());
    cut.lanes[0].lane = "foreign:other:lane".into();
    assert!(store.seal(&id, &program, PROGRAM, &cut).is_err());
    cut.lanes.clear();
    store.seal(&id, &program, PROGRAM, &cut).unwrap();
    let report = store.observe_attempt(PROGRAM, &program, cut, &id).unwrap();
    assert_eq!(report.result, ResultKind::Unknown);
    assert_eq!(
        report.inventory.unavailable.first().map(String::as_str),
        Some("RosterUnavailable")
    );
    assert!(!report.evidence_complete);
}

pub(crate) fn published_pass_fixture(scope: &crate::program_review::ProgramScope) -> Report {
    published_activity(scope, None)
}

pub(crate) fn published_activity(
    scope: &crate::program_review::ProgramScope,
    observed: Option<LaneObservation>,
) -> Report {
    use super::store::Collection;
    let dir = tempfile::tempdir().unwrap();
    let mut owner = Store::open(&dir.path().join("pass.db")).unwrap();
    let program = Program {
        coordinator: scope.coordinator.clone().unwrap(),
        scope: Box::new(scope.clone()),
        enforce: true,
    };
    let name = &scope.program;
    let Collection::Start(id) = owner
        .collection(&program, name, "check", std::time::Duration::from_secs(10))
        .unwrap()
    else {
        panic!()
    };
    owner.collecting(&id, &program, name).unwrap();
    let mut cut = scoped_cut(&program, super::now_ms());
    cut.binding.as_mut().unwrap().session_id = "native".into();
    cut.lanes = scope
        .lanes
        .iter()
        .map(|l| LaneObservation {
            lane: l.address.clone(),
            ..lane(ClassKind::Idle, None)
        })
        .collect();
    cut.assignment = scope.assignment;
    if let Some(row) = observed {
        let index = cut.lanes.iter().position(|l| l.lane == row.lane).unwrap();
        cut.lanes[index] = row;
    }
    cut.inventory.membership_read = true;
    owner.seal(&id, &program, name, &cut).unwrap();
    let report = owner.observe_attempt(name, &program, cut, &id).unwrap();
    let published = super::cli::published_at(&owner, name, &program).unwrap();
    assert_eq!(published.generation, report.generation);
    assert!(published.findings.is_empty(), "{:?}", published.findings);
    published
}
