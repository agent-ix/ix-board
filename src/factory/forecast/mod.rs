// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Forecast the open plan from a single replay and its resource observations (FR-091).

pub(crate) mod archive;
pub(crate) mod archive_store;
mod durations;
mod issue;
mod resources;
mod schedule;
mod score;
#[cfg(test)]
mod tests;

pub use score::{
    ForecastScore, LeadTimeBand, LeadTimeSummary, MIN_SCORED, ScoreStatus, Scoreboard, score,
    scoreboard,
};

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use self::archive::Span;
use super::error::{FactoryError, FactoryErrorCode};
use super::event::Event;
use super::fold::{Cut, FoldKind, Replay, project};
use super::model::{Coverage, ForecastId, ItemId, ProgramId, Resource, Timestamp};
use crate::program_review::LaneRef;

pub(super) use issue::issue;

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
}

/// What delayed a stage on the binding chain.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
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
    /// Serial scheduling priority.
    pub order: Vec<ItemId>,
    /// Open changes and batches.
    pub items: BTreeMap<ItemId, Finish>,
    /// Constraints deciding the last median finish.
    pub chain: Vec<Binding>,
}

const FORMAT: &str = "forecast-issued/1";

fn read_format<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let value = String::deserialize(d)?;
    if value != FORMAT {
        return Err(serde::de::Error::custom("expected forecast-issued/1"));
    }
    Ok(value)
}

pub(super) const RUNS: u32 = 1000;

fn invalid(message: impl Into<String>) -> FactoryError {
    FactoryError::new(FactoryErrorCode::Payload, message)
}

#[implements("FR-091-AC-6", "FR-091-AC-12", "FR-091-AC-13")]
pub(super) fn forecast(
    input: &Replay<'_>,
    lanes: &[LaneRef],
    events: &[Event],
    as_of: Timestamp,
    seed: u64,
    runs: u32,
    order: &[ItemId],
) -> Result<Issued, FactoryError> {
    if runs < RUNS {
        return Err(invalid(format!("at least {RUNS} runs are required")));
    }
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
    let events = observations.as_slice();
    let report = project(
        input,
        events,
        Cut {
            at: Some(as_of),
            known_at: Some(as_of),
        },
    );
    let history = durations::History::new(input, &report, events);
    // An observed landing can precede plan write-back. Use the same terminal
    // evidence for open work, dependencies and reservations at this cutoff.
    let mut remaining = input.plan.clone();
    for item in &report.items {
        if matches!(item.kind, FoldKind::Change | FoldKind::Batch)
            && input
                .rules
                .of(item.kind)
                .is_some_and(|rules| rules.lifecycle.is_final(&item.state))
            && let Some(status) = remaining.status_mut(&item.id)
        {
            status.ended = true;
        }
    }
    let mut resources = resources::Resources::new(&remaining, lanes, events);
    let jobs = schedule::jobs(&remaining, &history, &mut resources, order)?;
    let (items, chain) = schedule::simulate(&jobs, as_of.millis(), seed, runs);
    let mut record = Issued {
        format: FORMAT.into(),
        id: ForecastId::new("preview")?,
        program: ProgramId::new(input.program)?,
        plan_revision: input.plan_revision,
        cutoff: events
            .iter()
            .map(|e| e.observed_time)
            .max()
            .unwrap_or(Timestamp::EPOCH),
        as_of,
        model_version: 1,
        seed,
        runs,
        resources: resources.report,
        order: jobs.iter().map(|job| job.id.clone()).collect(),
        items,
        chain,
    };
    // Include resource observations, order and model assumptions in the identity.
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(&record).map_err(|err| FactoryError::store(err.to_string()))?;
    record.id = ForecastId::new(format!("{:x}", Sha256::digest(bytes)))?;
    Ok(record)
}
