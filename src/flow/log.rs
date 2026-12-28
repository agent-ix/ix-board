// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The observation log: one JSON line per subject per run, so what was observed over time can be
//! read back later.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::evaluate::{Assessment, Subject, unknown_state};
use super::pack::{FactValue, Pack, time_seconds, time_text};
use super::path_evidence::PathEvidence;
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

#[derive(Serialize)]
pub(super) struct TraceAudit {
    pub(super) file: PathEvidence,
    pub(super) provenance: Option<super::extract::TraceProvenance>,
    pub(super) verified: bool,
}

#[derive(Serialize)]
pub(super) struct SnapshotAudit<'a> {
    pub(super) program: &'a str,
    revision: u64,
    source: &'static str,
    destination_verified: bool,
    pub(super) input_verified: bool,
    pub(super) traces: Vec<TraceAudit>,
}

impl<'a> SnapshotAudit<'a> {
    pub(super) fn new(
        program: &'a crate::program_registry::ProgramDefinition,
        source: &'static str,
    ) -> Self {
        Self {
            program: program.name(),
            revision: program.revision(),
            source,
            destination_verified: true,
            input_verified: false,
            traces: Vec::new(),
        }
    }

    #[implements("FR-073-AC-5")]
    pub(super) fn record_failure(&self, error: &FlowError) {
        let record = snapshot_failure_judgement(self, error, crate::work_scope::now_ms());
        if let Err(reason) = self.append(vec![record]) {
            eprintln!("snapshot judgement could not be recorded: {reason}");
        }
    }

