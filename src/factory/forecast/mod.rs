// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Forecast the open plan from a single replay and its resource observations (FR-091).

pub(crate) mod archive;
pub(crate) mod archive_store;
mod compare;
mod correct;
mod durations;
mod goals;
#[cfg(test)]
mod issue;
mod measured;
mod operations;
mod resources;
mod schedule;
mod score;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

pub use compare::{Column, Comparison, Question, compare};
pub use correct::Track;
pub use goals::{DeliveryForecast, GoalForecast, GoalKind, TargetForecast};
#[cfg(test)]
pub(super) use issue::issue;
use ix_trace_rs::implements;
pub use measured::{BuildTime, Workers};
pub use score::{
    ForecastScore, LeadTimeBand, LeadTimeSummary, MIN_SCORED, ScoreStatus, Scoreboard, score,
    scoreboard,
};
use serde::{Deserialize, Serialize};

use self::{archive::Span, correct::Outcome};
use super::{
    error::{FactoryError, FactoryErrorCode},
    event::{Event, Payload},
    fold::{Cut, FoldKind, Replay, project_at, sort_key},
    model::{
        Coverage, EnvironmentId, ForecastId, ItemId, ProgramId, Resource, Subject, Timestamp,
        handoff::{Operation, Reservation},
    },
};
use crate::{plan::handoff::Graph, program_review::LaneRef};

/// One source of capacity. Unknown coverage leaves the finish unbounded by this resource.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Availability {
    /// The resource being measured.
    pub resource: Resource,
    /// The lane, host, repository or other provider.
    pub name: String,
    /// Available at the cut, after observed consumption.
    pub coverage: Coverage,
    /// Evidence for the limit, or what is missing.
    pub source: String,
    /// Whether the capacity was measured or set; absent in older records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<Basis>,
}

/// Where an input of a forecast comes from.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// The log shows it.
    Measured,
    /// The roster, a rule or a scenario says so.
    Set,
    /// Nothing says how much there is.
    Unknown,
}

/// What delayed a stage on the binding chain.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Constraint {
    /// A predecessor, including a file conflict or landing order.
    Dependency,
    /// Coding slots.
    Lane,
    /// Units or memory.
    Host,
    /// Review slots.
    Reviewer,
    /// The repository's landing test.
    MergeSlot,
    /// An exclusive environment.
    Environment,
    /// A recorded wait.
    Hold,
}

/// A binding wait, in the replay that gave the median finish.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    /// The item that waited.
    pub item: ItemId,
    /// What it waited for.
    pub on: ItemId,
    /// The constraint.
    pub kind: Constraint,
    /// The resource or relation.
    pub name: String,
    /// When the wait ended.
    pub until_ms: i64,
}

/// A finish, or the evidence missing for one.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Finish {
    /// The bootstrap distribution.
    Range {
        /// 10th, 50th and 90th percentile.
        range: Span,
        /// Distinct comparable journeys.
        samples: usize,
        /// Constraints deciding this median.
        chain: Vec<Binding>,
    },
    /// No date may be printed for this item.
    NoEstimate {
        /// FE_NO_ESTIMATE.
        code: FactoryErrorCode,
        /// The stage or dependency lacking evidence.
        reason: String,
        /// Distinct journeys found.
        found: usize,
        /// Minimum distinct journeys.
        needed: usize,
    },
}

