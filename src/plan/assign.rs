// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Recording an assignment in the plan: the tickets a lane is given are put in the plan, in a
//! batch for the lane with its order, what it waits on and its risk, and carried through the
//! moves its packs declare for an assignment.

use std::cell::RefCell;
use std::collections::BTreeSet;

use ix_factory_contracts::identity::{QualifiedRef, SubjectRevision};
use ix_trace_rs::implements;
use serde::Serialize;

use super::cli::{DEFAULT_MERGED_WITHIN_SECONDS, Write, write_plan};
use super::document::{Kind, Plan, Risk};
use super::edit::{Editor, RadiusEdit};
use super::events::taken_back;
use super::observe::Live;
use super::queue::container;
use super::rules::{Fsl, PackDirs, Rules};
use super::{PlanCode, PlanError};
use crate::program_registry::{self, ProgramDefinition};
use crate::program_store::ProgramStore;

/// Read the current authenticated M12 binding for one exact assignment member.
///
/// The store is supplied by the consumer so integration tests and embedded
/// callers use Board's production owner against their configured persistence.
/// Reader authority still comes from this Board process's verified session
/// identity and must match the lane on the current M12 original.
///
/// # Errors
/// Returns the owner refusal when the session, program, assignment or member
/// cannot be authenticated and recovered from Board's current records.
#[implements("FR-1572-AC-2")]
pub fn case_binding_readback_v2(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    assignment: QualifiedRef,
    case: SubjectRevision,
) -> Result<ix_factory_contracts::event::AssignmentCaseBindingReadbackV2, PlanError> {
    super::authority::coordination::assignment::case_binding_readback_v2_from_store(
        store,
        program,
        &assignment,
        &case,
    )
    .map_err(|hold| PlanError::refused(format!("M12 owner read refused: {hold:?}")))
}

/// One exact M05 spend retained by an M12 assignment original.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProtectedGrantSpendReadback {
    /// The ticket whose grant was spent.
    pub ticket: String,
    /// The lane named by the original claim.
    pub lane: String,
    /// The exact M05 grant approval.
    pub approval: QualifiedRef,
    /// The exact original reservation claim.
    pub reservation: QualifiedRef,
    /// The Board assignment that owns the spend.
    pub assignment: QualifiedRef,
    /// The M12 ownership epoch installed with the spend.
    pub epoch: u64,
    /// The exact E036 original record.
    pub spend: QualifiedRef,
}

/// Readback of one already committed M12 assignment original.
///
/// This projection proves what Board committed without retrying the
/// reservation or grant spend. It does not prove that Relay publication
/// succeeded.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProtectedAssignmentReadback {
    /// The Board-owned assignment identity and current owner revision.
    pub assignment: SubjectRevision,
    /// The committed M12 phase.
    pub phase: String,
    /// Publication remains unknown until the owning Relay receipt is read.
    pub publication: ProtectedPublicationState,
    /// The lane named by the original assignment.
    pub lane: String,
    /// Tickets in the exact original order.
    pub tickets: Vec<String>,
    /// Ownership epochs in that same order.
    pub epochs: Vec<u64>,
    /// Exact M05 E036 spends committed with the M12 issue.
    pub grant_spends: Vec<ProtectedGrantSpendReadback>,
}

/// Publication status known to the Board M12 owner readback.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtectedPublicationState {
    /// Board has no authenticated M17 receipt for this projection.
    Unknown,
}

impl ProtectedPublicationState {
    /// Stable plain-text spelling for the command readback.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
        }
    }
}

/// The protected fleet assignment route either commits a new assignment or
/// returns the authoritative projection of an existing M12 original.
#[derive(Clone, Debug, PartialEq)]
pub enum ProtectedAssignmentOutcome {
    /// A newly committed provider assignment.
    Report(crate::fleet::assign::AssignReport),
    /// An already committed M12 original recovered by exact readback.
    Readback(ProtectedAssignmentReadback),
}

