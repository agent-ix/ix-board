// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Queues: which items are worked next to each other, and what a lane takes next.

use std::cmp::Reverse;

use ix_trace_rs::implements;
use serde::Serialize;

use super::document::{Kind, Plan, Status, Wait};
use super::edit::ASSIGN;
use super::rules::Rules;
use super::{PlanCode, PlanError};

/// The kind and status of `id`.
///
/// # Errors
///
/// The plan has no such item.
pub(super) fn item<'a>(plan: &'a Plan, id: &str) -> Result<(Kind, &'a Status), PlanError> {
    plan.kind(id).zip(plan.status(id)).ok_or_else(|| {
        PlanError::new(
            PlanCode::UnknownItem,
            format!("the plan has no item {id}; `ix-board plan show` lists its items"),
        )
    })
}

/// The container that holds `id` and is not final: a change's batch, a batch's landing group.
pub(super) fn container(
    plan: &Plan,
    rules: &Rules,
    id: &str,
) -> Result<Option<(Kind, String)>, PlanError> {
    let holders = match plan.kind(id) {
        Some(Kind::Change) => plan
            .batches
            .iter()
            .filter(|batch| batch.members.iter().any(|member| member == id))
            .map(|batch| (Kind::Batch, &batch.name, &batch.status))
            .collect::<Vec<_>>(),
        Some(Kind::Batch) => plan
            .landing_groups
            .iter()
            .filter(|group| group.members.iter().any(|member| member.batch == id))
            .map(|group| (Kind::LandingGroup, &group.name, &group.status))
            .collect(),
        Some(Kind::LandingGroup) | None => Vec::new(),
    };
    for (kind, name, status) in holders {
        if !rules.lifecycle(kind, name, status)?.is_final(&status.state) {
            return Ok(Some((kind, name.clone())));
        }
    }
    Ok(None)
}

/// The batch that ended with the change `id` still in it, and its final state. The batch is the
/// one of the last command in the history that put the change into a batch or took it out (a
/// merge records its target last, a split its new batch last). A change that went on to a later
/// batch, or was taken out of it, is not left out because of an earlier one. Only a change has
/// one: an ended landing group keeps batches that may still land.
pub(super) fn ended_batch(
    plan: &Plan,
    rules: &Rules,
    id: &str,
) -> Result<Option<(String, String)>, PlanError> {
    if plan.kind(id) != Some(Kind::Change) {
        return Ok(None);
    }
    let last = plan
        .history
        .iter()
        .rev()
        .filter(|event| event.members.iter().any(|member| member == id))
        .find_map(|event| plan.batch(&event.item));
    let Some(batch) = last else {
        return Ok(None);
    };
    if !batch.members.iter().any(|member| member == id) {
        return Ok(None);
    }
    let ended = rules
        .lifecycle(Kind::Batch, &batch.name, &batch.status)?
        .is_final(&batch.status.state);
    Ok(ended.then(|| (batch.name.clone(), batch.status.state.clone())))
}

/// The ids in the queue of `id`, itself included, in order.
#[implements("FR-075-AC-10")]
pub(super) fn queue_of(plan: &Plan, rules: &Rules, id: &str) -> Result<Vec<String>, PlanError> {
    let (kind, status) = item(plan, id)?;
    if let Some((_, holder)) = container(plan, rules, id)? {
        return Ok(match kind {
            Kind::Change => plan
                .batch(&holder)
                .map(|batch| batch.members.clone())
                .unwrap_or_default(),
            Kind::Batch | Kind::LandingGroup => plan
                .landing_group(&holder)
                .map(|group| group.members.iter().map(|m| m.batch.clone()).collect())
                .unwrap_or_default(),
        });
    }
    let mut queue = Vec::new();
    for other in plan.ids(kind) {
        let same_state = plan.status(other).is_some_and(|s| s.state == status.state);
        if kind == Kind::LandingGroup || (same_state && container(plan, rules, other)?.is_none()) {
            queue.push(other.to_owned());
        }
    }
    Ok(queue)
}

