// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Answers one host-pinned runtime whether the named inputs of an exact operation are met.
//!
//! The answer covers named inputs at one plan revision. It is not a permission to act.

use std::{
    collections::BTreeMap,
    io,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    Bindings, Effect, Graph, Hold, Missing, Observation, Operation, OperationSubject, OutputId,
    Scope as EvidenceScope, pending_admissions,
};
use crate::{
    factory::model::{CaseId, ProgramId, Timestamp, handoff::EvidenceSource},
    host_socket::{self, Listener, RuntimePeer, frame, send},
    plan::{
        PlanCode, PlanError,
        document::{Kind, Plan},
        rules::{Fsl, KindRules, PackDirs, Rules},
    },
    program_registry::{self, ProgramDefinition},
    relay_address,
    work_scope::now_ms,
};

const SCHEMA: u8 = 1;
const MAX_IDENTIFIER: usize = 256;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    schema: u8,
    socket: PathBuf,
    runtime: RuntimePeer,
    scope: Scope,
}

/// What the host lets this caller ask about.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    tenant: String,
    case: CaseId,
    program: ProgramId,
    governing: Approved,
    operations: Vec<Operation>,
}

/// The exports the case was approved under, by the subject whose lifecycle they bind.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Approved {
    change: Option<Governing>,
    batch_member: Option<Governing>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Governing {
    handoffs: String,
    lifecycle: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema: u8,
    challenge: String,
    request: Request,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    EvaluateNamedPrerequisites(Question),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    program: ProgramId,
    expected_plan_revision: u64,
    cut: Cut,
    operation: Operation,
    batch: Option<String>,
    lane: Option<String>,
    before: Effect,
    governing: Governing,
    correlation: String,
}

/// The cut the case step was approved at.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Cut {
    at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    known_at: Option<Timestamp>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "verdict", rename_all = "snake_case")]
enum Decision {
    Satisfied {
        inputs: Vec<Input>,
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at_ms: Option<i64>,
    },
    Held {
        holds: Vec<Hold>,
    },
    Unavailable {
        reason: Reason,
    },
}

/// An accepted observation, without the content of its receipt.
#[derive(Debug, Serialize)]
struct Input {
    input: OutputId,
    declared_at: u64,
    scope: EvidenceScope,
    issuer: String,
    reference: String,
    source: Option<EvidenceSource>,
    occurred_at: Option<Timestamp>,
    recorded_at_ms: i64,
    expires_at_ms: Option<i64>,
}

impl From<&Observation> for Input {
    fn from(observation: &Observation) -> Self {
        let claim = &observation.claim;
        Self {
            input: claim.output.clone(),
            declared_at: claim.revision,
            scope: claim.scope.clone(),
            issuer: observation.issuer.clone(),
            reference: claim.reference.clone(),
            source: claim.source.clone(),
            occurred_at: claim.occurred_at,
            recorded_at_ms: observation.at_ms,
            expires_at_ms: claim.expires_at_ms,
        }
    }
}

/// Why no decision could be made, in the order the checks run.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Reason {
    PlanUnavailable,
    PlanRevisionChanged,
    ModelUnverified,
    OperationUnbound,
    OperationUndeclared,
    BatchChanged,
    OperationNotCurrent,
    CutUnusable,
}

fn identifier(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_IDENTIFIER && id.bytes().all(|byte| byte.is_ascii_graphic())
}

impl Scope {
    fn approved(&self, subject: OperationSubject) -> Option<&Governing> {
        match subject {
            OperationSubject::Change => self.governing.change.as_ref(),
            OperationSubject::BatchMember => self.governing.batch_member.as_ref(),
        }
    }

    fn valid(&self) -> bool {
        identifier(&self.tenant)
            && !self.operations.is_empty()
            && self.operations.iter().all(|operation| {
                self.approved(operation.subject).is_some_and(|known| {
                    identifier(&known.handoffs) && identifier(&known.lifecycle)
                })
            })
    }

    /// Whether the host configured this caller for the question.
    fn admits(&self, question: &Question) -> bool {
        question.program == self.program
            && identifier(&question.correlation)
            && self.operations.contains(&question.operation)
            && self.approved(question.operation.subject) == Some(&question.governing)
            && question.batch.is_some() != question.operation.subject.is_change()
            && question.batch.as_deref().is_none_or(identifier)
            && question.lane.is_some()
                == matches!(question.before, Effect::Assign | Effect::Dispatch)
            && question.lane.as_deref().is_none_or(relay_address::is_valid)
    }
}

impl Config {
    fn read(path: &Path) -> Result<Self, host_socket::Error> {
        let config: Self = host_socket::read_config(path)?;
        if config.schema != SCHEMA
            || !config.runtime.valid()
            || !config.scope.valid()
            || !host_socket::is_launch_socket(&config.socket, "handoff-", ".sock")
        {
            return Err(host_socket::Error::Config);
        }
        Ok(config)
    }
}

