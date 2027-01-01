// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Every change of a plan. [`Editor::step`] is the only place an item's state changes.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::{
    PlanCode, PlanError,
    controller::{ALL_MEMBERS_MERGED, Request, Skipped},
    document::{
        Batch, BatchBuild, Change, Dispatch, Event, Kind, Landing, LandingGroup, Plan,
        RELEASE_ACTIVITY, Radius, ReleaseActivity, Risk, Status, Verification, Wait,
    },
    lifecycle::{Lifecycle, Move},
    queue::{container, item, members, queue_of, repository},
    rules::{Rules, Untold},
};
use crate::{
    factory::model::Timestamp,
    flow::{
        fsl::Verdict,
        pack::{FactValue, Pack},
    },
};

fn merge_activity_time(
    first: Option<Timestamp>,
    second: Option<Timestamp>,
) -> Result<Option<Timestamp>, PlanError> {
    if first
        .zip(second)
        .is_some_and(|(first, second)| first != second)
    {
        return Err(PlanError::refused(
            "the batches record different times for the same release activity",
        ));
    }
    Ok(first.or(second))
}

/// The operations a command makes together with its change of the plan's data. They are matched
/// with the lifecycle's by name; a lifecycle that declares none of them loses nothing but the
/// move.
pub(super) const ASSIGN: &str = "assign";
const UNASSIGN: &str = "unassign";
const ADD: &str = "add";
const REMOVE: &str = "remove";
const SPLIT: &str = "split";
const MERGE: &str = "merge";
pub(crate) const EJECT: &str = "eject";
pub(crate) const JOIN: &str = "join_landing";

/// The command that records a blast radius, as the history names it. Its events hold a radius in
/// `from` and `to`, not a state.
pub(crate) const RADIUS_SET: &str = "radius set";
pub(crate) const LEAVE: &str = "leave_landing";

/// The command that makes `operation` on an item of `kind`, when `plan move` must not.
fn command_of(kind: Kind, operation: &str) -> Option<&'static str> {
    match (kind, operation) {
        (_, ASSIGN) => Some("plan assign <item> <lane>"),
        (_, UNASSIGN) => Some("plan assign <item> --none"),
        (Kind::Batch, ADD) => Some("plan batch add"),
        (Kind::Batch, REMOVE) => Some("plan batch remove"),
        (Kind::Batch, SPLIT) => Some("plan batch split, or plan eject <ticket>"),
        (Kind::Batch, MERGE) => Some("plan batch merge"),
        (Kind::Batch, JOIN) | (Kind::LandingGroup, ADD) => Some("plan landing add"),
        (Kind::Batch | Kind::LandingGroup, EJECT) => Some("plan eject <batch>"),
        _ => None,
    }
}

/// Where `order` puts an item in its queue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Place {
    /// Directly before this item.
    Before(String),
    /// Directly after this item.
    After(String),
    /// Before every other item of the queue.
    First,
    /// After every other item of the queue.
    Last,
}

/// What `hold` records.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hold {
    /// The gate, when the caller names one.
    pub kind: Option<super::document::WaitKind>,
    /// Why the item waits.
    pub reason: String,
    /// What it waits on.
    pub on: Option<String>,
}

/// What `radius set` changes of a blast radius. A part that is `None` stays as it was; a list
/// that is given replaces the one recorded, and an empty one clears it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RadiusEdit {
    /// The tickets that must be finished first.
    pub depends_on: Option<Vec<String>>,
    /// The repositories the change touches.
    pub repositories: Option<Vec<String>>,
    /// The files the change touches.
    pub files: Option<Vec<String>>,
    /// The risk level and its reason.
    pub risk: Option<Risk>,
    /// The builds it is expected to take.
    pub expected_builds: Option<u32>,
    /// Size inputs to set, by name; the others stay.
    pub size: BTreeMap<String, u64>,
    /// Complexity factors to set, by name; the others stay.
    pub complexity: BTreeMap<String, bool>,
    /// What breaks, and for whom.
    pub consequence: Option<String>,
    /// Likely and high seconds of the estimate.
    pub estimate_time: Option<(u64, u64)>,
    /// Likely and high tokens of the estimate.
    pub estimate_tokens: Option<(u64, u64)>,
    /// Remove the estimate, so it has no basis again.
    pub clear_estimate: bool,
    /// The seconds it took.
    pub actual_time: Option<u64>,
    /// The tokens it took.
    pub actual_tokens: Option<u64>,
    /// The files it changed.
    pub actual_files: Option<Vec<String>>,
}

#[cfg(test)]
impl From<Radius> for RadiusEdit {
    /// The parts of `radius` that are given: its lists and maps that are not empty, and the rest.
    fn from(radius: Radius) -> Self {
        let given = |list: Vec<String>| (!list.is_empty()).then_some(list);
        let estimate = radius.estimate.unwrap_or_default();
        let actuals = radius.actuals.unwrap_or_default();
        Self {
            depends_on: given(radius.depends_on),
            repositories: given(radius.repositories),
            files: given(radius.files),
            risk: radius.risk,
            expected_builds: radius.expected_builds,
            size: radius.size,
            complexity: radius.complexity,
            consequence: radius.consequence,
            estimate_time: estimate.time_likely_s.zip(estimate.time_high_s),
            estimate_tokens: estimate.tokens_likely.zip(estimate.tokens_high),
            clear_estimate: false,
            actual_time: actuals.time_s,
            actual_tokens: actuals.tokens,
            actual_files: given(actuals.files),
        }
    }
}

/// What a history entry of a command stands for, besides the move it may record: the plan events
/// that no state change names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Mark {
    /// The move records a transition the fold already made.
    Advanced,
    /// A lane was given to the item or taken from it.
    Assigned,
    /// A batch dispatch was linked to the batch.
    Dispatched(crate::factory::event::Stage),
    /// The item was added to the plan.
    Added,
    /// The batch's waits were set.
    WaitsSet,
}

/// One command at work on a copy of the plan. A command that fails leaves the copy half changed:
/// the caller drops it.
pub struct Editor<'a> {
    /// The plan.
    pub plan: Plan,
    /// Limit rules that could not be told.
    pub untold: Vec<Untold>,
    /// Due moves the controller did not make.
    pub skipped: Vec<Skipped>,
    /// Tests the controller asked for.
    pub requests: Vec<Request>,
    rules: &'a Rules,
    first_event: usize,
    marks: Vec<(usize, Mark)>,
    base: Event,
    /// The program whose plan this is; fills `{program}` of a pack's `asks`.
    pub(super) program: String,
    pub(super) factory_events: Vec<crate::factory::event::Event>,
    pub(super) defer_closes: bool,
    pub(super) preview: bool,
    pub(super) pending_test_request: bool,
}

/// What a move settles besides the state.
#[derive(Default)]
struct Settled {
    /// The guard of the move, when it could not be checked.
    guard_not_checked: Option<String>,
    /// The facts a landing group has after the move.
    facts: Option<BTreeMap<String, bool>>,
    /// The main head the move recorded.
    base: Option<String>,
    /// The pull request heads the move recorded, for a batch.
    heads: Option<BTreeMap<String, String>>,
}

fn undeclared(lifecycle: &Lifecycle, id: &str, state: &str, operation: &str) -> PlanError {
    let from = lifecycle.declared_from(operation);
    let message = if from.is_empty() {
        let has = lifecycle.operations(state);
        format!(
            "lifecycle {} declares no operation {operation}; from {state}, the state of {id}, it \
             declares {}",
            lifecycle.id,
            if has.is_empty() {
                "none: the state is final".to_owned()
            } else {
                has.join(", ")
            }
        )
    } else {
        format!(
            "lifecycle {} declares {operation} from {} and not from {state}, the state of {id}",
            lifecycle.id,
            from.join(", ")
        )
    };
    PlanError::new(PlanCode::UndeclaredMove, message)
}

