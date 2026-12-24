// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Runs one pack rule on one subject's facts with the `fsl` binary.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::pack::{FactValue, Pack, Rule};
use super::{FlowCode, FlowError};
use crate::team_metrics::history::command_output;

/// Longest one `fsl` run may take.
const RUN_TIMEOUT: Duration = Duration::from_secs(60);
/// Most bytes read from one `fsl` run.
const MAX_OUTPUT: usize = 8 * 1024 * 1024;
/// Most `fsl` processes at once.
const MAX_WORKERS: usize = 8;
/// The authority and prefix of the identities ix-board gives its FSL documents.
const AUTHORITY: &str = "ix-board";
/// The key of the one subject in a snapshot.
const SUBJECT_KEY: &str = "subject";
/// The field of a subject's object that refers to the rule's limit, fixed by the pack format.
const LIMIT_REFERENCE: &str = "limits";

/// What FSL answered for one rule on one subject.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The rule holds.
    Holds,
    /// The subject breaks the rule.
    Broken,
    /// FSL could not tell.
    CannotTell,
}

impl Verdict {
    /// The verdict of an FSL result category, as a case's `expect` spells it.
    #[must_use]
    pub fn from_category(category: &str) -> Option<Self> {
        match category {
            "success" => Some(Self::Holds),
            "violation" => Some(Self::Broken),
            "refusal" => Some(Self::CannotTell),
            _ => None,
        }
    }

    /// The words the text output prints.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Holds => "holds",
            Self::Broken => "broken",
            Self::CannotTell => "cannot tell",
        }
    }
}

/// Why FSL could not tell.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Cause {
    /// FSL's cause code.
    pub code: String,
    /// FSL's cause kind.
    pub kind: Option<String>,
    /// The missing member FSL names.
    pub member: Option<String>,
}

/// The answer for one rule on one subject.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Evaluation {
    /// The verdict.
    pub verdict: Verdict,
    /// The operands of the comparison that decided, as FSL gives them. Empty when FSL gives
    /// none, which is so for a rule that compares no numbers.
    pub witness: Vec<Value>,
    /// FSL's cause, when it could not tell.
    pub cause: Option<Cause>,
}

/// The parts of `filament-outcome/1` ix-board reads. FSL writes more.
#[derive(Deserialize)]
struct Outcome {
    category: String,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    diagnostics: Vec<Diagnostic>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    clause: Option<String>,
    #[serde(default)]
    cause: Option<ItemCause>,
    #[serde(default)]
    witness: Option<Witness>,
}

#[derive(Deserialize)]
struct ItemCause {
    code: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    locus: Option<Locus>,
}

#[derive(Deserialize)]
struct Locus {
    #[serde(default)]
    member: Option<String>,
}

#[derive(Deserialize)]
struct Witness {
    #[serde(default)]
    operands: Vec<Value>,
}

#[derive(Deserialize)]
struct Diagnostic {
    code: String,
    #[serde(default)]
    message: Option<String>,
}

/// One rule to run on one set of facts.
#[derive(Clone, Copy, Debug)]
pub struct Job<'a> {
    /// The rule.
    pub rule: &'a Rule,
    /// The observed facts; those the rule does not read are ignored.
    pub facts: &'a BTreeMap<String, FactValue>,
}

/// The `fsl` binary.
#[derive(Clone, Debug, Serialize)]
pub struct Evaluator {
    /// The program run.
    pub path: PathBuf,
    /// What `fsl --version` printed, on one line.
    pub version: String,
}

