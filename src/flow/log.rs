// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The observation log: one JSON line per subject per run, so what was observed over time can be
//! read back later.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::evaluate::{Assessment, Subject, unknown_state};
use super::pack::{FactValue, Pack, time_seconds, time_text};
use super::{FlowCode, FlowError};

/// How a rule did not hold, spelled as a recorded case spells an expected result.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoggedResult {
    /// The rule is broken.
    Violation,
    /// It could not be told.
    Refusal,
}

/// One rule that did not hold.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LoggedFinding {
    /// The rule's clause.
    pub rule: String,
    /// What the rule says.
    pub title: String,
    /// How it did not hold.
    pub result: LoggedResult,
    /// The missing fact FSL named, for a refusal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// One line of the log.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// `flow-observation/1`.
    pub format: String,
    /// RFC 3339 time of the reading.
    pub at: String,
    /// The lifecycle the pack names.
    pub lifecycle: String,
    /// The subject's id.
    pub item: String,
    /// The state the pack names from the facts, or null when it names none.
    pub state: Option<String>,
    /// Why there is no state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_reason: Option<String>,
    /// The observed facts, as a recorded case holds them.
    pub facts: BTreeMap<String, FactValue>,
    /// The rules that did not hold, broken ones first.
    pub findings: Vec<LoggedFinding>,
}

const FORMAT: &str = "flow-observation/1";

/// The lines of one assessment read at `at` (Unix seconds), in subject order.
#[must_use]
#[implements("FR-071-AC-11")]
pub fn observations(pack: &Pack, assessment: &Assessment, at: i64) -> Vec<Observation> {
    assessment
        .subjects
        .iter()
        .map(|subject| observation(pack, assessment, subject, at))
        .collect()
}

/// The line of `subject`, one of the subjects of `assessment`, read at `at` (Unix seconds).
#[implements("FR-071-AC-11", "FR-071-AC-12")]
pub(super) fn observation(
    pack: &Pack,
    assessment: &Assessment,
    subject: &Subject,
    at: i64,
) -> Observation {
    let title = |clause: &str| {
        pack.rules
            .iter()
            .find(|rule| rule.clause == clause)
            .map(|rule| rule.title.clone())
            .unwrap_or_default()
    };
    let broken = assessment
        .findings
        .iter()
        .filter(|finding| finding.subject == subject.subject)
        .map(|finding| LoggedFinding {
            rule: finding.rule.clone(),
            title: finding.title.clone(),
            result: LoggedResult::Violation,
            missing: None,
        });
    let untold = assessment
        .cannot_tell
        .iter()
        .filter(|untold| untold.subject == subject.subject)
        .map(|untold| LoggedFinding {
            rule: untold.rule.clone(),
            title: title(&untold.rule),
            result: LoggedResult::Refusal,
            missing: untold
                .cause
                .as_ref()
                .and_then(|cause| cause.member.clone())
                .or_else(|| untold.missing.first().map(|missing| missing.fact.clone())),
        });
    Observation {
        format: FORMAT.to_owned(),
        at: time_text(at),
        lifecycle: pack.lifecycle.clone(),
        item: subject.subject.clone(),
        state: subject.state.clone(),
        state_reason: unknown_state(pack, subject),
        facts: subject
            .facts
            .iter()
            .map(|(name, fact)| (name.clone(), fact.value))
            .collect(),
        findings: broken.chain(untold).collect(),
    }
}

fn failed(path: &Path, reason: impl std::fmt::Display) -> FlowError {
    FlowError::new(
        FlowCode::Log,
        format!("observation log {}: {reason}", path.display()),
    )
}

/// Refuses a path that already holds something.
///
/// # Errors
///
/// [`FlowCode::Log`] when the path exists.
#[implements("FR-078-AC-7")]
pub(super) fn absent(path: &Path) -> Result<(), FlowError> {
    if path.symlink_metadata().is_ok() {
        return Err(failed(path, "it exists, and history starts a new log"));
    }
    Ok(())
}