/// The immutable forecast history record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Issued {
    /// Wire format.
    #[serde(deserialize_with = "read_format")]
    pub format: String,
    /// The key of the event and of the history entry.
    pub id: ForecastId,
    /// Program that owns the plan.
    pub program: ProgramId,
    /// Revision read.
    pub plan_revision: u64,
    /// Last observation available for this run.
    pub cutoff: Timestamp,
    /// Schedule origin.
    pub as_of: Timestamp,
    /// Scheduling and sampling model.
    pub model_version: u32,
    /// Bootstrap seed.
    pub seed: u64,
    /// Number of schedules.
    pub runs: u32,
    /// Constraints and coverage. Missing coverage leaves the finish unbounded by that resource.
    pub resources: Vec<Availability>,
    /// The general lanes of the roster and those that the log shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workers: Option<Workers>,
    /// The run times of builds for the targets of the open batches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub build_times: Vec<BuildTime>,
    /// Serial scheduling priority.
    pub order: Vec<ItemId>,
    /// Open changes and batches.
    pub items: BTreeMap<ItemId, Finish>,
    /// The ranges of the items before the correction, when there is one (FR-103).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub uncorrected: BTreeMap<ItemId, Span>,
    /// The median time of the finished work that the durations are drawn from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pace_ms: Option<i64>,
    /// How earlier forecasts held for each lead time, and the correction that follows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub track: Vec<Track>,
    /// When the remaining work of each item with a range can begin, after its queues. A batch begins
    /// with the first of its open members.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub starts: BTreeMap<ItemId, Span>,
    /// Constraints deciding the last median finish.
    pub chain: Vec<Binding>,
    /// Operation-level placements in the same schedule.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operations: Vec<OperationForecast>,
    /// The deliverables, milestones and releases that are not there yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goals: Vec<GoalForecast>,
    /// The targets on what is not there yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<TargetForecast>,
    /// Unissued alternative capacity inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<Scenario>,
}

/// A timing-only alternative to the observed capacity input.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// Alternate slot counts for lanes present in the plan roster.
    #[serde(default)]
    pub lane_slots: BTreeMap<String, u32>,
    /// Alternate slot counts for approved compatible environment resources.
    #[serde(default)]
    pub environment_slots: BTreeMap<EnvironmentId, u32>,
}

/// Immutable operation placement within an issued or preview forecast.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationForecast {
    /// Exact operation evaluated.
    pub operation: Operation,
    /// Identifier used in scheduler binding constraints.
    pub key: ItemId,
    /// Proposed start range when placement is feasible.
    pub start: Option<Span>,
    /// Proposed finish or reason a date is unavailable.
    pub finish: Finish,
    /// Observed windows preserved independently of the proposed placement.
    pub reservations: Vec<Reservation>,
}

/// The immutable forecast available to an operation at a projection cut.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationForecastLink {
    /// Issued forecast identity.
    pub id: ForecastId,
    /// Plan revision of the forecast.
    pub revision: u64,
    /// Observation cut of the forecast.
    pub as_of: Timestamp,
    /// Issued operation placement.
    pub placement: OperationForecast,
}

const FORMAT: &str = "forecast-issued/1";
const OPERATIONS_FORMAT: &str = "forecast-issued/2";

#[derive(Clone, Copy)]
pub(crate) enum ArchiveVersion {
    Legacy,
    Operations,
}

impl ArchiveVersion {
    pub(crate) fn requested(operation_model: bool) -> Self {
        if operation_model {
            Self::Operations
        } else {
            Self::Legacy
        }
    }

    pub(crate) fn format(self) -> &'static str {
        match self {
            Self::Legacy => FORMAT,
            Self::Operations => OPERATIONS_FORMAT,
        }
    }

    pub(crate) fn issuance(
        self,
        payload: &super::event::Payload,
    ) -> Option<&super::event::ForecastIssued> {
        use super::event::Payload;
        match (self, payload) {
            (Self::Legacy, Payload::FactoryForecastIssued(issued))
            | (Self::Operations, Payload::FactoryOperationForecastIssued(issued)) => Some(issued),
            _ => None,
        }
    }
}

fn read_format<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = String::deserialize(d)?;
    if value != FORMAT && value != OPERATIONS_FORMAT {
        return Err(serde::de::Error::custom("unknown issued forecast format"));
    }
    Ok(value)
}

pub(super) const RUNS: u32 = 1000;

fn invalid(message: impl Into<String>) -> FactoryError {
    FactoryError::new(FactoryErrorCode::Payload, message)
}

