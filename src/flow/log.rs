// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The observation log: one JSON line per subject per run, so what was observed over time can be
//! read back later.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use ix_trace_rs::implements;
use serde::Serialize;

use super::evaluate::Assessment;
use super::pack::{FactValue, Pack, time_text};
use super::{FlowCode, FlowError};

/// How a rule did not hold, spelled as a recorded case spells an expected result.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoggedResult {
    /// The rule is broken.
    Violation,
    /// It could not be told.
    Refusal,
}

/// One rule that did not hold.
#[derive(Clone, Debug, Serialize)]
pub struct LoggedFinding {
    /// The rule's clause.
    pub rule: String,
    /// What the rule says.
    pub title: String,
    /// How it did not hold.
    pub result: LoggedResult,
    /// The missing fact FSL named, for a refusal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing: Option<String>,
}

/// One line of the log.
#[derive(Clone, Debug, Serialize)]
pub struct Observation {
    /// `flow-observation/1`.
    pub format: &'static str,
    /// RFC 3339 time of the reading.
    pub at: String,
    /// The lifecycle the pack names.
    pub lifecycle: String,
    /// The subject's id.
    pub item: String,
    /// The state the pack names from the facts, or null when it names none.
    pub state: Option<String>,
    /// The observed facts, as a recorded case holds them.
    pub facts: BTreeMap<String, FactValue>,
    /// The rules that did not hold, broken ones first.
    pub findings: Vec<LoggedFinding>,
}

/// The lines of one assessment read at `at` (Unix seconds), in subject order.
#[must_use]
#[implements("FR-071-AC-11")]
pub fn observations(pack: &Pack, assessment: &Assessment, at: i64) -> Vec<Observation> {
    let title = |clause: &str| {
        pack.rules
            .iter()
            .find(|rule| rule.clause == clause)
            .map(|rule| rule.title.clone())
            .unwrap_or_default()
    };
    assessment
        .subjects
        .iter()
        .map(|subject| {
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
                format: "flow-observation/1",
                at: time_text(at),
                lifecycle: pack.lifecycle.clone(),
                item: subject.subject.clone(),
                state: subject.state.clone(),
                facts: subject
                    .facts
                    .iter()
                    .map(|(name, fact)| (name.clone(), fact.value))
                    .collect(),
                findings: broken.chain(untold).collect(),
            }
        })
        .collect()
}

/// Appends each observation to the file at `path` as one line in one write, creating the file
/// when it is missing.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be opened or written.
#[implements("FR-071-AC-11")]
pub fn append(path: &Path, observations: &[Observation]) -> Result<(), FlowError> {
    let failed = |reason: String| {
        FlowError::new(
            FlowCode::Log,
            format!("observation log {}: {reason}", path.display()),
        )
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| failed(error.to_string()))?;
    for observation in observations {
        let mut line =
            serde_json::to_vec(observation).map_err(|error| failed(error.to_string()))?;
        line.push(b'\n');
        // In append mode one write lands whole at the end, also beside another run's lines.
        file.write_all(&line)
            .map_err(|error| failed(error.to_string()))?;
    }
    Ok(())
}
