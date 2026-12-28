// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The metric and trace fact sources: Prometheus query results and nightly trace extracts, read
//! as snapshots and turned into [`Subject`]s for whatever pack asks for their facts. Nothing
//! here knows a rule, a limit or a fact by name; the pack's declared fact types decide how a
//! value is read, and a value that does not fit is missing with the reason.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::check::assessment_lines;
use super::evaluate::{Assessment, Subject};
use super::fsl::Evaluator;
use super::log::{SnapshotAudit, TraceAudit};
use super::pack::{FactType, FactValue, Pack, time_seconds, time_text};
use super::path_evidence::PathEvidence;
use super::{FlowCode, FlowError, Unavailable};

const METRICS_FORMAT: &str = "flow-metrics/1";
pub(super) const TRACES_FORMAT: &str = "flow-traces/1";

/// A saved set of Prometheus instant-query responses, each filling one fact.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetricsFile {
    format: String,
    /// Where the responses came from, such as the server and the time they were run.
    source: String,
    /// When they were read.
    read_at: String,
    queries: Vec<MetricQuery>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetricQuery {
    /// The query text, kept for the reader of a finding.
    query: String,
    /// The fact each sample of the response is.
    fact: String,
    /// The label whose value names the subject of a sample.
    subject_label: String,
    /// The response body of `/api/v1/query`.
    response: Response,
}

#[derive(Debug, Deserialize)]
struct Response {
    status: String,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    data: Option<ResponseData>,
}

#[derive(Debug, Deserialize)]
struct ResponseData {
    #[serde(rename = "resultType")]
    result_type: String,
    #[serde(default)]
    result: Vec<Sample>,
}

#[derive(Debug, Deserialize)]
struct Sample {
    metric: BTreeMap<String, String>,
    /// `[unix seconds, "value"]`.
    value: (f64, String),
}

/// A nightly trace extract: one subject per trace, with facts spelled as in a case file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TracesFile {
    format: String,
    source: String,
    extracted_at: String,
    #[serde(default)]
    program: Option<String>,
    #[serde(default, rename = "provenance")]
    _provenance: Option<serde::de::IgnoredAny>,
    traces: Vec<TraceRecord>,
}

// Read the claim independently so a malformed trace field cannot erase it from the audit.
#[derive(Deserialize)]
struct TraceProvenanceField {
    provenance: Option<super::extract::TraceProvenance>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceRecord {
    trace: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    url: Option<String>,
    facts: BTreeMap<String, Value>,
}

fn invalid(path: &Path, reason: impl std::fmt::Display) -> FlowError {
    FlowError::new(
        FlowCode::Source,
        format!("snapshot {}: {reason}", path.display()),
    )
}

fn read_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, FlowError> {
    let text = std::fs::read_to_string(path).map_err(|error| invalid(path, error))?;
    serde_json::from_str(&text).map_err(|error| invalid(path, error))
}

fn read_time(path: &Path, text: &str) -> Result<i64, FlowError> {
    time_seconds(text).ok_or_else(|| invalid(path, format!("{text:?} is not an RFC 3339 time")))
}

/// A Prometheus sample value as a fact of `kind`. A fractional number is not an integer, and a
/// boolean is exactly 0 or 1: neither is rounded into a fact.
fn metric_value(text: &str, kind: FactType) -> Result<FactValue, String> {
    let number: f64 = text
        .parse()
        .map_err(|_| format!("the sample value {text:?} is not a number"))?;
    if !number.is_finite() {
        return Err(format!("the sample value {text} is not finite"));
    }
    #[allow(clippy::cast_possible_truncation, clippy::float_cmp)]
    let whole = (number.fract() == 0.0 && number.abs() < 9e15).then_some(number as i64);
    match (kind, whole) {
        (FactType::Integer, Some(value)) => Ok(FactValue::Integer(value)),
        (FactType::Boolean, Some(0)) => Ok(FactValue::Boolean(false)),
        (FactType::Boolean, Some(1)) => Ok(FactValue::Boolean(true)),
        (FactType::Time, Some(seconds)) => Ok(FactValue::Time(Some(seconds))),
        (kind, _) => Err(format!("the sample value {text} is not a {kind:?} fact").to_lowercase()),
    }
}

fn subject<'a>(subjects: &'a mut BTreeMap<String, Subject>, id: &str) -> &'a mut Subject {
    subjects.entry(id.to_owned()).or_insert_with(|| Subject {
        subject: id.to_owned(),
        title: id.to_owned(),
        ..Subject::default()
    })
}

