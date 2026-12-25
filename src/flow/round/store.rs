// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The store of rounds: a JSON-lines file, one round a line, appended and never rewritten.

use std::io::Write;
use std::path::Path;

use ix_trace_rs::implements;

use super::Round;
use crate::flow::{FlowCode, FlowError};

fn failed(path: &Path, reason: impl std::fmt::Display) -> FlowError {
    FlowError::new(
        FlowCode::Log,
        format!("round store {}: {reason}", path.display()),
    )
}

/// The rounds of the store, oldest first; a missing file is an empty store.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be read, a line is not a round, or a line is a
/// round of another program.
#[implements("FR-087-AC-4")]
pub fn read(path: &Path, program: &str) -> Result<Vec<Round>, FlowError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(failed(path, error)),
    };
    let rounds: Vec<Round> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line)
                .map_err(|error| failed(path, format!("line {}: {error}", index + 1)))
        })
        .collect::<Result<_, _>>()?;
    if let Some(last) = rounds.iter().rev().find(|round| round.program != program) {
        return Err(failed(
            path,
            format!(
                "it holds round {} of program {}, not {program}",
                last.number, last.program
            ),
        ));
    }
    Ok(rounds)
}

/// Appends `round` as one line.
///
/// # Errors
///
/// [`FlowCode::Log`] when the round carries a proposal with no evidence, or the file cannot be
/// written.
#[implements("FR-087-AC-3", "FR-087-AC-4")]
pub fn append(path: &Path, round: &Round) -> Result<(), FlowError> {
    round.validate()?;
    let mut line = serde_json::to_vec(round).map_err(|error| failed(path, error))?;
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
