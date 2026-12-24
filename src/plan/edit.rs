// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Every change of a plan. [`Editor::step`] is the only place an item's state changes.

use std::collections::BTreeMap;

use ix_trace_rs::implements;

use super::document::{Batch, Change, Event, Kind, Landing, LandingGroup, Plan, Status, Wait};
use super::lifecycle::{Lifecycle, Move};
use super::queue::{container, item, members, queue_of, repository};
use super::rules::{Rules, Untold};
use super::{PlanCode, PlanError};
use crate::flow::pack::FactValue;

/// The operations a command makes together with its change of the plan's data. They are matched
/// with the lifecycle's by name; a lifecycle that declares none of them loses nothing but the
/// move.
pub(super) const ASSIGN: &str = "assign";
const UNASSIGN: &str = "unassign";
const ADD: &str = "add";
const REMOVE: &str = "remove";
const SPLIT: &str = "split";
const MERGE: &str = "merge";
const EJECT: &str = "eject";
const JOIN: &str = "join_landing";
const LEAVE: &str = "leave_landing";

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
    /// Why the item waits.
    pub reason: String,
    /// What it waits on.
    pub on: Option<String>,
}

/// One command at work on a copy of the plan. A command that fails leaves the copy half changed:
/// the caller drops it.
pub struct Editor<'a> {
    /// The plan.
    pub plan: Plan,
    /// Limit rules that could not be told.
    pub untold: Vec<Untold>,
    rules: &'a Rules,
    first_event: usize,
    base: Event,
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
            plan,
            untold: Vec::new(),
            rules,
            base: Event {
                at_ms,
                by: by.to_owned(),
                command: command.to_owned(),
                ..Event::default()
            },
        }
    }

    /// The events this command recorded.
    #[must_use]
    pub fn events(&self) -> &[Event] {
        &self.plan.history[self.first_event..]
    }

    fn event(&self, item: &str) -> Event {
        Event {
            item: item.to_owned(),
            ..self.base.clone()
        }
    }

    fn start(&self, kind: Kind) -> Result<Status, PlanError> {
        let lifecycle = &self.rules.of(kind)?.lifecycle;
        Ok(Status {
            lifecycle: lifecycle.id.clone(),
            state: lifecycle.start().to_owned(),
            since_ms: self.base.at_ms,
            lane: None,
            wait: None,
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
    fn step(
        &mut self,
        event: Event,
        operation: &str,
        to: Option<&str>,
        hold: Option<Hold>,
    ) -> Result<(), PlanError> {
        let id = event.item.clone();
        let (kind, status) = item(&self.plan, &id)?;
        let lifecycle = self.rules.lifecycle(kind, &id, status)?;
        let step = declared(lifecycle, &id, status, operation, to)?;
        let waits = lifecycle.return_operation(&step.to).is_some();
        let wait = match (waits, hold) {
            (false, None) => None,
            (true, Some(hold)) => Some(Wait {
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
                    "{} is a wait and needs a reason: use `ix-board plan hold {id} --operation \
                     {operation} --reason <text>`",
                    step.to
                )));
            }
            (false, Some(_)) => {
                return Err(PlanError::refused(format!(
                    "{operation} leads {id} to {}, which is not a wait",
                    step.to
                )));
            }
        };
        let event = Event {
            operation: Some(operation.to_owned()),
            from: Some(step.from.clone()),
            to: Some(step.to.clone()),
            guard_not_checked: step.guard.clone(),
            ..event
        };
        let next = step.to.clone();
        let at_ms = self.base.at_ms;
        if let Some(status) = self.plan.status_mut(&id) {
            if status.state != next {
                status.since_ms = at_ms;
                status.state = next;
            }
            status.wait = wait;
        }
        self.plan.history.push(event);
        Ok(())
    }

    /// Makes `operation` when the item's lifecycle declares it anywhere, else only records the
    /// event.
    #[implements("FR-075-AC-9", "FR-075-AC-14")]
    fn own_step(&mut self, event: Event, operation: &str) -> Result<(), PlanError> {
        let (_, lifecycle) = self.open(&event.item)?;
        if lifecycle.declared_from(operation).is_empty() {
            self.plan.history.push(event);
            Ok(())
        } else {
            self.step(event, operation, None, None)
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
                status,
            });
            self.plan.history.push(event);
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
        if self.plan.kind(name).is_some() || self.plan.history.iter().any(|e| e.names(name)) {
            return Err(PlanError::refused(format!(
                "the name {name} is or was used in this plan"
            )));
        }
        Ok(())
    }

    /// Refuses tickets that cannot join a batch of `repository`.
    #[implements("FR-075-AC-7")]
    fn check_joining(&self, tickets: &[String], repository: &str) -> Result<(), PlanError> {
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
            let own = self::repository(&self.plan, ticket);
            if own != repository {
                return Err(PlanError::refused(format!(
                    "{ticket} is in {own}, and the batch is in {repository}: a batch has one \
                     repository"
                )));
            }
        }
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
        self.check_joining(tickets, &repository)?;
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
            members: tickets.to_vec(),
            status,
        });
        self.plan.history.push(event);
        self.check_limits(name)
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
        let repository = repository(&self.plan, name).to_owned();
        self.check_joining(tickets, &repository)?;
        let event = Event {
            members: tickets.to_vec(),
            ..self.event(name)
        };
        self.member_step(event, ADD)?;
        self.batch_mut(name)?.members.extend_from_slice(tickets);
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
        let batch = Batch {
            name: into.to_owned(),
            repository: repository(&self.plan, name).to_owned(),
            members: taken,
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
        self.check_limits(into)
    }

    /// Appends the members of `from` to `into` and removes `from`.
    ///
    /// # Errors
    ///
    /// The members of one of them do not change now, they are of two repositories, or a limit is
    /// exceeded.
    #[implements("FR-075-AC-7", "FR-075-AC-12")]
    pub fn batch_merge(&mut self, into: &str, from: &str) -> Result<(), PlanError> {
        self.open_as(into, Kind::Batch)?;
        self.open_as(from, Kind::Batch)?;
        if into == from {
            return Err(PlanError::refused(format!(
                "{into} cannot be merged with itself"
            )));
        }
        let (ours, theirs) = (
            repository(&self.plan, into).to_owned(),
            repository(&self.plan, from).to_owned(),
        );
        if ours != theirs {
            return Err(PlanError::refused(format!(
                "{into} is in {ours} and {from} in {theirs}: a batch has one repository"
            )));
        }
        let moved = members(&self.plan, from);
        for (name, other) in [(from, into), (into, from)] {
            let event = Event {
                members: moved.clone(),
                other: Some(other.to_owned()),
                ..self.event(name)
            };
            self.member_step(event, MERGE)?;
        }
        self.plan.batches.retain(|batch| batch.name != from);
        self.batch_mut(into)?.members.extend(moved);
        self.check_limits(into)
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
            status,
        });
        self.plan.history.push(event);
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
        let joined = Event {
            members: vec![batch.to_owned()],
            ..self.event(group)
        };
        self.member_step(joined, ADD)?;
        let joins = Event {
            other: Some(group.to_owned()),
            ..self.event(batch)
        };
        self.own_step(joins, JOIN)?;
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
        self.own_step(leaves, EJECT)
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
        let event = Event {
            other: lane.clone(),
            ..self.event(id)
        };
        let operation = if lane.is_some() { ASSIGN } else { UNASSIGN };
        self.own_step(event, operation)?;
        if let Some(status) = self.plan.status_mut(id) {
            status.lane = lane;
        }
        Ok(())
    }

    /// Makes one declared move that changes nothing but the state.
    ///
    /// # Errors
    ///
    /// The lifecycle does not declare it from this state, or another command makes it.
    #[implements("FR-075-AC-2", "FR-075-AC-8")]
    pub fn move_item(
        &mut self,
        id: &str,
        operation: &str,
        to: Option<&str>,
    ) -> Result<(), PlanError> {
        let (kind, status) = item(&self.plan, id)?;
        let lifecycle = self.rules.lifecycle(kind, id, status)?;
        if !lifecycle.declared_from(operation).is_empty()
            && let Some(command) = command_of(kind, operation)
        {
            return Err(PlanError::refused(format!(
                "{operation} also changes the plan's data: use `ix-board {command}`"
            )));
        }
        if operation == LEAVE
            && let Some((_, group)) = container(&self.plan, self.rules, id)?
        {
            return Err(PlanError::refused(format!(
                "landing group {group} still holds {id}; {LEAVE} is for a group that has ended"
            )));
        }
        self.step(self.event(id), operation, to, None)
    }

    /// Puts an item in a wait its lifecycle declares.
    ///
    /// # Errors
    ///
    /// The state has no such move, or several and `operation` names none.
    #[implements("FR-075-AC-6")]
    pub fn hold(&mut self, id: &str, operation: Option<&str>, hold: Hold) -> Result<(), PlanError> {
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