/// The command the plan's history names an assignment by.
const COMMAND: &str = "fleet assign";

/// What an assignment records.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    /// The tickets, in the order the lane works them.
    pub tickets: Vec<String>,
    /// Tickets covered by a scope reference without an individual assignment record.
    pub covered: BTreeSet<String>,
    /// Whether the caller requires an individual plan record in addition to scope eligibility.
    pub require_record: bool,
    /// The lane the work goes to.
    pub lane: String,
    /// The repository of the tickets that are not in the plan yet, `owner/name`.
    pub repository: Option<String>,
    /// The batch they are worked in; derived from the first ticket when not given.
    pub batch: Option<String>,
    /// The batches that must be finished before this one starts.
    pub waits_on: Vec<String>,
    /// The tickets each new ticket depends on.
    pub depends_on: Vec<String>,
    /// The risk of every ticket that has no level.
    pub risk: Option<Risk>,
}

/// What a recording changed, kept so that a refused assignment can take it back.
#[derive(Clone, Debug)]
pub struct Recorded {
    program: String,
    lane: String,
    /// The batch the tickets are in.
    pub batch: String,
    /// The program's revision with the record in it.
    pub revision: u64,
    /// What the assignment left waiting for a move it does not make, in words.
    pub notes: Vec<String>,
    before: Plan,
    after: Plan,
    /// Whether the recording appended plan events, which its taking back and its dispatch
    /// append as well.
    events: bool,
    tickets: Vec<String>,
}

/// A verified per-ticket plan transition made as part of a committed assignment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AssignmentTransition {
    pub(crate) ticket: String,
    pub(crate) lifecycle: String,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) actor: String,
    pub(crate) plan_revision: u64,
    pub(crate) dependencies: Vec<String>,
}

impl Recorded {
    /// Return only the exact per-ticket `assign` transitions in this recorded plan write.
    ///
    /// The caller still verifies the transition against the pinned lifecycle policy and waits
    /// for a committed relay assignment before persisting a case.
    pub(crate) fn assignment_transitions(&self) -> Result<Vec<AssignmentTransition>, &'static str> {
        if self.after.history.len() < self.before.history.len()
            || self.after.history[..self.before.history.len()] != self.before.history
        {
            return Err("assignment plan history changed shape during recording");
        }
        let added = &self.after.history[self.before.history.len()..];
        let mut transitions = Vec::with_capacity(self.tickets.len());
        for ticket in &self.tickets {
            let before = self
                .before
                .change(ticket)
                .ok_or("assignment has no exact pre-state for this ticket")?;
            let after = self
                .after
                .change(ticket)
                .ok_or("assignment has no exact post-state for this ticket")?;
            let mut matching = added.iter().filter(|event| event.item == *ticket);
            let event = matching
                .next()
                .ok_or("assignment plan receipt has no per-ticket transition")?;
            if matching.next().is_some()
                || event.command != COMMAND
                || event.operation.as_deref() != Some("assign")
                || event
                    .other
                    .as_deref()
                    .is_none_or(|lane| !lane.eq_ignore_ascii_case(&self.lane))
                || event.from.as_deref() != Some(before.status.state.as_str())
                || event.to.as_deref() != Some(after.status.state.as_str())
                || before.status.lifecycle != after.status.lifecycle
                || after
                    .status
                    .lane
                    .as_deref()
                    .is_none_or(|lane| !lane.eq_ignore_ascii_case(&self.lane))
                || event.by.trim().is_empty()
            {
                return Err("assignment plan receipt does not prove one exact assign transition");
            }
            transitions.push(AssignmentTransition {
                ticket: ticket.clone(),
                lifecycle: after.status.lifecycle.clone(),
                from: before.status.state.clone(),
                to: after.status.state.clone(),
                actor: event.by.clone(),
                plan_revision: self.revision,
                dependencies: after
                    .radius
                    .as_ref()
                    .map_or_else(Vec::new, |radius| radius.depends_on.clone()),
            });
        }
        Ok(transitions)
    }
}

