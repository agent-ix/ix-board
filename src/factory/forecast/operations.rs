// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Maps the full named operation graph to the ordinary interval scheduler.

use std::{collections::BTreeMap, sync::Arc};

use ix_trace_rs::implements;
use sha2::{Digest, Sha256};

use super::{
    Basis, Constraint, Finish, OperationForecast, Scenario,
    durations::{History, missing},
    resources::Resources,
    schedule::{Job, Reserved, Step, placement_order, predecessors_with, steps},
};
use crate::{
    factory::{error::FactoryError, model::ItemId},
    plan::{
        document::Plan,
        handoff::{Missing, Operation, OperationRow, Projection},
    },
};

/// A booking was observed, and the slots of a scenario are set.
fn basis(assumed: Option<u32>) -> Basis {
    assumed.map_or(Basis::Measured, |_| Basis::Set)
}

fn id(operation: &Operation) -> Result<ItemId, FactoryError> {
    let bytes =
        serde_json::to_vec(operation).map_err(|error| FactoryError::store(error.to_string()))?;
    ItemId::new(format!("operation:{:x}", Sha256::digest(bytes)))
}

pub(super) struct OperationJobs {
    pub jobs: Vec<Job>,
    pub reserved: Vec<Reserved>,
    pub operations: BTreeMap<Operation, ItemId>,
}

#[implements("FR-091-AC-14")]
pub(super) fn jobs(
    plan: &Plan,
    projection: &Projection,
    history: &History<'_>,
    resources: &mut Resources,
    scenario: &Scenario,
    evidence: &crate::factory::view::Evidence,
    mut legacy: Vec<Job>,
) -> Result<OperationJobs, FactoryError> {
    let operations: BTreeMap<_, _> = projection
        .operations
        .iter()
        .filter(|row| !row.completed && !row.alternative)
        .map(|row| Ok((row.operation.clone(), id(&row.operation)?)))
        .collect::<Result<_, FactoryError>>()?;
    let mut reserved = Vec::new();
    for observed in &projection.reservations {
        let name = &observed.window.need.resource;
        let assumed = scenario.environment_slots.get(name).copied();
        let capacity = assumed.unwrap_or(1);
        let demand = resources
            .environment(basis(assumed), name.as_str(), Some(u64::from(capacity)))
            .remove(0);
        reserved.push(Reserved {
            resource: demand.index,
            owner: id(&observed.window.need.operation)?,
            from: observed.window.from.millis(),
            until: observed.window.until.millis(),
        });
    }
    let mut jobs = Vec::new();
    for row in &projection.operations {
        let Some(key) = operations.get(&row.operation) else {
            continue;
        };
        let mut after: Vec<_> = projection
            .edges
            .iter()
            .filter(|edge| {
                edge.to == row.operation && (edge.input.is_none() || edge.missing.is_some())
            })
            .filter_map(|edge| {
                operations
                    .get(edge.from.as_ref()?)
                    .map(|key| (key.to_string(), Constraint::Dependency))
            })
            .collect();
        let policy =
            predecessors_with(plan, &row.operation.change, evidence).and_then(|mut required| {
                if let Some(batch) = &row.batch {
                    required.extend(predecessors_with(plan, batch, evidence)?);
                }
                Ok(required)
            });
        let (paths, window) = match policy {
            Ok(required) => {
                after.extend(required);
                paths(plan, projection, row, history, resources, scenario)
            }
            Err(hold) => (Err(hold), None),
        };
        jobs.push(Job {
            id: key.clone(),
            after,
            landing_after: None,
            paths,
            members: Vec::new(),
            running: row.next,
            window,
        });
    }
    for job in &mut legacy {
        if let Some(path) = plan
            .handoffs
            .paths
            .iter()
            .find(|path| path.change == job.id.as_str())
        {
            if let Some(last) = path
                .operations
                .iter()
                .rev()
                .find_map(|op| operations.get(op))
            {
                job.after.push((last.to_string(), Constraint::Dependency));
            }
            job.members = path
                .operations
                .iter()
                .filter_map(|op| operations.get(op))
                .map(ToString::to_string)
                .collect();
            job.paths = Ok(Vec::new());
        }
    }
    jobs.extend(legacy);
    jobs.sort_by_key(|job| !job.running);
    let aliases = operations
        .iter()
        .map(|(operation, id)| (id.clone(), operation.change.clone()))
        .collect();
    let sorted = placement_order(plan, jobs, &aliases);
    Ok(OperationJobs {
        jobs: sorted,
        reserved,
        operations,
    })
}