impl Question {
    /// The operation with those that the `plan` gate of the same effect checks beside it: the same
    /// admission of the batch's other members, or the admissions still ahead of an assigned change.
    fn moves(&self, plan: &Plan, rules: &Rules) -> Result<Vec<Operation>, Reason> {
        let op = &self.operation;
        let mut moves = vec![op.clone()];
        if self.before == Effect::Assign {
            let pending = pending_admissions(plan, rules, std::slice::from_ref(&op.change))
                .map_err(|_| Reason::ModelUnverified)?;
            moves.extend(pending);
        }
        for member in self.members(plan) {
            let same = Operation {
                change: member.clone(),
                ..op.clone()
            };
            if same != *op
                && plan
                    .handoffs
                    .path(member)
                    .is_some_and(|path| path.admissions.contains(&same))
            {
                moves.push(same);
            }
        }
        Ok(moves)
    }

    fn members<'a>(&self, plan: &'a Plan) -> &'a [String] {
        self.batch
            .as_ref()
            .and_then(|name| plan.batch(name))
            .map_or(&[], |batch| &batch.members)
    }

    /// The plan as it will be when the effect gives the work to another lane.
    fn proposed(&self, plan: &Plan) -> Option<Plan> {
        let lane = self.lane.as_ref()?;
        let mut proposed = plan.clone();
        for ticket in std::iter::once(&self.operation.change).chain(self.members(plan)) {
            if let Some(status) = proposed.status_mut(ticket) {
                status.lane = Some(lane.clone());
            }
        }
        Some(proposed)
    }

    /// Whether the approved export governs the operation and the items it moves.
    fn governed(&self, plan: &Plan, rules: &Rules, kind: &KindRules, export: &Bindings) -> bool {
        let op = &self.operation;
        let follows = |kind, id: &str| {
            plan.status(id)
                .is_none_or(|status| rules.lifecycle(kind, id, status).is_ok())
        };
        export.revision == self.governing.handoffs
            && kind.lifecycle.fingerprint() == self.governing.lifecycle
            && plan.handoffs.path(&op.change).is_none_or(|path| {
                let declared = if op.subject.is_change() {
                    &path.change_binding_revision
                } else {
                    &path.admission_revision
                };
                declared.as_ref() == Some(&export.revision)
            })
            && follows(Kind::Change, &op.change)
            && self
                .batch
                .as_ref()
                .is_none_or(|batch| follows(Kind::Batch, batch))
    }

    /// Decides on one read of the plan document at one revision. A proposed lane must meet the
    /// inputs beside the lanes the plan holds, because the gates judge the evidence with both.
    #[implements("FR-094-AC-3", "FR-094-AC-4", "FR-094-AC-5", "FR-094-AC-6")]
    fn decide(&self, plan: &Plan, rules: &Rules, now: Timestamp) -> Result<Decision, Reason> {
        let stored = self.decide_on(plan, rules, now)?;
        match (&stored, self.proposed(plan)) {
            (Decision::Satisfied { .. }, Some(proposed)) => self.decide_on(&proposed, rules, now),
            _ => Ok(stored),
        }
    }

    fn decide_on(&self, plan: &Plan, rules: &Rules, now: Timestamp) -> Result<Decision, Reason> {
        let op = &self.operation;
        let (change, batch) = (rules.of(Kind::Change).ok(), rules.of(Kind::Batch).ok());
        let kind = if op.subject.is_change() {
            change
        } else {
            batch
        }
        .ok_or(Reason::ModelUnverified)?;
        let export = Bindings::load(kind).map_err(|_| Reason::ModelUnverified)?;
        // An admission reaches a build start through both exports.
        if change.is_none_or(|kind| Bindings::load(kind).is_err())
            && (plan.handoffs.paths.iter()).any(|path| !path.admissions.is_empty())
        {
            return Err(Reason::ModelUnverified);
        }
        let moves = self.moves(plan, rules)?;
        let graph = Graph::new(
            plan,
            &plan.handoffs,
            change.map(|kind| &kind.lifecycle),
            now.millis(),
        )
        .with_admissions(batch, change);
        let declared = plan
            .handoffs
            .path(&op.change)
            .is_some_and(|path| path.all_operations().any(|step| step == op));
        let holds: Vec<Hold> = if declared {
            moves.iter().flat_map(|op| graph.holds(op)).collect()
        } else {
            Vec::new()
        };
        if !self.governed(plan, rules, kind, &export)
            || holds.iter().any(|hold| {
                matches!(
                    hold.reason,
                    Missing::LifecycleUnavailable | Missing::OffPath
                )
            })
        {
            return Err(Reason::ModelUnverified);
        }
        if !export
            .matching(op)
            .is_some_and(|binding| binding.checked_by_runtime(self.before))
        {
            return Err(Reason::OperationUnbound);
        }
        if !declared {
            return Err(Reason::OperationUndeclared);
        }
        if let Some(name) = &self.batch
            && graph.live_batch(&op.change).map(|batch| &batch.name) != Some(name)
        {
            return Err(Reason::BatchChanged);
        }
        if !graph.current(op) {
            return Err(Reason::OperationNotCurrent);
        }
        let required: BTreeMap<_, _> = moves.iter().flat_map(|op| graph.required(op)).collect();
        if !self.cut.covers(plan, |id| required.contains_key(id), now) {
            return Err(Reason::CutUnusable);
        }
        if !holds.is_empty() {
            return Ok(Decision::Held { holds });
        }
        let inputs: Vec<Input> = required
            .into_values()
            .map(|observation| observation.map(Input::from))
            .collect::<Result<_, _>>()
            .map_err(|_| Reason::ModelUnverified)?;
        Ok(Decision::Satisfied {
            expires_at_ms: inputs.iter().filter_map(|input| input.expires_at_ms).min(),
            inputs,
        })
    }
}

