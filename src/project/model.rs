// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The projection a program's plan gets, as `plan project --json` prints it. One type is the
//! output of the command and the input of the timeline that draws it. Instants are Unix
//! milliseconds, durations are seconds.

use serde::{Deserialize, Serialize};

/// The format of [`Projection`].
pub const FORMAT: &str = "plan-projection/1";

/// An instant with its range: the median projection, and the early and late ones.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Span {
    /// Projected from the median of each stage.
    pub median_ms: i64,
    /// Projected from the quicker quarter of each stage.
    pub low_ms: i64,
    /// Projected from the slower quarter of each stage.
    pub high_ms: i64,
}

/// A start or a finish: a [`Span`], or the reason there is none.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Instant {
    /// It already happened or is projected.
    Estimate {
        /// When.
        #[serde(flatten)]
        span: Span,
        /// Whether it is recorded (`true`) or projected (`false`).
        actual: bool,
    },
    /// History is too thin or a wait cannot be projected.
    NoEstimate {
        /// Why.
        reason: String,
    },
}

impl Instant {
    /// A recorded instant.
    #[must_use]
    pub fn actual(ms: i64) -> Self {
        Self::Estimate {
            span: Span {
                median_ms: ms,
                low_ms: ms,
                high_ms: ms,
            },
            actual: true,
        }
    }

    /// The reason, when there is no estimate.
    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::NoEstimate { reason } => Some(reason),
            Self::Estimate { .. } => None,
        }
    }

    /// The span, when there is an estimate.
    #[must_use]
    pub fn span(&self) -> Option<Span> {
        match self {
            Self::Estimate { span, .. } => Some(*span),
            Self::NoEstimate { .. } => None,
        }
    }
}

/// How long a stage takes a ticket, revisits added, from the tickets that left it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct StageEstimate {
    /// The state of the change's lifecycle.
    pub stage: String,
    /// Tickets it is read from.
    pub samples: usize,
    /// The median stay in seconds; absent when there are too few samples.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_seconds: Option<i64>,
    /// The first quartile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low_seconds: Option<i64>,
    /// The third quartile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high_seconds: Option<i64>,
    /// Why there is no estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_estimate: Option<String>,
}

/// A thing a ticket or a batch waits for.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct WaitsFor {
    /// The recorded gate, when this is a typed plan hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_kind: Option<crate::plan::document::WaitKind>,
    /// `dependency`, `merge_order`, `lane` or `hold`.
    pub kind: String,
    /// The ticket, batch or person; absent for a lane.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// What it is.
    pub reason: String,
}

/// A pull request of a ticket.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct PullRequest {
    /// `owner/name`.
    pub repository: String,
    /// Its number.
    pub number: u64,
    /// `open`, `draft` or `merged`.
    pub state: String,
    /// When it was opened, Unix milliseconds.
    pub opened_ms: i64,
    /// When it merged, Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merged_ms: Option<i64>,
}

/// One ticket's part of the projection.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct TicketProjection {
    /// The ticket.
    pub ticket: String,
    /// `owner/name`.
    pub repository: String,
    /// Its state in the plan.
    pub stage: String,
    /// When it entered the stage, Unix milliseconds.
    pub since_ms: i64,
    /// The lane that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    /// Whether it is done: no move leaves its state.
    pub ended: bool,
    /// Its place in the order it merges: 1 is first, within its landing group, else its batch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_order: Option<usize>,
    /// Its pull requests, as far as GitHub could be read.
    pub pull_requests: Vec<PullRequest>,
    /// What it waits for.
    pub waits_for: Vec<WaitsFor>,
    /// The stages it still goes through, in order, with each one's estimate.
    pub remaining: Vec<StageEstimate>,
    /// When work on it began or will.
    pub start: Instant,
    /// When it is done or will be.
    pub finish: Instant,
    /// Whether the critical path runs through it.
    pub critical: bool,
}

/// A batch and its parts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct BatchProjection {
    /// Its name.
    pub name: String,
    /// `owner/name`.
    pub repository: String,
    /// The landing group it is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing_group: Option<String>,
    /// Its place among the batches of its landing group: 1 is first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_order: Option<usize>,
    /// Its state in the plan.
    pub stage: String,
    /// When it entered the stage, Unix milliseconds.
    pub since_ms: i64,
    /// What the batch itself waits for: its hold and the batches it lands after.
    pub waits_for: Vec<WaitsFor>,
    /// Its tickets in merge order.
    pub tickets: Vec<TicketProjection>,
    /// When its first ticket starts.
    pub start: Instant,
    /// When its last ticket is done.
    pub finish: Instant,
}

/// One step of the critical path.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct PathStep {
    /// The ticket.
    pub ticket: String,
    /// What made it wait for the step before it: `dependency`, `merge_order` or `lane`; absent
    /// for the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_by: Option<String>,
    /// When it is done at the median.
    pub finish_ms: i64,
}

/// The longest chain of waits that decides when the plan is done.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct CriticalPath {
    /// The tickets in order; empty when there is none.
    pub steps: Vec<PathStep>,
    /// Why there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_estimate: Option<String>,
}

/// How well the same method predicted tickets that are done.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Backtest {
    /// Tickets predicted from the others' stays.
    pub samples: usize,
    /// The median of the absolute errors, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_abs_error_seconds: Option<i64>,
    /// The median of predicted minus actual, in seconds: positive is too slow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_signed_error_seconds: Option<i64>,
    /// How many actual times fell inside the predicted range.
    pub within_range: usize,
    /// Why there is no backtest.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_estimate: Option<String>,
}

/// What the estimates were read from.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Inputs {
    /// Finished stays read from the observation logs.
    pub log_stays: usize,
    /// Finished stays read from the plan's own history.
    pub history_stays: usize,
    /// The newest observation the estimates could see, Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_cutoff_ms: Option<i64>,
    /// Pull requests matched to tickets.
    pub pull_requests: usize,
    /// How many tickets may work at once.
    pub lanes: u32,
    /// Where that number came from: `flag` or `roster`.
    pub lanes_source: String,
    /// Sources that were not read, and what is not modelled.
    pub notes: Vec<String>,
}

/// The projection of a program's plan.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
pub struct Projection {
    /// [`FORMAT`].
    pub format: String,
    /// The program.
    pub program: String,
    /// The plan's revision.
    pub revision: u64,
    /// When it was projected, Unix milliseconds.
    pub as_of_ms: i64,
    /// What it was read from.
    pub inputs: Inputs,
    /// The stages with their estimates.
    pub stages: Vec<StageEstimate>,
    /// The batches in landing order: those in a landing group first, then the others in plan
    /// order.
    pub batches: Vec<BatchProjection>,
    /// Tickets in no batch.
    pub unbatched: Vec<TicketProjection>,
    /// When the plan is done.
    pub finish: Instant,
    /// What decides it.
    pub critical_path: CriticalPath,
    /// How well it predicted.
    pub backtest: Backtest,
}