/// Whether the program has a plan or packs, so that an assignment must be recorded in it.
#[must_use]
pub fn configured(program: &ProgramDefinition, dirs: &PackDirs) -> bool {
    !program.scope().plan.is_empty() || dirs.change_pack.is_some() || dirs.batch_pack.is_some()
}

impl Wanted {
    /// Whether the requested assignment has a mandatory handoff evaluation.
    #[must_use]
    pub fn mandatory(&self, plan: &Plan) -> bool {
        plan.handoffs.concerns(&self.tickets)
            || plan.handoffs.paths.iter().any(|path| {
                self.covered.contains(&path.change)
                    && plan
                        .status(&path.change)
                        .is_some_and(|status| !status.ended)
            })
            || self
                .batch
                .as_deref()
                .and_then(|name| plan.batch(name))
                .is_some_and(|batch| plan.handoffs.concerns(&batch.members))
    }
}

/// Records `wanted` in the plan of `program`, in one revision-checked write.
///
/// # Errors
///
/// A ticket is not in the plan and no repository was given, the tickets are in several batches,
/// a pack is missing, or a move the packs declare for an assignment is refused. Nothing is
/// written.
#[implements("FR-075-AC-21", "FR-075-AC-22")]
pub fn record(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    dirs: &PackDirs,
    by: &str,
    wanted: &Wanted,
) -> Result<Option<Recorded>, PlanError> {
    let current = program_registry::fetch(store, program.name())?;
    if !super::authority::program::same(program, &current) {
        return Err(PlanError::new(
            PlanCode::StaleRevision,
            format!("{} changed during assignment", program.name()),
        ));
    }
    if current.scope().protected() {
        return Err(PlanError::refused(
            "M04 governing plan and M12 original grant spend required",
        ));
    }
    if !configured(program, dirs) {
        return Err(PlanError::refused(
            "the program has no plan and no rule pack is named",
        ));
    }
    let rules = Rules::load(dirs, Box::new(Fsl(dirs.fsl.clone())))?;
    for kind in [Kind::Change, Kind::Batch]
        .into_iter()
        .filter(|_| !wanted.tickets.is_empty() || wanted.batch.is_some())
    {
        rules.of(kind).map_err(|_| {
            PlanError::new(
                PlanCode::Rules,
                format!(
                    "the plan records {}s and no rule pack of them is named: pass --{}-pack",
                    kind.as_str(),
                    kind.as_str()
                ),
            )
        })?;
    }
    let live = Live::new(
        program.name().to_owned(),
        program.repositories(),
        rules.of(Kind::Change).ok().map(|kind| kind.pack.clone()),
        program.scope().plan.clone(),
        i64::try_from(DEFAULT_MERGED_WITHIN_SECONDS).unwrap_or(i64::MAX),
    );
    let rules = rules.with_observations(Box::new(live));
    let write = Write {
        program: program.name(),
        command: COMMAND,
        by,
        revision: Some(program.revision()),
        events: true,
    };
    record_at(store, &rules, &write, wanted)
}

/// [`record`] with the rules already loaded.
///
/// # Errors
///
/// As [`record`].
#[cfg(test)]
pub(super) fn record_with(
    store: &mut dyn ProgramStore,
    program: &str,
    rules: &Rules,
    by: &str,
    wanted: &Wanted,
    events: bool,
) -> Result<Recorded, PlanError> {
    let write = Write {
        program,
        command: COMMAND,
        by,
        revision: None,
        events,
    };
    record_at(store, rules, &write, wanted)?
        .ok_or_else(|| PlanError::refused("no individual assignment was recorded"))
}

