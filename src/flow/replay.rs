// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow replay`: the pack's rules on its recorded cases, against the results they expect.

use std::path::PathBuf;

use ix_trace_rs::implements;
use serde::Serialize;

use super::FlowError;
use super::fsl::{Evaluation, Evaluator, Job, Verdict, witness_text};
use super::pack::{Pack, load_cases};

/// The result of one rule on one case.
#[derive(Clone, Debug, Serialize)]
pub struct ReplayResult {
    /// The case.
    pub case: String,
    /// What the case records.
    pub title: String,
    /// The rule's clause.
    pub rule: String,
    /// What the case expects.
    pub expected: Verdict,
    /// Whether FSL answered that.
    pub matched: bool,
    /// What FSL answered.
    #[serde(flatten)]
    pub actual: Evaluation,
}

/// The result of a replay.
#[derive(Clone, Debug, Serialize)]
pub struct ReplayReport {
    /// `flow-replay/1`.
    pub format: &'static str,
    /// The pack directory.
    pub pack: PathBuf,
    /// The `fsl` binary used.
    pub evaluator: Evaluator,
    /// Cases replayed.
    pub cases: usize,
    /// Results as expected.
    pub matched: usize,
    /// Results that differ.
    pub mismatched: usize,
    /// Every result, by case and then clause.
    pub results: Vec<ReplayResult>,
}

/// Runs every case of `pack`.
///
/// # Errors
///
/// A malformed case, or a rule run that gave no answer.
#[implements("FR-071-AC-4")]
pub fn replay(pack: &Pack, evaluator: &Evaluator) -> Result<ReplayReport, FlowError> {
    let (cases, results) = run_cases(pack, |jobs| evaluator.run_all(pack, jobs))?;
    let matched = results.iter().filter(|result| result.matched).count();
    Ok(ReplayReport {
        format: "flow-replay/1",
        pack: pack.dir.clone(),
        evaluator: evaluator.clone(),
        cases,
        matched,
        mismatched: results.len() - matched,
        results,
    })
}

/// Run the same recorded jobs for flow replay and the factory write-back gate.
#[implements("FR-071-AC-4", "FR-088-AC-12")]
pub(crate) fn run_cases(
    pack: &Pack,
    run: impl FnOnce(&[Job<'_>]) -> Result<Vec<Evaluation>, FlowError>,
) -> Result<(usize, Vec<ReplayResult>), FlowError> {
    let cases = load_cases(pack)?;
    let mut expected = Vec::new();
    let mut jobs = Vec::new();
    for case in &cases {
        for rule in &pack.rules {
            if let Some(verdict) = case.expect.get(&rule.clause) {
                expected.push((case, *verdict));
                jobs.push(Job {
                    rule,
                    facts: &case.facts,
                });
            }
        }
    }
    let answers = run(&jobs)?;
    if answers.len() != jobs.len() {
        return Err(FlowError::new(
            super::FlowCode::Run,
            "incomplete replay answers",
        ));
    }
    let results = expected
        .into_iter()
        .zip(&jobs)
        .zip(answers)
        .map(|(((case, expected), job), actual)| ReplayResult {
            case: case.name.clone(),
            title: case.title.clone(),
            rule: job.rule.clause.clone(),
            expected,
            matched: actual.verdict == expected,
            actual,
        })
        .collect::<Vec<_>>();
    Ok((cases.len(), results))
}

impl ReplayReport {
    /// The report as text.
    #[must_use]
    pub fn render_text(&self) -> String {
        let mut lines = Vec::new();
        let mut case = None;
        for result in &self.results {
            if case != Some(&result.case) {
                lines.push(format!("{}: {}", result.case, result.title));
                case = Some(&result.case);
            }
            let detail = match (&result.actual.cause, result.actual.witness.as_slice()) {
                (Some(cause), _) => cause
                    .member
                    .as_ref()
                    .or(cause.kind.as_ref())
                    .map(|member| format!(" ({member})"))
                    .unwrap_or_default(),
                (None, []) => String::new(),
                (None, witness) => format!(" ({})", witness_text(witness)),
            };
            lines.push(format!(
                "  {} {}: expected {}, got {}{detail}",
                if result.matched {
                    "ok      "
                } else {
                    "MISMATCH"
                },
                result.rule,
                result.expected.as_str(),
                result.actual.verdict.as_str(),
            ));
        }
        lines.push(format!(
            "{} cases, {} results: {} matched, {} mismatched",
            self.cases,
            self.results.len(),
            self.matched,
            self.mismatched
        ));
        lines.join("\n")
    }
}