/// An item a lane may take.
#[derive(Clone, Debug, Serialize)]
pub struct Takeable {
    /// Its id.
    pub item: String,
    /// Its kind.
    pub kind: Kind,
    /// `owner/name`.
    pub repository: String,
    /// Its state.
    pub state: String,
    /// Whether the lane already holds it.
    pub assigned: bool,
    /// Its members, in order.
    pub members: Vec<String>,
    /// The operations its lifecycle declares from its state.
    pub operations: Vec<String>,
}

/// An item left out because it waits.
#[derive(Clone, Debug, Serialize)]
pub struct Waiting {
    /// Its id.
    pub item: String,
    /// Its state.
    pub state: String,
    /// Its wait.
    pub wait: Option<Wait>,
}

/// A change left out because the last batch that held it has ended.
#[derive(Clone, Debug, Serialize)]
pub struct Ended {
    /// Its id.
    pub item: String,
    /// The batch that ended.
    pub batch: String,
    /// The final state of that batch.
    pub batch_state: String,
}

/// What a lane may take, first first, and what waits.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Queue {
    /// Items to take, in order.
    pub queue: Vec<Takeable>,
    /// Items that would be in it if they did not wait.
    pub waiting: Vec<Waiting>,
    /// Changes left out because their last batch ended.
    pub ended: Vec<Ended>,
}

/// The items `lane` may take, in order.
///
/// # Errors
///
/// A pack of a kind the plan holds is not named or is for another lifecycle.
#[implements("FR-075-AC-11")]
pub fn next(plan: &Plan, rules: &Rules, lane: &str) -> Result<Queue, PlanError> {
    let mut found = Vec::new();
    let mut waiting = Vec::new();
    let mut ended = Vec::new();
    for kind in [Kind::LandingGroup, Kind::Batch, Kind::Change] {
        for id in plan.ids(kind) {
            let (_, status) = item(plan, id)?;
            let lifecycle = rules.lifecycle(kind, id, status)?;
            let state = status.state.as_str();
            let assigned = match &status.lane {
                Some(holder) if holder.eq_ignore_ascii_case(lane) => true,
                Some(_) => continue,
                None => false,
            };
            if lifecycle.is_final(state) || container(plan, rules, id)?.is_some() {
                continue;
            }
            if let Some((batch, final_state)) = ended_batch(plan, rules, id)? {
                ended.push(Ended {
                    item: id.to_owned(),
                    batch,
                    batch_state: final_state,
                });
                continue;
            }
            if lifecycle.return_operation(state).is_some() {
                waiting.push(Waiting {
                    item: id.to_owned(),
                    state: state.to_owned(),
                    wait: status.wait.clone(),
                });
                continue;
            }
            let assignable = lifecycle.declared_from(ASSIGN).is_empty()
                || lifecycle.moves(state, ASSIGN).next().is_some();
            if !assigned && !assignable {
                continue;
            }
            let stage = lifecycle.states.iter().position(|other| other == state);
            let takeable = Takeable {
                item: id.to_owned(),
                kind,
                repository: repository(plan, id).to_owned(),
                state: state.to_owned(),
                assigned,
                members: members(plan, id),
                operations: lifecycle
                    .operations(state)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            };
            found.push(((!assigned, kind, Reverse(stage)), takeable));
        }
    }
    // The sort is stable, so items equal in all three stay in plan order.
    found.sort_by_key(|(key, _)| *key);
    Ok(Queue {
        queue: found.into_iter().map(|(_, takeable)| takeable).collect(),
        waiting,
        ended,
    })
}

/// The repository of `id`.
pub(super) fn repository<'a>(plan: &'a Plan, id: &str) -> &'a str {
    plan.change(id)
        .map(|change| change.repository.as_str())
        .or_else(|| plan.batch(id).map(|batch| batch.repository.as_str()))
        .or_else(|| {
            plan.landing_group(id)
                .map(|group| group.repository.as_str())
        })
        .unwrap_or_default()
}

/// The members of `id`, in order.
pub(super) fn members(plan: &Plan, id: &str) -> Vec<String> {
    if let Some(batch) = plan.batch(id) {
        return batch.members.clone();
    }
    plan.landing_group(id)
        .map(|group| group.members.iter().map(|m| m.batch.clone()).collect())
        .unwrap_or_default()
}