#[implements("FR-055-AC-27")]
pub(super) fn record_at(
    store: &mut dyn ProgramStore,
    rules: &Rules,
    write: &Write<'_>,
    wanted: &Wanted,
) -> Result<Option<Recorded>, PlanError> {
    let seen = RefCell::new(None);
    let changed = write_plan(store, rules, write, |editor| {
        let before = editor.plan.clone();
        for ticket in &wanted.covered {
            if editor.plan.handoffs.path(ticket).is_some()
                && editor
                    .plan
                    .status(ticket)
                    .is_some_and(|status| !status.ended)
            {
                editor.check_handoff_assignment(ticket, &wanted.lane)?;
            }
        }
        if wanted.tickets.is_empty()
            && wanted.batch.is_none()
            && wanted.mandatory(&before)
            && !wanted.require_record
        {
            return Ok(());
        }
        let (batch, notes) = record_in(editor, wanted).map_err(|error| {
            if wanted.mandatory(&before) {
                PlanError::new(PlanCode::Handoff, error.message)
            } else {
                error
            }
        })?;
        *seen.borrow_mut() = Some((before, editor.plan.clone(), batch, notes));
        Ok(())
    })?;
    Ok(seen
        .into_inner()
        .map(|(before, after, batch, notes)| Recorded {
            program: write.program.to_owned(),
            lane: wanted.lane.clone(),
            batch,
            revision: changed.revision,
            notes,
            before,
            after,
            events: write.events,
            tickets: wanted.tickets.clone(),
        }))
}

/// The edits of one recording, on a copy of the plan.
fn record_in(editor: &mut Editor<'_>, wanted: &Wanted) -> Result<(String, Vec<String>), PlanError> {
    for ticket in &wanted.tickets {
        if editor.plan.handoffs.path(ticket).is_some() {
            editor.check_handoff_assignment(ticket, &wanted.lane)?;
        }
    }
    let missing = wanted
        .tickets
        .iter()
        .filter(|ticket| editor.plan.change(ticket).is_none())
        .cloned()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        let repository = wanted.repository.as_deref().ok_or_else(|| {
            PlanError::refused(format!(
                "{} not in the plan: give --repository <owner/name> so the assignment can record \
                 {}",
                if missing.len() == 1 {
                    format!("{} is", missing[0])
                } else {
                    format!("{} are", missing.join(", "))
                },
                if missing.len() == 1 { "it" } else { "them" }
            ))
        })?;
        editor.add(&missing, repository)?;
        if !wanted.depends_on.is_empty() {
            for ticket in &missing {
                editor.radius_set(
                    ticket,
                    RadiusEdit {
                        depends_on: Some(wanted.depends_on.clone()),
                        ..RadiusEdit::default()
                    },
                )?;
            }
        }
    }
    let batch = batch_of(editor, wanted)?;
    if let Some(risk) = &wanted.risk {
        editor.batch_risk(&batch, risk)?;
    }
    // What the plan already has is kept: an assignment supplies only what is missing.
    let waits = editor
        .plan
        .batch(&batch)
        .is_some_and(|found| found.waits_on.is_empty());
    if !wanted.waits_on.is_empty() && waits {
        editor.batch_waits_on(&batch, &wanted.waits_on)?;
    }
    let mut notes = Vec::new();
    for id in wanted.tickets.iter().chain([&batch]) {
        let before = editor
            .plan
            .status(id)
            .map(|status| (status.state.clone(), status.lane.is_some()));
        editor.assign_on(id, &wanted.lane)?;
        let first = before.as_ref().is_some_and(|(_, laned)| !laned);
        let state = before.as_ref().map(|(state, _)| state.as_str());
        if let Some(note) = first.then(|| waiting_note(editor, id, state)).flatten() {
            notes.push(note);
        }
    }
    Ok((batch, notes))
}

