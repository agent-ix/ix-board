// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The controller: makes the moves a pack declares due, with no judgement (FR-076).

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    PlanError,
    document::{Event, Kind},
    edit::Editor,
    handoff::{Bindings, Effect, Operation, OperationSubject, Scope},
    queue::{container, members},
};
use crate::{
    flow::{fsl::Verdict, pack::FactValue},
    tracker::Completion,
};

fn unavailable_reason(missing: &[String], unavailable: &BTreeMap<String, String>) -> String {
    let reasons = missing
        .iter()
        .filter_map(|fact| {
            unavailable
                .get(fact)
                .map(|reason| format!("{fact}: {reason}"))
        })
        .collect::<Vec<_>>();
    if reasons.is_empty() {
        String::new()
    } else {
        format!("; GitHub reads unavailable ({})", reasons.join("; "))
    }
}

/// Most moves the controller makes in a row on one change.
const MOST_MOVES_PER_CHANGE: usize = 8;

/// The fact a source gives of one change: its pull requests are merged.
const MERGED: &str = "merged";
pub(crate) const CLOSE_AUTHORIZED: &str = "tracker-close-authorized";
const CLOSE_UNCONFIRMED: &str = "tracker-close-unconfirmed";
pub(crate) const CLOSE_RECONCILED: &str = "tracker-close-reconciled";

pub(crate) fn close_deadline(authorization: &Event) -> i64 {
    // One provider read and at most one update share this window. A different
    // controller can take over an unanswered attempt only after it expires.
    authorization
        .at_ms
        .saturating_add(crate::linear::REQUEST_TIMEOUT.as_secs() as i64 * 2_000)
}

/// Resolve the same governed change close that the plan controller would authorize.
#[cfg(target_os = "linux")]
pub(crate) fn protected_close_operation(
    plan: &super::document::Plan,
    rules: &super::rules::Rules,
    ticket: &str,
) -> Result<Option<Operation>, String> {
    let pack = &rules
        .of(Kind::Change)
        .map_err(|error| error.to_string())?
        .pack;
    Editor::new(
        plan.clone(),
        rules,
        "lead case-close",
        "",
        crate::work_scope::now_ms(),
    )
    .close_binding(ticket, pack, None)
}

/// The fact of a batch or group: every pull request of its members is merged.
pub(super) const ALL_MEMBERS_MERGED: &str = "all_members_merged";

/// A due move the controller did not make, and why.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Skipped {
    /// The item.
    pub item: String,
    /// The operation that is due.
    pub operation: String,
    /// Why it was not made.
    pub reason: String,
}

/// A test the controller asks for: a landing group closed on the main head it names.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The landing group.
    pub group: String,
    /// The repository.
    pub repository: String,
    /// The head of the main branch the group is to be tested on.
    pub base: String,
    /// The batches of the group, in merge order.
    pub members: Vec<String>,
    /// The id of the build the controller submitted for it in this run, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitted: Option<String>,
    /// What the build submitted for it reads back as when it ended without passing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
}

