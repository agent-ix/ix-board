// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The finish ranges `plan project` issued, kept as they were issued, and how they fared.
//!
//! Each projected finish (the plan's, and each batch's) is saved with the plan revision, the
//! observation cutoff and the assumptions it was made under. When the same subject later has a
//! recorded finish, the saved range is scored against it unchanged: it is never recomputed.
//! The file is JSON lines, append-only: a forecast line, and later a score line for it.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::estimate::median;
use super::model::{Inputs, Instant, Projection, Span};

/// One line of the file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Entry {
    /// A complete factory forecast. The relay holds the identity and membership only.
    Issued {
        /// The immutable record used for scoring.
        forecast: Box<crate::factory::forecast::Issued>,
    },
    /// A range as issued.
    Forecast {
        /// Names the forecast: program, subject, revision and cutoff.
        id: String,
        /// The program.
        program: String,
        /// `plan` or `batch:<name>`.
        subject: String,
        /// The plan's revision when it was issued.
        plan_revision: u64,
        /// When it was issued, Unix milliseconds.
        issued_ms: i64,
        /// The newest observation it could see, Unix milliseconds; absent without any.
        observation_cutoff_ms: Option<i64>,
        /// The finish range.
        range: Span,
        /// What it was made under.
        assumptions: Inputs,
    },
    /// A forecast measured against the finish that followed.
    Score {
        /// The forecast.
        id: String,
        /// When the subject finished, Unix milliseconds.
        actual_ms: i64,
        /// Median minus actual, in seconds: positive is too late.
        error_seconds: i64,
        /// Whether the actual finish fell inside the range.
        within_range: bool,
        /// The stays the forecast was read from.
        samples: usize,
    },
}

/// Why the history could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum ForecastError {
    /// The file could not be read or written.
    #[error("{path}: {source}")]
    Io {
        /// The file.
        path: PathBuf,
        /// What failed.
        source: std::io::Error,
    },
    /// A line is not an entry.
    #[error("{path}:{line}: {message}")]
    Line {
        /// The file.
        path: PathBuf,
        /// The line, from 1.
        line: usize,
        /// What is wrong.
        message: String,
    },
    /// No state directory.
    #[error(
        "cannot resolve the forecast history: set IX_BOARD_FORECAST_PATH, XDG_STATE_HOME or HOME"
    )]
    NoStateDir,
}

/// Where the history lives: `IX_BOARD_FORECAST_PATH`, else next to the fleet ledger.
///
/// # Errors
///
/// No state directory can be resolved.
pub fn default_path() -> Result<PathBuf, ForecastError> {
    if let Some(path) = std::env::var_os("IX_BOARD_FORECAST_PATH") {
        return Ok(PathBuf::from(path));
    }
    crate::fleet::ledger::default_path()
        .map(|path| path.with_file_name("forecasts.jsonl"))
        .map_err(|_| ForecastError::NoStateDir)
}

/// Every entry of the file; a missing file is an empty history.
///
/// # Errors
///
/// The file cannot be read or has a line that is not an entry.
pub fn read(path: &Path) -> Result<Vec<Entry>, ForecastError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(ForecastError::Io {
                path: path.to_owned(),
                source,
            });
        }
    };
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line).map_err(|error| ForecastError::Line {
                path: path.to_owned(),
                line: index + 1,
                message: error.to_string(),
            })
        })
        .collect()
}

pub(crate) fn append(path: &Path, entries: &[Entry]) -> Result<(), ForecastError> {
    if entries.is_empty() {
        return Ok(());
    }
    let io = |source| ForecastError::Io {
        path: path.to_owned(),
        source,
    };
    if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    let mut out = String::new();
    for entry in entries {
        out.push_str(
            &serde_json::to_string(entry).map_err(|error| ForecastError::Line {
                path: path.to_owned(),
                line: 0,
                message: error.to_string(),
            })?,
        );
        out.push('\n');
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(io)?;
    file.write_all(out.as_bytes()).map_err(io)
}

fn forecast_id(program: &str, subject: &str, revision: u64, cutoff: Option<i64>) -> String {
    let cutoff = cutoff.map_or_else(|| "none".to_owned(), |ms| ms.to_string());
    format!("{program}|{subject}|r{revision}|{cutoff}")
}

/// The finishes of `projection` that are still ranges: the plan's and each batch's.
fn subjects(projection: &Projection) -> Vec<(String, &Instant)> {
    std::iter::once(("plan".to_owned(), &projection.finish))
        .chain(
            projection
                .batches
                .iter()
                .map(|batch| (format!("batch:{}", batch.name), &batch.finish)),
        )
        .collect()
}

/// What recording and scoring did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Update {
    /// Forecasts saved now.
    pub saved: usize,
    /// Forecasts scored now.
    pub scored: usize,
}