/// Says that `id` stayed in its state because no move the pack makes on assignment is declared
/// from there, and which moves its lifecycle does declare from there.
fn waiting_note(editor: &Editor<'_>, id: &str, before: Option<&str>) -> Option<String> {
    let status = editor.plan.status(id)?;
    if before != Some(status.state.as_str()) || status.wait.is_some() {
        return None;
    }
    let kind = if editor.plan.change(id).is_some() {
        Kind::Change
    } else {
        Kind::Batch
    };
    let lifecycle = editor.rules().lifecycle(kind, id, status).ok()?;
    if lifecycle.is_final(&status.state) {
        return None;
    }
    let open = lifecycle.operations(&status.state);
    Some(format!(
        "{id} stays {}: assignment makes no move from there; moves open from it: {}",
        status.state,
        open.join(", ")
    ))
}

/// The batch the tickets are worked in: the one they are all in, else a new one holding them.
fn batch_of(editor: &mut Editor<'_>, wanted: &Wanted) -> Result<String, PlanError> {
    let rules = editor.rules();
    let mut holders = Vec::new();
    for ticket in &wanted.tickets {
        let holder = container(&editor.plan, rules, ticket)?.map(|(_, name)| name);
        if !holders.contains(&holder) {
            holders.push(holder);
        }
    }
    match holders.as_slice() {
        [Some(existing)] => match &wanted.batch {
            Some(named) if named != existing => Err(PlanError::refused(format!(
                "the tickets are already in batch {existing}, not {named}"
            ))),
            _ => Ok(existing.clone()),
        },
        [None] => {
            let name = match &wanted.batch {
                Some(name) => name.clone(),
                None => {
                    editor.fresh_name(&format!("batch-{}", wanted.tickets[0].to_ascii_lowercase()))
                }
            };
            editor.batch_create(&name, &wanted.tickets, None)?;
            Ok(name)
        }
        _ => Err(PlanError::refused(
            "the tickets are in different batches, or only some are in one: an assignment is \
             worked as one batch",
        )),
    }
}

/// Takes the recording back when the plan is still as the recording left it; otherwise leaves it
/// and says so.
///
/// # Errors
///
/// The plan changed since, or the program store failed.
#[implements("FR-075-AC-22")]
pub fn undo(store: &mut dyn ProgramStore, by: &str, recorded: &Recorded) -> Result<(), PlanError> {
    program_registry::edit_events(store, &recorded.program, by, |_, scope, revision| {
        let mut current = scope.plan.clone();
        current.history.clear();
        let mut after = recorded.after.clone();
        after.history.clear();
        if current != after {
            return Err(
                "the plan changed after the assignment was recorded, so it was left as it is"
                    .to_owned(),
            );
        }
        scope.plan = recorded.before.clone();
        if recorded.events {
            let topology = if !current.handoffs.is_empty()
                || !scope.plan.handoffs.is_empty()
                || !scope.plan.delivery.is_empty()
            {
                super::handoff::topology_events(
                    &current,
                    &scope.plan,
                    by,
                    &recorded.program,
                    crate::work_scope::now_ms(),
                )
                .map_err(|error| error.to_string())?
            } else {
                Vec::new()
            };
            taken_back(
                &recorded.program,
                revision,
                &recorded.batch,
                &recorded.lane,
                &topology,
            )
            .map(Into::into)
            .map_err(|error| error.to_string())
        } else {
            Ok(Default::default())
        }
    })
    .map(|_| ())
    .map_err(PlanError::from)
}

/// Records on the batch of `recorded` that `lane` was given it by the assignment the relay
/// committed at `assignment_ms`, with the plan revision it was made from. Recording the same
/// assignment again only replaces the link, so a retried send does not duplicate it.
///
/// # Errors
///
/// A pack is missing or the program store failed.
#[implements("FR-075-AC-24")]
pub fn dispatched(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    dirs: &PackDirs,
    by: &str,
    recorded: &Recorded,
    lane: &str,
    assignment_ms: i64,
) -> Result<(), PlanError> {
    let rules = Rules::load(dirs, Box::new(Fsl(dirs.fsl.clone())))?;
    dispatched_with(
        store,
        program.name(),
        &rules,
        by,
        recorded,
        lane,
        assignment_ms,
    )
}