#[cfg(test)]
pub(super) fn forecast(
    input: &Replay<'_>,
    lanes: &[LaneRef],
    events: &[Event],
    as_of: Timestamp,
    seed: u64,
    runs: u32,
    (order, scenario): (&[ItemId], Option<&Scenario>),
) -> Result<Issued, FactoryError> {
    forecast_for_model(
        input,
        lanes,
        events,
        as_of,
        seed,
        runs,
        ForecastModel {
            order,
            scenario,
            operations: false,
            added: None,
        },
        &[],
    )
}

#[derive(Clone, Copy)]
pub(super) struct ForecastModel<'a> {
    pub order: &'a [ItemId],
    pub scenario: Option<&'a Scenario>,
    pub operations: bool,
    /// Capacity that a comparison adds; it is never issued.
    pub added: Option<&'a compare::Added>,
}

#[implements("FR-091-AC-6", "FR-091-AC-12", "FR-091-AC-13")]
pub(super) fn forecast_for_model(
    input: &Replay<'_>,
    lanes: &[LaneRef],
    events: &[Event],
    as_of: Timestamp,
    seed: u64,
    runs: u32,
    model: ForecastModel<'_>,
    earlier: &[Issued],
) -> Result<Issued, FactoryError> {
    Base::new(input, lanes, events, as_of, earlier)
        .run(seed, runs, model)
        .map(|(record, _)| record)
}

/// The open work at a cutoff. Every forecast of it reads the same evidence.
struct Base<'a> {
    input: &'a Replay<'a>,
    lanes: &'a [LaneRef],
    as_of: Timestamp,
    observations: Vec<Event>,
    report: super::fold::ReplayReport,
    remaining: crate::plan::document::Plan,
    earlier: &'a [Issued],
    voided: BTreeSet<(ForecastId, ItemId)>,
}

impl<'a> Base<'a> {
    fn new(
        input: &'a Replay<'a>,
        lanes: &'a [LaneRef],
        events: &[Event],
        as_of: Timestamp,
        earlier: &'a [Issued],
    ) -> Self {
        // The read model and capacity evidence must see precisely the same prefix.
        // Factory annotations are outputs and cannot change the observation identity.
        let mut seen = std::collections::BTreeSet::new();
        let observations: Vec<_> = events
            .iter()
            .filter(|e| {
                e.source() != crate::factory::model::Source::Factory
                    && e.observed_time <= as_of
                    && e.event_time.is_none_or(|at| at <= as_of)
                    && seen.insert(&e.id)
            })
            .cloned()
            .collect();
        let cut = Cut {
            at: Some(as_of),
            known_at: Some(as_of),
        };
        let report = project_at(input, input.plan, events, cut);
        let mut selected: Vec<_> = observations.iter().collect();
        selected.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
        let mut remaining =
            super::view::intent::intent(input.plan, events, &selected, cut, input.plan_revision)
                .into_owned();
        remaining.handoffs.admitted.clone_from(&report.admitted);
        // An observed landing can precede plan write-back. Use the same terminal
        // evidence for open work, dependencies and reservations at this cutoff.
        let typed = !remaining_has_legacy_model(&remaining);
        for item in &report.items {
            if matches!(item.kind, FoldKind::Change | FoldKind::Batch)
                && let Some(rules) = input.rules.of(item.kind)
                && let Some(status) = remaining.status_mut(&item.id)
            {
                if rules.lifecycle.is_final(&item.state) {
                    status.ended = true;
                }
                if typed && item.stays.iter().any(|stay| stay.entered.is_some()) {
                    status.state.clone_from(&item.state);
                }
            }
        }
        let voided = events
            .iter()
            .filter_map(|event| match (&event.subject, &event.payload) {
                (Subject::Forecast(id), Payload::FactoryForecastVoided(voided)) => {
                    Some((id.clone(), voided.item.clone()))
                }
                _ => None,
            });
        Self {
            input,
            lanes,
            as_of,
            observations,
            report,
            remaining,
            earlier,
            voided: voided.collect(),
        }
    }

