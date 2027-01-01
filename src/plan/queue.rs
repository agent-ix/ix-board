// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Queues: which items are worked next to each other, and what a lane takes next.

use std::{cmp::Reverse, collections::BTreeSet};

use ix_trace_rs::implements;
use serde::Serialize;

use super::{
    PlanCode, PlanError,
    document::{Change, Kind, Plan, Status, Wait},
    edit::ASSIGN,
    rules::Rules,
};
use crate::factory::view::{Evidence, Hold};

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
    factory_events: &[crate::factory::event::Event],
) -> Result<Option<(String, String)>, PlanError> {
    if plan.kind(id) != Some(Kind::Change) {
        return Ok(None);
    }
    let activities = crate::plan::events::activities(factory_events);
    let history = if activities.is_empty() {
        plan.history.as_slice()
    } else {
        activities.as_slice()
    };
    let last = history
        .iter()
        .rev()
        .find(|&event| event.members.iter().any(|member| member == id))
        .and_then(|event| plan.batch(&event.item));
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

/// Why an item a lane could take is not offered now.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Withhold {
    /// A hold from the plan or the event log.
    Evidence {
        /// The cause with its evidence.
        hold: Hold,
    },
    /// A ticket its blast radius depends on is in the plan and not in a final state.
    OpenDependency {
        /// The ticket.
        ticket: String,
        /// Its state.
        state: String,
    },
    /// It changes files of a repository that an item in progress, or offered before it, also
    /// changes.
    SharedFiles {
        /// That item.
        with: String,
        /// The files both change.
        files: Vec<String>,
    },
}

/// An item left out until what it waits for is done.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Withheld {
    /// Its id.
    pub item: String,
    /// Why.
    #[serde(flatten)]
    pub why: Withhold,
}

/// What a lane may take, first first, and what waits.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Queue {
    /// The named operation decisions, including later holds that do not prevent a start.
    #[serde(skip_serializing_if = "super::handoff::Projection::is_empty")]
    pub handoffs: super::handoff::Projection,
    /// Items to take, in order.
    pub queue: Vec<Takeable>,
    /// Items that would be in it if they did not wait.
    pub waiting: Vec<Waiting>,
    /// Changes left out because their last batch ended.
    pub ended: Vec<Ended>,
    /// Items left out because of an open dependency or a file an item in progress shares.
    pub withheld: Vec<Withheld>,
}

/// The tickets, repositories and files an item reaches, by the blast radius of its changes.
#[derive(Clone, Debug, Default)]
pub(crate) struct Footprint {
    pub(crate) tickets: BTreeSet<String>,
    pub(crate) repositories: BTreeSet<String>,
    pub(crate) files: BTreeSet<String>,
}

impl Footprint {
    /// What the changes of `id` reach: the change itself, or the members of a batch.
    pub(crate) fn of(plan: &Plan, id: &str) -> Self {
        Self::matching(plan, id, |_| true)
    }

    /// Files still reserved by unfinished changes of the item.
    #[implements("FR-090-AC-19")]
    pub(crate) fn unfinished(plan: &Plan, id: &str, evidence: &Evidence) -> Self {
        Self::matching(plan, id, |change| evidence.reserves_files(plan, change))
    }

    fn matching(plan: &Plan, id: &str, reserves: impl Fn(&Change) -> bool) -> Self {
        let tickets = if plan.change(id).is_some() {
            vec![id.to_owned()]
        } else {
            members(plan, id)
        };
        let mut footprint = Self::default();
        for change in tickets.iter().filter_map(|ticket| plan.change(ticket)) {
            footprint.tickets.insert(change.ticket.clone());
            if !reserves(change) {
                continue;
            }
            footprint
                .repositories
                .extend(change.repositories().into_iter().map(str::to_owned));
            if let Some(radius) = &change.radius {
                footprint.files.extend(radius.files.iter().cloned());
            }
        }
        footprint
    }

    /// The files both change in a repository both change; none for items that share a change,
    /// which are one piece of work.
    pub(crate) fn shared(&self, other: &Self) -> Vec<String> {
        if !self.tickets.is_disjoint(&other.tickets)
            || self.repositories.is_disjoint(&other.repositories)
        {
            return Vec::new();
        }
        self.files.intersection(&other.files).cloned().collect()
    }
}

/// The changes and batches in progress, with what they reach: not in a final state, and held
/// by a lane or by a landing group that is not.
#[implements("FR-090-AC-19")]
pub(super) fn in_progress(
    plan: &Plan,
    rules: &Rules,
    evidence: &Evidence,
) -> Result<Vec<(String, Footprint)>, PlanError> {
    let mut busy = Vec::new();
    for kind in [Kind::Batch, Kind::Change] {
        for id in plan.ids(kind) {
            let (_, status) = item(plan, id)?;
            if rules.lifecycle(kind, id, status)?.is_final(&status.state) {
                continue;
            }
            let landing = kind == Kind::Batch && container(plan, rules, id)?.is_some();
            if status.lane.is_some() || landing {
                busy.push((id.to_owned(), Footprint::unfinished(plan, id, evidence)));
            }
        }
    }
    Ok(busy)
}