type Paths = Result<Vec<Vec<Step>>, Finish>;

fn paths(
    plan: &Plan,
    projection: &Projection,
    row: &OperationRow,
    history: &History<'_>,
    resources: &mut Resources,
    scenario: &Scenario,
) -> (Paths, Option<(i64, i64)>) {
    if let Some(hold) = row
        .holds
        .iter()
        .find(|hold| hold.reason != Missing::Unobserved || row.wave.is_none())
    {
        return (Err(missing(hold.to_string(), 0, 1)), None);
    }
    let change = plan.change(&row.operation.change);
    let batch = row.batch.as_deref().and_then(|id| plan.batch(id));
    let lane = change
        .and_then(|change| change.status.lane.as_deref())
        .or_else(|| batch.and_then(|batch| batch.status.lane.as_deref()));
    let repo = change.map_or("", |change| change.repository.as_str());
    let mut choices = if row.dispatch_stage.is_some() {
        resources.admission_lane(lane)
    } else {
        resources.stage(&row.operation.from, batch, lane, repo)
    };
    if choices.is_empty() {
        return (
            Err(missing(
                "compatible work lane availability is unknown",
                0,
                1,
            )),
            None,
        );
    }
    let mut window: Option<(i64, i64)> = None;
    for need in &row.resources {
        let booking = projection.reservations.iter().find(|record| {
            record.window.need == *need && record.window.until.millis() > projection.at_ms
        });
        let assumed = scenario.environment_slots.get(&need.resource).copied();
        let capacity = assumed.or_else(|| booking.map(|_| 1));
        let demand = resources.environment(
            capacity.map_or(Basis::Unknown, |_| basis(assumed)),
            need.resource.as_str(),
            capacity.map(u64::from),
        );
        if capacity.is_none() {
            return (
                Err(missing(format!("availability for {}", need.resource), 0, 1)),
                None,
            );
        }
        if let Some(booking) = booking {
            let from = booking.window.from.millis();
            let until = booking.window.until.millis();
            window = Some(window.map_or((from, until), |(a, b)| (a.max(from), b.min(until))));
        }
        for choice in &mut choices {
            choice.extend_from_slice(&demand);
        }
    }
    let runs = history.builds.measures(batch);
    let choices = Arc::new(choices);
    (
        history.operation_samples(&row.operation).map(|samples| {
            samples
                .into_iter()
                .map(|stage| steps(vec![(stage, choices.clone())], &runs))
                .collect()
        }),
        window,
    )
}

pub(super) fn results(
    operations: BTreeMap<Operation, ItemId>,
    projection: &Projection,
    items: &mut BTreeMap<ItemId, Finish>,
    mut starts: BTreeMap<ItemId, super::Span>,
    begins: &mut BTreeMap<ItemId, super::Span>,
) -> Vec<OperationForecast> {
    operations
        .into_iter()
        .filter_map(|(operation, key)| {
            let finish = items.remove(&key)?;
            let start = starts.remove(&key);
            begins.remove(&key);
            let reservations = projection
                .reservations
                .iter()
                .filter(|entry| entry.window.need.operation == operation)
                .cloned()
                .collect();
            Some(OperationForecast {
                operation,
                key,
                start,
                finish,
                reservations,
            })
        })
        .collect()
}