/// The subjects of a metrics file: one per distinct value of a query's subject label. A query the
/// server did not answer, or answered with something other than a vector, is listed in
/// `unavailable` and fills nothing.
///
/// # Errors
///
/// [`FlowCode::Source`] when the file is unreadable or has another format.
#[implements("FR-073-AC-1", "FR-073-AC-2")]
pub fn read_metrics(
    pack: &Pack,
    path: &Path,
    unavailable: &mut Vec<Unavailable>,
) -> Result<Vec<Subject>, FlowError> {
    let file: MetricsFile = read_file(path)?;
    if file.format != METRICS_FORMAT {
        return Err(invalid(
            path,
            format!("format {} is not {METRICS_FORMAT}", file.format),
        ));
    }
    let read_at = read_time(path, &file.read_at)?;
    let mut subjects = BTreeMap::new();
    for query in &file.queries {
        let source = format!("{}: {}", file.source, query.query);
        let Some(kind) = pack.fact_type(&query.fact) else {
            unavailable.push(Unavailable {
                source,
                reason: format!("no rule of the pack reads the fact {}", query.fact),
            });
            continue;
        };
        let samples = match &query.response {
            Response {
                status,
                data: Some(data),
                ..
            } if status == "success" && data.result_type == "vector" => &data.result,
            Response {
                status,
                error,
                data,
            } => {
                let reason = error.clone().unwrap_or_else(|| {
                    format!(
                        "status {status}, result type {}",
                        data.as_ref()
                            .map_or("none", |data| data.result_type.as_str())
                    )
                });
                unavailable.push(Unavailable { source, reason });
                continue;
            }
        };
        let mut seen = std::collections::BTreeSet::new();
        for sample in samples {
            let Some(id) = sample.metric.get(&query.subject_label) else {
                unavailable.push(Unavailable {
                    source: source.clone(),
                    reason: format!("a sample has no label {}", query.subject_label),
                });
                continue;
            };
            let entry = subject(&mut subjects, id);
            if !seen.insert(id) {
                entry.facts.remove(&query.fact);
                entry.leave_out(
                    &query.fact,
                    format!("more than one sample names {id} by {}", query.subject_label),
                );
                continue;
            }
            match metric_value(&sample.value.1, kind) {
                Ok(value) => entry.observe(&query.fact, value, &source, read_at),
                Err(reason) => entry.leave_out(&query.fact, reason),
            }
        }
    }
    Ok(subjects.into_values().collect())
}

/// The subjects of a trace extract: one per trace, each fact read as the pack declares its type.
///
/// # Errors
///
/// [`FlowCode::Source`] when the file is unreadable or has another format.
#[implements("FR-073-AC-3")]
pub fn read_traces(pack: &Pack, path: &Path) -> Result<Vec<Subject>, FlowError> {
    read_traces_for_program(pack, path, None)
}

