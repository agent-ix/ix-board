// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Derived waves and per-batch release edges, with observed intervals kept apart (FR-090).
use super::builds::Builds;
use super::{Hold, Holds};
use crate::factory::event::{Event, Payload};
use crate::factory::model::Timestamp;
use crate::plan::{
    document::Plan,
    queue::Footprint,
    waves::{self, Waves},
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Potential parallelism with independent release edges.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// Topological levels for display only.
    pub plan: Waves,
    /// Direct prerequisites of each batch, with no wave barrier.
    pub prerequisites: BTreeMap<String, BTreeSet<String>>,
    /// Possible concurrency, with every uncertainty named.
    pub overlap: Vec<Overlap>,
    /// Intersections of two observed intervals.
    pub observed: Vec<Interval>,
    /// Work holding a lane without an observed start.
    pub assigned: Vec<String>,
    /// Work observed to start.
    pub started: Vec<String>,
    /// Items with explicit holds.
    pub waiting: Vec<String>,
    /// Recorded gates from the same eligibility results, including inherited waits.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub recorded_waits: BTreeMap<String, Vec<crate::plan::document::Wait>>,
}

/// Two batches that could share a wave.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Overlap {
    /// First in stored order.
    pub left: String,
    /// Second in stored order.
    pub right: String,
    /// Whether the recorded files allow overlap.
    pub could_overlap: bool,
    /// What makes that judgement tentative.
    pub unknown: Vec<String>,
    /// Paths preventing overlap.
    pub conflicts: Vec<String>,
}

/// Intersection supported by both starts and both finishes.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Interval {
    /// The two batches.
    pub batches: [String; 2],
    /// Later start.
    pub from: Timestamp,
    /// Earlier end.
    pub until: Timestamp,
}

#[implements("FR-090-AC-8", "FR-089-AC-5")]
pub(super) fn schedule(
    plan: &Plan,
    events: &[&Event],
    builds: &Builds,
    holds: &Holds,
    at: Option<i64>,
) -> Schedule {
    let mut levels = waves::waves_at(plan, at);
    let mut prerequisites: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut overlap = Vec::new();
    for batch in plan.batches.iter().filter(|b| !b.status.ended) {
        let waits: BTreeSet<String> = waves::waits_of(plan, batch, at)
            .into_iter()
            .map(str::to_owned)
            .collect();
        prerequisites.insert(batch.name.clone(), waits);
        for other in &batch.waits_on {
            if plan.batch(other).is_none() {
                levels
                    .external
                    .push(format!("{} waits on {other}", batch.name));
            }
        }
    }
    for batch in plan.batches.iter().filter(|batch| !batch.status.ended) {
        for dep in batch
            .members
            .iter()
            .filter_map(|id| plan.change(id)?.radius.as_ref())
            .flat_map(|r| &r.depends_on)
        {
            if plan.change(dep).is_some_and(|c| !c.status.ended)
                && !plan
                    .batches
                    .iter()
                    .any(|b| !b.status.ended && b.members.contains(dep))
            {
                levels
                    .external
                    .push(format!("{} waits on {dep}", batch.name));
            }
        }
    }
    for (batch, holds) in plan
        .batches
        .iter()
        .filter(|batch| !batch.status.ended)
        .filter_map(|batch| Some((batch, holds.get(&batch.name)?)))
    {
        let mut loose = BTreeSet::new();
        for hold in holds {
            let tickets = match hold {
                Hold::DeliverableOpen { need } => &need.tickets,
                Hold::MilestoneOpen { milestone } => &milestone.tickets,
                _ => continue,
            };
            loose.extend(tickets.iter().filter(|ticket| {
                !plan
                    .batches
                    .iter()
                    .any(|b| !b.status.ended && b.members.contains(ticket))
            }));
        }
        for ticket in loose {
            let line = format!("{} waits on {ticket}", batch.name);
            if !levels.external.contains(&line) {
                levels.external.push(line);
            }
        }
    }
    let mut ancestors: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for wave in &levels.waves {
        for batch in &wave.batches {
            let mut prior = BTreeSet::new();
            for dep in &prerequisites[batch] {
                prior.insert(dep.as_str());
                if let Some(inherited) = ancestors.get(dep.as_str()) {
                    prior.extend(inherited.iter().copied());
                }
            }
            ancestors.insert(batch, prior);
        }
    }
    let open = plan
        .batches
        .iter()
        .filter(|b| ancestors.contains_key(b.name.as_str()))
        .map(|b| &b.name)
        .collect::<Vec<_>>();

    for (i, &left) in open.iter().enumerate() {
        let first = Footprint::of(plan, left);
        for &right in open.iter().skip(i + 1) {
            if ancestors[right.as_str()].contains(left.as_str())
                || ancestors[left.as_str()].contains(right.as_str())
            {
                continue;
            }
            let second = Footprint::of(plan, right);
            let conflicts = first.shared(&second);
            let mut unknown = Vec::new();
            for ticket in first.tickets.union(&second.tickets) {
                match plan.change(ticket).and_then(|c| c.radius.as_ref()) {
                    None => unknown.push(format!("{ticket}: missing radius")),
                    Some(r) if r.files.is_empty() => {
                        unknown.push(format!("{ticket}: missing file list"))
                    }
                    Some(_) => {}
                }
            }
            if builds.hosts.is_empty() {
                unknown.push("host capacity unknown".into());
            }
            overlap.push(Overlap {
                left: left.clone(),
                right: right.clone(),
                could_overlap: conflicts.is_empty(),
                unknown,
                conflicts,
            });
        }
    }
    let mut assigned = Vec::new();
    let mut started = Vec::new();
    let mut waiting = Vec::new();
    let mut spans = Vec::new();
    let mut observed = Vec::new();
    for batch in &plan.batches {
        let mut start = None;
        for e in events {
            let Payload::PlanMoved(m) = &e.payload else {
                continue;
            };
            if m.item.as_str() != batch.name {
                continue;
            }
            if m.operation == "begin" || m.operation == "start" {
                start = e.event_time;
                started.push(batch.name.clone());
            }
            if let Some(from) = start
                && let Some(until) = e.event_time
                && (m.r#final || m.to == batch.status.state && batch.status.wait.is_some())
            {
                spans.push((batch.name.clone(), from, until));
                start = None;
            }
        }
        if holds.contains_key(&batch.name) {
            waiting.push(batch.name.clone());
        } else if batch.status.lane.is_some() && !started.contains(&batch.name) {
            assigned.push(batch.name.clone());
        }
    }
    for build in &builds.requests {
        if let (Some(start), Some(end)) = (build.started, build.ended) {
            for id in &build.batches {
                spans.push((id.clone(), start, end));
            }
        }
    }
    for (i, (a, start, end)) in spans.iter().enumerate() {
        for (b, other_start, other_end) in spans.iter().skip(i + 1) {
            let from = *start.max(other_start);
            let until = *end.min(other_end);
            if a != b && from < until {
                observed.push(Interval {
                    batches: [a.clone(), b.clone()],
                    from,
                    until,
                });
            }
        }
    }
    let mut recorded_waits = BTreeMap::<String, Vec<_>>::new();
    for (id, reasons) in holds {
        for hold in reasons {
            if let super::Hold::ManualHold { wait } = hold {
                recorded_waits
                    .entry(id.clone())
                    .or_default()
                    .push(wait.clone());
            }
        }
    }
    Schedule {
        recorded_waits,
        plan: levels,
        prerequisites,
        overlap,
        observed,
        assigned,
        started,
        waiting,
    }
}