/// Leaves out of `found`, which is in queue order, every item with an open dependency, and every
/// item the lane does not hold yet that shares files with an item in progress or offered before
/// it. Items that share nothing are offered side by side.
#[implements("FR-081-AC-4")]
fn withhold(
    plan: &Plan,
    lane: &str,
    evidence: &Evidence,
    rules: &Rules,
    found: Vec<Takeable>,
) -> Result<(Vec<Takeable>, Vec<Withheld>), PlanError> {
    let mut busy = in_progress(plan, rules, evidence)?;
    let mut offered = Vec::new();
    let mut withheld = Vec::new();
    for takeable in found {
        if takeable.kind == Kind::LandingGroup {
            offered.push(takeable);
            continue;
        }
        let holds = crate::factory::view::why_not_moving::eligibility_for_lane(
            plan,
            &takeable.item,
            lane,
            &busy,
            evidence,
        );
        if holds.is_empty() {
            busy.push((
                takeable.item.clone(),
                Footprint::unfinished(plan, &takeable.item, evidence),
            ));
            offered.push(takeable);
        } else {
            for hold in holds {
                let why = match hold {
                    Hold::DependencyOpen {
                        ticket,
                        state,
                        source: crate::factory::model::Source::Plan,
                    } => Withhold::OpenDependency { ticket, state },
                    Hold::FileConflict { with, files } => Withhold::SharedFiles { with, files },
                    hold => Withhold::Evidence { hold },
                };
                withheld.push(Withheld {
                    item: takeable.item.clone(),
                    why,
                });
            }
        }
    }
    Ok((offered, withheld))
}

/// Stable precedence before file reservations are made.
pub(crate) fn dispatch_rank(
    assigned: bool,
    kind: Kind,
    stage: Option<usize>,
) -> (bool, Kind, Reverse<Option<usize>>) {
    (!assigned, kind, Reverse(stage))
}

/// Whether a free lane may take the item in this lifecycle state.
pub(crate) fn can_assign(lifecycle: &super::lifecycle::Lifecycle, state: &str) -> bool {
    lifecycle.declared_from(ASSIGN).is_empty() || lifecycle.moves(state, ASSIGN).next().is_some()
}

/// The items `lane` may take, in order.
///
/// # Errors
///
/// A pack of a kind the plan holds is not named or is for another lifecycle.
#[implements("FR-075-AC-11", "FR-081-AC-4")]
pub fn next(plan: &Plan, rules: &Rules, lane: &str) -> Result<Queue, PlanError> {
    next_with_evidence(plan, rules, lane, &Evidence::default())
}

/// Dispatch with the same telemetry the factory view reads.
pub(crate) fn next_with_evidence(
    plan: &Plan,
    rules: &Rules,
    lane: &str,
    evidence: &Evidence,
) -> Result<Queue, PlanError> {
    next_with_factory_events(plan, rules, lane, evidence, &[])
}

/// Dispatch with telemetry and durable plan activities.
pub(crate) fn next_with_factory_events(
    plan: &Plan,
    rules: &Rules,
    lane: &str,
    evidence: &Evidence,
    factory_events: &[crate::factory::event::Event],
) -> Result<Queue, PlanError> {
    let lifecycle = rules.of(Kind::Change).ok().map(|kind| &kind.lifecycle);
    let handoffs =
        super::handoff::Graph::new(plan, &plan.handoffs, lifecycle, crate::work_scope::now_ms())
            .with_admissions(rules.of(Kind::Batch).ok(), rules.of(Kind::Change).ok())
            .projection();
    let mut evidence = evidence
        .clone()
        .at(crate::work_scope::now_ms())
        .with_plan_rules(
            rules.of(Kind::Change).ok(),
            rules.of(Kind::Batch).ok(),
            rules.of(Kind::LandingGroup).ok(),
        );
    evidence.include_handoffs(&handoffs);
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
            if lifecycle.is_final(state) {
                continue;
            }
            if let Some((_, parent)) = container(plan, rules, id)?
                && !(kind == Kind::Change && evidence.partial_batch(plan, &parent))
            {
                continue;
            }
            if let Some((batch, final_state)) = ended_batch(plan, rules, id, factory_events)? {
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
            let assignable = can_assign(lifecycle, state);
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
            found.push((dispatch_rank(assigned, kind, stage), takeable));
        }
    }
    // The sort is stable, so items equal in all three stay in plan order.
    found.sort_by_key(|(key, _)| *key);
    let (queue, withheld) = withhold(
        plan,
        lane,
        &evidence,
        rules,
        found.into_iter().map(|(_, takeable)| takeable).collect(),
    )?;
    Ok(Queue {
        handoffs,
        queue,
        waiting,
        ended,
        withheld,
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