#[implements("FR-073-AC-3", "FR-073-AC-5")]
fn read_traces_for_program(
    pack: &Pack,
    path: &Path,
    audit: Option<&mut SnapshotAudit<'_>>,
) -> Result<Vec<Subject>, FlowError> {
    let (file, read_at) = if let Some(audit) = audit {
        let mut source = TraceAudit {
            file: PathEvidence::new(path),
            provenance: None,
            verified: false,
        };
        let result = read_audited_trace(path, audit.program, &mut source);
        audit.traces.push(source);
        result?
    } else {
        let file = read_file(path)?;
        let read_at = trace_time(path, &file)?;
        (file, read_at)
    };
    Ok(file
        .traces
        .into_iter()
        .map(|trace| {
            let mut entry = Subject {
                title: trace.title.unwrap_or_else(|| trace.trace.clone()),
                subject: trace.trace,
                url: trace.url,
                ..Subject::default()
            };
            for (name, value) in &trace.facts {
                let read = pack
                    .fact_type(name)
                    .ok_or_else(|| format!("no rule of the pack reads the fact {name}"))
                    .and_then(|kind| FactValue::from_json(value, kind));
                match read {
                    Ok(value) => entry.observe(name, value, &file.source, read_at),
                    Err(reason) => entry.leave_out(name, reason),
                }
            }
            entry
        })
        .collect())
}

#[implements("FR-073-AC-3")]
fn trace_time(path: &Path, file: &TracesFile) -> Result<i64, FlowError> {
    if file.format != TRACES_FORMAT {
        return Err(invalid(
            path,
            format!("format {} is not {TRACES_FORMAT}", file.format),
        ));
    }
    read_time(path, &file.extracted_at)
}

#[implements("FR-073-AC-5")]
fn read_audited_trace(
    path: &Path,
    expected: &str,
    source: &mut TraceAudit,
) -> Result<(TracesFile, i64), FlowError> {
    let text = std::fs::read_to_string(path).map_err(|error| invalid(path, error))?;
    let claim_error = match serde_json::from_str::<TraceProvenanceField>(&text) {
        Ok(TraceProvenanceField { provenance }) => {
            source.provenance = provenance;
            None
        }
        Err(error) => Some(error),
    };
    let file: TracesFile = serde_json::from_str(&text).map_err(|error| invalid(path, error))?;
    let read_at = trace_time(path, &file)?;
    let actual = file
        .program
        .as_deref()
        .ok_or_else(|| invalid(path, "trace extract has no program provenance"))?;
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(invalid(
            path,
            format!("trace extract belongs to program {actual}, not {expected}"),
        ));
    }
    if let Some(error) = claim_error {
        return Err(invalid(path, format!("trace input provenance: {error}")));
    }
    let provenance = source
        .provenance
        .as_ref()
        .ok_or_else(|| invalid(path, "trace extract has no input provenance"))?;
    let expected_facts = provenance
        .verify(expected, read_at)
        .map_err(|error| invalid(path, error))?;
    if !matches!(file.traces.as_slice(), [trace] if serde_json::json!(trace.facts) == expected_facts)
    {
        return Err(invalid(
            path,
            "trace facts differ from the configured program inputs",
        ));
    }
    source.verified = true;
    Ok((file, read_at))
}

/// The result of checking snapshots.
#[derive(Clone, Debug, Serialize)]
pub struct SnapshotReport {
    /// `flow-snapshot-check/1`.
    pub format: &'static str,
    /// The time of the check.
    pub observed_at: String,
    /// The snapshot files read.
    #[serde(serialize_with = "super::path_evidence::serialize_paths")]
    pub files: Vec<PathBuf>,
    /// The `fsl` binary used.
    pub evaluator: Evaluator,
    /// What the pack says about each subject.
    #[serde(flatten)]
    pub assessment: Assessment,
    /// Queries that could not be used.
    pub unavailable: Vec<Unavailable>,
}

impl SnapshotReport {
    /// Whether every rule holds on every subject and every query was used.
    #[must_use]
    pub fn clean(&self) -> bool {
        self.assessment.findings.is_empty()
            && self.assessment.cannot_tell.is_empty()
            && self.unavailable.is_empty()
    }