impl Cut {
    /// Whether the caller could have seen all the evidence of the required inputs at this cut.
    fn covers(&self, plan: &Plan, required: impl Fn(&OutputId) -> bool, now: Timestamp) -> bool {
        let known_at = self.known_at.unwrap_or(self.at);
        self.at <= known_at
            && known_at <= now
            && plan
                .handoffs
                .observations
                .iter()
                .filter(|observation| required(&observation.claim.output))
                .all(|observation| {
                    observation.at_ms <= known_at.millis()
                        && observation.claim.occurred_at.is_none_or(|at| at <= self.at)
                })
    }
}

/// Where the current plan and the governing rules are read, again for each request.
struct Sources<'a> {
    program: &'a dyn Fn(&str) -> Option<ProgramDefinition>,
    rules: &'a dyn Fn() -> Option<Rules>,
    clock: &'a dyn Fn() -> Option<Timestamp>,
}

/// The answer to one frame, or none for a request outside the host's scope.
#[implements("FR-094-AC-2", "FR-094-AC-7")]
fn answer(frame: &[u8], scope: &Scope, sources: &Sources<'_>) -> Option<Value> {
    let envelope: Envelope = serde_json::from_slice(frame).ok()?;
    let Request::EvaluateNamedPrerequisites(question) = envelope.request;
    if envelope.schema != SCHEMA || !identifier(&envelope.challenge) || !scope.admits(&question) {
        return None;
    }
    let program = (sources.program)(scope.program.as_str());
    let revision = program.as_ref().map(ProgramDefinition::revision);
    // The clock is read after the plan, so evidence in the plan is never newer than the answer.
    let now = (sources.clock)()?;
    let decision = match &program {
        None => Err(Reason::PlanUnavailable),
        Some(program) if program.revision() != question.expected_plan_revision => {
            Err(Reason::PlanRevisionChanged)
        }
        Some(program) => (sources.rules)()
            .ok_or(Reason::ModelUnverified)
            .and_then(|rules| question.decide(&program.scope().plan, &rules, now)),
    }
    .unwrap_or_else(|reason| Decision::Unavailable { reason });
    Some(json!({
        "schema": SCHEMA,
        "challenge": envelope.challenge,
        "result": {
            "correlation": question.correlation,
            "tenant": scope.tenant,
            "case": scope.case,
            "program": scope.program,
            "operation": question.operation,
            "batch": question.batch,
            "lane": question.lane,
            "before": question.before,
            "governing": question.governing,
            "cut": question.cut,
            "plan_revision": revision,
            "evaluated_at": now,
            "decision": decision,
        },
    }))
}

/// Serves the configured caller until the endpoint fails.
#[implements("FR-094-AC-1")]
pub(crate) fn serve(path: &Path, packs: &PackDirs) -> Result<(), PlanError> {
    let refused = |error| match error {
        host_socket::Error::Config => PlanError::new(
            PlanCode::Refused,
            "protected handoff configuration is unavailable or invalid",
        ),
        _ => PlanError::new(PlanCode::Store, "protected handoff socket is unavailable"),
    };
    let config = Config::read(path).map_err(refused)?;
    let listener = Listener::bind(&config.socket).map_err(refused)?;
    serve_connections(
        listener.incoming(),
        &config,
        &Sources {
            program: &|name| {
                let mut store = program_registry::connect().ok()?;
                program_registry::fetch(&mut store, name).ok()
            },
            rules: &|| Rules::load(packs, Box::new(Fsl(packs.fsl.clone()))).ok(),
            clock: &|| Timestamp::from_millis(now_ms()).ok(),
        },
    )
    .map_err(refused)
}

#[implements("FR-094-AC-1", "FR-094-AC-2")]
fn serve_connections(
    incoming: impl IntoIterator<Item = io::Result<UnixStream>>,
    config: &Config,
    sources: &Sources<'_>,
) -> Result<(), host_socket::Error> {
    for stream in incoming {
        let stream = match stream {
            Ok(stream) => stream,
            // The caller left before it was accepted.
            Err(error) if error.kind() == io::ErrorKind::ConnectionAborted => continue,
            Err(_) => return Err(host_socket::Error::Socket),
        };
        // A refused peer, frame or request gets a closed connection and nothing else.
        if let Ok(request) = frame(&stream, &config.runtime)
            && let Some(response) = answer(&request, &config.scope, sources)
        {
            // A caller that left has no answer and asks again.
            let _ = send(stream, &response);
        }
    }
    Err(host_socket::Error::Socket)
}

#[cfg(test)]
mod tests;
