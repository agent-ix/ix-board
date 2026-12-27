// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The report of `flow check`: a pack's assessment of a program's changes.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::Unavailable;
use super::evaluate::{Assessment, MissingFact};
use super::fsl::{Evaluator, witness_text};
use super::log::Observation;
use super::pack::Pack;

/// The pack a report was made with.
#[derive(Clone, Debug, Serialize)]
pub struct PackUsed {
    /// Its directory.
    pub path: PathBuf,
    /// The record that declares the lifecycle.
    pub lifecycle: String,
    /// The exported lifecycle, when the pack names one.
    pub lifecycle_file: Option<PathBuf>,
    /// The record that declares the limits.
    pub process: String,
}

impl From<&Pack> for PackUsed {
    fn from(pack: &Pack) -> Self {
        Self {
            path: pack.dir.clone(),
            lifecycle: pack.lifecycle.clone(),
            lifecycle_file: pack.lifecycle_file.clone(),
            process: pack.process.clone(),
        }
    }
}

/// The result of a check.
#[derive(Clone, Debug, Serialize)]
pub struct CheckReport {
    /// `flow-check/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// The time of the check.
    pub observed_at: String,
    /// How far back merged changes were read, in seconds.
    pub merged_within_seconds: u64,
    /// The repositories of the program.
    pub repositories: Vec<String>,
    /// The pack used.
    pub pack: PackUsed,
    /// The `fsl` binary used.
    pub evaluator: Evaluator,
    /// What the pack says about each change.
    #[serde(flatten)]
    pub assessment: Assessment,
    /// Sources that were not read.
    pub unavailable: Vec<Unavailable>,
}

/// The readings carried alongside a live assessment, with activity source completeness.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ViewerReadings {
    pub(crate) observations: Vec<Observation>,
    pub(crate) repo_activity_available: bool,
}

#[derive(Serialize)]
pub(crate) struct WithViewerReadings<'a> {
    #[serde(flatten)]
    pub(crate) report: &'a CheckReport,
    pub(crate) viewer_readings: ViewerReadings,
}

impl CheckReport {
    /// Whether every rule holds on every subject and every source was read.
    #[must_use]
    pub fn clean(&self) -> bool {
        self.assessment.findings.is_empty()
            && self.assessment.cannot_tell.is_empty()
            && self.unavailable.is_empty()
    }

    /// The report as text.
    #[must_use]
    #[implements("FR-071-AC-8", "FR-071-AC-14")]
    pub fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "{} at {}: {} changes in {} repositories, {} findings, {} could not be told",
            self.program,
            self.observed_at,
            self.assessment.subjects.len(),
            self.repositories.len(),
            self.assessment.findings.len(),
            self.assessment.cannot_tell.len()
        )];
        for source in &self.unavailable {
            lines.push(format!("NOT READ {}: {}", source.source, source.reason));
        }
        lines.extend(assessment_lines(&self.assessment));
        lines.join("\n")
    }
}

/// The rule counts, findings and untold rules of an assessment, as text lines.
pub(super) fn assessment_lines(assessment: &Assessment) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push("\nRules (holds / broken / cannot tell):".to_owned());
    for rule in &assessment.rules {
        lines.push(format!(
            "  {:>4} {:>4} {:>4}  {}",
            rule.holds, rule.broken, rule.cannot_tell, rule.title
        ));
    }
    lines.push("\nFindings:".to_owned());
    for finding in &assessment.findings {
        lines.push(format!(
            "  {} [{}] {}",
            finding.subject,
            finding.tickets.join(", "),
            finding.title
        ));
        if !finding.witness.is_empty() {
            lines.push(format!("    witness: {}", witness_text(&finding.witness)));
        }
        let facts = finding
            .facts
            .iter()
            .map(|(name, fact)| format!("{name}={}", fact.value))
            .collect::<Vec<_>>();
        lines.push(format!("    facts: {}", facts.join(" ")));
        for (name, fact) in &finding.facts {
            if let Some(detail) = &fact.detail {
                lines.push(format!("    {name}: {detail}"));
            }
        }
    }
    if assessment.findings.is_empty() {
        lines.push("  (none)".to_owned());
    }
    let mut grouped = BTreeMap::<(&str, &MissingFact), usize>::new();
    let mut unexplained = BTreeMap::<(&str, &str), usize>::new();
    for untold in &assessment.cannot_tell {
        for missing in &untold.missing {
            *grouped.entry((&untold.rule, missing)).or_default() += 1;
        }
        if untold.missing.is_empty() {
            let code = untold
                .cause
                .as_ref()
                .map_or("no cause", |cause| &cause.code);
            *unexplained.entry((&untold.rule, code)).or_default() += 1;
        }
    }
    lines.push("\nCould not tell (changes, rule, missing fact):".to_owned());
    for ((rule, missing), count) in &grouped {
        lines.push(format!(
            "  {count:>4}  {rule}: {}: {}",
            missing.fact, missing.reason
        ));
    }
    for ((rule, code), count) in &unexplained {
        lines.push(format!("  {count:>4}  {rule}: FSL answered {code}"));
    }
    if assessment.cannot_tell.is_empty() {
        lines.push("  (none)".to_owned());
    }
    lines
}