    fn append(&self, records: Vec<Value>) -> Result<(), &'static str> {
        crate::halt::append_snapshot(
            &crate::halt::Context {
                program: self.program,
                lane: "",
                session: "",
                child: None,
            },
            records,
        )
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum SnapshotAnswer {
    Holds,
    Violation,
    CannotDecide,
}

#[derive(Serialize)]
struct SnapshotDecisionFacts {
    rule_broken: bool,
    rule_unknown: bool,
}

const SNAPSHOT_DECIDER: fn(&SnapshotDecisionFacts) -> SnapshotAnswer = |facts| {
    if facts.rule_unknown {
        SnapshotAnswer::CannotDecide
    } else if facts.rule_broken {
        SnapshotAnswer::Violation
    } else {
        SnapshotAnswer::Holds
    }
};

#[cfg(test)]
#[test]
#[ix_trace_rs::trace("FR-073-AC-5")]
fn snapshot_and_halt_journals_keep_missing_evidence_distinct() {
    for (broken, unknown, expected) in [
        (false, false, "holds"),
        (true, false, "violation"),
        (false, true, "cannot_decide"),
        (true, true, "cannot_decide"),
    ] {
        let answer = SNAPSHOT_DECIDER(&SnapshotDecisionFacts {
            rule_broken: broken,
            rule_unknown: unknown,
        });
        assert_eq!(json!(answer), expected);
    }
}

#[test]
#[ix_trace_rs::trace("FR-073-AC-5")]
fn a_verified_snapshot_preflight_error_is_saved_as_cannot_decide() {
    let error = FlowError::new(FlowCode::Source, "trace input could not be read");
    let program = crate::program_registry::ProgramDefinition::new(
        1,
        crate::program_review::ProgramScope::new("AIDLC"),
    );
    let audit = SnapshotAudit::new(&program, "traces");
    let record = snapshot_failure_judgement(&audit, &error, 1_767_225_600_000);
    assert_eq!(record["input_provenance"]["program"], "AIDLC");
    assert_eq!(record["input_provenance"]["source"], "traces");
    assert_eq!(record["input_provenance"]["destination_verified"], true);
    assert_eq!(record["input_provenance"]["input_verified"], false);
    assert_eq!(record["answer"], "cannot_decide");
    assert_eq!(record["facts"]["source_error"]["code"], "source");
    assert_eq!(
        record["facts"]["source_error"]["message"],
        "trace input could not be read"
    );
    assert_eq!(record["as_of"], "2026-01-01T00:00:00Z");
}

/// Records each rule answer as an observation. Only a later native/provider receipt can supply
/// the eventual effect of a response to that finding.
#[implements("FR-073-AC-5")]
pub(super) fn audit_snapshot(
    audit: &SnapshotAudit<'_>,
    pack: &Pack,
    evaluator: &super::fsl::Evaluator,
    assessment: &Assessment,
    unavailable: &[super::Unavailable],
    observed_at: &str,
    elapsed: std::time::Duration,
) -> Result<(), FlowError> {
    let records = snapshot_judgements(
        audit,
        pack,
        evaluator,
        assessment,
        unavailable,
        observed_at,
        elapsed,
    );
    audit
        .append(records)
        .map_err(|reason| FlowError::new(FlowCode::Log, reason))
}

pub(super) fn snapshot_judgements(
    audit: &SnapshotAudit<'_>,
    pack: &Pack,
    evaluator: &super::fsl::Evaluator,
    assessment: &Assessment,
    unavailable: &[super::Unavailable],
    observed_at: &str,
    elapsed: std::time::Duration,
) -> Vec<Value> {
    let findings = assessment
        .findings
        .iter()
        .map(|finding| {
            (
                (finding.subject.as_str(), finding.rule.as_str()),
                &finding.witness,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let unknowns = assessment
        .cannot_tell
        .iter()
        .map(|untold| ((untold.subject.as_str(), untold.rule.as_str()), untold))
        .collect::<BTreeMap<_, _>>();
    let record =
        |subject: Option<&str>, rule: Option<&str>, answer: SnapshotAnswer, facts: Value| {
            json!({
                "decision_point":"snapshot_divergence","subject":subject,"rule":rule,
                "input_provenance":audit,
                "pack":{"domain":pack.domain,"lifecycle":pack.lifecycle},
                "facts":facts,"answer":answer,
            "decider":{"id":"fsl_snapshot","tier":"deterministic","version":evaluator.version},
                "as_of":observed_at,"run_elapsed_ms":elapsed.as_millis(),
                "outcome":"observation_only","later_outcome":null
            })
        };
    let mut records = Vec::new();
    if assessment.subjects.is_empty() || pack.rules.is_empty() || !unavailable.is_empty() {
        records.push(record(
            None,
            None,
            SnapshotAnswer::CannotDecide,
            json!({"no_subjects":assessment.subjects.is_empty(),"no_rules":pack.rules.is_empty(),"unavailable":unavailable}),
        ));
    }
    for subject in &assessment.subjects {
        for rule in &pack.rules {
            let key = (subject.subject.as_str(), rule.clause.as_str());
            let witness = findings.get(&key);
            let unknown = unknowns.get(&key);
            let decision_facts = SnapshotDecisionFacts {
                rule_broken: witness.is_some(),
                rule_unknown: unknown.is_some(),
            };
            let answer = SNAPSHOT_DECIDER(&decision_facts);
            let facts = rule
                .facts
                .iter()
                .filter_map(|(name, kind)| Some((name, subject.fact(name, *kind).ok()?)))
                .collect::<BTreeMap<_, _>>();
            records.push(record(Some(&subject.subject), Some(&rule.clause), answer,
                json!({"decision_inputs":decision_facts,"inputs":facts,"limit":pack.limit(rule),"witness":witness,"unknown":unknown})));
        }
    }
    records
}

fn snapshot_failure_judgement(
    audit: &SnapshotAudit<'_>,
    error: &FlowError,
    observed_ms: i64,
) -> Value {
    json!({
        "decision_point":"snapshot_divergence",
        "input_provenance":audit,
        "facts":{"source_error":{"code":error.code,"message":error.message}},
        "answer":SnapshotAnswer::CannotDecide,
        "decider":{"id":"ix_board_snapshot_preflight","tier":"deterministic","version":env!("CARGO_PKG_VERSION")},
        "as_of":super::pack::time_text(observed_ms.div_euclid(1000)),
        "run_elapsed_ms":0,
        "outcome":"observation_failed",
        "later_outcome":null
    })
}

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

/// Every reading of `lifecycle` in the log at `path`, oldest first and in line order for equal
/// times. A missing file is an error.
///
/// # Errors
///
/// [`FlowCode::Log`] when the file cannot be read or a line is not an observation. A last line
/// without a line end is left out.
#[implements("FR-077-AC-1")]
pub(crate) fn readings(path: &Path, lifecycle: &str) -> Result<Vec<(i64, Observation)>, FlowError> {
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
