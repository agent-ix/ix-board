// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Append-only records of issued factory forecasts.

use std::io::Write;
use std::path::{Path, PathBuf};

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