/// The snapshot holding `facts` as the one object `rule` is checked on.
#[implements("FR-071-AC-2")]
pub(super) fn snapshot(pack: &Pack, job: Job<'_>) -> Value {
    let Job { rule, facts } = job;
    let domain = &pack.domain;
    let mut fields = serde_json::Map::new();
    for fact in rule.facts.keys() {
        let Some(value) = facts.get(fact) else {
            continue;
        };
        let value = match value {
            FactValue::Boolean(value) => json!({ "boolean": value }),
            FactValue::Integer(value) => json!({ "integer": value.to_string() }),
            FactValue::Time(seconds) => json!({ "integer": seconds.unwrap_or(0).to_string() }),
        };
        fields.insert(fact.clone(), value);
    }
    let mut populations = Vec::new();
    if let Some(limit) = pack.limit(rule) {
        let population = format!("ix://{domain}/{}", pack.limit_population);
        fields.insert(
            LIMIT_REFERENCE.to_owned(),
            json!({ "reference": { "population": population, "key": limit.name } }),
        );
        populations.push(json!({
            "population": population,
            "complete": true,
            "objects": [{
                "key": limit.name,
                "type": format!("ix://{domain}/{}", pack.limit_type),
                "fields": { pack.limit_field.as_str(): { "integer": limit.amount.to_string() } },
            }],
        }));
    }
    populations.push(json!({
        "population": format!("ix://{domain}/{}", rule.population),
        "complete": true,
        "objects": [{
            "key": SUBJECT_KEY,
            "type": format!("ix://{domain}/{}", rule.object_type),
            "fields": fields,
        }],
    }));
    json!({
        "format": "filament.state.snapshot/v1",
        "identity": { "authority": AUTHORITY, "identity": format!("{AUTHORITY}:subject") },
        "observation": "current",
        "anchor": { "kind": "handler", "name": "validate" },
        "model": { "identity": domain },
        "populations": populations,
    })
}

/// The `fsl run` request for `rule` over the snapshot at `snapshot`.
fn request(pack: &Pack, rule: &Rule, snapshot: &Path) -> Value {
    let source = |file: &Path, name: &str, document: &str| {
        json!({
            "file": file,
            "authority": AUTHORITY,
            "identity": format!("{AUTHORITY}:{name}"),
            "document": document,
            "formal_revision": 1,
        })
    };
    json!({
        "format": "native-run/1",
        "request": {
            "models": [{
                "format": "native-model-unit/1",
                "source": source(&pack.model, "model", "Model"),
            }],
            "program": { "source": source(&pack.rules_file, "rules", "Rules") },
            "clause": {
                "selection": { "clause": {
                    "name": rule.clause,
                    "observation": "current",
                    "self": {
                        "population": format!("ix://{}/{}", pack.domain, rule.population),
                        "key": SUBJECT_KEY,
                    },
                    "anchor": { "kind": "handler", "name": "validate" },
                } },
                "observations": { "current": snapshot },
            },
        },
    })
}

/// Maps an exit status and outcome document to an evaluation. An outcome that does not agree
/// with the exit is an error: it is never read as a result.
#[implements("FR-071-AC-3")]
pub(super) fn evaluation(
    clause: &str,
    exit: Option<i32>,
    output: &[u8],
) -> Result<Evaluation, String> {
    let shown = exit.map_or_else(|| "a signal".to_owned(), |code| format!("exit {code}"));
    let outcome: Outcome = serde_json::from_slice(output)
        .map_err(|error| format!("{shown} with an unreadable outcome: {error}"))?;
    let detail = || {
        outcome
            .diagnostics
            .first()
            .map(|d| format!(": {}: {}", d.code, d.message.as_deref().unwrap_or("")))
            .unwrap_or_default()
    };
    let [item] = outcome.items.as_slice() else {
        return Err(format!(
            "{shown} with {} results for one clause{}",
            outcome.items.len(),
            detail()
        ));
    };
    if item.clause.as_deref() != Some(clause) {
        return Err(format!("{shown} with a result for another clause"));
    }
    let settled = matches!(outcome.category.as_str(), "success" | "violation");
    let verdict = match (exit, outcome.category.as_str()) {
        (Some(0), "success") => Verdict::Holds,
        (Some(10), "violation") => Verdict::Broken,
        (Some(20 | 22), _) if !settled => Verdict::CannotTell,
        (_, category) => return Err(format!("{shown} with category {category}{}", detail())),
    };
    Ok(Evaluation {
        verdict,
        witness: match verdict {
            Verdict::Broken => item
                .witness
                .as_ref()
                .map(|witness| witness.operands.clone())
                .unwrap_or_default(),
            Verdict::Holds | Verdict::CannotTell => Vec::new(),
        },
        cause: item.cause.as_ref().map(|cause| Cause {
            code: cause.code.clone(),
            kind: cause.kind.clone(),
            member: cause.locus.as_ref().and_then(|locus| locus.member.clone()),
        }),
    })
}

/// The witness on one line: the compared operands, or empty.
#[must_use]
pub fn witness_text(witness: &[Value]) -> String {
    let operand = |value: &Value| {
        value
            .get("decimal")
            .and_then(Value::as_str)
            .map_or_else(|| value.to_string(), str::to_owned)
    };
    witness
        .iter()
        .map(operand)
        .collect::<Vec<_>>()
        .join(" against ")
}

