// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `metrics.json` of a change pack: the general metrics of a program, the window a reading covers
//! and how a limit moves.

use std::collections::BTreeSet;
use std::path::Path;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::flow::pack::Pack;
use crate::flow::{FlowCode, FlowError};
use crate::plan::lifecycle::Lifecycle;

const FORMAT: &str = "flow-general-metrics/1";
const FILE: &str = "metrics.json";

/// Which way a figure gets better.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Better {
    /// A higher figure.
    Higher,
    /// A lower figure.
    Lower,
}

impl Better {
    /// Whether `a` is better than `b`.
    #[must_use]
    pub fn is_better(self, a: f64, b: f64) -> bool {
        match self {
            Self::Higher => a > b,
            Self::Lower => a < b,
        }
    }

    /// Whether `value` is worse than `limit` by more than `margin`.
    #[must_use]
    pub fn beyond(self, value: f64, limit: f64, margin: f64) -> bool {
        match self {
            Self::Higher => value < limit - margin,
            Self::Lower => value > limit + margin,
        }
    }
}

/// What a metric reads.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadingKind {
    /// Tickets that landed.
    LandedTickets,
    /// Median seconds from a pull request opening to its merge.
    MergeTime,
    /// Median seconds a landed ticket waited.
    WaitingTime,
    /// Median seconds of a batch.
    BatchTime,
    /// Median build requests of a landed ticket.
    Builds,
    /// Median tokens of a landed ticket.
    Tokens,
    /// Median review disposition rounds of a landed ticket.
    ReviewRounds,
    /// Median distance of a landed ticket's changed files from its planned files.
    FilesOffPlan,
    /// Median distance of a landed ticket's time from its estimate.
    TimeOffPlan,
    /// The share of merged pull requests of planned tickets with no review record.
    UnreviewedMerges,
    /// Median seconds a landed batch waited in the landing queue.
    QueueTime,
    /// Ejects from the landing queue for each batch that landed from it.
    EjectedLandings,
    /// The share of landing group tests that tested what an earlier one had.
    RepeatedLandingTests,
    /// The share of merged pull requests of planned tickets that a later defect names.
    EscapedDefects,
}

impl ReadingKind {
    /// Which way the reading gets better.
    #[must_use]
    pub fn better(self) -> Better {
        match self {
            Self::LandedTickets => Better::Higher,
            _ => Better::Lower,
        }
    }

    /// Whether it reads the landing queue, and so which state a landed batch is in.
    #[must_use]
    pub fn of_queue(self) -> bool {
        matches!(
            self,
            Self::QueueTime | Self::EjectedLandings | Self::RepeatedLandingTests
        )
    }
}

/// One general metric.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    /// The record that defines it.
    pub id: String,
    /// Its title.
    pub title: String,
    /// What it reads.
    pub reading: ReadingKind,
    /// How far beyond the limit a figure may be, as a fraction of the limit.
    pub tolerance: f64,
    /// The least a figure may be beyond the limit, in the unit of the reading: a limit near zero
    /// leaves no room as a fraction.
    #[serde(default)]
    pub slack: f64,
    /// Whether its limit moves; a metric that is not ratcheted keeps its baseline as the limit.
    #[serde(default = "yes")]
    pub ratchet: bool,
}

impl Metric {
    /// How far beyond `limit` a figure may be.
    #[must_use]
    pub fn margin(&self, limit: f64) -> f64 {
        (limit * self.tolerance).max(self.slack)
    }
}

fn yes() -> bool {
    true
}

/// The declared metrics.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    format: String,
    /// The final state of a ticket whose change landed.
    pub landed_state: String,
    /// The state of a batch that landed; the readings of the landing queue need it.
    #[serde(default)]
    pub landed_batch_state: Option<String>,
    /// The seconds a reading covers.
    pub window_seconds: i64,
    /// The seconds a better level is held before the limit moves to it.
    pub hold_seconds: i64,
    /// The fewest items a median rests on.
    pub minimum: u64,
    /// The metrics, in the order they are shown.
    pub metrics: Vec<Metric>,
}

impl Declaration {
    /// The metrics of the change pack in `dir`.
    ///
    /// # Errors
    ///
    /// [`FlowCode::Pack`] when the pack is invalid, or its `metrics.json` is missing, malformed or
    /// holds a value outside its range.
    #[implements("FR-095-AC-1")]
    pub fn load(dir: &Path) -> Result<Self, FlowError> {
        let path = dir.join(FILE);
        let invalid = |reason: String| {
            FlowError::new(FlowCode::Pack, format!("{}: {reason}", path.display()))
        };
        let pack = Pack::load(dir)?;
        let lifecycle = Lifecycle::load(&pack)
            .map_err(|error| FlowError::new(FlowCode::Pack, error.to_string()))?;
        let text = std::fs::read_to_string(&path).map_err(|error| invalid(error.to_string()))?;
        let declared: Self =
            serde_json::from_str(&text).map_err(|error| invalid(error.to_string()))?;
        match declared.problem(&lifecycle) {
            Some(problem) => Err(invalid(problem)),
            None => Ok(declared),
        }
    }

    /// Whether a metric reads `kind`.
    #[must_use]
    pub fn reads(&self, kind: ReadingKind) -> bool {
        self.metrics.iter().any(|metric| metric.reading == kind)
    }

    fn problem(&self, lifecycle: &Lifecycle) -> Option<String> {
        if self.format != FORMAT {
            return Some(format!("format {} is not {FORMAT}", self.format));
        }
        if !lifecycle.states.contains(&self.landed_state) || !lifecycle.is_final(&self.landed_state)
        {
            return Some(format!(
                "landed_state {} is not a final state of {}",
                self.landed_state, lifecycle.id
            ));
        }
        if self.window_seconds <= 0 {
            return Some("window_seconds is not above zero".to_owned());
        }
        if self.hold_seconds < self.window_seconds || self.hold_seconds % self.window_seconds != 0 {
            return Some("hold_seconds is not a whole number of windows".to_owned());
        }
        if self.minimum == 0 {
            return Some("minimum is not above zero".to_owned());
        }
        let no_batch_state = match &self.landed_batch_state {
            Some(state) if state.trim().is_empty() => {
                return Some("landed_batch_state is blank".to_owned());
            }
            state => state.is_none(),
        };
        if self.metrics.is_empty() {
            return Some("it declares no metric".to_owned());
        }
        let mut readings = BTreeSet::new();
        self.metrics.iter().find_map(|metric| {
            if metric.id.trim().is_empty() || metric.title.trim().is_empty() {
                Some("a metric needs an id and a title".to_owned())
            } else if !readings.insert(metric.reading) {
                Some(format!("metric {} repeats a reading", metric.id))
            } else if no_batch_state && metric.reading.of_queue() {
                Some(format!("metric {} needs a landed_batch_state", metric.id))
            } else if [metric.tolerance, metric.slack]
                .iter()
                .any(|value| !value.is_finite() || *value < 0.0)
            {
                Some(format!(
                    "metric {} has a tolerance or slack below zero",
                    metric.id
                ))
            } else {
                None
            }
        })
    }
}