    /// What the error of the earlier forecasts of the same kind says.
    #[implements("FR-103-AC-4")]
    fn correction(&self, operations: bool, pace: Option<i64>) -> correct::Correction {
        let format = ArchiveVersion::requested(operations).format();
        let same: Vec<_> = self
            .earlier
            .iter()
            .filter(|forecast| {
                forecast.program.as_str() == self.input.program
                    && forecast.format == format
                    && forecast.model_version == model_version(operations)
            })
            .collect();
        correct::Correction::learn(&same, self.as_of, pace, |forecast, item| {
            if self.voided.contains(&(forecast.id.clone(), item.clone())) {
                return Outcome::Untold;
            }
            let known = self.report.items.iter().find_map(|known| {
                let kinds = matches!(known.kind, FoldKind::Change | FoldKind::Batch);
                let rules = self.input.rules.of(known.kind);
                rules
                    .filter(|_| kinds && known.id == item.as_str())
                    .map(|rules| (known, rules))
            });
            match known {
                None => Outcome::Untold,
                Some((known, rules)) if !rules.lifecycle.is_final(&known.state) => Outcome::Open,
                Some((known, rules)) if goals::cancelled(&self.report, rules, known) => {
                    Outcome::Untold
                }
                Some((known, _)) => known.entered().map_or(Outcome::Untold, Outcome::Finished),
            }
        })
    }

    fn target(&self, name: &str) -> Option<&crate::plan::delivery::Target> {
        let targets = &self.remaining.delivery.targets;
        targets.iter().find(|target| target.name == name)
    }