    /// The report as text.
    #[must_use]
    pub fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "{}: {} subjects from {} files, {} findings, {} could not be told",
            self.observed_at,
            self.assessment.subjects.len(),
            self.files.len(),
            self.assessment.findings.len(),
            self.assessment.cannot_tell.len()
        )];
        for source in &self.unavailable {
            lines.push(format!("NOT USED {}: {}", source.source, source.reason));
        }
        lines.extend(assessment_lines(&self.assessment));
        lines.join("\n")
    }
}

/// Reads the metric and trace files and builds the report's subjects, merging facts of the same
/// subject id.
///
/// # Errors
///
/// A file that cannot be read.
#[implements("FR-073-AC-1", "FR-073-AC-3")]
pub fn read_all(
    pack: &Pack,
    metrics: &[PathBuf],
    traces: &[PathBuf],
    unavailable: &mut Vec<Unavailable>,
) -> Result<Vec<Subject>, FlowError> {
    read_all_for_program(pack, metrics, traces, unavailable, None)
}

pub(super) fn read_all_for_program(
    pack: &Pack,
    metrics: &[PathBuf],
    traces: &[PathBuf],
    unavailable: &mut Vec<Unavailable>,
    mut audit: Option<&mut SnapshotAudit<'_>>,
) -> Result<Vec<Subject>, FlowError> {
    let mut merged = BTreeMap::<String, Subject>::new();
    let mut add = |found: Vec<Subject>| {
        for incoming in found {
            let entry = merged
                .entry(incoming.subject.clone())
                .or_insert_with(|| Subject {
                    subject: incoming.subject.clone(),
                    title: incoming.title.clone(),
                    url: incoming.url.clone(),
                    ..Subject::default()
                });
            // A file that only knows the id gives the id as title; a later name or url wins.
            if incoming.title != incoming.subject {
                entry.title = incoming.title;
            }
            if incoming.url.is_some() {
                entry.url = incoming.url;
            }
            entry.facts.extend(incoming.facts);
            entry.missing.extend(incoming.missing);
        }
    };
    for path in metrics {
        add(read_metrics(pack, path, unavailable)?);
    }
    for path in traces {
        add(read_traces_for_program(pack, path, audit.as_deref_mut())?);
    }
    // A fact read in one file clears the reason another file had for lacking it.
    let mut subjects = merged.into_values().collect::<Vec<_>>();
    for subject in &mut subjects {
        let read = subject.facts.keys().cloned().collect::<Vec<_>>();
        for name in read {
            subject.missing.remove(&name);
        }
    }
    Ok(subjects)
}

/// Evaluates the pack on the snapshots.
///
/// # Errors
///
/// A file that cannot be read, or a rule run that gave no answer.
#[implements("FR-073-AC-4")]
pub fn check(
    pack: &Pack,
    evaluator: Evaluator,
    metrics: &[PathBuf],
    traces: &[PathBuf],
    observed_at: i64,
) -> Result<SnapshotReport, FlowError> {
    check_for_program(pack, evaluator, metrics, traces, observed_at, None)
}

pub(super) fn check_for_program(
    pack: &Pack,
    evaluator: Evaluator,
    metrics: &[PathBuf],
    traces: &[PathBuf],
    observed_at: i64,
    mut audit: Option<&mut SnapshotAudit<'_>>,
) -> Result<SnapshotReport, FlowError> {
    let mut unavailable = Vec::new();
    let subjects = read_all_for_program(
        pack,
        metrics,
        traces,
        &mut unavailable,
        audit.as_deref_mut(),
    )?;
    if let Some(audit) = audit {
        audit.input_verified = true;
    }
    let assessment = super::evaluate::evaluate(pack, &evaluator, subjects)?;
    Ok(SnapshotReport {
        format: "flow-snapshot-check/1",
        observed_at: time_text(observed_at),
        files: metrics.iter().chain(traces).cloned().collect(),
        evaluator,
        assessment,
        unavailable,
    })
}