impl Editor<'_> {
    /// Makes every move that is due: forms batches of ready changes and landing groups of
    /// batches that wait to land, closes a landing group and moves a change as its pack declares,
    /// each with the facts the sources give. A move that is refused, and one whose facts cannot
    /// be read, are listed in `skipped` and change nothing.
    ///
    /// # Errors
    ///
    /// A rule run gave no answer.
    #[implements("FR-076-AC-3", "FR-076-AC-6", "FR-076-AC-7", "FR-076-AC-8")]
    pub fn controller(&mut self) -> Result<(), PlanError> {
        if let Some(reason) = super::authority::governing::pending(&self.plan) {
            self.skip("plan", "commit_governing_plan", reason);
        }
        if let Some(reason) = super::authority::satisfaction::pending(&self.plan) {
            self.skip("plan", "commit_satisfaction", reason);
        }
        for (ticket, reason) in super::authority::readiness::reassess(&self.plan) {
            self.skip(&ticket, "readiness", reason);
        }
        self.form_batches()?;
        self.form_landing_groups()?;
        let groups = self
            .plan
            .landing_groups
            .iter()
            .map(|group| group.name.clone())
            .collect::<Vec<_>>();
        for name in groups {
            self.settle_group(&name)?;
        }
        let tickets = self
            .plan
            .changes
            .iter()
            .map(|change| change.ticket.clone())
            .collect::<Vec<_>>();
        for ticket in tickets {
            self.settle_change(&ticket)?;
        }
        let batches = self
            .plan
            .batches
            .iter()
            .map(|batch| batch.name.clone())
            .collect::<Vec<_>>();
        for batch in batches {
            self.settle_batch(&batch)?;
        }
        self.request_waiting_tests()
    }

    fn skip(&mut self, item: &str, operation: &str, reason: impl Into<String>) {
        self.skipped.push(Skipped {
            item: item.to_owned(),
            operation: operation.to_owned(),
            reason: reason.into(),
        });
    }

    /// Whether every fact of `when` has its value in `facts`; else the facts that decide it and
    /// were not read, or `None` when one that was read differs.
    #[implements("FR-076-AC-24", "FR-076-AC-26")]
    pub(super) fn due_by(
        when: &BTreeMap<String, bool>,
        facts: &BTreeMap<String, FactValue>,
    ) -> Result<bool, Vec<String>> {
        let mut missing = Vec::new();
        for (name, wanted) in when {
            match facts.get(name) {
                Some(FactValue::Boolean(value)) if value == wanted => {}
                Some(_) => return Ok(false),
                None => missing.push(name.clone()),
            }
        }
        if missing.is_empty() {
            Ok(true)
        } else {
            Err(missing)
        }
    }

    /// The moves of a landing group that are due: an operation whose `when_broken` rule is
    /// broken, or whose `when` facts all hold, on the group's facts as they are now.
    fn settle_group(&mut self, name: &str) -> Result<(), PlanError> {
        let rules = self.rules();
        let Some(group) = self.plan.landing_group(name) else {
            return Ok(());
        };
        let (state, waits) = (group.status.state.clone(), group.status.wait.is_some());
        let (recorded, base) = (group.facts.clone(), group.base.clone());
        let lifecycle = rules.lifecycle(Kind::LandingGroup, name, &group.status)?;
        if waits || lifecycle.is_final(&state) {
            return Ok(());
        }
        let pack = &rules.of(Kind::LandingGroup)?.pack;
        let mut unavailable = BTreeMap::new();
        let facts = self.group_facts(name, &state, &recorded, base.as_deref(), &mut unavailable)?;
        for operation in lifecycle.operations(&state) {
            let Some(declared) = pack.operations.get(operation) else {
                continue;
            };
            if declared.when_broken.is_empty() && declared.when.is_empty() {
                continue;
            }
            let mut due = false;
            for clause in &declared.when_broken {
                match rules.check_rule(Kind::LandingGroup, clause, &facts)? {
                    (Verdict::Broken, _) => due = true,
                    (Verdict::CannotTell, missing) => self.skip(
                        name,
                        operation,
                        format!(
                            "cannot tell {clause}: the plan and its sources do not supply {}{}",
                            missing.join(", "),
                            unavailable_reason(&missing, &unavailable)
                        ),
                    ),
                    (Verdict::Holds, _) => {}
                }
            }
            if !declared.when.is_empty() {
                match Self::due_by(&declared.when, &facts) {
                    Ok(holds) => due |= holds,
                    Err(missing) => self.skip(
                        name,
                        operation,
                        format!(
                            "the sources do not supply {}{}",
                            missing.join(", "),
                            unavailable_reason(&missing, &unavailable)
                        ),
                    ),
                }
            }
            if !due {
                continue;
            }
            match self.step(self.event(name), operation, None, None) {
                Ok(()) => {
                    return Ok(());
                }
                Err(error) => self.skip(name, operation, error.message),
            }
        }
        Ok(())
    }

    /// Asks for the test of every landing group that waits for one, on the main head it recorded.
    /// A group waits for its test while it is in a state an operation that records the base leads
    /// to, so the request is listed again on every run until its result is recorded. When the
    /// operation declares a command to ask with, the controller runs it once for each base and
    /// records that it did; a command that fails is listed in `skipped` and tried again.
    fn request_waiting_tests(&mut self) -> Result<(), PlanError> {
        let rules = self.rules();
        let Ok(kind) = rules.of(Kind::LandingGroup) else {
            return Ok(());
        };
        let waiting = kind
            .pack
            .operations
            .iter()
            .filter(|(_, declared)| declared.records_base)
            .flat_map(|(operation, declared)| {
                kind.lifecycle
                    .leads_to(operation)
                    .into_iter()
                    .map(move |state| (state, operation.as_str(), &declared.asks, &declared.reads))
            })
            .collect::<Vec<_>>();
        let mut asked = Vec::new();
        for group in &self.plan.landing_groups {
            let Some((_, operation, asks, reads)) = waiting
                .iter()
                .find(|(state, ..)| *state == group.status.state.as_str())
            else {
                continue;
            };
            if group.status.wait.is_none()
                && let Some(base) = &group.base
            {
                asked.push((
                    Request {
                        group: group.name.clone(),
                        repository: group.repository.clone(),
                        base: base.clone(),
                        members: members(&self.plan, &group.name),
                        submitted: None,
                        failed: None,
                    },
                    (*operation).to_owned(),
                    (*asks).clone(),
                    (*reads).clone(),
                    group.submitted.clone(),
                    group.failed.clone(),
                    group.requested.as_deref() == Some(base.as_str()),
                ));
            }
        }
        for (mut request, operation, asks, reads, stored, kept, already) in asked {
            if !asks.is_empty() && !already {
                if self.preview {
                    self.pending_test_request = true;
                    self.requests.push(request);
                    continue;
                }
                match self.submit_test(&request, &asks) {
                    Ok(id) => {
                        request.submitted = Some(id.clone());
                        if let Some(group) = self
                            .plan
                            .landing_groups
                            .iter_mut()
                            .find(|group| group.name == request.group)
                        {
                            group.requested = Some(request.base.clone());
                            group.submitted = Some(id);
                        }
                    }
                    Err(reason) => self.skip(&request.group, &operation, reason),
                }
            }
            if already && let Some(kept) = kept {
                // Failed on an earlier run: ix-build may have pruned the request since.
                request.failed = Some(kept);
            } else if already
                && !reads.is_empty()
                && let Some(id) = stored
            {
                match self.read_build(&reads, &id) {
                    Ok(Some(failed)) => {
                        request.failed = Some(failed.clone());
                        self.plan.history.push(Event {
                            reason: Some(format!("the test build failed: {failed}")),
                            ..self.event(&request.group)
                        });
                        if let Some(group) = self
                            .plan
                            .landing_groups
                            .iter_mut()
                            .find(|group| group.name == request.group)
                        {
                            group.failed = Some(failed);
                        }
                    }
                    Ok(None) => {}
                    Err(reason) => self.skip(&request.group, "read the build back", reason),
                }
            }
            self.requests.push(request);
        }
        Ok(())
    }

    /// Reads back the build submitted for a group's test with the command its pack declares: what
    /// it printed when that starts with `failed`, nothing when the build has not failed.
    #[implements("FR-076-AC-22")]
    fn read_build(&self, reads: &[String], id: &str) -> Result<Option<String>, String> {
        let command = reads
            .iter()
            .map(|part| part.replace("{submitted}", id))
            .collect::<Vec<_>>();
        let printed = self
            .rules()
            .observations()
            .ok_or_else(|| "no builder was given".to_owned())
            .and_then(|sources| sources.read_build(&command))?;
        let first = printed.lines().next().unwrap_or_default();
        Ok(first
            .starts_with("failed")
            .then(|| format!("build {id} {first}")))
    }

    /// The tickets of the group's batches, in merge order, each with the head commit of its open
    /// pull request in the group's repository: what the test merges onto the recorded main head.
    fn member_heads(&self, request: &Request) -> Result<Vec<(String, String)>, String> {
        let sources = self
            .rules()
            .observations()
            .ok_or_else(|| "no source of the pull requests was given".to_owned())?;
        let prefix = format!("{}#", request.repository);
        let mut pairs = Vec::new();
        for batch in &request.members {
            for ticket in members(&self.plan, batch) {
                let mut heads = sources
                    .open_pull_request_heads(&ticket)
                    .map_err(|reason| {
                        format!("the pull requests of {ticket} cannot be read: {reason}")
                    })?
                    .into_iter()
                    .filter(|(pull_request, _)| pull_request.starts_with(&prefix))
                    .collect::<Vec<_>>();
                match heads.len() {
                    0 => {}
                    1 => pairs.push((ticket, heads.remove(0).1)),
                    _ => {
                        return Err(format!(
                            "{ticket} has more than one open pull request in {}, so no one head names it",
                            request.repository
                        ));
                    }
                }
            }
        }
        if pairs.is_empty() {
            return Err(format!(
                "{} holds no open pull request of {}",
                request.group, request.repository
            ));
        }
        Ok(pairs)
    }

    /// Runs the declared command for `request` and records that it was submitted.
    #[implements("FR-076-AC-18")]
    fn submit_test(&mut self, request: &Request, asks: &[String]) -> Result<String, String> {
        let needs_heads = asks
            .iter()
            .any(|part| part == "{member_tickets}" || part == "{member_heads}");
        let pairs = if needs_heads {
            self.member_heads(request)?
        } else {
            Vec::new()
        };
        let mut command = Vec::new();
        for part in asks {
            match part.as_str() {
                "{member_tickets}" => {
                    for (ticket, _) in &pairs {
                        command.extend(["--ticket".to_owned(), ticket.clone()]);
                    }
                }
                "{member_heads}" => {
                    for (ticket, commit) in &pairs {
                        command.extend(["--head".to_owned(), format!("{ticket}={commit}")]);
                    }
                }
                _ => command.push(
                    part.replace("{group}", &request.group)
                        .replace("{program}", &self.program)
                        .replace("{repository}", &request.repository)
                        .replace("{base}", &request.base)
                        // The group's own head is the main head its test was recorded on: the
                        // one commit of the test that exists before the build is asked for.
                        .replace("{group_head}", &request.base)
                        .replace("{members}", &request.members.join(",")),
                ),
            }
        }
        let id = self
            .rules()
            .observations()
            .ok_or_else(|| "no builder was given".to_owned())
            .and_then(|sources| sources.submit(&command))?;
        self.plan.history.push(Event {
            reason: Some(format!(
                "submitted the test of {} on main {}: {id}",
                request.group, request.base
            )),
            ..self.event(&request.group)
        });
        Ok(id)
    }

    /// Says in the history, once, that the pull requests of a change that is not in a final state
    /// have merged while the lifecycle declares no move the merge makes from the change's state:
    /// the work was done outside the plan, whatever its ticket says. The plan makes no move to
    /// a state the lifecycle does not declare from where the change is.
    #[implements("FR-076-AC-23")]
    fn note_merge_outside_the_plan(
        &mut self,
        ticket: &str,
        pack: &crate::flow::pack::Pack,
        observed: &BTreeMap<String, FactValue>,
    ) {
        let merged_facts = pack
            .closes_ticket
            .iter()
            .filter(|(_, wanted)| **wanted)
            .map(|(name, _)| name)
            .collect::<Vec<_>>();
        if merged_facts.is_empty()
            || !merged_facts
                .iter()
                .all(|name| matches!(observed.get(*name), Some(FactValue::Boolean(true))))
        {
            return;
        }
        let rules = self.rules();
        let Some(change) = self.plan.change(ticket) else {
            return;
        };
        let state = change.status.state.clone();
        let Ok(lifecycle) = rules.lifecycle(Kind::Change, ticket, &change.status) else {
            return;
        };
        let merge_is_made_here = lifecycle.operations(&state).into_iter().any(|operation| {
            pack.operations.get(operation).is_some_and(|declared| {
                merged_facts
                    .iter()
                    .all(|name| declared.when.get(*name) == Some(&true))
            })
        });
        if merge_is_made_here {
            return;
        }
        let ticket_state = match observed.get("closed") {
            Some(FactValue::Boolean(true)) => ", and its ticket is already closed",
            _ => "",
        };
        let reason = format!(
            "its pull requests merged while the change is {state}{ticket_state}; the lifecycle \
             declares no move from {state} that a merge makes, so the plan keeps it {state}"
        );
        // Said once for each state the change is in, whatever else was recorded since.
        let opening = format!("its pull requests merged while the change is {state}");
        let activities = crate::plan::events::activities(&self.factory_events);
        let said = self
            .plan
            .history
            .iter()
            .chain(activities.iter())
            .any(|event| {
                event.item == ticket
                    && event
                        .reason
                        .as_deref()
                        .is_some_and(|said| said.starts_with(&opening))
            });
        if !said {
            self.plan.history.push(Event {
                reason: Some(reason),
                ..self.event(ticket)
            });
        }
    }

    /// Closes the ticket in the tracker when the facts the pack names for it hold, and records
    /// that it did. The facts the pack declares false are true afterwards, so a move that waits
    /// for the ticket to be closed is due in the same run. A ticket that cannot be closed is
    /// listed in `skipped` and tried again on the next run.
    #[implements("FR-076-AC-17")]
    fn close_ticket_after_merge(
        &mut self,
        ticket: &str,
        pack: &crate::flow::pack::Pack,
        facts: &mut Option<Result<BTreeMap<String, FactValue>, String>>,
    ) -> Result<(), PlanError> {
        let rules = self.rules();
        let Some(change) = self.plan.change(ticket) else {
            return Ok(());
        };
        let wait = change.status.wait.is_some();
        if rules
            .lifecycle(Kind::Change, ticket, &change.status)?
            .is_final(&change.status.state)
        {
            return Ok(());
        }
        let Some(sources) = rules.observations() else {
            self.skip(
                ticket,
                "close ticket",
                "no source of the change's facts was given",
            );
            return Ok(());
        };
        match sources.has_observed_pull_request(ticket) {
            Ok(true) => {}
            Ok(false) => return Ok(()),
            Err(reason) => {
                self.skip(ticket, "close ticket", reason);
                return Ok(());
            }
        }
        let required = pack.closes_ticket.keys().cloned().collect::<Vec<_>>();
        let read = facts.get_or_insert_with(|| sources.guarded_change_facts(ticket, &required));
        let Ok(observed) = read else {
            self.skip(ticket, "close ticket", read.as_ref().unwrap_err().clone());
            return Ok(());
        };
        if !wait {
            self.close_when_due(ticket, pack, observed);
        }
        // After the close, so that a ticket found closed is said to be closed.
        self.note_merge_outside_the_plan(ticket, pack, observed);
        Ok(())
    }

    fn close_binding(
        &mut self,
        ticket: &str,
        pack: &crate::flow::pack::Pack,
        pending_operation: Option<&str>,
    ) -> Result<Option<Operation>, String> {
        let uses = self
            .plan
            .handoffs
            .uses
            .iter()
            .filter(|usage| usage.operation.change == ticket && usage.operation.subject.is_change())
            .collect::<Vec<_>>();
        let binding_revision = self
            .plan
            .handoffs
            .path(ticket)
            .and_then(|path| path.change_binding_revision.as_ref());
        // Older plans identify their proof-bearing close by the exact operation
        // stored on the use. The pack's close observation identifies that operation
        // even when the companion export supplies no replacement binding.
        let close_trigger = crate::factory::model::EventKind::TrackerTicketClosed.trigger();
        let proof_close = uses.iter().find(|usage| {
            pack.operations
                .get(&usage.operation.operation)
                .is_some_and(|operation| {
                    operation
                        .on
                        .iter()
                        .any(|trigger| trigger.event() == close_trigger)
                })
                && self
                    .plan
                    .handoffs
                    .output(&usage.input)
                    .is_some_and(|declaration| {
                        matches!(declaration.output.scope, Scope::WitnessedProof { .. })
                    })
        });
        if pending_operation.is_none()
            && (uses.is_empty() || (binding_revision.is_none() && proof_close.is_none()))
        {
            return Ok(None);
        }
        let model = Bindings::load(
            self.rules()
                .of(Kind::Change)
                .map_err(|error| error.to_string())?,
        )?;
        if binding_revision.is_some_and(|revision| revision != &model.revision) {
            return Err("the governing close export changed".into());
        }
        let unavailable = "the required close input lacks an exact allowed binding";
        for entry in model.for_effect(Effect::Close, OperationSubject::Change) {
            let operation = entry.operation(ticket);
            if pending_operation.is_some_and(|pending| pending != operation.operation)
                || proof_close.is_some_and(|usage| usage.operation != operation)
            {
                continue;
            }
            let mut named = uses
                .iter()
                .filter(|usage| usage.operation == operation)
                .peekable();
            if named.peek().is_none() {
                continue;
            }
            return if named.all(|usage| {
                self.plan
                    .handoffs
                    .output(&usage.input)
                    .is_some_and(|declaration| entry.accepts(&declaration.output.scope))
            }) {
                Ok(Some(operation))
            } else {
                Err(unavailable.into())
            };
        }
        if pending_operation.is_some() || proof_close.is_some() {
            return Err(unavailable.into());
        }
        Ok(None)
    }

    fn latest_close_activity(&self, ticket: &str) -> Option<Event> {
        crate::plan::events::activities(&self.factory_events)
            .iter()
            .chain(&self.plan.history)
            .rev()
            .find(|event| {
                event.item == ticket
                    && matches!(
                        event.source.as_deref(),
                        Some(CLOSE_AUTHORIZED | CLOSE_UNCONFIRMED | CLOSE_RECONCILED)
                    )
            })
            .cloned()
    }

    /// Closes a ticket on the pack's facts after any pending authorization has been resolved.
    #[implements("FR-076-AC-17", "FR-075-AC-33")]
    fn close_when_due(
        &mut self,
        ticket: &str,
        pack: &crate::flow::pack::Pack,
        observed: &mut BTreeMap<String, FactValue>,
    ) {
        let rules = self.rules();
        let pending = self
            .latest_close_activity(ticket)
            .filter(|event| event.source.as_deref() != Some(CLOSE_RECONCILED));
        if let Some(pending) = &pending
            && !self.close_retry_due(pending, observed)
        {
            return;
        }
        if !matches!(Self::due_by(&pack.closes_ticket, observed), Ok(true)) {
            return;
        }
        let governed = match self.close_binding(
            ticket,
            pack,
            pending.as_ref().and_then(|event| event.other.as_deref()),
        ) {
            Ok(binding) => binding,
            Err(reason) => {
                self.skip(ticket, "close ticket", reason);
                return;
            }
        };
        if let Some(operation) = &governed
            && let Err(reason) = self.check_close_effect(ticket, operation, observed)
        {
            self.skip(ticket, "close ticket", reason.to_string());
            return;
        }
        match rules
            .observations()
            .map(|sources| sources.closes_ticket(ticket))
        {
            Some(Ok(true)) if governed.is_some() => {
                self.skip(
                    ticket,
                    "close ticket",
                    "witnessed acceptance requires a reference-only pull request",
                );
                return;
            }
            Some(Ok(true)) | None => {}
            Some(Ok(false)) if governed.is_some() => {}
            Some(Ok(false)) => {
                self.skip(
                    ticket,
                    "close ticket",
                    "its pull requests only refer to the ticket (Refs): a pull request closes it \
                     by saying `Closes` before it",
                );
                return;
            }
            Some(Err(reason)) => {
                self.skip(ticket, "close ticket", reason);
                return;
            }
        }
        // Recorded once: a ticket the history already says was closed is not asked again, and
        // the facts it closes on read true, so the move that waits for it is still made.
        let closed_line = format!("closed {ticket} in the tracker");
        let found_line = format!("{ticket} was already closed in the tracker");
        let said_in_document = self.plan.history.iter().any(|event| {
            event.item == ticket
                && event.reason.as_deref().is_some_and(|said| {
                    said.starts_with(&closed_line) || said.starts_with(&found_line)
                })
        });
        let said_in_log = crate::plan::events::activities(&self.factory_events)
            .iter()
            .any(|event| {
                event.item == ticket
                    && event.reason.as_deref().is_some_and(|said| {
                        said.starts_with(&closed_line) || said.starts_with(&found_line)
                    })
            });
        let said = said_in_document || said_in_log;
        let mut record_closed = || {
            let sets = governed
                .as_ref()
                .and_then(|operation| pack.operations.get(&operation.operation));
            if let Some(declared) = sets {
                observed.extend(
                    declared
                        .sets
                        .iter()
                        .map(|(name, value)| (name.clone(), FactValue::Boolean(*value))),
                );
            } else {
                for (name, wanted) in &pack.closes_ticket {
                    if !wanted {
                        observed.insert(name.clone(), FactValue::Boolean(true));
                    }
                }
            }
        };
        if said {
            record_closed();
            return;
        }
        if self.defer_closes || self.preview || governed.is_some() {
            self.plan.history.push(Event {
                source: Some(CLOSE_AUTHORIZED.into()),
                other: governed
                    .as_ref()
                    .map(|operation| operation.operation.clone()),
                reason: Some("authorized tracker close".into()),
                ..self.event(ticket)
            });
            return;
        }
        let closed = rules
            .observations()
            .ok_or_else(|| "no tracker was given".to_owned())
            .and_then(|sources| sources.close_ticket(ticket));
        match closed {
            Ok(done) => {
                record_closed();
                self.plan.history.push(Event {
                    reason: Some(match done {
                        Completion::Now => {
                            format!("closed {ticket} in the tracker after its merge")
                        }
                        Completion::Already => format!(
                            "{ticket} was already closed in the tracker when its merge was seen"
                        ),
                    }),
                    ..self.event(ticket)
                });
            }
            Err(reason) => self.skip(ticket, "close ticket", reason),
        }
    }

    fn close_retry_due(
        &mut self,
        pending: &Event,
        observed: &mut BTreeMap<String, FactValue>,
    ) -> bool {
        let ticket = &pending.item;
        let readback = self
            .rules()
            .observations()
            .ok_or_else(|| "no tracker was given".to_owned())
            .and_then(|source| source.read_close(ticket));
        match readback {
            Ok(true) => {
                observed.insert("closed".into(), FactValue::Boolean(true));
                self.record_close(ticket, Completion::Already);
            }
            Ok(false) => {
                if pending.source.as_deref() == Some(CLOSE_UNCONFIRMED)
                    || self.event(ticket).at_ms >= close_deadline(pending)
                {
                    observed.insert("closed".into(), FactValue::Boolean(false));
                    return true;
                }
                self.skip(
                    ticket,
                    "close ticket",
                    "the authorized close can still be sent",
                );
            }
            Err(reason) => self.skip(ticket, "read back tracker close", reason),
        }
        false
    }

    fn record_close(&mut self, ticket: &str, done: Completion) {
        self.plan.history.push(Event {
            source: Some(CLOSE_RECONCILED.into()),
            reason: Some(match done {
                Completion::Now => format!("closed {ticket} in the tracker after its merge"),
                Completion::Already => {
                    format!("{ticket} was already closed in the tracker when its merge was seen")
                }
            }),
            ..self.event(ticket)
        });
    }

    pub(super) fn reconcile_close_reply(
        &mut self,
        authorization: &Event,
        reply: &Result<Completion, String>,
        attempted: bool,
    ) -> Result<(), PlanError> {
        let ticket = &authorization.item;
        if self.latest_close_activity(ticket).as_ref() != Some(authorization) {
            return Ok(());
        }
        match reply {
            Ok(done) => {
                self.record_close(ticket, *done);
                self.settle_change(ticket)
            }
            Err(reason) => {
                let source = if attempted || authorization.other.is_some() {
                    CLOSE_UNCONFIRMED
                } else {
                    CLOSE_RECONCILED
                };
                self.plan.history.push(Event {
                    source: Some(source.into()),
                    other: authorization.other.clone(),
                    reason: Some(format!("tracker close did not complete: {reason}")),
                    ..self.event(ticket)
                });
                self.skip(ticket, "close ticket", reason.clone());
                Ok(())
            }
        }
    }

    /// The moves of a change that are due on the facts its sources give, one after the other. A
    /// change that makes several in one run reached the states between before the plan saw them:
    /// those moves are marked so, as their times are only when they were seen.
    #[implements("FR-076-AC-25")]
    fn settle_change(&mut self, ticket: &str) -> Result<(), PlanError> {
        let from = self.plan.history.len();
        self.settle_change_moves(ticket)?;
        self.mark_caught_up(ticket, from);
        Ok(())
    }

    /// Marks the moves of `item` recorded since `from` as reached before recording when there
    /// are several: it was found already past the states between them.
    fn mark_caught_up(&mut self, item: &str, from: usize) {
        let moves = self.plan.history[from..]
            .iter()
            .filter(|event| event.item == item && event.operation.is_some())
            .count();
        if moves < 2 {
            return;
        }
        for event in &mut self.plan.history[from..] {
            if event.item == item && event.operation.is_some() {
                event.reached_before_recording = true;
            }
        }
    }

    /// The moves of a batch that are due on the facts its members' sources give, one after the
    /// other, by the `when` its pack declares for each operation. A batch whose members have all
    /// merged and closed is carried through the moves its pack makes of that, so it is not left
    /// in an early state.
    #[implements("FR-076-AC-24", "FR-076-AC-25")]
    fn settle_batch(&mut self, name: &str) -> Result<(), PlanError> {
        let from = self.plan.history.len();
        self.settle_batch_moves(name)?;
        self.mark_caught_up(name, from);
        Ok(())
    }

    fn settle_batch_moves(&mut self, name: &str) -> Result<(), PlanError> {
        let rules = self.rules();
        let Ok(kind) = rules.of(Kind::Batch) else {
            return Ok(());
        };
        let pack = &kind.pack;
        let mut observed: Option<Result<BTreeMap<String, FactValue>, String>> = None;
        for _ in 0..MOST_MOVES_PER_CHANGE {
            let Some(batch) = self.plan.batch(name) else {
                return Ok(());
            };
            let lifecycle = rules.lifecycle(Kind::Batch, name, &batch.status)?;
            let state = batch.status.state.clone();
            if batch.status.wait.is_some() || lifecycle.is_final(&state) {
                return Ok(());
            }
            let candidates = lifecycle
                .operations(&state)
                .into_iter()
                .filter(|operation| {
                    pack.operations
                        .get(*operation)
                        .is_some_and(|declared| !declared.when.is_empty())
                })
                .collect::<Vec<_>>();
            if candidates.is_empty() {
                return Ok(());
            }
            let read = observed.get_or_insert_with(|| self.batch_facts(name));
            let facts = match read {
                Ok(facts) => facts.clone(),
                Err(reason) => {
                    let reason = reason.clone();
                    for operation in candidates {
                        self.skip(name, operation, reason.clone());
                    }
                    return Ok(());
                }
            };
            let mut moved = false;
            for operation in candidates {
                match Self::due_by(&pack.operations[operation].when, &facts) {
                    Ok(true) => {
                        match self.step_with(self.event(name), operation, None, None, Some(&facts))
                        {
                            Ok(()) => {
                                moved = true;
                                break;
                            }
                            Err(error) => self.skip(name, operation, error.message),
                        }
                    }
                    Ok(false) => {}
                    Err(missing) => self.skip(
                        name,
                        operation,
                        format!(
                            "the sources do not supply {} for every member of {name}",
                            missing.join(", ")
                        ),
                    ),
                }
            }
            if !moved {
                return Ok(());
            }
        }
        Ok(())
    }

    fn settle_change_moves(&mut self, ticket: &str) -> Result<(), PlanError> {
        let rules = self.rules();
        if rules.of(Kind::Change).is_err() {
            return Ok(());
        }
        let pack = &rules.of(Kind::Change)?.pack;
        let mut facts: Option<Result<BTreeMap<String, FactValue>, String>> = None;
        if !pack.closes_ticket.is_empty() {
            self.close_ticket_after_merge(ticket, pack, &mut facts)?;
        }
        for _ in 0..MOST_MOVES_PER_CHANGE {
            let Some(change) = self.plan.change(ticket) else {
                return Ok(());
            };
            let lifecycle = rules.lifecycle(Kind::Change, ticket, &change.status)?;
            let state = change.status.state.clone();
            if change.status.wait.is_some() || lifecycle.is_final(&state) {
                return Ok(());
            }
            let candidates = lifecycle
                .operations(&state)
                .into_iter()
                .filter(|operation| {
                    pack.operations
                        .get(*operation)
                        .is_some_and(|declared| !declared.when.is_empty())
                })
                .collect::<Vec<_>>();
            if candidates.is_empty() {
                return Ok(());
            }
            let Some(sources) = rules.observations() else {
                for operation in candidates {
                    self.skip(
                        ticket,
                        operation,
                        "no source of the change's facts was given",
                    );
                }
                return Ok(());
            };
            let mut moved = false;
            for operation in candidates {
                let when = &pack.operations[operation].when;
                let required = when.keys().cloned().collect::<Vec<_>>();
                let observed = match sources.guarded_change_facts(ticket, &required) {
                    Ok(observed) => observed,
                    Err(reason) => {
                        self.skip(ticket, operation, reason);
                        continue;
                    }
                };
                let mut observed = observed;
                if let Some(Ok(close_facts)) = &facts {
                    for (name, wanted) in &pack.closes_ticket {
                        if !wanted && let Some(value) = close_facts.get(name) {
                            observed.insert(name.clone(), *value);
                        }
                    }
                }
                match Self::due_by(when, &observed) {
                    Ok(false) => {
                        // Part of what makes it due holds and the rest does not: say what it
                        // waits for, as for a merged change whose ticket is still open.
                        let holds = |value: bool, wanted: bool| value == wanted;
                        let read = |name: &String| match observed.get(name) {
                            Some(FactValue::Boolean(value)) => Some(*value),
                            _ => None,
                        };
                        let some_hold = when
                            .iter()
                            .any(|(name, wanted)| read(name).is_some_and(|v| holds(v, *wanted)));
                        let waits_for = when
                            .iter()
                            .filter(|(name, wanted)| {
                                read(name).is_some_and(|v| !holds(v, **wanted))
                            })
                            .map(|(name, wanted)| format!("{name} to be {wanted}"))
                            .collect::<Vec<_>>();
                        if some_hold && !waits_for.is_empty() {
                            self.skip(
                                ticket,
                                operation,
                                format!("it waits for {}", waits_for.join(" and ")),
                            );
                        }
                    }
                    Err(missing) => self.skip(
                        ticket,
                        operation,
                        format!(
                            "the sources do not supply {} for every pull request of {ticket}",
                            missing.join(", ")
                        ),
                    ),
                    Ok(true) => {
                        let mut observed = observed;
                        if let Some(step) = lifecycle.moves(&state, operation).next()
                            && let Some(guard) = &step.guard
                            && let Some(rule) = pack.rules.iter().find(|rule| rule.clause == *guard)
                        {
                            let required = rule
                                .facts
                                .keys()
                                .filter(|fact| !pack.operations[operation].sets.contains_key(*fact))
                                .cloned()
                                .collect::<Vec<_>>();
                            match sources.guarded_change_facts(ticket, &required) {
                                Ok(guard_facts) => observed.extend(guard_facts),
                                Err(reason) => {
                                    self.skip(ticket, operation, reason);
                                    continue;
                                }
                            }
                        }
                        if let Some(Ok(close_facts)) = &facts {
                            for (name, wanted) in &pack.closes_ticket {
                                if !wanted && let Some(value) = close_facts.get(name) {
                                    observed.insert(name.clone(), *value);
                                }
                            }
                        }
                        match self.step_with(
                            self.event(ticket),
                            operation,
                            None,
                            None,
                            Some(&observed),
                        ) {
                            Ok(()) => {
                                moved = true;
                                break;
                            }
                            Err(error) => self.skip(ticket, operation, error.message),
                        }
                    }
                }
            }
            if !moved {
                return Ok(());
            }
        }
        Ok(())
    }

    /// Forms a batch, in each repository, of the changes that are in no batch and are in the state
    /// the batch pack names. As many join as the pack's limits allow.
    fn form_batches(&mut self) -> Result<(), PlanError> {
        if !self.plan.delivery.ticket_delivery.is_empty() && !super::delivery::anchored(&self.plan)
        {
            return Ok(());
        }
        let rules = self.rules();
        let Ok(batch) = rules.of(Kind::Batch) else {
            return Ok(());
        };
        let Some(formation) = batch.pack.formation.clone() else {
            return Ok(());
        };
        let mut waiting: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for change in &self.plan.changes {
            if change.status.state == formation.member_state
                && change.status.wait.is_none()
                && !self.plan.delivery.dependency_edges.iter().any(|e| {
                    e.waiting_task.id == change.ticket
                        && super::authority::readiness::unresolved(&self.plan, e).is_some()
                })
                && container(&self.plan, rules, &change.ticket)?.is_none()
            {
                waiting
                    .entry(change.repository.clone())
                    .or_default()
                    .push(change.ticket.clone());
            }
        }
        for tickets in waiting.into_values() {
            let name = self.fresh_name(&format!(
                "{}-{}",
                formation.name_prefix,
                tickets[0].to_ascii_lowercase()
            ));
            let mut count = tickets.len();
            while count > 0 {
                let before = self.plan.clone();
                match self.batch_create(&name, &tickets[..count], None) {
                    Ok(()) => break,
                    Err(error) if error.code == super::PlanCode::Limit && count > 1 => {
                        self.plan = before;
                        count -= 1;
                    }
                    Err(error) => {
                        self.plan = before;
                        self.skip(&tickets[0], "batch create", error.message);
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    /// Forms a landing group in each repository for the batches that wait to land: the open group
    /// when there is one, else a new one. A batch the group does not take is listed.
    fn form_landing_groups(&mut self) -> Result<(), PlanError> {
        let rules = self.rules();
        let Ok(landing) = rules.of(Kind::LandingGroup) else {
            return Ok(());
        };
        let Some(formation) = landing.pack.formation.clone() else {
            return Ok(());
        };
        let mut waiting: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for batch in &self.plan.batches {
            if batch.status.state == formation.member_state
                && batch.status.wait.is_none()
                && container(&self.plan, rules, &batch.name)?.is_none()
            {
                waiting
                    .entry(batch.repository.clone())
                    .or_default()
                    .push(batch.name.clone());
            }
        }
        for (repository, batches) in waiting {
            let open = self.open_group(&repository)?;
            let before_group = self.plan.clone();
            let (group, created) = match open {
                Some(group) => (group, false),
                None => {
                    let name =
                        self.fresh_name(&format!("{}-{}", formation.name_prefix, batches[0]));
                    if let Err(error) = self.landing_create(&name, &repository, None) {
                        self.plan = before_group;
                        self.skip(&batches[0], "landing create", error.message);
                        continue;
                    }
                    (name, true)
                }
            };
            for batch in batches {
                let before = self.plan.clone();
                let checked = rules
                    .of(Kind::Batch)
                    .is_ok_and(|kind| kind.pack.operations.contains_key("join_landing"));
                let facts = if checked {
                    match self.batch_facts(&batch) {
                        Ok(facts) => Some(facts),
                        Err(reason) => {
                            self.skip(&batch, "landing add", reason);
                            continue;
                        }
                    }
                } else {
                    None
                };
                if let Err(error) = self.landing_add_observed(&group, &batch, facts.as_ref()) {
                    self.plan = before;
                    self.skip(&batch, "landing add", error.message);
                    if error.code == super::PlanCode::Limit {
                        break;
                    }
                }
            }
            // A group no batch joined is not left behind, and does not use up its name.
            if created
                && self
                    .plan
                    .landing_group(&group)
                    .is_some_and(|group| group.members.is_empty())
            {
                self.plan = before_group;
            }
        }
        Ok(())
    }

    /// The facts a batch has for the guard of joining a landing group: each fact its members'
    /// sources give, true when it is true for every member. A fact some member's sources do not
    /// give is left out, so a guard that needs it cannot be told.
    #[implements("FR-076-AC-19", "FR-076-AC-24", "FR-076-AC-26")]
    pub(super) fn batch_facts(&self, batch: &str) -> Result<BTreeMap<String, FactValue>, String> {
        let sources = self
            .rules()
            .observations()
            .ok_or_else(|| "no source of the changes' facts was given".to_owned())?;
        let tickets = members(&self.plan, batch);
        let mut all: Option<BTreeMap<String, FactValue>> = None;
        for ticket in &tickets {
            let facts = sources.change_facts(ticket)?;
            all = Some(match all {
                None => facts,
                Some(mut known) => {
                    known.retain(|name, value| match (facts.get(name), &*value) {
                        (Some(FactValue::Boolean(other)), FactValue::Boolean(mine)) => {
                            *value = FactValue::Boolean(*mine && *other);
                            true
                        }
                        _ => false,
                    });
                    known
                }
            });
        }
        let mut facts = all.unwrap_or_default();
        facts.retain(|_, value| matches!(value, FactValue::Boolean(_)));
        // `merged` is already true only when it is for every member.
        facts.remove(ALL_MEMBERS_MERGED);
        if let Some(merged) = facts.get(MERGED).cloned() {
            facts.insert(ALL_MEMBERS_MERGED.to_owned(), merged);
        }
        Ok(facts)
    }

    /// The landing group of `repository` that still takes batches.
    fn open_group(&self, repository: &str) -> Result<Option<String>, PlanError> {
        let rules = self.rules();
        for group in &self.plan.landing_groups {
            if group.repository != repository {
                continue;
            }
            let lifecycle = rules.lifecycle(Kind::LandingGroup, &group.name, &group.status)?;
            if !lifecycle.is_final(&group.status.state)
                && lifecycle.moves(&group.status.state, "add").next().is_some()
            {
                return Ok(Some(group.name.clone()));
            }
        }
        Ok(None)
    }
}