/// [`dispatched`] with the rules already loaded.
///
/// # Errors
///
/// As [`dispatched`].
pub(super) fn dispatched_with(
    store: &mut dyn ProgramStore,
    program: &str,
    rules: &Rules,
    by: &str,
    recorded: &Recorded,
    lane: &str,
    assignment_ms: i64,
) -> Result<(), PlanError> {
    let write = Write {
        program,
        command: COMMAND,
        by,
        revision: None,
        events: recorded.events,
    };
    let batch = recorded
        .after
        .batch(&recorded.batch)
        .ok_or_else(|| PlanError::refused("committing assignment has no batch"))?;
    let stage = super::handoff::assignment_stage(&recorded.after, rules, &batch.members)?;
    write_plan(store, rules, &write, |editor| {
        editor.batch_dispatched_for(
            &recorded.batch,
            lane,
            assignment_ms,
            recorded.revision,
            stage,
        )
    })
    .map(|_| ())
}

/// What the relay did with an assignment whose plan record was made first.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sent {
    /// The relay committed it at this time, Unix milliseconds.
    Committed(i64),
    /// The relay or a check before it refused it, so that nothing was committed.
    Refused,
    /// The reply was lost or the relay failed: the lane may hold the work.
    Unknown,
}

/// Brings the plan in line with what became of the assignment: a refused one takes its record
/// back, a committed one links its time and revision to the batch, and one whose outcome is
/// unknown keeps the record as it is.
///
/// # Errors
///
/// The record could not be taken back or linked.
#[implements("FR-075-AC-22", "FR-075-AC-24")]
pub fn settle(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    dirs: &PackDirs,
    by: &str,
    recorded: &Recorded,
    sent: Sent,
) -> Result<(), PlanError> {
    match sent {
        Sent::Refused => undo(store, by, recorded),
        Sent::Unknown => Ok(()),
        Sent::Committed(at_ms) => {
            dispatched(store, program, dirs, by, recorded, &recorded.lane, at_ms)
        }
    }
}

/// What came of trying to record an assignment.
#[derive(Debug)]
pub enum Observed {
    /// It is in the plan.
    Recorded(Box<Recorded>),
    /// It is not, for this reason, and the assignment goes on.
    NotRecorded(String),
}

/// Applies the observation policy to the outcome of [`record`]: a record that cannot be made is
/// a reason to warn, and with `require_plan` a reason to refuse.
///
/// # Errors
///
/// The reason, when `require_plan` is set and the assignment could not be recorded.
#[implements("FR-075-AC-22")]
pub fn observe(outcome: Result<Recorded, String>, require_plan: bool) -> Result<Observed, String> {
    match outcome {
        Ok(recorded) => Ok(Observed::Recorded(Box::new(recorded))),
        Err(why) if require_plan => Err(why),
        Err(why) => Ok(Observed::NotRecorded(why)),
    }
}

/// A named handoff refusal is mandatory even when plan recording is ordinarily optional.
///
/// # Errors
///
/// The assignment's refusal to report before sending.
#[implements("FR-055-AC-27")]
pub fn observe_checked(
    outcome: Result<Recorded, PlanError>,
    require_plan: bool,
) -> Result<Observed, String> {
    let required = require_plan
        || outcome
            .as_ref()
            .is_err_and(|error| matches!(error.code, PlanCode::Handoff | PlanCode::StaleRevision));
    observe(outcome.map_err(|error| error.to_string()), required)
}

/// Enter the relay and ledger effect only after the plan has authorized the assignment.
///
/// # Errors
/// Returns an authorization failure before invoking the effect.
#[implements("FR-055-AC-27")]
pub fn dispatch_after_plan<P, E, T>(
    prepared: Result<P, E>,
    send: impl FnOnce() -> T,
) -> Result<(P, T), E> {
    let prepared = prepared?;
    Ok((prepared, send()))
}

