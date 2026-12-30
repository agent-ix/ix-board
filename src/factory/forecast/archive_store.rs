// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Append-only records of issued factory forecasts.

use std::{
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// One immutable issued forecast.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Entry {
    /// The immutable record used for scoring.
    Issued {
        /// The forecast record.
        forecast: Box<crate::factory::forecast::Issued>,
    },
    /// A forecast written before factory forecasts replaced `plan project`.
    Forecast {
        /// The stable forecast identity.
        id: String,
        /// The program.
        program: String,
        /// `plan` or `batch:<name>`.
        subject: String,
        /// The plan revision.
        plan_revision: u64,
        /// When it was issued, in Unix milliseconds.
        issued_ms: i64,
        /// The newest observation it could see, when present.
        observation_cutoff_ms: Option<i64>,
        /// The range.
        range: super::archive::Span,
        /// The inputs used for this estimate.
        assumptions: LegacyInputs,
    },
    /// A score written before factory forecasts replaced `plan project`.
    Score {
        /// The forecast identity.
        id: String,
        /// When the subject finished, in Unix milliseconds.
        actual_ms: i64,
        /// Median minus actual, in seconds.
        error_seconds: i64,
        /// Whether the actual finish fell inside the range.
        within_range: bool,
        /// The number of stays used.
        samples: usize,
    },
}

/// The inputs retained by a legacy forecast line.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyInputs {
    /// Finished stays read from observation logs.
    pub log_stays: usize,
    /// Finished stays read from plan history.
    pub history_stays: usize,
    /// The newest observation, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_cutoff_ms: Option<i64>,
    /// Pull requests matched to tickets.
    pub pull_requests: usize,
    /// How many tickets may work at once.
    pub lanes: u32,
    /// Where the lane count came from.
    pub lanes_source: String,
    /// Sources not read or not modelled.
    pub notes: Vec<String>,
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

pub(in crate::factory) fn operation_path() -> Result<PathBuf, ForecastError> {
    default_path().map(|path| path.with_extension("operations.jsonl"))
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

/// The issued forecasts of the file.
pub(in crate::factory) fn issued(path: &Path) -> Result<Vec<super::Issued>, ForecastError> {
    let entries = read(path)?.into_iter();
    Ok(entries
        .filter_map(|entry| match entry {
            Entry::Issued { forecast } => Some(*forecast),
            Entry::Forecast { .. } | Entry::Score { .. } => None,
        })
        .collect())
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use tempfile::NamedTempFile;

    use super::*;
    use crate::factory::{
        forecast::{Availability, Finish, Issued},
        model::{Coverage, ForecastId, ItemId, ProgramId, Resource, Timestamp},
    };

    fn issued() -> Issued {
        let item = ItemId::new("ticket-a").unwrap();
        Issued {
            format: "forecast-issued/1".into(),
            id: ForecastId::new("forecast-a").unwrap(),
            program: ProgramId::new("P").unwrap(),
            plan_revision: 4,
            cutoff: Timestamp::from_millis(10_000).unwrap(),
            as_of: Timestamp::from_millis(11_000).unwrap(),
            model_version: 1,
            seed: 17,
            runs: 1000,
            resources: vec![Availability {
                resource: Resource::Lane,
                name: "code".into(),
                coverage: Coverage::Known(1),
                source: "test".into(),
                basis: None,
            }],
            order: vec![item.clone()],
            items: BTreeMap::from([(
                item,
                Finish::Range {
                    range: crate::factory::forecast::archive::Span {
                        low_ms: 20_000,
                        median_ms: 30_000,
                        high_ms: 40_000,
                    },
                    samples: 3,
                    chain: vec![],
                },
            )]),
            chain: vec![],
            operations: vec![],
            uncorrected: Default::default(),
            pace_ms: None,
            track: Vec::new(),
            starts: Default::default(),
            workers: None,
            build_times: Vec::new(),
            goals: vec![],
            targets: vec![],
            scenario: None,
        }
    }

    #[test]
    fn reads_legacy_and_factory_forecasts_in_one_archive() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"kind":"forecast","id":"old-plan","program":"P","subject":"plan","plan_revision":2,"issued_ms":5,"observation_cutoff_ms":null,"range":{{"median_ms":10,"low_ms":8,"high_ms":12}},"assumptions":{{"log_stays":1,"history_stays":2,"observation_cutoff_ms":null,"pull_requests":3,"lanes":4,"lanes_source":"roster","notes":[]}}}}"#).unwrap();
        writeln!(file, r#"{{"kind":"score","id":"old-plan","actual_ms":15,"error_seconds":-1,"within_range":true,"samples":3}}"#).unwrap();
        writeln!(
            file,
            "{}",
            serde_json::to_string(&Entry::Issued {
                forecast: Box::new(issued()),
            })
            .unwrap()
        )
        .unwrap();

        let entries = read(file.path()).unwrap();
        assert_eq!(entries.len(), 3);
        assert!(matches!(entries[0], Entry::Forecast { .. }));
        assert!(matches!(entries[1], Entry::Score { .. }));
        assert!(matches!(entries[2], Entry::Issued { .. }));
    }

    #[test]
    fn still_rejects_an_unknown_archive_entry() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, r#"{{"kind":"unknown"}}"#).unwrap();
        assert!(matches!(read(file.path()), Err(ForecastError::Line { .. })));
    }
}