/// The jobs that ask something different, in order, and for each job the index of the one that
/// asks the same: the same rule on the same snapshot.
#[implements("FR-071-AC-8")]
pub(super) fn distinct<'a>(pack: &Pack, jobs: &[Job<'a>]) -> (Vec<Job<'a>>, Vec<usize>) {
    let mut distinct = Vec::new();
    let mut asked = BTreeMap::new();
    let runs = jobs
        .iter()
        .map(|job| {
            let question = (job.rule.clause.as_str(), snapshot(pack, *job).to_string());
            *asked.entry(question).or_insert_with(|| {
                distinct.push(*job);
                distinct.len() - 1
            })
        })
        .collect();
    (distinct, runs)
}

impl Evaluator {
    /// The binary at `path`, or on `PATH` for a bare name.
    ///
    /// # Errors
    ///
    /// [`FlowCode::Evaluator`] when it cannot be run.
    #[implements("FR-071-AC-1")]
    pub fn open(path: &Path) -> Result<Self, FlowError> {
        let missing = |reason: String| {
            FlowError::new(
                FlowCode::Evaluator,
                format!(
                    "fsl binary {}: {reason}; name it with --fsl or IX_BOARD_FSL",
                    path.display()
                ),
            )
        };
        let output = command_output(Command::new(path).arg("--version"), RUN_TIMEOUT, MAX_OUTPUT)
            .map_err(|error| missing(error.to_string()))?;
        if !output.status.success() {
            return Err(missing(format!("--version ended with {}", output.status)));
        }
        let version = String::from_utf8_lossy(&output.bytes)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        Ok(Self {
            path: path.to_owned(),
            version,
        })
    }

    fn run(
        &self,
        pack: &Pack,
        job: Job<'_>,
        dir: &Path,
        index: usize,
    ) -> Result<Evaluation, FlowError> {
        let failed = |reason: String| {
            FlowError::new(
                FlowCode::Run,
                format!("fsl on rule {}: {reason}", job.rule.clause),
            )
        };
        let snapshot_path = dir.join(format!("{index}.snapshot.json"));
        let request_path = dir.join(format!("{index}.request.json"));
        std::fs::write(&snapshot_path, snapshot(pack, job).to_string())
            .and_then(|()| {
                std::fs::write(
                    &request_path,
                    request(pack, job.rule, &snapshot_path).to_string(),
                )
            })
            .map_err(|error| failed(error.to_string()))?;
        let output = command_output(
            Command::new(&self.path)
                .arg("run")
                .arg(&request_path)
                .args(["--format", "json"]),
            RUN_TIMEOUT,
            MAX_OUTPUT,
        )
        .map_err(|error| failed(error.to_string()))?;
        evaluation(&job.rule.clause, output.status.code(), &output.bytes).map_err(failed)
    }

    /// Runs every job, at most [`MAX_WORKERS`] at once, and returns the answers in job order.
    /// Jobs that ask the same share one run.
    ///
    /// # Errors
    ///
    /// [`FlowCode::Run`] for the first job that gave no answer.
    #[implements("FR-071-AC-3", "FR-071-AC-8")]
    pub fn run_all(&self, pack: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        let dir = tempfile::tempdir()
            .map_err(|error| FlowError::new(FlowCode::Run, format!("temporary files: {error}")))?;
        let (distinct, runs) = distinct(pack, jobs);
        let answers = bounded(distinct.len(), |index| {
            self.run(pack, distinct[index], dir.path(), index)
        })
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
        Ok(runs.into_iter().map(|run| answers[run].clone()).collect())
    }
}

/// Calls `work` for `0..count` on at most [`MAX_WORKERS`] threads; the answers are in order.
pub(super) fn bounded<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let answers = Mutex::new(Vec::with_capacity(count));
    std::thread::scope(|scope| {
        for _ in 0..count.min(MAX_WORKERS) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    if index >= count {
                        break;
                    }
                    let answer = work(index);
                    answers
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push((index, answer));
                }
            });
        }
    });
    let mut answers = answers.into_inner().unwrap_or_else(PoisonError::into_inner);
    answers.sort_unstable_by_key(|(index, _)| *index);
    answers.into_iter().map(|(_, answer)| answer).collect()
}