    fn run(
        &self,
        seed: u64,
        runs: u32,
        model: ForecastModel<'_>,
    ) -> Result<(Issued, schedule::Replays), FactoryError> {
        let ForecastModel {
            order,
            scenario,
            operations: operation_model,
            added,
        } = model;
        if runs < RUNS {
            return Err(invalid(format!("at least {RUNS} runs are required")));
        }
        let Self {
            input,
            lanes,
            as_of,
            report,
            remaining,
            ..
        } = self;
        let as_of = *as_of;
        let events = self.observations.as_slice();
        let default_scenario = Scenario::default();
        let capacity = if operation_model || added.is_some() {
            scenario.unwrap_or(&default_scenario)
        } else {
            &default_scenario
        };
        if capacity.lane_slots.iter().any(|(name, slots)| {
            *slots == 0
                || !lanes
                    .iter()
                    .any(|lane| lane.address == *name && lane.binding.is_none())
        }) || capacity.environment_slots.iter().any(|(name, slots)| {
            *slots == 0
                || !remaining
                    .handoffs
                    .environments
                    .iter()
                    .any(|environment| environment.id == *name)
        }) {
            return Err(invalid(
                "scenario names unknown capacity or a nonpositive slot count",
            ));
        }
        let history = durations::History::new(input, report, events);
        let mut resources = resources::Resources::new(remaining, lanes, events);
        let seen = measured::workers(
            remaining,
            lanes,
            events,
            &capacity.lane_slots,
            as_of.millis(),
        );
        let workers = seen.workers.clone();
        resources.observe(seen);
        resources.apply_scenario(capacity);
        if let Some(added) = added {
            resources.add(added)?;
        }
        let draws = if added.is_some() {
            schedule::Draws::ByItem
        } else {
            schedule::Draws::InTurn
        };
        let unlimited = added.is_some_and(|added| added.unlimited);
        let correction = self.correction(operation_model, history.pace());
        let change = input.rules.of(FoldKind::Change);
        let evidence = super::view::dispatch_evidence(remaining, events, input.plan_revision)
            .at(as_of.millis())
            .with_plan_rules(
                change,
                input.rules.of(FoldKind::Batch),
                input.rules.of(FoldKind::LandingGroup),
            );
        let jobs = schedule::jobs(remaining, &history, &mut resources, order, &evidence)?;
        let projection = Graph::new(
            remaining,
            &remaining.handoffs,
            change.map(|rules| &rules.lifecycle),
            as_of.millis(),
        )
        .with_admissions(input.rules.of(FoldKind::Batch), change)
        .projection();
        let (simulated, operations, order) = if !operation_model || projection.operations.is_empty()
        {
            let jobs = schedule::placement_order(remaining, jobs, &BTreeMap::new());
            let order = jobs.iter().map(|job| job.id.clone()).collect();
            let jobs = if unlimited {
                schedule::unlimited(jobs)
            } else {
                jobs
            };
            let simulated = schedule::simulate_reserved(
                &jobs,
                &[],
                as_of.millis(),
                seed,
                runs,
                draws,
                correction,
            );
            (simulated, Vec::new(), order)
        } else {
            let mut planned = operations::jobs(
                remaining,
                &projection,
                &history,
                &mut resources,
                capacity,
                &evidence,
                jobs,
            )?;
            if unlimited {
                planned.jobs = schedule::unlimited(planned.jobs);
            }
            let mut simulated = schedule::simulate_reserved(
                &planned.jobs,
                &planned.reserved,
                as_of.millis(),
                seed,
                runs,
                draws,
                correction,
            );
            let operations = operations::results(
                planned.operations,
                &projection,
                &mut simulated.items,
                std::mem::take(&mut simulated.starts),
                &mut simulated.begins,
            );
            let order = planned
                .jobs
                .iter()
                .map(|job| &job.id)
                .filter(|id| simulated.items.contains_key(*id))
                .cloned()
                .collect();
            (simulated, operations, order)
        };
        let (goals, targets) = if remaining.delivery.is_empty() {
            Default::default()
        } else {
            let seen = goals::observed(remaining, report, input.rules);
            let left = crate::plan::delivery::report(&seen, change, Some(as_of.millis()));
            goals::forecast(&left, &simulated.replays, &goals::owners(&operations))
        };
        // An operation has its times in its own row.
        let mut uncorrected = simulated.uncorrected;
        uncorrected.retain(|id, _| simulated.items.contains_key(id));
        let mut record = Issued {
            format: if !operation_model {
                FORMAT
            } else {
                OPERATIONS_FORMAT
            }
            .into(),
            id: ForecastId::new("preview")?,
            program: ProgramId::new(input.program)?,
            plan_revision: input.plan_revision,
            cutoff: events
                .iter()
                .map(|e| e.observed_time)
                .max()
                .unwrap_or(Timestamp::EPOCH),
            as_of,
            model_version: model_version(operation_model),
            seed,
            runs,
            resources: resources.report,
            workers: (workers.roster > 0).then_some(workers),
            build_times: history.builds.told(remaining),
            order,
            items: simulated.items,
            uncorrected,
            pace_ms: history.pace(),
            track: simulated.replays.correction.track.clone(),
            starts: simulated.begins,
            chain: simulated.chain,
            operations,
            goals,
            targets,
            scenario: if operation_model {
                scenario.cloned()
            } else {
                None
            },
        };
        // Include resource observations, order and model assumptions in the identity.
        use sha2::{Digest, Sha256};
        let bytes =
            serde_json::to_vec(&record).map_err(|err| FactoryError::store(err.to_string()))?;
        record.id = ForecastId::new(format!("{:x}", Sha256::digest(bytes)))?;
        Ok((record, simulated.replays))
    }
}

fn model_version(operations: bool) -> u32 {
    if operations { 4 } else { 3 }
}

fn remaining_has_legacy_model(plan: &crate::plan::document::Plan) -> bool {
    plan.handoffs
        .paths
        .iter()
        .all(|path| path.admissions.is_empty())
        && plan.handoffs.resource_needs.is_empty()
        && plan.handoffs.waves.is_empty()
}