#[cfg(test)]
mod declared_case_tests {
    use super::*;
    use crate::plan::document::{Change, Event, Plan, Status};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-075-AC-24")]
    fn only_the_exact_committed_plan_assign_transition_is_exported() {
        let ticket = "SWM-1389";
        let lane = "titan:dev:lead";
        let before = Plan {
            changes: vec![Change {
                ticket: ticket.into(),
                repository: "agent-ix/ix-board".into(),
                radius: None,
                status: Status {
                    lifecycle: "SM-CODE-FACTORY-CHANGE".into(),
                    state: "Ready".into(),
                    since_ms: 10,
                    lane: None,
                    wait: None,
                    ended: false,
                },
            }],
            ..Default::default()
        };
        let mut after = before.clone();
        after.changes[0].status.state = "Assigned".into();
        after.changes[0].status.lane = Some(lane.into());
        after.history.push(Event {
            at_ms: 20,
            by: "coordinator-session".into(),
            command: COMMAND.into(),
            item: ticket.into(),
            operation: Some("assign".into()),
            from: Some("Ready".into()),
            to: Some("Assigned".into()),
            other: Some(lane.into()),
            ..Default::default()
        });
        let recorded = Recorded {
            program: "AIDLC".into(),
            lane: lane.into(),
            batch: "batch-1389".into(),
            revision: 42,
            notes: Vec::new(),
            before,
            after,
            events: true,
            tickets: vec![ticket.into()],
        };

        let transitions = recorded.assignment_transitions().unwrap();

        assert_eq!(transitions.len(), 1);
        assert_eq!(transitions[0].ticket, ticket);
        assert_eq!(transitions[0].from, "Ready");
        assert_eq!(transitions[0].to, "Assigned");
        assert_eq!(transitions[0].actor, "coordinator-session");
        assert_eq!(transitions[0].plan_revision, 42);
    }
}

/// A protected assignment has a single M12 epoch/spend owner. Never send a
/// second ordinary assignment when this route refuses or loses its reply.
#[implements("FR-1572-AC-1", "FR-061-AC-2")]
pub fn protected(
    program: &ProgramDefinition,
    actor: &str,
    lane: &str,
    tickets: &[String],
) -> Option<Result<ProtectedAssignmentOutcome, String>> {
    if !program.scope().protected() {
        return None;
    }
    Some((|| {
        let mut store = program_registry::connect().map_err(|e| e.to_string())?;
        protected_with_store(&mut store, program, actor, tickets, lane)
    })())
}

/// Store-injected protected assignment path used by the CLI and owner tests.
/// It checks for an exact committed M12 original before entering the write
/// path, so a lost publication reply cannot reserve or spend a second time.
pub(crate) fn protected_with_store(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    actor: &str,
    tickets: &[String],
    lane: &str,
) -> Result<ProtectedAssignmentOutcome, String> {
    if !program.scope().protected() {
        return Err("program has no protected M12 assignment owner".into());
    }
    if let Some(readback) = super::authority::coordination::assignment::read_committed(
        store, program, actor, tickets, lane,
    )
    .map_err(|e| format!("protected assignment original read held: {e:?}"))?
    {
        return Ok(ProtectedAssignmentOutcome::Readback(readback));
    }
    super::authority::grant::assign(store, program, actor, tickets, lane)
        .map(ProtectedAssignmentOutcome::Report)
        .map_err(|e| format!("protected assignment held: {e:?}"))
}

/// Read one authenticated current protected assignment cut from Board's M12
/// owner journal. The case identity selects a member; all authority-bearing
/// fields are derived from the retained M12 issuance and adoption records.
/// Unprotected programs do not have an M12 source and are refused.
pub fn protected_readback(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    case: &ix_factory_contracts::identity::QualifiedRef,
) -> Result<ix_factory_contracts::scope::CaseAuthorityCut, String> {
    if !program.scope().protected() {
        return Err("program has no protected M12 assignment owner".into());
    }
    super::authority::coordination::assignment::read_current(store, program, case)
        .map_err(|hold| format!("protected M12 assignment read held: {hold:?}"))
}