/// Writes a new log with one line per observation.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file exists or cannot be written.
#[implements("FR-078-AC-6", "FR-078-AC-7")]
pub(super) fn create(path: &Path, observations: &[Observation]) -> Result<(), FlowError> {
    let mut lines = Vec::new();
    for observation in observations {
        serde_json::to_writer(&mut lines, observation).map_err(|error| failed(path, error))?;
        lines.push(b'\n');
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(&lines))
        .map_err(|error| failed(path, error))
}

/// Every reading of `lifecycle` in the log at `path`, oldest first and in line order for equal
/// times. Unlike [`last_readings`] a missing file is an error.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be read or a line is not an observation. A last line
/// without a line end is left out.
#[implements("FR-077-AC-1")]
pub(super) fn readings(path: &Path, lifecycle: &str) -> Result<Vec<(i64, Observation)>, FlowError> {
    let file = std::fs::File::open(path).map_err(|error| failed(path, error))?;
    let mut lines = BufReader::new(file);
    let mut line = Vec::new();
    let mut all = Vec::new();
    for number in 1_usize.. {
        line.clear();
        lines
            .read_until(b'\n', &mut line)
            .map_err(|error| failed(path, error))?;
        if line.last() != Some(&b'\n') {
            break;
        }
        let malformed = |reason: String| failed(path, format!("line {number}: {reason}"));
        let observation: Observation =
            serde_json::from_slice(&line).map_err(|error| malformed(error.to_string()))?;
        if observation.format != FORMAT {
            return Err(malformed(format!(
                "format {} is not {FORMAT}",
                observation.format
            )));
        }
        let at = time_seconds(&observation.at)
            .ok_or_else(|| malformed(format!("{} is not a time", observation.at)))?;
        if observation.lifecycle == lifecycle {
            all.push((at, observation));
        }
    }
    all.sort_by_key(|(at, _)| *at);
    Ok(all)
}

/// The last reading of each item of `lifecycle` in the log at `path`, by item: the one with the
/// latest time, and of two with the same time the later line. A missing file has none.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be read or a line is not an observation. A last line
/// without a line end is still being written by another run and is left out.
#[implements("FR-074-AC-6")]
pub(super) fn last_readings(
    path: &Path,
    lifecycle: &str,
) -> Result<BTreeMap<String, Reading>, FlowError> {
    let mut last = BTreeMap::<String, Reading>::new();
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(last),
        Err(error) => return Err(failed(path, error)),
    };
    let mut lines = BufReader::new(file);
    let mut line = Vec::new();
    for number in 1_usize.. {
        line.clear();
        lines
            .read_until(b'\n', &mut line)
            .map_err(|error| failed(path, error))?;
        if line.last() != Some(&b'\n') {
            break;
        }
        let malformed = |reason: String| failed(path, format!("line {number}: {reason}"));
        let observation: Observation =
            serde_json::from_slice(&line).map_err(|error| malformed(error.to_string()))?;
        if observation.format != FORMAT {
            return Err(malformed(format!(
                "format {} is not {FORMAT}",
                observation.format
            )));
        }
        let at = time_seconds(&observation.at)
            .ok_or_else(|| malformed(format!("{} is not a time", observation.at)))?;
        if observation.lifecycle == lifecycle
            && last
                .get(&observation.item)
                .is_none_or(|earlier| at >= earlier.at)
        {
            last.insert(observation.item.clone(), Reading { at, observation });
        }
    }
    Ok(last)
}

/// One line of a log with its time.
#[derive(Clone, Debug)]
pub(super) struct Reading {
    /// Unix seconds of the reading.
    pub at: i64,
    /// The line.
    pub observation: Observation,
}

/// Appends each observation to the file at `path` as one line in one write, creating the file
/// when it is missing.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be opened or written.
#[implements("FR-071-AC-11")]
pub fn append(path: &Path, observations: &[Observation]) -> Result<(), FlowError> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| failed(path, error))?;
    for observation in observations {
        let mut line = serde_json::to_vec(observation).map_err(|error| failed(path, error))?;
        line.push(b'\n');
        // In append mode one write lands whole at the end, also beside another run's lines.
        file.write_all(&line).map_err(|error| failed(path, error))?;
    }
    Ok(())
}
