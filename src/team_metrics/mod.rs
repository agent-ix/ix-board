// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Bounded operational-team evidence and cached Prometheus export.
mod collect;
mod config;
mod github;
mod github_http;
pub(crate) mod history;
mod journal;
mod pr_stats;
mod quota_frontier;
mod render;
pub(crate) mod reviews;
mod timeline;
pub(crate) use github::guarded_graphql;
pub(crate) use relay_work_wire as wire;

pub use collect::Collector;
pub use config::{Config, ScopeConfig, ScopeFile, ScopeSelectors, Selectors};
pub use history::{History, read_history};
pub use journal::Journal;
pub use render::render;
use thiserror::Error as ThisError;
pub use timeline::{ScopeState, State};
pub use wire::{Assignment, Binding, Change, Event, EventPage};

/// Typed exporter boundary failures; callers never branch on diagnostic prose.
#[derive(Debug, ThisError)]
pub enum Error {
    /// A scope's program cannot be resolved, or the file carries a key the registry replaced.
    #[error("team metrics program: {0}")]
    Program(String),
    /// Invalid or unsupported configuration/evidence.
    #[error("invalid team metrics input: {0}")]
    Invalid(&'static str),
    /// A filesystem or socket operation failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A typed payload failed to decode.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// The bounded evidence store failed.
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    /// The journal file has another schema version; it is refused unchanged.
    #[error(
        "journal {path} has schema version {found}; this exporter reads version {expected} only: delete the file to reset it"
    )]
    JournalVersion {
        /// Journal file.
        path: std::path::PathBuf,
        /// Version found in the file.
        found: i64,
        /// Version this exporter reads.
        expected: i64,
    },
    /// The render would serve more series than the configured or derived budget.
    #[error(
        "team exporter would serve {count} series, above its budget of {budget}: raise `max_series` in the exporter configuration"
    )]
    SeriesBudget {
        /// Series the render produced.
        count: usize,
        /// The budget: `max_series`, or the larger of 1,000 and 250 per scope.
        budget: usize,
    },
    /// A source command failed, timed out or exceeded its output bound.
    #[error("team metrics source failed: {0}")]
    Source(String),
}

/// Wall clock in checked Unix milliseconds.
pub fn now_ms() -> Result<i64, Error> {
    let elapsed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| Error::Invalid("clock predates Unix epoch"))?;
    i64::try_from(elapsed.as_millis()).map_err(|_| Error::Invalid("clock overflow"))
}

#[cfg(test)]
mod tests;