/// Scores the saved forecasts whose subject has finished, then saves the ranges `projection`
/// issues that are not saved yet. A forecast with the same program, subject, revision and
/// cutoff as a saved one is the same forecast and is not saved twice; a forecast is scored
/// once.
///
/// # Errors
///
/// The history cannot be read or written.
pub fn update(path: &Path, projection: &Projection) -> Result<Update, ForecastError> {
    let history = read(path)?;
    let mut known = BTreeSet::new();
    let mut scored = BTreeSet::new();
    let mut open = Vec::new();
    for entry in &history {
        match entry {
            Entry::Issued { .. } => continue,
            Entry::Forecast { id, .. } => {
                known.insert(id.clone());
                open.push(entry);
            }
            Entry::Score { id, .. } => {
                scored.insert(id.clone());
            }
        }
    }
    let now = subjects(projection);
    let mut added = Vec::new();
    let mut result = Update::default();
    for entry in open {
        let Entry::Forecast {
            id,
            program,
            subject,
            range,
            assumptions,
            ..
        } = entry
        else {
            continue;
        };
        if scored.contains(id) || *program != projection.program {
            continue;
        }
        let Some(Instant::Estimate { span, actual: true }) = now
            .iter()
            .find(|(name, _)| name == subject)
            .map(|(_, instant)| instant)
        else {
            continue;
        };
        let actual_ms = span.median_ms;
        added.push(Entry::Score {
            id: id.clone(),
            actual_ms,
            error_seconds: (range.median_ms - actual_ms) / 1000,
            within_range: (range.low_ms..=range.high_ms).contains(&actual_ms),
            samples: assumptions.log_stays + assumptions.history_stays,
        });
        result.scored += 1;
    }
    let cutoff = projection.inputs.observation_cutoff_ms;
    for (subject, instant) in now {
        let Instant::Estimate {
            span,
            actual: false,
        } = instant
        else {
            continue;
        };
        let id = forecast_id(&projection.program, &subject, projection.revision, cutoff);
        if !known.insert(id.clone()) {
            continue;
        }
        added.push(Entry::Forecast {
            id,
            program: projection.program.clone(),
            subject,
            plan_revision: projection.revision,
            issued_ms: projection.as_of_ms,
            observation_cutoff_ms: cutoff,
            range: *span,
            assumptions: projection.inputs.clone(),
        });
        result.saved += 1;
    }
    append(path, &added)?;
    Ok(result)
}

/// How the scored forecasts did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Summary {
    /// Forecasts scored.
    pub scored: usize,
    /// Forecasts saved and not finished yet.
    pub open: usize,
    /// Median absolute error in seconds.
    pub median_abs_error_seconds: Option<i64>,
    /// Scored forecasts whose range held the actual finish.
    pub within_range: usize,
}

/// Summarises `program`'s history.
#[must_use]
pub fn summarize(history: &[Entry], program: &str) -> Summary {
    let mut forecasts = BTreeSet::new();
    for entry in history {
        if let Entry::Forecast { id, program: p, .. } = entry
            && p == program
        {
            forecasts.insert(id.as_str());
        }
    }
    let scores = history
        .iter()
        .filter_map(|entry| match entry {
            Entry::Score {
                id,
                error_seconds,
                within_range,
                ..
            } if forecasts.contains(id.as_str()) => Some((*error_seconds, *within_range)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let absolute = scores.iter().map(|(e, _)| e.abs()).collect::<Vec<_>>();
    Summary {
        scored: scores.len(),
        open: forecasts.len().saturating_sub(scores.len()),
        median_abs_error_seconds: median(&absolute),
        within_range: scores.iter().filter(|(_, within)| *within).count(),
    }
}