/// The one move `operation` makes from `status`, or why there is none.
#[implements("FR-075-AC-3", "FR-075-AC-6")]
fn declared<'a>(
    lifecycle: &'a Lifecycle,
    id: &str,
    status: &'a Status,
    operation: &'a str,
    to: Option<&str>,
) -> Result<&'a Move, PlanError> {
    let state = &status.state;
    let moves = lifecycle.moves(state, operation).collect::<Vec<_>>();
    if moves.is_empty() {
        return Err(undeclared(lifecycle, id, state, operation));
    }
    let targets = || {
        moves
            .iter()
            .map(|step| step.to.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let resumes = status
        .wait
        .as_ref()
        .filter(|_| moves.len() > 1)
        .map(|wait| wait.resumes_to.as_str());
    if let (Some(resumes), Some(to)) = (resumes, to)
        && resumes != to
    {
        return Err(PlanError::new(
            PlanCode::UndeclaredMove,
            format!(
                "{id} waits since it left {resumes}, so {operation} returns it there, not to {to}"
            ),
        ));
    }
    match (resumes.or(to), moves.as_slice()) {
        (None, [only]) => Ok(only),
        (None, _) => Err(PlanError::refused(format!(
            "lifecycle {} declares {operation} from {state} to {}; name one with --to",
            lifecycle.id,
            targets()
        ))),
        (Some(target), _) => moves
            .iter()
            .copied()
            .find(|step| step.to == target)
            .ok_or_else(|| {
                PlanError::new(
                    PlanCode::UndeclaredMove,
                    format!(
                        "lifecycle {} declares {operation} from {state} to {} and not to {target}",
                        lifecycle.id,
                        targets()
                    ),
                )
            }),
    }
}

impl<'a> Editor<'a> {
    /// Starts `command`, run by `by` at `at_ms`, on `plan`.
    #[must_use]
    pub fn new(plan: Plan, rules: &'a Rules, command: &str, by: &str, at_ms: i64) -> Self {
        Self {
            first_event: plan.history.len(),
            marks: Vec::new(),
            plan,
            untold: Vec::new(),
            skipped: Vec::new(),
            requests: Vec::new(),
            rules,
            base: Event {
                at_ms,
                by: by.to_owned(),
                command: command.to_owned(),
                ..Event::default()
            },
            program: String::new(),
            factory_events: Vec::new(),
            defer_closes: false,
            preview: false,
            pending_test_request: false,
        }
    }

    /// Supplies the persisted event prefix for decisions that must survive a document reload.
    #[must_use]
    pub(super) fn with_factory_events(mut self, events: &[crate::factory::event::Event]) -> Self {
        self.factory_events = events.to_vec();
        self
    }

    /// Names the program whose plan this is.
    #[must_use]
    pub fn for_program(mut self, program: &str) -> Self {
        program.clone_into(&mut self.program);
        self
    }

    pub(super) fn rules(&self) -> &'a Rules {
        self.rules
    }

    fn activity_history(&self) -> Vec<Event> {
        let mut history = self.plan.history.clone();
        for activity in crate::plan::events::activities(&self.factory_events) {
            if !history.contains(&activity) {
                history.push(activity);
            }
        }
        history
    }

    /// The events this command recorded.
    #[must_use]
    pub fn events(&self) -> &[Event] {
        &self.plan.history[self.first_event..]
    }

    /// The history entries of this command that stand for more than a move, by their position in
    /// [`Editor::events`].
    pub(super) fn marks(&self) -> Vec<(usize, Mark)> {
        self.marks
            .iter()
            .map(|(at, mark)| (at - self.first_event, *mark))
            .collect()
    }

    fn mark_last(&mut self, mark: Mark) {
        let last = self.plan.history.len().saturating_sub(1);
        self.marks.push((last, mark));
    }

    pub(super) fn event(&self, item: &str) -> Event {
        Event {
            item: item.to_owned(),
            ..self.base.clone()
        }
    }

    /// Acts as a host whose clock is behind.
    #[cfg(test)]
    pub(super) fn delay_clock(&mut self, by_ms: i64) {
        self.base.at_ms -= by_ms;
    }

    /// Records `edits` of the program's records, later than every earlier one: another host's
    /// clock may be ahead of this one.
    pub(super) fn record_journal(
        &mut self,
        edits: Vec<super::handoff::Edit>,
    ) -> Result<(), PlanError> {
        let at = self
            .activity_history()
            .iter()
            .filter(|event| super::handoff::is_activity(event))
            .map(|event| event.at_ms)
            .chain(self.factory_events.iter().filter_map(|event| {
                match &event.payload {
                    crate::factory::event::Payload::PlanHandoffRecorded(_) => event
                        .event_time
                        .map(crate::factory::model::Timestamp::millis),
                    _ => None,
                }
            }))
            .map(|at| at.saturating_add(1))
            .fold(self.base.at_ms, i64::max);
        let events = super::handoff::journal(edits, &self.base.by, &self.program, at)?;
        self.plan.history.extend(events);
        Ok(())
    }

    fn start(&self, kind: Kind) -> Result<Status, PlanError> {
        let lifecycle = &self.rules.of(kind)?.lifecycle;
        Ok(Status {
            lifecycle: lifecycle.id.clone(),
            state: lifecycle.start().to_owned(),
            since_ms: self.base.at_ms,
            lane: None,
            wait: None,
            ended: false,
        })
    }

    /// The kind and lifecycle of an item that is not in a final state.
    #[implements("FR-075-AC-14")]
    fn open(&self, id: &str) -> Result<(Kind, &'a Lifecycle), PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        let rules = self.rules;
        let lifecycle = rules.lifecycle(kind, id, status)?;
        if lifecycle.is_final(&status.state) {
            return Err(PlanError::refused(format!(
                "{id} is in state {}, which is final in lifecycle {}",
                status.state, lifecycle.id
            )));
        }
        Ok((kind, lifecycle))
    }

    fn open_as(&self, id: &str, wanted: Kind) -> Result<&'a Lifecycle, PlanError> {
        let (kind, lifecycle) = self.open(id)?;
        if kind == wanted {
            Ok(lifecycle)
        } else {
            Err(PlanError::refused(format!(
                "{id} is a {}, not a {}",
                kind.as_str(),
                wanted.as_str()
            )))
        }
    }

    /// Makes one declared move of the item `event` names and records it: the only place a state
    /// changes.
    #[implements("FR-075-AC-2", "FR-075-AC-3", "FR-075-AC-5", "FR-075-AC-6")]
    pub(super) fn step(
        &mut self,
        event: Event,
        operation: &str,
        to: Option<&str>,
        hold: Option<Hold>,
    ) -> Result<(), PlanError> {
        self.step_with(event, operation, to, hold, None)
    }

    /// [`Self::step`] for a move whose guard is run on `observed`, the facts the sources gave of
    /// the item, and on what the operation sets.
    #[implements("FR-076-AC-4", "FR-076-AC-19")]
    pub(super) fn step_with(
        &mut self,
        event: Event,
        operation: &str,
        to: Option<&str>,
        hold: Option<Hold>,
        observed: Option<&BTreeMap<String, FactValue>>,
    ) -> Result<(), PlanError> {
        let id = event.item.clone();
        let (kind, status) = item(&self.plan, &id)?;
        let lifecycle = self.rules.lifecycle(kind, &id, status)?;
        let step = declared(lifecycle, &id, status, operation, to)?;
        self.check_handoff(kind, &id, &step.from, operation, &step.to)?;
        let (read, batch_read);
        let mut unavailable = BTreeMap::new();
        let observed = if observed.is_none()
            && kind == Kind::Change
            && self.rules.of(kind)?.pack.operations.contains_key(operation)
        {
            read =
                self.change_guard_facts(&id, step.guard.as_deref(), operation, &mut unavailable)?;
            Some(&read)
        } else {
            observed
        };
        let observed = if observed.is_none()
            && kind == Kind::Batch
            && step.guard.is_some()
            && self.rules.of(kind)?.pack.operations.contains_key(operation)
        {
            // A batch moved by hand is checked on what its members' sources give; facts that
            // cannot be read leave the guard untold only if the plan and operation do not give
            // them.
            batch_read = match self.batch_facts(&id) {
                Ok(facts) => facts,
                Err(error) => {
                    if let Some(guard) = &step.guard
                        && let Some(rule) = self
                            .rules
                            .of(kind)?
                            .pack
                            .rules
                            .iter()
                            .find(|rule| rule.clause == *guard)
                    {
                        let batch = self.plan.batch(&id).expect("batch item was resolved");
                        let declared = self
                            .rules
                            .of(kind)?
                            .pack
                            .operations
                            .get(operation)
                            .expect("declared operation was checked");
                        for fact in rule.facts.keys() {
                            if !batch.facts.contains_key(fact) && !declared.sets.contains_key(fact)
                            {
                                unavailable.insert(fact.clone(), error.clone());
                            }
                        }
                    }
                    BTreeMap::new()
                }
            };
            Some(&batch_read)
        } else {
            observed
        };
        let settled = self.settle(&id, kind, step, operation, observed, &unavailable)?;
        let target = step.to.clone();
        self.apply_move(event, operation, target, hold, settled)?;
        self.members_follow(&id, kind, operation)
    }

    #[implements("FR-081-AC-9", "FR-088-AC-25")]
    pub(super) fn check_handoff(
        &self,
        kind: Kind,
        change: &str,
        from: &str,
        operation: &str,
        to: &str,
    ) -> Result<(), PlanError> {
        let returning = self
            .plan
            .status(change)
            .and_then(|status| status.wait.as_ref())
            .is_some_and(|wait| {
                wait.resumes_to == to
                    && self.rules.of(kind).is_ok_and(|rules| {
                        rules
                            .pack
                            .operations
                            .get(operation)
                            .is_some_and(|entry| entry.returns_to_previous)
                    })
            });
        if kind == Kind::Change && !returning {
            super::handoff::check(
                &self.plan,
                self.rules,
                &super::handoff::Operation {
                    change: change.to_owned(),
                    subject: super::handoff::OperationSubject::Change,
                    from: from.to_owned(),
                    operation: operation.to_owned(),
                    to: to.to_owned(),
                },
                self.base.at_ms,
            )?;
        }
        if kind == Kind::Batch
            && !returning
            && let Some(batch) = self.plan.batch(change)
        {
            super::handoff::check_members(
                &self.plan,
                self.rules,
                &batch.members,
                self.base.at_ms,
                |op| op.from == from && op.operation == operation && op.to == to,
            )?;
        }
        Ok(())
    }

    pub(super) fn check_close_effect(
        &self,
        ticket: &str,
        op: &super::handoff::Operation,
        facts: &BTreeMap<String, FactValue>,
    ) -> Result<(), PlanError> {
        let (_, status) = item(&self.plan, ticket)?;
        let lifecycle = self.rules.lifecycle(Kind::Change, ticket, status)?;
        let step = declared(lifecycle, ticket, status, &op.operation, Some(&op.to))?;
        if step.from != op.from {
            return Err(PlanError::new(
                PlanCode::Handoff,
                "the change is outside the named close operation's source state",
            ));
        }
        self.check_handoff(Kind::Change, ticket, &step.from, &op.operation, &step.to)?;
        self.settle(
            ticket,
            Kind::Change,
            step,
            &op.operation,
            Some(facts),
            &BTreeMap::new(),
        )?;
        Ok(())
    }

    #[implements("FR-055-AC-27", "FR-090-AC-19")]
    pub(super) fn check_handoff_assignment(&self, id: &str, lane: &str) -> Result<(), PlanError> {
        if self.plan.handoffs.is_empty() && self.plan.delivery.is_empty() {
            return Ok(());
        }
        let affected = if self.plan.change(id).is_some() {
            vec![id.to_owned()]
        } else {
            members(&self.plan, id)
        };
        if !self.plan.handoffs.concerns(&affected) {
            let state = super::delivery::State::new(&self.plan, Some(self.base.at_ms))
                .with_rules(self.rules.of(Kind::Change).ok());
            for ticket in &affected {
                if let Some(hold) = state.holds(ticket).into_iter().find(|held| {
                    !held.missing().is_empty()
                        || held.tickets().iter().any(|t| !affected.contains(t))
                }) {
                    return Err(PlanError::new(
                        PlanCode::Handoff,
                        format!("{ticket} is held: {hold:?}"),
                    ));
                }
            }
            return Ok(());
        }
        let mut proposed = self.plan.clone();
        for ticket in &affected {
            if let Some(status) = proposed.status_mut(ticket) {
                status.lane = Some(lane.to_owned());
            }
        }
        let pending = super::handoff::pending_admissions(&proposed, self.rules, &affected)?;
        super::handoff::check_members(&proposed, self.rules, &affected, self.base.at_ms, |op| {
            pending.contains(op)
        })?;
        let lifecycle = self
            .rules
            .of(Kind::Change)
            .ok()
            .map(|rules| &rules.lifecycle);
        let graph =
            super::handoff::Graph::new(&proposed, &proposed.handoffs, lifecycle, self.base.at_ms)
                .with_admissions(
                    self.rules.of(Kind::Batch).ok(),
                    self.rules.of(Kind::Change).ok(),
                );
        if let Some(hold) = affected
            .iter()
            .find_map(|ticket| graph.next_holds(ticket).into_iter().next())
        {
            return Err(PlanError::new(PlanCode::Handoff, hold.to_string()));
        }
        let evidence =
            crate::factory::view::dispatch_evidence(&self.plan, &self.factory_events, u64::MAX)
                .with_plan_rules(
                    self.rules.of(Kind::Change).ok(),
                    self.rules.of(Kind::Batch).ok(),
                    self.rules.of(Kind::LandingGroup).ok(),
                )
                .at(self.base.at_ms);
        let busy = super::queue::in_progress(&self.plan, self.rules, &evidence)?;
        for subject in std::iter::once(id).chain(
            affected
                .iter()
                .map(String::as_str)
                .filter(|ticket| *ticket != id),
        ) {
            let holds = crate::factory::view::why_not_moving::eligibility_for_lane(
                &self.plan, subject, lane, &busy, &evidence,
            );
            if let Some(hold) = holds.first() {
                return Err(PlanError::new(
                    PlanCode::Handoff,
                    format!("{subject} is held: {hold:?}"),
                ));
            }
        }
        Ok(())
    }

    /// Commit one checked move, including its wait, final status and recorded facts.
    #[implements("FR-075-AC-2", "FR-075-AC-5", "FR-075-AC-6", "FR-076-AC-26")]
    fn apply_move(
        &mut self,
        event: Event,
        operation: &str,
        to: String,
        hold: Option<Hold>,
        settled: Settled,
    ) -> Result<(), PlanError> {
        let id = event.item.as_str();
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        let waits = lifecycle.return_operation(&to).is_some();
        let wait = match (waits, hold) {
            (false, None) => None,
            (true, Some(hold)) => Some(Wait {
                kind: hold.kind,
                reason: hold.reason,
                on: hold.on,
                since_ms: self.base.at_ms,
                by: self.base.by.clone(),
                resumes_to: status
                    .wait
                    .as_ref()
                    .map_or_else(|| status.state.clone(), |wait| wait.resumes_to.clone()),
            }),
            (true, None) => {
                return Err(PlanError::refused(format!(
                    "{to} is a wait and needs a reason: use `ix-board plan hold {id} --operation \
                     {operation} --reason <text>`"
                )));
            }
            (false, Some(_)) => {
                return Err(PlanError::refused(format!(
                    "{operation} leads {id} to {to}, which is not a wait"
                )));
            }
        };
        let event = Event {
            operation: Some(operation.to_owned()),
            from: Some(status.state.clone()),
            to: Some(to.clone()),
            guard_not_checked: settled.guard_not_checked,
            reached_before_recording: event.reached_before_recording
                || self
                    .rules
                    .of(kind)?
                    .pack
                    .operations
                    .get(operation)
                    .is_some_and(|declared| declared.observes),
            ..event
        };
        let id = event.item.as_str();
        let ended = lifecycle.is_final(&to);
        let at_ms = self.base.at_ms;
        if kind == Kind::Batch {
            super::handoff::record_admission(&mut self.plan, id, |op| {
                event.from.as_ref() == Some(&op.from) && op.operation == operation && op.to == to
            });
        }
        if let Some(status) = self.plan.status_mut(id) {
            if status.state != to {
                status.since_ms = at_ms;
                status.state = to;
            }
            status.wait = wait;
            status.ended = ended;
        }
        if kind == Kind::LandingGroup
            && let Some(group) = self
                .plan
                .landing_groups
                .iter_mut()
                .find(|group| group.name == id)
        {
            // Whatever was asked for and read back belongs to the move that is left.
            group.requested = None;
            group.submitted = None;
            group.failed = None;
        }
        if let Some(facts) = settled.facts {
            if let Some(group) = self
                .plan
                .landing_groups
                .iter_mut()
                .find(|group| group.name == id)
            {
                group.facts = facts;
                if settled.base.is_some() {
                    group.base = settled.base;
                }
            } else if let Some(batch) = self.plan.batches.iter_mut().find(|batch| batch.name == id)
            {
                batch.facts = facts;
                if let Some(heads) = settled.heads {
                    batch.heads = heads;
                }
            }
        }
        self.plan.history.push(event);
        Ok(())
    }

    /// Makes the operation a pack names for the members of a landing group that made
    /// `operation`, on each member.
    fn members_follow(&mut self, id: &str, kind: Kind, operation: &str) -> Result<(), PlanError> {
        if kind != Kind::LandingGroup {
            return Ok(());
        }
        let Some(follow) = self
            .rules
            .of(kind)?
            .pack
            .operations
            .get(operation)
            .and_then(|declared| declared.members_make.clone())
        else {
            return Ok(());
        };
        let batches = members(&self.plan, id);
        for batch in batches {
            let event = Event {
                other: Some(id.to_owned()),
                ..self.event(&batch)
            };
            self.step(event, &follow, None, None)?;
        }
        Ok(())
    }

    /// The facts a move of a change made by hand is checked on: what the plan gives of the
    /// ticket, and the sources when the guard reads a fact the plan and the operation do not
    /// give. A source that cannot be read leaves its facts out, so the guard cannot be told and
    /// the move is refused.
    #[implements("FR-076-AC-1")]
    fn change_guard_facts(
        &self,
        ticket: &str,
        guard: Option<&str>,
        operation: &str,
        unavailable: &mut BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, FactValue>, PlanError> {
        let pack = &self.rules.of(Kind::Change)?.pack;
        let mut facts =
            super::facts::ticket_facts_with_events(&self.plan, &self.factory_events, pack, ticket);
        let sets = pack
            .operations
            .get(operation)
            .map(|declared| &declared.sets);
        let needed = guard
            .and_then(|clause| pack.rules.iter().find(|rule| rule.clause == clause))
            .map(|rule| rule.facts.keys().collect::<Vec<_>>())
            .unwrap_or_default();
        let covered = |facts: &BTreeMap<String, FactValue>| {
            needed.iter().all(|fact| {
                facts.contains_key(*fact) || sets.is_some_and(|s| s.contains_key(*fact))
            })
        };
        if !covered(&facts)
            && let Some(sources) = self.rules.observations()
        {
            let required = needed
                .iter()
                .filter(|fact| {
                    !facts.contains_key(**fact) && !sets.is_some_and(|set| set.contains_key(**fact))
                })
                .map(|fact| (*fact).clone())
                .collect::<Vec<_>>();
            match sources.guarded_change_facts(ticket, &required) {
                Ok(read) => {
                    for (fact, value) in read {
                        facts.entry(fact).or_insert(value);
                    }
                }
                Err(error) => {
                    // A guarded read can fail because one required fact is absent while
                    // still having read other useful facts. Preserve those facts so a guard
                    // they fully decide can still be evaluated.
                    if let Ok(read) = sources.change_facts(ticket) {
                        for (fact, value) in read {
                            facts.entry(fact).or_insert(value);
                        }
                    }
                    for fact in required {
                        if !facts.contains_key(&fact) {
                            unavailable.insert(fact, error.clone());
                        }
                    }
                }
            }
        }
        Ok(facts)
    }

    /// What a move does to the facts of a landing group, and whether its guard was checked. A
    /// pack that declares nothing for the operation leaves the guard unchecked. A landing group
    /// runs it on its recorded facts; any other item runs it on `observed` when it is given.
    ///
    /// # Errors
    ///
    /// The guard is broken, or cannot be told, on the facts after the move; or the operation
    /// records the main branch, which could not be read.
    #[implements("FR-076-AC-1", "FR-076-AC-2", "FR-076-AC-5")]
    fn settle(
        &self,
        id: &str,
        kind: Kind,
        step: &Move,
        operation: &str,
        observed: Option<&BTreeMap<String, FactValue>>,
        unavailable: &BTreeMap<String, String>,
    ) -> Result<Settled, PlanError> {
        let rules = self.rules;
        let unchecked = || Settled {
            guard_not_checked: step.guard.clone(),
            ..Settled::default()
        };
        let Some(declared) = rules.of(kind)?.pack.operations.get(operation) else {
            return Ok(unchecked());
        };
        let (seen, facts, base, heads, group_unavailable) =
            if let Some(group) = self.plan.landing_group(id) {
                let mut recorded = group.facts.clone();
                recorded.extend(declared.sets.clone());
                let base = if declared.records_base {
                    let head = self.main_head(&group.repository).map_err(|reason| {
                    PlanError::refused(format!(
                        "{operation} records the head of the main branch of {}, which could not \
                         be read: {reason}",
                        group.repository
                    ))
                })?;
                    Some(head)
                } else {
                    group.base.clone()
                };
                let mut unavailable = BTreeMap::new();
                let seen =
                    self.group_facts(id, &step.to, &recorded, base.as_deref(), &mut unavailable)?;
                (seen, Some(recorded), base, None, unavailable)
            } else if let Some(batch) = self.plan.batch(id) {
                let mut recorded = batch.facts.clone();
                recorded.extend(declared.sets.clone());
                let heads = if declared.records_head {
                    Some(self.pull_request_heads(&batch.members).map_err(|reason| {
                    PlanError::refused(format!(
                        "{operation} records the pull request heads of {id}, which could not be \
                         read: {reason}"
                    ))
                })?)
                } else {
                    None
                };
                let Some(observed) = observed else {
                    // A move made by hand records its facts and heads and leaves the guard unchecked.
                    return Ok(Settled {
                        guard_not_checked: step.guard.clone(),
                        facts: Some(recorded),
                        heads,
                        base: None,
                    });
                };
                let stored = heads.as_ref().unwrap_or(&batch.heads);
                let seen = self.batch_guard_facts(id, observed, &recorded, stored)?;
                (seen, Some(recorded), None, heads, BTreeMap::new())
            } else if let Some(observed) = observed {
                let mut seen = observed.clone();
                seen.extend(
                    declared
                        .sets
                        .iter()
                        .map(|(fact, value)| (fact.clone(), FactValue::Boolean(*value))),
                );
                (seen, None, None, None, BTreeMap::new())
            } else {
                return Ok(unchecked());
            };
        let settled = |guard_not_checked| Settled {
            guard_not_checked,
            facts: facts.clone(),
            base: base.clone().filter(|_| declared.records_base),
            heads: heads.clone(),
        };
        let Some(guard) = &step.guard else {
            return Ok(settled(None));
        };
        match rules.check_rule(kind, guard, &seen)? {
            (Verdict::Holds, _) => Ok(settled(None)),
            (Verdict::Broken, _) => Err(PlanError::refused(format!(
                "{operation} would leave {id} breaking {guard}{}",
                rules
                    .of(kind)?
                    .pack
                    .rules
                    .iter()
                    .find(|rule| rule.clause == *guard)
                    .map_or_else(String::new, |rule| format!(": {}", rule.title))
            ))),
            (Verdict::CannotTell, missing) => Err(PlanError::refused(format!(
                "{operation} needs {guard} to hold on {id}, and it cannot be told{}",
                if missing.is_empty() {
                    String::new()
                } else {
                    let reasons = missing
                        .iter()
                        .filter_map(|fact| {
                            group_unavailable
                                .get(fact)
                                .or_else(|| unavailable.get(fact))
                        })
                        .cloned()
                        .collect::<Vec<_>>();
                    format!(
                        ": the plan and its sources do not supply {}{}",
                        missing.join(", "),
                        if reasons.is_empty() {
                            String::new()
                        } else {
                            format!("; GitHub read refused: {}", reasons.join("; "))
                        }
                    )
                }
            ))),
        }
    }

    /// The head of every pull request of `tickets`, by pull request.
    fn pull_request_heads(&self, tickets: &[String]) -> Result<BTreeMap<String, String>, String> {
        let sources = self
            .rules
            .observations()
            .ok_or_else(|| "no source of the pull requests was given".to_owned())?;
        let mut heads = BTreeMap::new();
        for ticket in tickets {
            heads.extend(sources.pull_request_heads(ticket)?);
        }
        Ok(heads)
    }

    /// The facts the rules of a batch read: what its members' sources give, then what its
    /// operations set, which is false until one sets it. A fact an operation that records heads
    /// sets holds only while every pull request of the batch is still at the head `stored`; when
    /// the heads cannot be read it is missing.
    pub(super) fn batch_guard_facts(
        &self,
        id: &str,
        observed: &BTreeMap<String, FactValue>,
        recorded: &BTreeMap<String, bool>,
        stored: &BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, FactValue>, PlanError> {
        let pack = &self.rules.of(Kind::Batch)?.pack;
        let mut seen = observed.clone();
        for name in pack.operations.values().flat_map(|op| op.sets.keys()) {
            let value = recorded.get(name).copied().unwrap_or(false);
            if recorded.contains_key(name) || !seen.contains_key(name) {
                seen.insert(name.clone(), FactValue::Boolean(value));
            }
        }
        let bound = pack
            .operations
            .values()
            .filter(|op| op.records_head)
            .flat_map(|op| op.sets.keys())
            .collect::<Vec<_>>();
        if bound
            .iter()
            .any(|name| seen.get(*name) == Some(&FactValue::Boolean(true)))
        {
            let members = members(&self.plan, id);
            let now = self.pull_request_heads(&members);
            for name in bound {
                if seen.get(name) != Some(&FactValue::Boolean(true)) {
                    continue;
                }
                match &now {
                    Ok(now) => {
                        seen.insert(
                            name.clone(),
                            FactValue::Boolean(!stored.is_empty() && now == stored),
                        );
                    }
                    Err(_) => {
                        seen.remove(name);
                    }
                }
            }
        }
        Ok(seen)
    }
    /// The head of the main branch of `repository`, from the sources.
    fn main_head(&self, repository: &str) -> Result<String, String> {
        self.rules
            .observations()
            .ok_or_else(|| "no source of the main branch was given".to_owned())?
            .main_head(repository)
    }

    /// The facts the rules of a landing group read, with the group in `state`, `recorded` as its
    /// yes-or-no facts and `base` the main head its test was asked for. A fact an operation of
    /// the pack sets is false until one sets it. `base_is_main` is the comparison of `base` with
    /// the main branch now; it is missing when the main branch cannot be read.
    #[implements("FR-076-AC-26")]
    pub(super) fn group_facts(
        &self,
        id: &str,
        state: &str,
        recorded: &BTreeMap<String, bool>,
        base: Option<&str>,
        unavailable: &mut BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, FactValue>, PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        let count = i64::try_from(members(&self.plan, id).len()).unwrap_or(i64::MAX);
        let group = self.plan.landing_group(id);
        let first = group.and_then(|group| {
            group
                .members
                .iter()
                .map(|m| m.joined_ms.div_euclid(1000))
                .min()
        });
        let mut facts = BTreeMap::from([
            ("members".to_owned(), FactValue::Integer(count)),
            (
                "observed_at".to_owned(),
                FactValue::Time(Some(self.base.at_ms.div_euclid(1000))),
            ),
            ("first_member_at".to_owned(), FactValue::Time(first)),
            (
                "taking_members".to_owned(),
                FactValue::Boolean(lifecycle.moves(state, ADD).next().is_some()),
            ),
        ]);
        let pack = &self.rules.of(kind)?.pack;
        match (base, group) {
            (None, _) => {
                facts.insert("base_is_main".to_owned(), FactValue::Boolean(false));
            }
            (Some(base), Some(group)) => match self.main_head(&group.repository) {
                Ok(head) => {
                    facts.insert("base_is_main".to_owned(), FactValue::Boolean(base == head));
                }
                Err(error) => {
                    unavailable.insert("base_is_main".to_owned(), error);
                }
            },
            (Some(_), None) => {}
        }
        if pack
            .operations
            .values()
            .map(|op| &op.when)
            .chain(pack.late_discovery.iter().map(|entry| &entry.when))
            .any(|when| when.contains_key(ALL_MEMBERS_MERGED))
        {
            // Merged for every member of every batch; left out when a batch's sources do not say.
            let merged = members(&self.plan, id)
                .iter()
                .map(|batch| match self.batch_facts(batch) {
                    Ok(facts) => Some(facts),
                    Err(error) => {
                        unavailable.insert(ALL_MEMBERS_MERGED.to_owned(), error);
                        None
                    }
                })
                .map(|facts| facts.and_then(|facts| facts.get(ALL_MEMBERS_MERGED).cloned()))
                .collect::<Option<Vec<_>>>();
            if let Some(batches) = merged
                && !batches.is_empty()
            {
                let all = batches
                    .iter()
                    .all(|value| *value == FactValue::Boolean(true));
                facts.insert(ALL_MEMBERS_MERGED.to_owned(), FactValue::Boolean(all));
            }
        }
        for name in pack.operations.values().flat_map(|op| op.sets.keys()) {
            if name == ALL_MEMBERS_MERGED {
                continue;
            }
            facts.entry(name.clone()).or_insert_with(|| {
                FactValue::Boolean(recorded.get(name).copied().unwrap_or(false))
            });
        }
        Ok(facts)
    }

    /// Makes `operation` when the item's lifecycle declares it anywhere, else only records the
    /// event.
    #[implements("FR-075-AC-9", "FR-075-AC-14")]
    fn own_step(
        &mut self,
        event: Event,
        operation: &str,
        observed: Option<&BTreeMap<String, FactValue>>,
    ) -> Result<(), PlanError> {
        let (_, lifecycle) = self.open(&event.item)?;
        if lifecycle.declared_from(operation).is_empty() {
            self.plan.history.push(event);
            Ok(())
        } else {
            self.step_with(event, operation, None, None, observed)
        }
    }

    /// Records that the members of a container change: by `operation` when its lifecycle declares
    /// it from the container's state, else only while the container is in its start state.
    #[implements("FR-075-AC-8")]
    fn member_step(&mut self, event: Event, operation: &str) -> Result<(), PlanError> {
        let id = event.item.clone();
        let (kind, lifecycle) = self.open(&id)?;
        if kind == Kind::Batch
            && let Some((_, group)) = container(&self.plan, self.rules, &id)?
        {
            return Err(PlanError::refused(format!(
                "{id} is in landing group {group}, so its members do not change; take it out with \
                 `ix-board plan eject {id}`"
            )));
        }
        let (_, status) = item(&self.plan, &id)?;
        if lifecycle.moves(&status.state, operation).next().is_some() {
            self.step(event, operation, None, None)
        } else if status.state == lifecycle.start() {
            self.plan.history.push(event);
            Ok(())
        } else {
            let error = undeclared(lifecycle, &id, &status.state, operation);
            Err(PlanError::new(
                error.code,
                format!(
                    "{}. Members change freely only in {}",
                    error.message,
                    lifecycle.start()
                ),
            ))
        }
    }

    /// Checks the limits of the container `id` as it now is.
    #[implements("FR-075-AC-12")]
    fn check_limits(&mut self, id: &str) -> Result<(), PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        let count = i64::try_from(members(&self.plan, id).len()).unwrap_or(i64::MAX);
        let seconds = |ms: i64| ms.div_euclid(1000);
        let mut facts = BTreeMap::from([
            ("members".to_owned(), FactValue::Integer(count)),
            (
                "observed_at".to_owned(),
                FactValue::Time(Some(seconds(self.base.at_ms))),
            ),
        ]);
        if let Some(group) = self.plan.landing_group(id) {
            let first = group.members.iter().map(|m| seconds(m.joined_ms)).min();
            facts.insert("first_member_at".to_owned(), FactValue::Time(first));
            let taking = lifecycle.moves(&status.state, ADD).next().is_some();
            facts.insert("taking_members".to_owned(), FactValue::Boolean(taking));
        }
        let untold = self.rules.check_limits(kind, id, &facts)?;
        self.untold.extend(untold);
        Ok(())
    }

    /// Puts tickets in the plan.
    ///
    /// # Errors
    ///
    /// A malformed ticket or repository, or a ticket already in the plan.
    #[implements("FR-075-AC-1")]
    pub fn add(&mut self, tickets: &[String], repository: &str) -> Result<(), PlanError> {
        check_repository(repository)?;
        for ticket in tickets {
            if !crate::work_scope::is_ticket_identifier(ticket) {
                return Err(PlanError::refused(format!(
                    "{ticket} is not a ticket identifier such as TEAM-12"
                )));
            }
            if let Some(change) = self.plan.change(ticket) {
                return Err(PlanError::refused(format!(
                    "{ticket} is already in the plan, in state {}",
                    change.status.state
                )));
            }
            let status = self.start(Kind::Change)?;
            let event = Event {
                to: Some(status.state.clone()),
                ..self.event(ticket)
            };
            self.plan.changes.push(Change {
                ticket: ticket.clone(),
                repository: repository.to_owned(),
                radius: None,
                status,
            });
            self.plan.history.push(event);
            self.mark_last(Mark::Added);
        }
        Ok(())
    }

    /// Refuses a name that is malformed, a ticket identifier, or was ever used in this plan.
    fn check_name(&self, name: &str) -> Result<(), PlanError> {
        let valid = name.starts_with(|c: char| c.is_ascii_alphabetic())
            && name.len() <= 64
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
            && !crate::work_scope::is_ticket_identifier(name);
        if !valid {
            return Err(PlanError::refused(format!(
                "{name:?} is not a name: use up to 64 letters, digits, `-`, `_` and `.`, a letter \
                 first, and not the form of a ticket identifier"
            )));
        }
        let activities = self.activity_history();
        if self.plan.kind(name).is_some()
            || self
                .plan
                .history
                .iter()
                .chain(activities.iter())
                .any(|event| event.names(name))
        {
            return Err(PlanError::refused(format!(
                "the name {name} is or was used in this plan"
            )));
        }
        Ok(())
    }

    /// `base` when no item ever had that name in this plan, else `base` with the first number
    /// from 2 that makes a free one.
    pub(super) fn fresh_name(&self, base: &str) -> String {
        if self.check_name(base).is_ok() {
            return base.to_owned();
        }
        (2..)
            .map(|number| format!("{base}-{number}"))
            .find(|name| self.check_name(name).is_ok())
            .unwrap_or_else(|| base.to_owned())
    }

    /// Refuses tickets that cannot join a batch. A change of any repository may join.
    #[implements("FR-075-AC-7", "FR-081-AC-5")]
    fn check_joining(&self, tickets: &[String]) -> Result<(), PlanError> {
        for (index, ticket) in tickets.iter().enumerate() {
            self.open_as(ticket, Kind::Change)?;
            if tickets[..index].contains(ticket) {
                return Err(PlanError::refused(format!("{ticket} is named twice")));
            }
            if let Some((_, batch)) = container(&self.plan, self.rules, ticket)? {
                return Err(PlanError::refused(format!(
                    "{ticket} is already in batch {batch}"
                )));
            }
        }
        Ok(())
    }

    /// Sets the repositories of the batch `name` from its members as they now are: its
    /// repository is that of its first member, and its other repositories those of the rest that
    /// differ, in member order, each once.
    #[implements("FR-081-AC-5")]
    fn follow_repositories(&mut self, name: &str) -> Result<(), PlanError> {
        let batch = self.plan.batch(name).ok_or_else(|| {
            PlanError::new(
                PlanCode::UnknownItem,
                format!("the plan has no batch {name}"),
            )
        })?;
        let mut repositories = batch
            .members
            .iter()
            .map(|member| repository(&self.plan, member).to_owned());
        let Some(first) = repositories.next() else {
            return Ok(());
        };
        let mut others: Vec<String> = Vec::new();
        for own in repositories {
            if own != first && !others.contains(&own) {
                others.push(own);
            }
        }
        let batch = self.batch_mut(name)?;
        batch.repository = first;
        batch.other_repositories = others;
        Ok(())
    }

    /// Creates a batch of `tickets`, in that order.
    ///
    /// # Errors
    ///
    /// The name or a ticket cannot be used, or a limit is exceeded.
    #[implements("FR-075-AC-7", "FR-075-AC-12")]
    pub fn batch_create(
        &mut self,
        name: &str,
        tickets: &[String],
        lane: Option<&str>,
    ) -> Result<(), PlanError> {
        self.check_name(name)?;
        let first = tickets
            .first()
            .ok_or_else(|| PlanError::refused("a batch needs a ticket"))?;
        item(&self.plan, first)?;
        let repository = repository(&self.plan, first).to_owned();
        self.check_joining(tickets)?;
        let mut status = self.start(Kind::Batch)?;
        status.lane = lane.map(checked_lane).transpose()?;
        let event = Event {
            to: Some(status.state.clone()),
            members: tickets.to_vec(),
            other: lane.map(str::to_owned),
            ..self.event(name)
        };
        self.plan.batches.push(Batch {
            name: name.to_owned(),
            repository,
            other_repositories: Vec::new(),
            members: tickets.to_vec(),
            waits_on: Vec::new(),
            builds: Vec::new(),
            dispatch: None,
            planning: Default::default(),
            verification: None,
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            status,
        });
        self.plan.history.push(event);
        self.mark_last(Mark::Added);
        self.follow_repositories(name)?;
        self.check_limits(name)
    }

    /// Records `risk` as the risk level of each member of the batch `name` whose radius has none;
    /// a member with a level keeps it. A round reads these levels, so a batch is planned with them.
    ///
    /// # Errors
    ///
    /// The batch is not in the plan, or the level is not one the change pack declares or has no
    /// reason.
    #[implements("FR-081-AC-8")]
    pub fn batch_risk(&mut self, name: &str, risk: &Risk) -> Result<(), PlanError> {
        self.check_risk(risk)?;
        let members: Vec<String> = self
            .plan
            .batch(name)
            .ok_or_else(|| {
                PlanError::new(
                    PlanCode::UnknownItem,
                    format!("the plan has no batch {name}"),
                )
            })?
            .members
            .clone();
        for ticket in members {
            let has_level = self
                .plan
                .change(&ticket)
                .and_then(|change| change.radius.as_ref())
                .is_some_and(|radius| radius.risk.is_some());
            if !has_level {
                self.radius_set(
                    &ticket,
                    RadiusEdit {
                        risk: Some(risk.clone()),
                        ..RadiusEdit::default()
                    },
                )?;
            }
        }
        Ok(())
    }

    /// Records the batches that must be finished before the batch `name` starts, replacing the
    /// recorded list; an empty list clears it. A wave is derived from these waits.
    ///
    /// # Errors
    ///
    /// The batch or one it waits on is not in the plan, a batch waits on itself or twice on one,
    /// or the waits lead back to the batch.
    #[implements("FR-075-AC-19")]
    pub fn batch_waits_on(&mut self, name: &str, on: &[String]) -> Result<(), PlanError> {
        let current = self
            .plan
            .batch(name)
            .ok_or_else(|| {
                PlanError::new(
                    PlanCode::UnknownItem,
                    format!("the plan has no batch {name}"),
                )
            })?
            .waits_on
            .clone();
        check_distinct("--waits-on", on)?;
        for other in on {
            if other == name {
                return Err(PlanError::refused(format!(
                    "batch {name} cannot wait on itself"
                )));
            }
            if self.plan.batch(other).is_none() {
                return Err(PlanError::new(
                    PlanCode::UnknownItem,
                    format!("the plan has no batch {other} for {name} to wait on"),
                ));
            }
        }
        if let Some(cycle) = batch_cycle(&self.plan, name, on) {
            return Err(PlanError::refused(format!(
                "{name} would wait on itself through {}",
                cycle.join(" -> ")
            )));
        }
        if current == on {
            return Err(PlanError::refused(format!(
                "batch {name} already waits on exactly that"
            )));
        }
        self.batch_mut(name)?.waits_on = on.to_vec();
        let event = Event {
            members: on.to_vec(),
            reason: Some(if on.is_empty() {
                "waits on no batch".to_owned()
            } else {
                "waits on the batches listed".to_owned()
            }),
            ..self.event(name)
        };
        self.plan.history.push(event);
        self.mark_last(Mark::WaitsSet);
        Ok(())
    }

    /// Records a build the batch `name` needs, or the request ix-build gave it once submitted. A
    /// purpose already recorded takes the request; a purpose that is new is added last.
    ///
    /// # Errors
    ///
    /// The batch is not in the plan, or the purpose or request is blank.
    #[implements("FR-075-AC-20")]
    pub fn batch_build(
        &mut self,
        name: &str,
        purpose: &str,
        targets: &[String],
        request: Option<&str>,
    ) -> Result<(), PlanError> {
        if purpose.trim().is_empty() || request.is_some_and(|request| request.trim().is_empty()) {
            return Err(PlanError::refused(
                "a build needs a purpose, and a request id when given is not blank",
            ));
        }
        let batch = self.batch_mut(name)?;
        let found = batch
            .builds
            .iter_mut()
            .find(|build| build.purpose == purpose);
        let said = match (found, request) {
            (Some(build), Some(request)) => {
                if !targets.is_empty() {
                    build.targets = targets.to_vec();
                }
                build.request = Some(request.to_owned());
                build.failed = None;
                format!("build {purpose} submitted as {request}")
            }
            (Some(_), None) => {
                return Err(PlanError::refused(format!(
                    "batch {name} already needs a build for {purpose}"
                )));
            }
            (None, request) => {
                batch.builds.push(BatchBuild {
                    purpose: purpose.to_owned(),
                    targets: targets.to_vec(),
                    request: request.map(str::to_owned),
                    failed: None,
                });
                format!("needs a build for {purpose}")
            }
        };
        let event = Event {
            reason: Some(said),
            ..self.event(name)
        };
        self.plan.history.push(event);
        Ok(())
    }

    /// Records a tag or release. Reusing its kind and reference updates the supplied clocks.
    ///
    /// # Errors
    /// The batch is absent, the reference is blank, or an observed time is in the future.
    pub fn batch_release_activity(
        &mut self,
        name: &str,
        mut activity: ReleaseActivity,
    ) -> Result<(), PlanError> {
        if activity.reference.trim().is_empty() {
            return Err(PlanError::refused("a tag or release needs a reference"));
        }
        if activity
            .observed
            .is_some_and(|at| at.millis() > self.base.at_ms)
        {
            return Err(PlanError::refused(
                "an observed time cannot be in the future",
            ));
        }
        self.batch_mut(name)?;
        let durable = self.activity_history();
        let mut activities = self.plan.release_activities_from(name, &durable);
        if let Some(prior) = activities
            .iter_mut()
            .find(|prior| prior.kind == activity.kind && prior.reference == activity.reference)
        {
            activity.planned = activity.planned.or(prior.planned);
            activity.observed = activity.observed.or(prior.observed);
            if *prior == activity {
                return Ok(());
            }
            *prior = activity;
        } else {
            activities.push(activity);
        }
        self.record_release_activities(name, &activities)
    }

    fn record_release_activities(
        &mut self,
        name: &str,
        activities: &[ReleaseActivity],
    ) -> Result<(), PlanError> {
        let reason = serde_json::to_string(activities)
            .map_err(|error| PlanError::refused(error.to_string()))?;
        self.plan.history.push(Event {
            command: RELEASE_ACTIVITY.into(),
            reason: Some(reason),
            ..self.event(name)
        });
        Ok(())
    }

    /// Records how the batch `name` is to be tested and reviewed, replacing what was recorded.
    ///
    /// # Errors
    ///
    /// The batch is not in the plan, or nothing is named.
    #[implements("FR-075-AC-26")]
    pub fn batch_verify(
        &mut self,
        name: &str,
        verification: Verification,
    ) -> Result<(), PlanError> {
        if verification == Verification::default() {
            return Err(PlanError::refused(
                "name a target, a review method, a review scope or a round limit",
            ));
        }
        self.batch_mut(name)?.verification = Some(verification);
        let event = Event {
            reason: Some("recorded how it is tested and reviewed".to_owned()),
            ..self.event(name)
        };
        self.plan.history.push(event);
        Ok(())
    }

    /// Records the assignment that gave the batch `name` to `lane`, and the plan revision it was
    /// made from, once: the first dispatch is the baseline.
    ///
    /// # Errors
    ///
    /// The batch is not in the plan.
    #[implements("FR-075-AC-24")]
    pub fn batch_dispatched(
        &mut self,
        name: &str,
        lane: &str,
        assignment_ms: i64,
        plan_revision: u64,
    ) -> Result<(), PlanError> {
        let batch = self
            .plan
            .batch(name)
            .ok_or_else(|| PlanError::refused(format!("unknown batch {name}")))?;
        let stage = super::handoff::assignment_stage(&self.plan, self.rules, &batch.members)?;
        self.batch_dispatched_for(name, lane, assignment_ms, plan_revision, stage)
    }

    pub(super) fn batch_dispatched_for(
        &mut self,
        name: &str,
        lane: &str,
        assignment_ms: i64,
        plan_revision: u64,
        stage: crate::factory::event::Stage,
    ) -> Result<(), PlanError> {
        let lane = checked_lane(lane)?;
        let batch = self
            .plan
            .batch(name)
            .ok_or_else(|| PlanError::refused(format!("unknown batch {name}")))?;
        let entries = self
            .rules
            .of(Kind::Batch)
            .ok()
            .and_then(|rules| super::handoff::Bindings::load(rules).ok());
        super::handoff::check_members(
            &self.plan,
            self.rules,
            &batch.members,
            self.base.at_ms,
            |op| {
                op.from == batch.status.state
                    && entries.as_ref().is_none_or(|bindings| {
                        bindings
                            .matching(op)
                            .is_some_and(|binding| binding.dispatch_stage() == Some(stage))
                    })
            },
        )?;
        let typed = batch.members.iter().any(|member| {
            self.plan
                .handoffs
                .path(member)
                .is_some_and(|path| !path.admissions.is_empty())
        });
        let already_recorded = typed && self.factory_events.iter().any(|record| {
            record.event_time.is_some_and(|at| at.millis() == assignment_ms)
                && matches!(&record.payload, crate::factory::event::Payload::PlanDispatchRecorded(dispatch)
                    if dispatch.item.as_str() == name && dispatch.stage == stage && dispatch.lane.as_str() == lane)
        });
        if typed {
            let state = batch.status.state.clone();
            super::handoff::record_admission(&mut self.plan, name, |op| {
                op.from == state
                    && entries
                        .as_ref()
                        .and_then(|model| model.matching(op))
                        .and_then(|binding| binding.dispatch_stage())
                        == Some(stage)
            });
        }
        let batch = self.batch_mut(name)?;
        // The baseline is kept from the first dispatch: a retry of the same assignment adds
        // nothing, and another lane is not a retry.
        if let Some(first) = &batch.dispatch {
            if first.lane != lane {
                return Err(PlanError::refused(format!(
                    "batch {name} was dispatched to {} as assignment {}; its baseline is kept",
                    first.lane, first.assignment_ms
                )));
            }
            if !typed || already_recorded {
                return Ok(());
            }
        } else {
            batch.dispatch = Some(Dispatch {
                lane: lane.clone(),
                assignment_ms,
                plan_revision,
                members: batch.members.clone(),
            });
        }
        let event = Event {
            at_ms: if typed {
                assignment_ms
            } else {
                self.base.at_ms
            },
            other: Some(lane),
            reason: Some(format!(
                "dispatched as assignment {assignment_ms} from plan revision {plan_revision}"
            )),
            ..self.event(name)
        };
        self.plan.history.push(event);
        self.mark_last(Mark::Dispatched(stage));
        Ok(())
    }

    /// Records an observed outcome in one lifecycle move or, if absent, a pack late discovery.
    /// A source id already recorded for the item records nothing.
    ///
    /// # Errors
    ///
    /// The operation is structural, undeclared from this state or its conditions cannot be met.
    #[implements("FR-076-AC-26")]
    pub fn reconcile(
        &mut self,
        id: &str,
        operation: &str,
        source: Option<&str>,
        evidence: &str,
    ) -> Result<(), PlanError> {
        if let Some(source) = source
            && (self
                .plan
                .history
                .iter()
                .any(|event| event.item == id && event.source.as_deref() == Some(source))
                || self.factory_events.iter().any(|event| {
                    matches!(
                        &event.payload,
                        crate::factory::event::Payload::PlanReconciled(reconciled)
                            if reconciled.item.as_str() == id
                                && reconciled.source.as_deref() == Some(source)
                    ) || matches!(
                        &event.payload,
                        crate::factory::event::Payload::PlanActivityRecorded(record)
                            if record.activity.item == id
                                && record.activity.source.as_deref() == Some(source)
                    )
                }))
        {
            return Ok(());
        }
        self.refuse_structural(id, operation)?;
        let event = Event {
            reason: Some(evidence.to_owned()),
            source: source.map(str::to_owned),
            reached_before_recording: true,
            ..self.event(id)
        };
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        if lifecycle.moves(&status.state, operation).next().is_some() {
            return self.step(event, operation, None, None);
        }
        let pack = &self.rules.of(kind)?.pack;
        let entry = pack
            .late_discovery
            .iter()
            .find(|entry| entry.operation == operation && entry.from.contains(&status.state))
            .ok_or_else(|| undeclared(lifecycle, id, &status.state, operation))?;
        self.check_handoff(kind, id, &status.state, operation, &entry.to)?;
        if !lifecycle.states.contains(&entry.to) {
            return Err(PlanError::new(
                PlanCode::Rules,
                format!(
                    "{operation} leads to {}, outside lifecycle {}",
                    entry.to, lifecycle.id
                ),
            ));
        }
        if !entry.when.is_empty() {
            let mut unavailable = BTreeMap::new();
            let needed = entry.when.keys().cloned().collect::<Vec<_>>();
            let facts = self.discovery_facts(id, kind, &needed, &mut unavailable)?;
            match Self::due_by(&entry.when, &facts) {
                Ok(true) => {}
                Ok(false) => {
                    return Err(PlanError::refused(format!(
                        "{id} does not meet the conditions of {operation}"
                    )));
                }
                Err(missing) => {
                    let reasons = missing
                        .iter()
                        .filter_map(|fact| unavailable.get(fact))
                        .cloned()
                        .collect::<Vec<_>>();
                    return Err(PlanError::refused(format!(
                        "{operation} on {id} needs facts the sources do not supply: {}{}",
                        missing.join(", "),
                        if reasons.is_empty() {
                            String::new()
                        } else {
                            format!("; GitHub read refused: {}", reasons.join("; "))
                        }
                    )));
                }
            }
        }
        let mut settled = Settled::default();
        if kind != Kind::Change && !entry.sets.is_empty() {
            let mut facts = self
                .plan
                .batch(id)
                .map(|batch| batch.facts.clone())
                .or_else(|| self.plan.landing_group(id).map(|group| group.facts.clone()))
                .unwrap_or_default();
            facts.extend(entry.sets.clone());
            settled.facts = Some(facts);
        }
        self.apply_move(event, operation, entry.to.clone(), None, settled)
    }

    /// Check conditions on the sources before applying any facts the discovery sets.
    #[implements("FR-076-AC-26")]
    fn discovery_facts(
        &self,
        id: &str,
        kind: Kind,
        required: &[String],
        unavailable: &mut BTreeMap<String, String>,
    ) -> Result<BTreeMap<String, FactValue>, PlanError> {
        match kind {
            Kind::Change => self
                .rules
                .observations()
                .ok_or_else(|| PlanError::refused("no source of the change's facts was given"))?
                .guarded_change_facts(id, required)
                .map_err(PlanError::refused),
            Kind::Batch => self.batch_facts(id).map_err(PlanError::refused),
            Kind::LandingGroup => {
                let group = self.plan.landing_group(id).ok_or_else(|| {
                    PlanError::new(PlanCode::UnknownItem, format!("no landing group {id}"))
                })?;
                self.group_facts(
                    id,
                    &group.status.state,
                    &group.facts,
                    group.base.as_deref(),
                    unavailable,
                )
            }
        }
    }

    /// Carries the item `id` through the moves a pack declares for giving it to `lane`
    /// (`on_assign`), one after another from its state, each only where its lifecycle declares it;
    /// then the lane is set. A move the guard refuses refuses the whole assignment.
    ///
    /// # Errors
    ///
    /// The item is final, the lane is malformed, or a move the pack declares is refused.
    #[implements("FR-075-AC-23")]
    pub fn assign_on(&mut self, id: &str, lane: &str) -> Result<(), PlanError> {
        let (kind, _) = self.open(id)?;
        let lane = checked_lane(lane)?;
        self.check_handoff_assignment(id, &lane)?;
        let wanted: BTreeSet<String> = self
            .rules
            .of(kind)
            .map(|kind| {
                kind.pack
                    .operations
                    .iter()
                    .filter(|(_, declared)| declared.on_assign)
                    .map(|(name, _)| name.clone())
                    .collect()
            })
            .unwrap_or_default();
        let mut made = BTreeSet::new();
        let mut laned = false;
        while let Some(operation) = self.next_on_assign(id, &wanted, &made)? {
            if operation == ASSIGN {
                self.assign(id, Some(&lane))?;
                laned = true;
            } else {
                self.step(self.event(id), &operation, None, None)?;
            }
            made.insert(operation);
        }
        // An item whose lifecycle declares assigning only from another state is recorded and
        // takes the lane when it gets there.
        if !laned && self.may_take_lane(id, &lane)? {
            self.assign(id, Some(&lane))?;
        }
        Ok(())
    }

    /// Whether `id` does not hold `lane` yet and its lifecycle lets the lane be set from its state:
    /// it declares no assigning, or declares it from the state the item is in.
    fn may_take_lane(&self, id: &str, lane: &str) -> Result<bool, PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        if status.lane.as_deref() == Some(lane) {
            return Ok(false);
        }
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        Ok(lifecycle.declared_from(ASSIGN).is_empty()
            || lifecycle.moves(&status.state, ASSIGN).next().is_some())
    }

    /// The operation in `wanted`, not yet `made`, that the lifecycle declares from the item's
    /// state; none when the item waits, is final or has none.
    fn next_on_assign(
        &self,
        id: &str,
        wanted: &BTreeSet<String>,
        made: &BTreeSet<String>,
    ) -> Result<Option<String>, PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        if status.wait.is_some() || lifecycle.is_final(&status.state) {
            return Ok(None);
        }
        Ok(lifecycle
            .operations(&status.state)
            .into_iter()
            .find(|operation| wanted.contains(*operation) && !made.contains(*operation))
            .map(str::to_owned))
    }

    /// Record explicit demand without changing assignments or dispatch.
    #[implements("FR-075-AC-1", "FR-075-AC-16")]
    pub(super) fn batch_demand(
        &mut self,
        name: &str,
        lanes: Option<u16>,
        reason: &str,
        allow_incompatible_readers: bool,
    ) -> Result<(), PlanError> {
        if lanes.is_some() && !allow_incompatible_readers {
            return Err(PlanError::refused(
                "batch demand writes batch.planning, which older ix-board readers may refuse; upgrade the readers or pass --allow-incompatible-readers after confirming they can handle this field",
            ));
        }
        if reason.trim().is_empty() {
            return Err(PlanError::refused("lane demand requires a reason"));
        }
        self.open_as(name, Kind::Batch)?;
        let batch = self.batch_mut(name)?;
        let old = std::mem::replace(&mut batch.planning.requested_lanes, lanes);
        let count = |n: Option<u16>| n.map_or_else(|| "unknown".to_owned(), |n| n.to_string());
        self.plan.history.push(Event {
            reason: Some(format!(
                "lanes requested {} to {} ({reason})",
                count(old),
                count(lanes)
            )),
            ..self.event(name)
        });
        Ok(())
    }

    /// Keep previous analyses, including findings superseded by this pass.
    #[implements("FR-075-AC-1", "FR-075-AC-16")]
    pub(super) fn batch_analysis(
        &mut self,
        args: &super::analysis::AnalysisArgs,
    ) -> Result<(), PlanError> {
        use super::analysis::{Record, basis};
        if !args.allow_incompatible_readers {
            return Err(PlanError::refused(
                "batch analysis writes batch.planning, which older ix-board readers may refuse; upgrade the readers or pass --allow-incompatible-readers after confirming they can handle this field",
            ));
        }
        self.open_as(&args.name, Kind::Batch)?;
        let event = self.event(&args.name);
        if [
            &args.inputs,
            &args.evidence,
            &args.finding,
            &args.owner,
            &args.next,
            &args.reason,
        ]
        .iter()
        .any(|text| text.trim().is_empty())
        {
            return Err(PlanError::refused(
                "an analysis requires inputs, evidence, finding, owner, next action and reason",
            ));
        }
        if args
            .valid_until
            .is_some_and(|end| end.millis() <= event.at_ms)
        {
            return Err(PlanError::refused("the analysis would already be expired"));
        }
        let batch = self.plan.batch(&args.name).ok_or_else(|| {
            PlanError::new(
                PlanCode::UnknownItem,
                format!("the plan has no batch {}", args.name),
            )
        })?;
        let record = Record {
            by: event.by.clone(),
            at_ms: event.at_ms,
            inputs: args.inputs.clone(),
            evidence: args.evidence.clone(),
            finding: args.finding.clone(),
            owner: args.owner.clone(),
            next: args.next.clone(),
            reason: args.reason.clone(),
            partial: args.partial,
            valid_until: args.valid_until,
            basis: basis(&self.plan, batch, args.kind)?,
        };
        self.batch_mut(&args.name)?
            .planning
            .analyses
            .entry(args.kind)
            .or_default()
            .push(record);
        self.plan.history.push(Event {
            reason: Some(format!(
                "{}: {} ({})",
                args.kind.label(),
                args.finding,
                args.reason
            )),
            ..event
        });
        Ok(())
    }

    fn batch_mut(&mut self, name: &str) -> Result<&mut Batch, PlanError> {
        self.plan
            .batches
            .iter_mut()
            .find(|batch| batch.name == name)
            .ok_or_else(|| {
                PlanError::new(
                    PlanCode::UnknownItem,
                    format!("the plan has no batch {name}"),
                )
            })
    }

    /// Adds `tickets` at the end of a batch.
    ///
    /// # Errors
    ///
    /// The batch takes no members now, a ticket cannot join, or a limit is exceeded.
    #[implements("FR-075-AC-7", "FR-075-AC-12")]
    pub fn batch_add(&mut self, name: &str, tickets: &[String]) -> Result<(), PlanError> {
        self.open_as(name, Kind::Batch)?;
        self.check_joining(tickets)?;
        let event = Event {
            members: tickets.to_vec(),
            ..self.event(name)
        };
        self.member_step(event, ADD)?;
        self.batch_mut(name)?.members.extend_from_slice(tickets);
        self.follow_repositories(name)?;
        self.check_limits(name)
    }

    /// Takes `tickets` out of a batch's list; the others keep their order. Returns them in the
    /// order the batch had.
    #[implements("FR-075-AC-7")]
    fn take(&mut self, name: &str, tickets: &[String]) -> Result<Vec<String>, PlanError> {
        let batch = self.batch_mut(name)?;
        if let Some(stranger) = tickets.iter().find(|t| !batch.members.contains(t)) {
            return Err(PlanError::refused(format!(
                "{stranger} is not in batch {name}"
            )));
        }
        let (taken, kept): (Vec<_>, Vec<_>) = batch
            .members
            .drain(..)
            .partition(|member| tickets.contains(member));
        if kept.is_empty() {
            return Err(PlanError::refused(format!(
                "batch {name} would have no ticket left; end the batch with a declared move \
                 instead"
            )));
        }
        batch.members = kept;
        self.follow_repositories(name)?;
        Ok(taken)
    }

    /// Takes `tickets` out of a batch.
    ///
    /// # Errors
    ///
    /// A ticket is not in it, none would be left, or its members do not change now.
    #[implements("FR-075-AC-7")]
    pub fn batch_remove(&mut self, name: &str, tickets: &[String]) -> Result<(), PlanError> {
        self.open_as(name, Kind::Batch)?;
        let taken = self.take(name, tickets)?;
        let event = Event {
            members: taken,
            ..self.event(name)
        };
        self.member_step(event, REMOVE)
    }

    /// Moves `tickets` to the new batch `into`, directly after the old one.
    ///
    /// # Errors
    ///
    /// As [`Self::batch_remove`], or the new name cannot be used.
    #[implements("FR-075-AC-7")]
    pub fn batch_split(
        &mut self,
        name: &str,
        into: &str,
        tickets: &[String],
    ) -> Result<(), PlanError> {
        self.open_as(name, Kind::Batch)?;
        self.check_name(into)?;
        let taken = self.take(name, tickets)?;
        let event = Event {
            members: taken.clone(),
            other: Some(into.to_owned()),
            ..self.event(name)
        };
        self.member_step(event, SPLIT)?;
        let mut status = self.start(Kind::Batch)?;
        status.lane = item(&self.plan, name)?.1.lane.clone();
        let event = Event {
            to: Some(status.state.clone()),
            members: taken.clone(),
            other: Some(name.to_owned()),
            ..self.event(into)
        };
        let first = taken.first().map_or_else(
            || repository(&self.plan, name),
            |ticket| repository(&self.plan, ticket),
        );
        let batch = Batch {
            name: into.to_owned(),
            repository: first.to_owned(),
            other_repositories: Vec::new(),
            members: taken,
            waits_on: self
                .plan
                .batch(name)
                .map(|old| old.waits_on.clone())
                .unwrap_or_default(),
            builds: Vec::new(),
            dispatch: None,
            planning: Default::default(),
            verification: None,
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            status,
        };
        let after = self
            .plan
            .batches
            .iter()
            .position(|other| other.name == name)
            .map_or(self.plan.batches.len(), |index| index + 1);
        self.plan.batches.insert(after, batch);
        self.plan.history.push(event);
        self.follow_repositories(into)?;
        self.check_limits(into)
    }

    /// Appends the members of `from` to `into` and removes `from`.
    ///
    /// # Errors
    ///
    /// The members of one of them do not change now, or a limit is exceeded.
    #[implements("FR-075-AC-7", "FR-075-AC-12", "FR-081-AC-5")]
    pub fn batch_merge(&mut self, into: &str, from: &str) -> Result<(), PlanError> {
        self.open_as(into, Kind::Batch)?;
        self.open_as(from, Kind::Batch)?;
        if into == from {
            return Err(PlanError::refused(format!(
                "{into} cannot be merged with itself"
            )));
        }
        self.refuse_merge_cycle(into, from)?;
        let moved = members(&self.plan, from);
        for (name, other) in [(from, into), (into, from)] {
            let event = Event {
                members: moved.clone(),
                other: Some(other.to_owned()),
                ..self.event(name)
            };
            self.member_step(event, MERGE)?;
        }
        let from_waits = self
            .plan
            .batch(from)
            .map(|batch| batch.waits_on.clone())
            .unwrap_or_default();
        let durable = self.activity_history();
        let activities = self.plan.release_activities_from(from, &durable);
        if !activities.is_empty() {
            let mut combined = self.plan.release_activities_from(into, &durable);
            for activity in activities {
                if let Some(existing) = combined.iter_mut().find(|existing| {
                    existing.kind == activity.kind && existing.reference == activity.reference
                }) {
                    existing.planned = merge_activity_time(existing.planned, activity.planned)?;
                    existing.observed = merge_activity_time(existing.observed, activity.observed)?;
                } else {
                    combined.push(activity);
                }
            }
            self.record_release_activities(into, &combined)?;
            self.record_release_activities(from, &[])?;
        }
        self.plan.batches.retain(|batch| batch.name != from);
        // What waited on the removed batch waits on the one that took its members.
        for batch in &mut self.plan.batches {
            for wait in &mut batch.waits_on {
                if wait == from {
                    into.clone_into(wait);
                }
            }
            if batch.name == into {
                batch.waits_on.extend(from_waits.iter().cloned());
            }
            let own = batch.name.clone();
            let mut seen = BTreeSet::new();
            batch
                .waits_on
                .retain(|wait| *wait != own && seen.insert(wait.clone()));
        }
        self.batch_mut(into)?.members.extend(moved);
        self.follow_repositories(into)?;
        self.check_limits(into)
    }

    /// Refuses a merge after which the batches would wait on one another: what waited on `from`
    /// waits on `into`, and `into` takes the waits of `from`.
    fn refuse_merge_cycle(&self, into: &str, from: &str) -> Result<(), PlanError> {
        let rewrite = |owner: &str, waits: &[String]| -> Vec<String> {
            let mut seen = BTreeSet::new();
            waits
                .iter()
                .map(|wait| if wait == from { into } else { wait.as_str() })
                .filter(|wait| *wait != owner && seen.insert(*wait))
                .map(str::to_owned)
                .collect()
        };
        let mut taken = self
            .plan
            .batch(into)
            .map(|batch| batch.waits_on.clone())
            .unwrap_or_default();
        taken.extend(
            self.plan
                .batch(from)
                .map(|batch| batch.waits_on.clone())
                .unwrap_or_default(),
        );
        let taken = rewrite(into, &taken);
        let cycle = cycle_through(into, &taken, |node| {
            self.plan
                .batch(node)
                .map(|batch| rewrite(node, &batch.waits_on))
                .unwrap_or_default()
        });
        match cycle {
            Some(cycle) => Err(PlanError::refused(format!(
                "merging {from} into {into} would make {into} wait on itself through {}",
                cycle.join(" -> ")
            ))),
            None => Ok(()),
        }
    }

    /// Creates an empty landing group.
    ///
    /// # Errors
    ///
    /// The name, repository or lane cannot be used.
    pub fn landing_create(
        &mut self,
        name: &str,
        repository: &str,
        lane: Option<&str>,
    ) -> Result<(), PlanError> {
        self.check_name(name)?;
        check_repository(repository)?;
        let mut status = self.start(Kind::LandingGroup)?;
        status.lane = lane.map(checked_lane).transpose()?;
        let event = Event {
            to: Some(status.state.clone()),
            other: lane.map(str::to_owned),
            ..self.event(name)
        };
        self.plan.landing_groups.push(LandingGroup {
            name: name.to_owned(),
            repository: repository.to_owned(),
            members: Vec::new(),
            facts: BTreeMap::new(),
            base: None,
            requested: None,
            submitted: None,
            failed: None,
            status,
        });
        self.plan.history.push(event);
        self.mark_last(Mark::Added);
        Ok(())
    }

    /// Adds a batch at the end of a landing group.
    ///
    /// # Errors
    ///
    /// The batch may not join or the group takes no batch, by their lifecycles, or a limit is
    /// exceeded.
    #[implements("FR-075-AC-9", "FR-075-AC-12")]
    pub fn landing_add(&mut self, group: &str, batch: &str) -> Result<(), PlanError> {
        self.landing_add_observed(group, batch, None)
    }

    /// [`Self::landing_add`], the guard of the batch joining run on `observed` as well.
    pub(super) fn landing_add_observed(
        &mut self,
        group: &str,
        batch: &str,
        observed: Option<&BTreeMap<String, FactValue>>,
    ) -> Result<(), PlanError> {
        self.open_as(group, Kind::LandingGroup)?;
        self.open_as(batch, Kind::Batch)?;
        if let Some((_, other)) = container(&self.plan, self.rules, batch)? {
            return Err(PlanError::refused(format!(
                "{batch} is already in landing group {other}"
            )));
        }
        let (ours, theirs) = (repository(&self.plan, group), repository(&self.plan, batch));
        if ours != theirs {
            return Err(PlanError::refused(format!(
                "{group} lands in {ours} and {batch} is in {theirs}: a landing group has one \
                 repository"
            )));
        }
        if let Some(other) = self
            .plan
            .batch(batch)
            .and_then(|found| found.other_repositories.first())
        {
            return Err(PlanError::refused(format!(
                "{batch} also has changes in {other}, and a landing group has one repository: \
                 split the batch by repository first"
            )));
        }
        let joined = Event {
            members: vec![batch.to_owned()],
            ..self.event(group)
        };
        self.member_step(joined, ADD)?;
        let joins = Event {
            other: Some(group.to_owned()),
            ..self.event(batch)
        };
        self.own_step(joins, JOIN, observed)?;
        let joined_ms = self.base.at_ms;
        if let Some(group) = self
            .plan
            .landing_groups
            .iter_mut()
            .find(|other| other.name == group)
        {
            group.members.push(Landing {
                batch: batch.to_owned(),
                joined_ms,
            });
        }
        self.check_limits(group)
    }

    /// Takes a change out of its batch, or a batch out of its landing group.
    ///
    /// # Errors
    ///
    /// The item is in neither, or a lifecycle does not declare the operation now.
    #[implements("FR-075-AC-7", "FR-075-AC-9")]
    pub fn eject(&mut self, id: &str, reason: &str) -> Result<(), PlanError> {
        let (kind, _) = self.open(id)?;
        let Some((_, holder)) = container(&self.plan, self.rules, id)? else {
            return Err(PlanError::refused(format!(
                "{id} is in no batch or landing group that is still open"
            )));
        };
        let out = Event {
            members: vec![id.to_owned()],
            reason: Some(reason.to_owned()),
            ..self.event(&holder)
        };
        if kind == Kind::Change {
            self.take(&holder, &[id.to_owned()])?;
            return self.member_step(out, SPLIT);
        }
        self.member_step(out, EJECT)?;
        if let Some(group) = self
            .plan
            .landing_groups
            .iter_mut()
            .find(|group| group.name == holder)
        {
            group.members.retain(|member| member.batch != id);
        }
        let leaves = Event {
            other: Some(holder),
            reason: Some(reason.to_owned()),
            ..self.event(id)
        };
        self.own_step(leaves, EJECT, None)
    }

    /// Gives the item to `lane`, or takes it back.
    ///
    /// # Errors
    ///
    /// The lifecycle declares the operation and not from this state, or the lane is malformed.
    #[implements("FR-075-AC-14")]
    pub fn assign(&mut self, id: &str, lane: Option<&str>) -> Result<(), PlanError> {
        self.open(id)?;
        let lane = lane.map(checked_lane).transpose()?;
        if let Some(lane) = &lane {
            self.check_handoff_assignment(id, lane)?;
        }
        let event = Event {
            other: lane.clone(),
            ..self.event(id)
        };
        let operation = if lane.is_some() { ASSIGN } else { UNASSIGN };
        self.own_step(event, operation, None)?;
        self.mark_last(Mark::Assigned);
        if let Some(status) = self.plan.status_mut(id) {
            status.lane = lane;
        }
        Ok(())
    }

    /// Record one move already checked by the fold. Reuse the plan's move commit, including
    /// wait and final-state handling. Only this subject was proved to move, so never cascade
    /// a group operation to members or run the live observation and dispatch paths.
    #[implements("FR-088-AC-12", "FR-088-AC-18", "FR-089-AC-7")]
    pub(crate) fn advance(
        &mut self,
        step: &crate::factory::fold::MoveRecord,
    ) -> Result<(), PlanError> {
        let id = &step.item.id;
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        if status.state != step.from {
            return Err(PlanError::refused(format!(
                "{id} is at {}, expected {}",
                status.state, step.from
            )));
        }
        self.refuse_structural(id, &step.operation)?;
        self.check_handoff(kind, id, &step.from, &step.operation, &step.to)?;
        let pack = &self.rules.of(kind)?.pack;
        let mut settled = Settled::default();
        if !lifecycle.states.contains(&step.to) {
            return Err(PlanError::new(
                PlanCode::Rules,
                format!("{} is outside lifecycle {}", step.to, lifecycle.id),
            ));
        }
        let sets = if step.observed_after {
            &pack
                .late_discovery
                .iter()
                .find(|entry| {
                    entry.operation == step.operation
                        && entry.from.contains(&step.from)
                        && entry.to == step.to
                })
                .ok_or_else(|| PlanError::refused(format!("undeclared late discovery for {id}")))?
                .sets
        } else {
            declared(lifecycle, id, status, &step.operation, Some(&step.to))?;
            let operation = pack
                .operations
                .get(&step.operation)
                .ok_or_else(|| undeclared(lifecycle, id, &step.from, &step.operation))?;
            if operation.records_head || operation.records_base {
                return Err(PlanError::refused(format!(
                    "{} needs a live observation",
                    step.operation
                )));
            }
            &operation.sets
        };
        if kind != Kind::Change {
            let mut facts = self
                .plan
                .batch(id)
                .map(|batch| batch.facts.clone())
                .or_else(|| self.plan.landing_group(id).map(|group| group.facts.clone()))
                .unwrap_or_default();
            facts.extend(sets.clone());
            settled.facts = Some(facts);
        }
        let event = Event {
            source: Some(step.event.as_str().to_owned()),
            reached_before_recording: true,
            ..self.event(id)
        };
        let hold = lifecycle.return_operation(&step.to).map(|_| Hold {
            kind: None,
            reason: step.event.as_str().to_owned(),
            on: None,
        });
        self.apply_move(event, &step.operation, step.to.clone(), hold, settled)?;
        self.mark_last(Mark::Advanced);
        Ok(())
    }

    /// Makes one declared move that changes nothing but the state.
    ///
    /// # Errors
    ///
    /// The lifecycle does not declare it from this state, or another command makes it.
    #[implements("FR-075-AC-2", "FR-075-AC-8", "FR-076-AC-19")]
    pub fn move_item(
        &mut self,
        id: &str,
        operation: &str,
        to: Option<&str>,
    ) -> Result<(), PlanError> {
        self.refuse_structural(id, operation)?;
        self.step(self.event(id), operation, to, None)
    }

    /// Refuses an operation that also changes the plan's data, or that its landing group makes,
    /// for a move made by name.
    #[implements("FR-075-AC-8", "FR-076-AC-19", "FR-076-AC-26")]
    fn refuse_structural(&self, id: &str, operation: &str) -> Result<(), PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        if let Some(command) = command_of(kind, operation)
            && (!lifecycle.declared_from(operation).is_empty()
                || self
                    .rules
                    .of(kind)?
                    .pack
                    .late_discovery
                    .iter()
                    .any(|entry| entry.operation == operation))
        {
            return Err(PlanError::refused(format!(
                "{operation} also changes the plan's data: use `ix-board {command}`"
            )));
        }
        if kind == Kind::Batch
            && let Ok(landing) = self.rules.of(Kind::LandingGroup)
            && let Some((group_operation, _)) = landing
                .pack
                .operations
                .iter()
                .find(|(_, declared)| declared.members_make.as_deref() == Some(operation))
            && let Some((_, group)) = container(&self.plan, self.rules, id)?
        {
            return Err(PlanError::refused(format!(
                "landing group {group} still holds {id}, and {operation} is made on it by its group: \
                 use `ix-board plan move {group} {group_operation}`"
            )));
        }
        if operation == LEAVE
            && let Some((_, group)) = container(&self.plan, self.rules, id)?
        {
            return Err(PlanError::refused(format!(
                "landing group {group} still holds {id}; {LEAVE} is for a group that has ended"
            )));
        }
        Ok(())
    }

    /// Records the result of a landing group's test as `operation`, with `reason` in the history,
    /// when the group is still in `state` on `base`, the head and state the test ran for. A group
    /// that was rebased or moved while the test ran is refused, so a result is never recorded for
    /// a head it was not measured on.
    ///
    /// # Errors
    ///
    /// The group changed since the test began, or the move is not declared from its state.
    #[implements("FR-076-AC-21")]
    pub fn record_test(
        &mut self,
        group: &str,
        base: &str,
        state: &str,
        operation: &str,
        reason: &str,
    ) -> Result<(), PlanError> {
        let found = self
            .plan
            .landing_group(group)
            .ok_or_else(|| PlanError::refused(format!("{group} is not a landing group")))?;
        if found.base.as_deref() != Some(base) || found.status.state != state {
            return Err(PlanError::refused(format!(
                "{group} changed while its test ran (tested on {base} in {state}): the result is \
                 not recorded"
            )));
        }
        let mut event = self.event(group);
        event.reason = Some(reason.to_owned());
        self.step(event, operation, None, None)
    }

    /// Puts an item in a wait its lifecycle declares.
    ///
    /// # Errors
    ///
    /// The state has no such move, or several and `operation` names none.
    #[implements("FR-075-AC-6")]
    pub fn hold(&mut self, id: &str, operation: Option<&str>, hold: Hold) -> Result<(), PlanError> {
        if hold.kind.is_some()
            && (hold.reason.trim().is_empty()
                || hold.on.as_deref().is_none_or(|on| on.trim().is_empty()))
        {
            return Err(PlanError::refused(
                "a typed wait needs --reason and --on naming who clears it",
            ));
        }
        let (_, lifecycle) = self.open(id)?;
        let state = item(&self.plan, id)?.1.state.clone();
        let into_wait = |operation: &&str| {
            lifecycle
                .moves(&state, operation)
                .any(|step| lifecycle.return_operation(&step.to).is_some())
        };
        let choices = lifecycle
            .operations(&state)
            .into_iter()
            .filter(into_wait)
            .collect::<Vec<_>>();
        let operation = match (operation, choices.as_slice()) {
            (Some(operation), _) => operation,
            (None, [only]) => only,
            (None, []) => {
                return Err(PlanError::new(
                    PlanCode::UndeclaredMove,
                    format!(
                        "lifecycle {} declares no wait from {state}, the state of {id}",
                        lifecycle.id
                    ),
                ));
            }
            (None, several) => {
                return Err(PlanError::refused(format!(
                    "lifecycle {} declares several waits from {state}: name one with --operation \
                     ({})",
                    lifecycle.id,
                    several.join(", ")
                )));
            }
        };
        let event = Event {
            wait_kind: hold.kind,
            other: hold.on.clone(),
            reason: Some(hold.reason.clone()),
            ..self.event(id)
        };
        self.step(event, operation, None, Some(hold))
    }

    /// Ends the wait of an item.
    ///
    /// # Errors
    ///
    /// The item does not wait.
    #[implements("FR-075-AC-6")]
    pub fn release(&mut self, id: &str) -> Result<(), PlanError> {
        let (_, lifecycle) = self.open(id)?;
        let state = &item(&self.plan, id)?.1.state;
        let operation = lifecycle.return_operation(state).ok_or_else(|| {
            PlanError::refused(format!("{id} does not wait: it is in state {state}"))
        })?;
        self.step(self.event(id), operation, None, None)
    }

    /// Records the blast radius of the change `ticket`: each part `edit` names replaces the one
    /// recorded (an empty list clears it), and the rest stay. The event keeps the radius before
    /// in `from` and the radius after in `to`, so what was planned can be compared with what was
    /// done.
    ///
    /// # Errors
    ///
    /// The ticket is not a change of the plan, `edit` names nothing or nothing new, a part is
    /// malformed, a dependency leads back to the ticket, or the risk level is not one the change
    /// pack declares, or a size input or complexity factor is not one its risk record declares.
    #[implements("FR-081-AC-2", "FR-081-AC-7")]
    pub fn radius_set(
        &mut self,
        ticket: &str,
        edit: impl Into<RadiusEdit>,
    ) -> Result<(), PlanError> {
        let edit = edit.into();
        let change = self.plan.change(ticket).ok_or_else(|| {
            PlanError::new(
                PlanCode::UnknownItem,
                format!("the plan has no change {ticket}; `ix-board plan add` puts it in"),
            )
        })?;
        if edit == RadiusEdit::default() {
            return Err(PlanError::refused(
                "name a part of the radius; `ix-board plan radius set --help` lists them",
            ));
        }
        let none = Vec::new();
        let depends_on = edit.depends_on.as_ref().unwrap_or(&none);
        let repositories = edit.repositories.as_ref().unwrap_or(&none);
        let files = edit.files.as_ref().unwrap_or(&none);
        check_distinct("--depends-on", depends_on)?;
        check_distinct("--repo", repositories)?;
        check_distinct("--file", files)?;
        if let Some(dependency) = depends_on
            .iter()
            .find(|dependency| !crate::work_scope::is_ticket_identifier(dependency))
        {
            return Err(PlanError::refused(format!(
                "{dependency} is not a ticket identifier such as TEAM-12"
            )));
        }
        for repository in repositories {
            check_repository(repository)?;
        }
        if files.iter().any(|file| file.trim().is_empty()) {
            return Err(PlanError::refused("a --file is blank"));
        }
        if let Some(risk) = &edit.risk {
            self.check_risk(risk)?;
        }
        self.check_declared("size input", "--size", edit.size.keys(), |pack| {
            &pack.size_inputs
        })?;
        self.check_declared(
            "complexity factor",
            "--complexity",
            edit.complexity.keys(),
            |pack| &pack.complexity_factors,
        )?;
        if edit
            .consequence
            .as_ref()
            .is_some_and(|text| text.trim().is_empty())
        {
            return Err(PlanError::refused("the --consequence is blank"));
        }
        for (flag, pair) in [
            ("--estimate-time", edit.estimate_time),
            ("--estimate-tokens", edit.estimate_tokens),
        ] {
            if let Some((likely, high)) = pair
                && likely > high
            {
                return Err(PlanError::refused(format!(
                    "{flag} {likely},{high}: the likely amount is above the high one"
                )));
            }
        }
        let before = change.radius.clone();
        let mut after = before.clone().unwrap_or_default();
        if let Some(depends_on) = edit.depends_on {
            after.depends_on = depends_on;
        }
        if let Some(repositories) = edit.repositories {
            after.repositories = repositories;
        }
        if let Some(files) = edit.files {
            after.files = files;
        }
        if edit.risk.is_some() {
            after.risk = edit.risk;
        }
        if edit.expected_builds.is_some() {
            after.expected_builds = edit.expected_builds;
        }
        after.size.extend(edit.size);
        after.complexity.extend(edit.complexity);
        if edit.consequence.is_some() {
            after.consequence = edit.consequence;
        }
        if edit.clear_estimate {
            after.estimate = None;
        }
        if let Some((likely, high)) = edit.estimate_time {
            let estimate = after.estimate.get_or_insert_default();
            estimate.time_likely_s = Some(likely);
            estimate.time_high_s = Some(high);
        }
        if let Some((likely, high)) = edit.estimate_tokens {
            let estimate = after.estimate.get_or_insert_default();
            estimate.tokens_likely = Some(likely);
            estimate.tokens_high = Some(high);
        }
        if edit.actual_time.is_some() {
            after.actuals.get_or_insert_default().time_s = edit.actual_time;
        }
        if edit.actual_tokens.is_some() {
            after.actuals.get_or_insert_default().tokens = edit.actual_tokens;
        }
        if let Some(files) = edit.actual_files {
            after.actuals.get_or_insert_default().files = files;
        }
        if before.clone().unwrap_or_default() == after {
            return Err(PlanError::refused(format!(
                "the radius of {ticket} is already that; nothing was written"
            )));
        }
        if let Some(cycle) = dependency_cycle(&self.plan, ticket, &after.depends_on) {
            return Err(PlanError::refused(format!(
                "{ticket} would depend on itself: {}",
                cycle.join(" -> ")
            )));
        }
        let text = |radius: &Radius| {
            serde_json::to_string(radius)
                .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))
        };
        // A radius with every part empty is no radius: the change needs one again.
        let after = (after != Radius::default()).then_some(after);
        let event = Event {
            command: RADIUS_SET.to_owned(),
            from: before.as_ref().map(text).transpose()?,
            to: after.as_ref().map(text).transpose()?,
            ..self.event(ticket)
        };
        if let Some(change) = self.plan.changes.iter_mut().find(|c| c.ticket == ticket) {
            change.radius = after;
        }
        self.plan.history.push(event);
        Ok(())
    }

    /// Refuses a name of `kind` that the change pack's risk record does not declare in the list
    /// `declared` reads, and any name when the pack names no risk record.
    fn check_declared<'n>(
        &self,
        kind: &str,
        flag: &str,
        names: impl IntoIterator<Item = &'n String>,
        declared: fn(&Pack) -> &[String],
    ) -> Result<(), PlanError> {
        let mut names = names.into_iter().peekable();
        if names.peek().is_none() {
            return Ok(());
        }
        let pack = &self.rules.of(Kind::Change)?.pack;
        if pack.risk_levels.is_empty() {
            return Err(PlanError::refused(format!(
                "the change pack {} names no risk record, so no {kind} can be named with {flag}",
                pack.dir.display()
            )));
        }
        let list = declared(pack);
        if let Some(name) = names.find(|name| !list.contains(*name)) {
            return Err(PlanError::refused(format!(
                "{name} is not a {kind} the change pack's risk record declares; it declares {}",
                if list.is_empty() {
                    "none".to_owned()
                } else {
                    list.join(", ")
                }
            )));
        }
        Ok(())
    }

    /// Refuses a risk level the change pack does not declare, or one without a reason.
    fn check_risk(&self, risk: &Risk) -> Result<(), PlanError> {
        let pack = &self.rules.of(Kind::Change)?.pack;
        if pack.risk_levels.is_empty() {
            return Err(PlanError::refused(format!(
                "the change pack {} names no risk record, so no risk level can be recorded",
                pack.dir.display()
            )));
        }
        if pack.risk_level(&risk.level).is_none() {
            let declared = pack
                .risk_levels
                .iter()
                .map(|level| level.name.as_str())
                .collect::<Vec<_>>();
            return Err(PlanError::refused(format!(
                "{} is not a risk level the change pack declares; it declares {}",
                risk.level,
                declared.join(", ")
            )));
        }
        if risk.reason.trim().is_empty() {
            return Err(PlanError::refused("a risk level needs a --reason"));
        }
        Ok(())
    }

    /// Moves a landing group within the landing order.
    ///
    /// # Errors
    ///
    /// The item is not a landing group, or as [`Self::order`].
    #[implements("FR-075-AC-10")]
    pub fn order_landing(&mut self, group: &str, place: &Place) -> Result<(), PlanError> {
        self.open_as(group, Kind::LandingGroup)?;
        self.order(group, place)
    }

    /// Moves an item within its queue.
    ///
    /// # Errors
    ///
    /// The other item is not in the queue, or there is no other.
    #[implements("FR-075-AC-10")]
    pub fn order(&mut self, id: &str, place: &Place) -> Result<(), PlanError> {
        let (kind, _) = self.open(id)?;
        let queue = queue_of(&self.plan, self.rules, id)?;
        let others = queue
            .iter()
            .filter(|other| *other != id)
            .collect::<Vec<_>>();
        let (anchor, after, word) = match place {
            Place::Before(other) => (Some(other), false, "before"),
            Place::After(other) => (Some(other), true, "after"),
            Place::First => (others.first().copied(), false, "first, before"),
            Place::Last => (others.last().copied(), true, "last, after"),
        };
        let anchor = anchor
            .ok_or_else(|| PlanError::refused(format!("{id} is alone in its queue")))?
            .clone();
        if !others.contains(&&anchor) {
            return Err(PlanError::refused(format!(
                "{anchor} is not another item of the queue of {id}, which is {}",
                queue.join(", ")
            )));
        }
        let holder = container(&self.plan, self.rules, id)?.map(|(_, holder)| holder);
        match (kind, holder) {
            (Kind::Change, Some(batch)) => {
                let members = &mut self.batch_mut(&batch)?.members;
                reorder(members, id, &anchor, after, String::as_str);
            }
            (Kind::Batch, Some(group)) => {
                if let Some(group) = self
                    .plan
                    .landing_groups
                    .iter_mut()
                    .find(|other| other.name == group)
                {
                    reorder(&mut group.members, id, &anchor, after, |m| &m.batch);
                }
            }
            (Kind::Change, None) => {
                reorder(&mut self.plan.changes, id, &anchor, after, |c| &c.ticket);
            }
            (Kind::Batch, None) => {
                reorder(&mut self.plan.batches, id, &anchor, after, |b| &b.name);
            }
            (Kind::LandingGroup, _) => {
                reorder(&mut self.plan.landing_groups, id, &anchor, after, |g| {
                    &g.name
                });
            }
        }
        let event = Event {
            command: format!("{} {word}", self.base.command),
            other: Some(anchor),
            ..self.event(id)
        };
        self.plan.history.push(event);
        Ok(())
    }
}

