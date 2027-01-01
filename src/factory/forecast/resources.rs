// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Derive the stage reservations once, before the bootstrap runs.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::{Availability, Basis, Constraint, measured::Seen};
use crate::{
    factory::{
        error::FactoryError,
        event::{Event, Payload},
        model::{Coverage, Resource, Subject},
    },
    plan::document::{Batch, Plan},
    program_review::{DutyRole, LaneRef},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Demand {
    pub index: usize,
    pub amount: u64,
    pub capacity: u64,
    pub kind: Constraint,
    pub name: String,
}

/// All requirements in one choice are simultaneous. Different choices are alternatives.
pub(super) type Choices = Vec<Vec<Demand>>;

#[derive(Clone, Default)]
struct Build {
    units: u64,
    memory: Option<u64>,
}

#[derive(Default)]
pub(super) struct Resources {
    pub report: Vec<Availability>,
    lanes: BTreeMap<String, u64>,
    reviewers: BTreeMap<String, u64>,
    hosts: BTreeMap<String, (u64, Option<u64>)>,
    /// The whole size of each host, in use or not.
    sizes: BTreeMap<String, (u64, Option<u64>)>,
    targets: BTreeMap<String, Build>,
    tokens: Vec<String>,
    /// The lanes that the log shows.
    seen: BTreeSet<String>,
}

pub(super) fn targets_of(batch: &Batch) -> impl Iterator<Item = &String> {
    batch
        .verification
        .iter()
        .flat_map(|v| &v.targets)
        .chain(batch.builds.iter().flat_map(|build| &build.targets))
}

impl Resources {
    #[implements("FR-091-AC-3", "FR-091-AC-4", "FR-089-AC-5")]
    pub(super) fn new(plan: &Plan, lanes: &[LaneRef], events: &[Event]) -> Self {
        let mut result = Self::default();
        for lane in lanes {
            let slots = u64::from(lane.slots.unwrap_or(1));
            match &lane.binding {
                Some(binding) if binding.role == DutyRole::Reviewer => {
                    *result.reviewers.entry(binding.domain.clone()).or_default() += slots;
                }
                None => {
                    result.lanes.insert(lane.address.clone(), slots);
                }
                Some(_) => {}
            }
        }
        let mut samples = BTreeMap::new();
        for event in events {
            match (&event.payload, &event.subject) {
                (Payload::BuildCapacitySampled(sample), Subject::Host(host)) => {
                    let at = event.event_time.unwrap_or(event.observed_time);
                    let last = samples.entry(host.as_str()).or_insert(at);
                    if at >= *last {
                        *last = at;
                        result.sizes.insert(
                            host.to_string(),
                            (u64::from(sample.units_total), sample.memory_total),
                        );
                        result.hosts.insert(
                            host.to_string(),
                            (
                                u64::from(sample.units_total.saturating_sub(sample.units_used)),
                                sample
                                    .memory_total
                                    .zip(sample.memory_used)
                                    .map(|(total, used)| total.saturating_sub(used)),
                            ),
                        );
                    }
                }
                (Payload::BuildQueued(request), Subject::Build(build)) => {
                    // The build wire names subjects and request ids. Resolve targets from
                    // that request in the plan, never from a command string.
                    let targets = plan
                        .batches
                        .iter()
                        .flat_map(|b| &b.builds)
                        .filter(|b| b.request.as_deref() == Some(build.request_id.as_str()))
                        .flat_map(|b| &b.targets);
                    for target in targets {
                        let demand = result.targets.entry(target.clone()).or_default();
                        demand.units = demand.units.max(u64::from(request.units));
                        demand.memory = demand.memory.max(request.memory_bytes);
                    }
                }
                (Payload::TokenUsageRecorded(usage), _) => {
                    let name = format!("{}/{}", usage.role, usage.model);
                    if !result.tokens.contains(&name) {
                        result.tokens.push(name);
                    }
                }
                _ => {}
            }
        }
        // usage_recorded has no limit or reset. A token count is not a budget.
        if result.tokens.is_empty() {
            result.tokens.push("token budget".into());
        }
        for name in result.tokens.clone() {
            result.demand(
                Resource::TokenBudget,
                &name,
                None,
                "no observed budget with reset",
                1,
            );
        }
        result
    }

    fn demand(
        &mut self,
        resource: Resource,
        name: &str,
        capacity: Option<u64>,
        source: &str,
        amount: u64,
    ) -> Vec<Demand> {
        let basis = match (capacity, resource) {
            (None, _) => Basis::Unknown,
            (_, Resource::HostUnits | Resource::HostMemory) => Basis::Measured,
            (_, Resource::Lane) if self.seen.contains(name) => Basis::Measured,
            _ => Basis::Set,
        };
        self.demand_on(basis, resource, name, capacity, source, amount)
    }

    fn demand_on(
        &mut self,
        basis: Basis,
        resource: Resource,
        name: &str,
        capacity: Option<u64>,
        source: &str,
        amount: u64,
    ) -> Vec<Demand> {
        let entry = Availability {
            resource,
            name: name.into(),
            coverage: capacity.map_or(Coverage::Unknown, Coverage::Known),
            source: source.into(),
            basis: Some(basis),
        };
        let index = self
            .report
            .iter()
            .position(|r| *r == entry)
            .unwrap_or_else(|| {
                self.report.push(entry);
                self.report.len() - 1
            });
        let kind = match resource {
            Resource::Lane => Constraint::Lane,
            Resource::HostUnits | Resource::HostMemory => Constraint::Host,
            Resource::Reviewer => Constraint::Reviewer,
            Resource::MergeSlot => Constraint::MergeSlot,
            Resource::TokenBudget => Constraint::Hold,
            Resource::Environment => Constraint::Environment,
        };
        capacity
            .map(|capacity| Demand {
                index,
                amount,
                capacity,
                kind,
                name: name.into(),
            })
            .into_iter()
            .collect()
    }

    pub(super) fn environment(
        &mut self,
        basis: Basis,
        name: &str,
        capacity: Option<u64>,
    ) -> Vec<Demand> {
        self.demand_on(
            basis,
            Resource::Environment,
            name,
            capacity,
            "environment booking calendar",
            1,
        )
    }

    pub(super) fn admission_lane(&mut self, lane: Option<&str>) -> Choices {
        let compatible: Vec<_> = self
            .lanes
            .iter()
            .filter(|(name, _)| lane.is_none_or(|assigned| *name == assigned))
            .map(|(name, slots)| (name.clone(), *slots))
            .collect();
        if compatible.is_empty() {
            self.demand(
                Resource::Lane,
                lane.unwrap_or("unassigned"),
                None,
                "compatible lane roster",
                1,
            );
        }
        compatible
            .into_iter()
            .map(|(name, slots)| self.demand(Resource::Lane, &name, Some(slots), "lane roster", 1))
            .collect()
    }

    pub(super) fn apply_scenario(&mut self, scenario: &super::Scenario) {
        for (lane, slots) in &scenario.lane_slots {
            if let Some(current) = self.lanes.get_mut(lane) {
                *current = u64::from(*slots);
                self.seen.remove(lane);
            }
        }
    }

    /// Take the lanes that the log shows as measured, and leave out those that are gone.
    pub(super) fn observe(&mut self, seen: Seen) {
        for lane in &seen.workers.left_out {
            self.lanes.remove(lane);
        }
        self.seen = seen.lanes;
    }

    /// Capacity that nobody has yet. An added worker takes any work that no lane has; an added build
    /// machine is like the largest one seen; an added reviewer serves every repository that has one.
    #[implements("FR-101-AC-2")]
    pub(super) fn add(&mut self, added: &super::compare::Added) -> Result<(), FactoryError> {
        let nothing = |what: &str| super::invalid(format!("no {what} is known to add to"));
        if added.workers > 0 && self.lanes.is_empty() {
            return Err(nothing("worker"));
        }
        for number in 1..=added.workers {
            self.lanes.insert(format!("added worker {number}"), 1);
        }
        if added.build_machines > 0 {
            let largest = self.sizes.values().max().copied();
            let largest = largest.ok_or_else(|| nothing("build machine"))?;
            for number in 1..=added.build_machines {
                self.hosts
                    .insert(format!("added build machine {number}"), largest);
            }
        }
        if added.reviewers > 0 && self.reviewers.is_empty() {
            return Err(nothing("reviewer"));
        }
        for slots in self.reviewers.values_mut() {
            *slots += u64::from(added.reviewers);
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn machine(&self, name: &str) -> Option<(u64, Option<u64>)> {
        self.hosts.get(name).copied()
    }

    fn build(&mut self, batch: Option<&Batch>) -> Choices {
        let targets: Vec<_> = batch.into_iter().flat_map(targets_of).collect();
        let history: Vec<_> = targets
            .iter()
            .filter_map(|target| self.targets.get(*target))
            .collect();
        let observed = !history.is_empty() && history.len() == targets.len();
        let units = history.iter().map(|d| d.units).max().unwrap_or_default();
        let memory = observed
            .then(|| {
                history
                    .iter()
                    .try_fold(0, |max, demand| demand.memory.map(|bytes| max.max(bytes)))
            })
            .flatten();
        let mut hosts = self.hosts.clone();
        if hosts.is_empty() {
            hosts.insert("unobserved host".into(), (0, None));
        }
        let mut choices = Vec::new();
        for (host, (free, bytes)) in hosts {
            let known = observed && self.hosts.contains_key(&host);
            let mut demands = self.demand(
                Resource::HostUnits,
                &host,
                known.then_some(free),
                "capacity sample and target history",
                units,
            );
            demands.extend(self.demand(
                Resource::HostMemory,
                &host,
                bytes.filter(|_| memory.is_some_and(|memory| memory > 0)),
                "capacity sample and target history",
                memory.unwrap_or_default(),
            ));
            choices.push(demands);
        }
        choices
    }

    #[implements("FR-091-AC-3", "FR-091-AC-4", "FR-091-AC-5")]
    pub(super) fn stage(
        &mut self,
        state: &str,
        batch: Option<&Batch>,
        lane: Option<&str>,
        repo: &str,
    ) -> Choices {
        let checks = is_check(state);
        let state = state.to_ascii_lowercase();
        let landing = is_landing(&state);
        if checks
            || state.contains("build") && batch.is_some_and(|b| targets_of(b).next().is_some())
        {
            let mut choices = self.build(batch);
            if landing {
                let slot = self.demand(
                    Resource::MergeSlot,
                    repo,
                    Some(1),
                    "one landing test per repository",
                    1,
                );
                for demands in &mut choices {
                    demands.extend_from_slice(&slot);
                }
            } else if !checks {
                // A worker builds in the course of the work.
                let workers = self.worker(lane);
                choices = workers
                    .iter()
                    .flat_map(|worker| {
                        choices
                            .iter()
                            .map(move |machine| [&worker[..], machine].concat())
                    })
                    .collect();
            }
            return choices;
        }
        if state.contains("review") {
            return vec![self.demand(
                Resource::Reviewer,
                repo,
                self.reviewers.get(repo).copied(),
                "reviewer roster",
                1,
            )];
        }
        if [
            "cod",
            "implement",
            "develop",
            "fix",
            "work",
            "build",
            "progress",
        ]
        .iter()
        .any(|word| state.contains(word))
        {
            return self.worker(lane);
        }
        vec![Vec::new()]
    }

    fn worker(&mut self, lane: Option<&str>) -> Choices {
        if let Some(name) = lane {
            let mut known = self.lanes.keys();
            let known = known.find(|known| known.eq_ignore_ascii_case(name));
            let name = &known.cloned().unwrap_or_else(|| name.to_owned());
            return vec![self.demand(
                Resource::Lane,
                name,
                self.lanes.get(name).copied(),
                "lane roster",
                1,
            )];
        }
        if self.lanes.is_empty() {
            return vec![self.demand(Resource::Lane, "unassigned", None, "no coding roster", 1)];
        }
        self.lanes
            .clone()
            .into_iter()
            .map(|(name, capacity)| {
                self.demand(Resource::Lane, &name, Some(capacity), "lane roster", 1)
            })
            .collect()
    }
}

fn is_landing(state: &str) -> bool {
    ["landing", "mergetest", "merge_test"]
        .iter()
        .any(|word| state.contains(word))
}

/// A state in which a machine works and no worker.
pub(super) fn is_check(state: &str) -> bool {
    let state = state.to_ascii_lowercase();
    is_landing(&state) || state.contains("test")
}
