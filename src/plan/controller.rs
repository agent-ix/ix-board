// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The controller: makes the moves a pack declares due, with no judgement (FR-076).

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::PlanError;
use super::document::Kind;
use super::edit::Editor;
use super::queue::{container, members};
use crate::flow::fsl::Verdict;
use crate::flow::pack::FactValue;

/// Most moves the controller makes in a row on one change.
const MOST_MOVES_PER_CHANGE: usize = 8;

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
    fn due_by(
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
        let facts = self.group_facts(name, &state, &recorded, base.as_deref())?;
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
                            "cannot tell {clause}: the plan and its sources do not supply {}",
                            missing.join(", ")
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
                        format!("the sources do not supply {}", missing.join(", ")),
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
    /// to, so the request is made again on every run until its result is recorded.
    fn request_waiting_tests(&mut self) -> Result<(), PlanError> {
        let rules = self.rules();
        let Ok(kind) = rules.of(Kind::LandingGroup) else {
            return Ok(());
        };
        let waiting_states = kind
            .pack
            .operations
            .iter()
            .filter(|(_, declared)| declared.records_base)
            .flat_map(|(operation, _)| kind.lifecycle.leads_to(operation))
            .collect::<Vec<_>>();
        let mut asked = Vec::new();
        for group in &self.plan.landing_groups {
            if group.status.wait.is_none()
                && waiting_states.contains(&group.status.state.as_str())
                && let Some(base) = &group.base
            {
                asked.push(Request {
                    group: group.name.clone(),
                    repository: group.repository.clone(),
                    base: base.clone(),
                    members: members(&self.plan, &group.name),
                });
            }
        }
        self.requests.extend(asked);
        Ok(())
    }

    /// The moves of a change that are due on the facts its sources give, one after the other.
    fn settle_change(&mut self, ticket: &str) -> Result<(), PlanError> {
        let rules = self.rules();
        if rules.of(Kind::Change).is_err() {
            return Ok(());
        }
        let pack = &rules.of(Kind::Change)?.pack;
        let mut facts: Option<Result<BTreeMap<String, FactValue>, String>> = None;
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
            let read = facts.get_or_insert_with(|| {
                rules
                    .observations()
                    .ok_or_else(|| "no source of the change's facts was given".to_owned())
                    .and_then(|sources| sources.change_facts(ticket))
            });
            let observed = match read {
                Ok(observed) => observed.clone(),
                Err(reason) => {
                    let reason = reason.clone();
                    for operation in candidates {
                        self.skip(ticket, operation, reason.clone());
                    }
                    return Ok(());
                }
            };
            let mut moved = false;
            for operation in candidates {
                let when = &pack.operations[operation].when;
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