/// Puts the entry `id` directly before or after the entry `anchor`.
fn reorder<T>(list: &mut Vec<T>, id: &str, anchor: &str, after: bool, name: impl Fn(&T) -> &str) {
    let Some(from) = list.iter().position(|entry| name(entry) == id) else {
        return;
    };
    let entry = list.remove(from);
    let to = list
        .iter()
        .position(|other| name(other) == anchor)
        .map_or(from, |index| index + usize::from(after));
    list.insert(to, entry);
}

/// The chain of recorded dependencies that leads from `ticket` back to itself when it depends on
/// `depends_on`, starting and ending with `ticket`; `None` when there is none.
#[implements("FR-081-AC-2")]
fn dependency_cycle(plan: &Plan, ticket: &str, depends_on: &[String]) -> Option<Vec<String>> {
    cycle_through(ticket, depends_on, |node| {
        plan.change(node)
            .and_then(|change| change.radius.as_ref())
            .map(|radius| radius.depends_on.clone())
            .unwrap_or_default()
    })
}

/// The chain of waits that leads from the batch `name` back to itself when it waits on `on`.
fn batch_cycle(plan: &Plan, name: &str, on: &[String]) -> Option<Vec<String>> {
    cycle_through(name, on, |node| {
        plan.batch(node)
            .map(|batch| batch.waits_on.clone())
            .unwrap_or_default()
    })
}

