// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The store of readings: a JSON-lines file, one reading a line, appended and never rewritten.

use std::io::Write;
use std::path::Path;

use ix_trace_rs::implements;

use super::{FORMAT, Reading};
use crate::flow::{FlowCode, FlowError};

fn failed(path: &Path, reason: impl std::fmt::Display) -> FlowError {
    FlowError::new(
        FlowCode::Log,
        format!("metrics store {}: {reason}", path.display()),
    )
}

/// The readings of the store, oldest first; a missing file is an empty store.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be read, or a line is not a reading of `program`.
#[implements("FR-095-AC-7")]
pub fn read(path: &Path, program: &str) -> Result<Vec<Reading>, FlowError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(failed(path, error)),
    };
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            let at = |reason: String| failed(path, format!("line {}: {reason}", index + 1));
            let reading: Reading =
                serde_json::from_str(line).map_err(|error| at(error.to_string()))?;
            if reading.format != FORMAT {
                return Err(at(format!("format {} is not {FORMAT}", reading.format)));
            }
            if reading.program != program {
                return Err(at(format!(
                    "it is a reading of program {}, not {program}",
                    reading.program
                )));
            }
            if reading.at_seconds().is_none() {
                return Err(at(format!("{:?} is not an RFC 3339 time", reading.at)));
            }
            Ok(reading)
        })
        .collect()
}

/// Appends `reading` as one line.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be written.
#[implements("FR-095-AC-7")]
pub fn append(path: &Path, reading: &Reading) -> Result<(), FlowError> {
    let mut line = serde_json::to_vec(reading).map_err(|error| failed(path, error))?;
    line.push(b'\n');
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent).map_err(|error| failed(parent, error))?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| failed(path, error))?;
    file.write_all(&line).map_err(|error| failed(path, error))
}