/// The chain from `start` back to itself when `start` is given the edges `edges`, and every
/// other node its own from `of`.
fn cycle_through(
    start: &str,
    edges: &[String],
    of: impl Fn(&str) -> Vec<String>,
) -> Option<Vec<String>> {
    let of = |node: &str| -> Vec<String> {
        if node == start {
            return edges.to_vec();
        }
        of(node)
    };
    let mut seen = BTreeSet::new();
    let mut path = vec![start.to_owned()];
    let mut stack = vec![of(start).into_iter()];
    while let Some(next) = stack.last_mut() {
        let Some(node) = next.next() else {
            stack.pop();
            path.pop();
            continue;
        };
        if node == start {
            path.push(node);
            return Some(path);
        }
        if seen.insert(node.clone()) {
            stack.push(of(&node).into_iter());
            path.push(node);
        }
    }
    None
}

/// Refuses a list that names one entry twice.
fn check_distinct(flag: &str, entries: &[String]) -> Result<(), PlanError> {
    for (index, entry) in entries.iter().enumerate() {
        if entries[..index].contains(entry) {
            return Err(PlanError::refused(format!("{flag} {entry} is named twice")));
        }
    }
    Ok(())
}

fn check_repository(repository: &str) -> Result<(), PlanError> {
    if crate::program_review::valid_repo_path(repository) {
        Ok(())
    } else {
        Err(PlanError::refused(format!(
            "{repository:?} is not a repository in owner/name form"
        )))
    }
}

fn checked_lane(lane: &str) -> Result<String, PlanError> {
    if crate::relay_address::is_valid(lane) {
        Ok(lane.to_owned())
    } else {
        Err(PlanError::refused(format!(
            "{lane:?} is not a lane address in server:workspace:tab form"
        )))
    }
}
