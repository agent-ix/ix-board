// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use clap::Subcommand;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{
    Claim, Declaration, ForwardPath, Graph, Observation, Output, OutputId, Projection, Scope, Use,
};
use crate::plan::cli::{Write, write_plan};
use crate::plan::document::{Batch, Event, Kind, Plan, Radius, Status};
use crate::plan::rules::Rules;
use crate::plan::{PlanCode, PlanError};
use crate::program_registry::{self, ProgramDefinition};
use crate::program_store::ProgramStore;
use crate::work_scope::now_ms;

const JOURNAL: &str = "handoff edit";

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Replace named handoff declarations from a JSON document.
    Set { file: PathBuf },
    /// Attest the exact output in a JSON observation using the caller's verified identity.
    Attest { file: PathBuf },
    /// Withdraw current observations of an output.
    Revoke { provider: String, output: String },
    /// Inspect declarations, their consumers and operation decisions.
    Show {
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        output: Option<String>,
        #[arg(long)]
        consumer: Option<String>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    paths: Vec<ForwardPath>,
    outputs: Vec<Output>,
    uses: Vec<Use>,
    #[serde(default)]
    replace_legacy: Vec<ReplaceLegacy>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplaceLegacy {
    consumer: String,
    provider: String,
}

/// Reversible intent, one field per entry to preserve the log's event size limit.
#[derive(Deserialize, Serialize)]
#[serde(tag = "record", rename_all = "snake_case", deny_unknown_fields)]
enum Value {
    Path {
        key: String,
        value: Option<ForwardPath>,
    },
    Output {
        key: OutputId,
        value: Option<Box<Declaration>>,
    },
    Uses {
        key: OutputId,
        value: Vec<Use>,
    },
    Observations {
        key: OutputId,
        value: Vec<Observation>,
    },
    Radius {
        key: String,
        value: Option<Box<Radius>>,
    },
    Dependencies {
        key: String,
        value: Vec<String>,
    },
    BatchTopology {
        key: String,
        value: Option<Box<BatchTopology>>,
    },
}

type Edit = (Value, Value);

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct BatchTopology {
    repository: String,
    members: Vec<String>,
    waits_on: Vec<String>,
    status: Status,
}

impl From<&Batch> for BatchTopology {
    fn from(batch: &Batch) -> Self {
        Self {
            repository: batch.repository.clone(),
            members: batch.members.clone(),
            waits_on: batch.waits_on.clone(),
            status: batch.status.clone(),
        }
    }
}

impl Value {
    fn apply(self, plan: &mut Plan) {
        let handoffs = &mut plan.handoffs;
        match self {
            Self::Path { key, value } => {
                handoffs.paths.retain(|path| path.change != key);
                handoffs.paths.extend(value);
                handoffs.paths.sort_by(|a, b| a.change.cmp(&b.change));
            }
            Self::Output { key, value } => {
                handoffs.outputs.retain(|out| out.output.id != key);
                handoffs
                    .outputs
                    .extend(value.map(|declaration| *declaration));
                handoffs
                    .outputs
                    .sort_by(|a, b| a.output.id.cmp(&b.output.id));
            }
            Self::Uses { key, value } => {
                handoffs.uses.retain(|usage| usage.input != key);
                handoffs.uses.extend(value);
                handoffs.uses.sort();
            }
            Self::Observations { key, value } => {
                handoffs
                    .observations
                    .retain(|observation| observation.claim.output != key);
                handoffs.observations.extend(value);
                handoffs
                    .observations
                    .sort_by(|a, b| a.claim.output.cmp(&b.claim.output));
            }
            Self::Radius { key, value } => {
                if let Some(change) = plan.changes.iter_mut().find(|change| change.ticket == key) {
                    change.radius = value.map(|radius| *radius);
                }
            }
            Self::Dependencies { key, value } => {
                if let Some(change) = plan.changes.iter_mut().find(|change| change.ticket == key) {
                    let radius = change.radius.get_or_insert_default();
                    radius.depends_on = value;
                    if *radius == Radius::default() {
                        change.radius = None;
                    }
                }
            }
            Self::BatchTopology { key, value } => match value {
                None => plan.batches.retain(|batch| batch.name != key),
                Some(value) => {
                    if let Some(batch) = plan.batches.iter_mut().find(|batch| batch.name == key) {
                        batch.members = value.members;
                        batch.waits_on = value.waits_on;
                    } else {
                        plan.batches.push(Batch {
                            name: key,
                            repository: value.repository,
                            members: value.members,
                            waits_on: value.waits_on,
                            status: value.status,
                            other_repositories: Vec::new(),
                            builds: Vec::new(),
                            verification: None,
                            dispatch: None,
                            planning: Default::default(),
                            facts: Default::default(),
                            heads: Default::default(),
                        });
                    }
                }
            },
        }
    }
}

pub(crate) fn is_activity(event: &Event) -> bool {
    event.command == JOURNAL
}

#[implements("FR-075-AC-31", "FR-088-AC-25")]
pub(crate) fn apply_activity(plan: &mut Plan, event: &Event, forward: bool) {
    if is_activity(event) {
        let value = if forward { &event.to } else { &event.from };
        if let Some(record) = value
            .as_deref()
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
        {
            record.apply(plan);
        }
    }
}

/// Record reversible graph inputs alongside the existing plan activities.
#[implements("FR-088-AC-25")]
pub(crate) fn topology_events(
    before: &Plan,
    after: &Plan,
    actor: &str,
    program: &str,
    at_ms: i64,
) -> Result<Vec<Event>, PlanError> {
    let mut edits = Vec::new();
    let tickets: BTreeSet<_> = before
        .changes
        .iter()
        .chain(&after.changes)
        .map(|change| &change.ticket)
        .collect();
    for ticket in tickets {
        let dependencies = |plan: &Plan| {
            plan.change(ticket)
                .and_then(|change| change.radius.as_ref())
                .map(|radius| radius.depends_on.clone())
                .unwrap_or_default()
        };
        let prev = dependencies(before);
        let next = dependencies(after);
        if prev != next {
            edits.push((
                Value::Dependencies {
                    key: ticket.clone(),
                    value: prev,
                },
                Value::Dependencies {
                    key: ticket.clone(),
                    value: next,
                },
            ));
        }
    }
    let batch_names: BTreeSet<_> = before
        .batches
        .iter()
        .chain(&after.batches)
        .map(|batch| &batch.name)
        .collect();
    for name in batch_names {
        let old = before.batch(name);
        let new = after.batch(name);
        let edges = |batch: &Batch| (batch.members.clone(), batch.waits_on.clone());
        if old.map(edges) != new.map(edges) {
            let value = |batch: Option<&Batch>| Value::BatchTopology {
                key: name.clone(),
                value: batch.map(|batch| Box::new(batch.into())),
            };
            edits.push((value(old), value(new)));
        }
    }
    journal(edits, actor, program, at_ms)
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, PlanError> {
    let error =
        |why: &dyn std::fmt::Display| PlanError::refused(format!("{}: {why}", path.display()));
    let file = std::fs::File::open(path).map_err(|why| error(&why))?;
    serde_json::from_reader(file).map_err(|why| error(&why))
}

fn exact(values: &[&str]) -> bool {
    values.iter().all(|value| !value.trim().is_empty())
}

pub(super) fn scope_is_valid(scope: &Scope) -> bool {
    match scope {
        Scope::AgreedInterface { contract } => exact(&[contract]),
        Scope::LandedCode {
            contract,
            repository,
            target,
            revision,
        } => {
            exact(&[contract, target])
                && crate::factory::model::Repository::new(repository.clone()).is_ok()
                && matches!(revision.len(), 40 | 64)
                && revision.bytes().all(|byte| byte.is_ascii_hexdigit())
        }
        Scope::WitnessedProof {
            criterion,
            candidate,
            case,
            policy,
            environment,
            executor,
        } => {
            exact(&[criterion, candidate, case, policy, environment])
                && crate::relay_address::is_valid(executor)
        }
    }
}

fn validate_paths(plan: &Plan, rules: &Rules, paths: &mut [ForwardPath]) -> Result<(), PlanError> {
    let mut seen = BTreeSet::new();
    for path in paths {
        if !seen.insert(path.change.clone()) || path.operations.is_empty() {
            return Err(PlanError::refused(format!(
                "{} requires one nonempty forward path",
                path.change
            )));
        }
        let status = plan
            .status(&path.change)
            .filter(|_| plan.change(&path.change).is_some())
            .ok_or_else(|| PlanError::refused(format!("unknown change {}", path.change)))?;
        let lifecycle = rules.lifecycle(Kind::Change, &path.change, status)?;
        if !path.lifecycle.is_empty() && path.lifecycle != lifecycle.fingerprint() {
            return Err(PlanError::refused(format!(
                "{} lifecycle binding changed",
                path.change
            )));
        }
        path.lifecycle = lifecycle.fingerprint().to_owned();
        let mut from = lifecycle.start();
        let mut states = BTreeSet::from([from]);
        for op in &path.operations {
            if op.change != path.change
                || op.from != from
                || !states.insert(&op.to)
                || lifecycle
                    .moves(from, &op.operation)
                    .filter(|step| step.to == op.to)
                    .count()
                    != 1
            {
                return Err(PlanError::refused(format!(
                    "invalid forward operation {op}"
                )));
            }
            from = &op.to;
        }
        if !lifecycle.is_final(from) {
            return Err(PlanError::refused(format!(
                "{} path does not reach a final state",
                path.change
            )));
        }
    }
    Ok(())
}

fn validate_inputs(plan: &Plan, input: &Input) -> Result<(), PlanError> {
    let operations: BTreeSet<_> = input.paths.iter().flat_map(|p| &p.operations).collect();
    let mut outputs = BTreeSet::new();
    for output in &input.outputs {
        if !outputs.insert(&output.id)
            || !exact(&[&output.id.provider, &output.id.output])
            || !scope_is_valid(&output.scope)
            || !crate::relay_address::is_valid(&output.owner)
            || !crate::relay_address::is_valid(&output.issuer)
        {
            return Err(PlanError::refused(format!(
                "invalid or duplicate output {}",
                output.id
            )));
        }
        match &output.produced_at {
            Some(op) if op.change == output.id.provider && operations.contains(op) => {}
            None if plan.change(&output.id.provider).is_none() => {}
            _ => {
                return Err(PlanError::refused(format!(
                    "{} needs its declared producing operation or an external producer",
                    output.id
                )));
            }
        }
    }
    let mut uses = BTreeSet::new();
    for usage in &input.uses {
        if !uses.insert(usage)
            || !outputs.contains(&usage.input)
            || !operations.contains(&usage.operation)
        {
            return Err(PlanError::refused(format!(
                "invalid or duplicate use of {} at {}",
                usage.input, usage.operation
            )));
        }
    }
    Ok(())
}

fn for_output<T: Clone>(values: &[T], id: &OutputId, key: impl Fn(&T) -> &OutputId) -> Vec<T> {
    values
        .iter()
        .filter(|value| key(value) == id)
        .cloned()
        .collect()
}

#[implements("FR-075-AC-30", "FR-081-AC-9")]
fn declarations(
    plan: &Plan,
    rules: &Rules,
    mut input: Input,
    revision: u64,
) -> Result<Vec<Edit>, PlanError> {
    validate_paths(plan, rules, &mut input.paths)?;
    validate_inputs(plan, &input)?;
    let mut edits = Vec::new();
    let paths: BTreeSet<_> = plan
        .handoffs
        .paths
        .iter()
        .chain(&input.paths)
        .map(|path| &path.change)
        .collect();
    for key in paths {
        let before = plan.handoffs.path(key);
        let after = input.paths.iter().find(|p| &p.change == key);
        if before != after {
            edits.push((
                Value::Path {
                    key: key.clone(),
                    value: before.cloned(),
                },
                Value::Path {
                    key: key.clone(),
                    value: after.cloned(),
                },
            ));
        }
    }
    let outputs: BTreeSet<_> = plan
        .handoffs
        .outputs
        .iter()
        .map(|out| &out.output.id)
        .chain(input.outputs.iter().map(|out| &out.id))
        .collect();
    for key in outputs {
        let before = plan.handoffs.output(key).cloned();
        let after = input.outputs.iter().find(|out| &out.id == key);
        let binding_changed = plan.handoffs.path(&key.provider)
            != input.paths.iter().find(|path| path.change == key.provider);
        if binding_changed || before.as_ref().map(|out| &out.output) != after {
            push_output_edits(plan, &mut edits, key, before, after, revision);
        }
        let old = for_output(&plan.handoffs.uses, key, |usage| &usage.input);
        let mut new = for_output(&input.uses, key, |usage| &usage.input);
        new.sort();
        if old != new {
            edits.push((
                Value::Uses {
                    key: key.clone(),
                    value: old,
                },
                Value::Uses {
                    key: key.clone(),
                    value: new,
                },
            ));
        }
    }
    replace_legacy(plan, &input, &mut edits)?;
    Ok(edits)
}

fn push_output_edits(
    plan: &Plan,
    edits: &mut Vec<Edit>,
    key: &OutputId,
    before: Option<Declaration>,
    after: Option<&Output>,
    revision: u64,
) {
    edits.push((
        Value::Output {
            key: key.clone(),
            value: before.map(Box::new),
        },
        Value::Output {
            key: key.clone(),
            value: after
                .cloned()
                .map(|output| Box::new(Declaration { output, revision })),
        },
    ));
    let old = for_output(&plan.handoffs.observations, key, |o| &o.claim.output);
    if !old.is_empty() {
        edits.push((
            Value::Observations {
                key: key.clone(),
                value: old,
            },
            Value::Observations {
                key: key.clone(),
                value: Vec::new(),
            },
        ));
    }
}

fn replace_legacy(plan: &Plan, input: &Input, edits: &mut Vec<Edit>) -> Result<(), PlanError> {
    let affected: BTreeSet<_> = input
        .replace_legacy
        .iter()
        .map(|replacement| &replacement.consumer)
        .collect();
    for consumer in affected {
        let before = plan
            .change(consumer)
            .and_then(|change| change.radius.clone());
        let mut radius = before.clone().unwrap_or_default();
        for replacement in input
            .replace_legacy
            .iter()
            .filter(|item| &item.consumer == consumer)
        {
            if !input.uses.iter().any(|usage| {
                usage.operation.change == *consumer && usage.input.provider == replacement.provider
            }) {
                return Err(PlanError::refused(format!(
                    "{consumer} has no named replacement for its wait on {}",
                    replacement.provider
                )));
            }
            radius.depends_on.retain(|dep| dep != &replacement.provider);
        }
        let after = (radius != Radius::default()).then(|| Box::new(radius));
        if before.as_ref() != after.as_deref() {
            edits.push((
                Value::Radius {
                    key: consumer.clone(),
                    value: before.map(Box::new),
                },
                Value::Radius {
                    key: consumer.clone(),
                    value: after,
                },
            ));
        }
    }
    Ok(())
}

#[implements("FR-075-AC-32")]
fn attest(plan: &Plan, issuer: &str, claim: Claim, at: i64) -> Result<Vec<Edit>, PlanError> {
    let key = claim.output.clone();
    let output = plan
        .handoffs
        .output(&key)
        .ok_or_else(|| PlanError::refused(format!("unknown output {key}")))?;
    let graph = Graph::new(plan, &plan.handoffs, None, at);
    if !scope_is_valid(&output.output.scope)
        || !graph.may_attest(&output.output, issuer)
        || output.revision != claim.revision
        || output.output.scope != claim.scope
        || claim.reference.trim().is_empty()
    {
        return Err(PlanError::refused(format!(
            "unverified issuer or mismatched observation for {key}"
        )));
    }
    let old = for_output(&plan.handoffs.observations, &key, |o| &o.claim.output);
    if old
        .iter()
        .any(|prior| prior.claim == claim && prior.issuer.eq_ignore_ascii_case(issuer))
    {
        return Ok(Vec::new());
    }
    if claim.expires_at_ms.is_some_and(|expiry| expiry <= at) {
        return Err(PlanError::refused(format!(
            "{key} observation already expired"
        )));
    }
    let mut new = old.clone();
    new.push(Observation {
        claim,
        issuer: issuer.to_owned(),
        at_ms: at,
        withdrawn: false,
    });
    Ok(vec![(
        Value::Observations {
            key: key.clone(),
            value: old,
        },
        Value::Observations { key, value: new },
    )])
}

fn revoke(plan: &Plan, issuer: &str, planner: bool, key: OutputId) -> Result<Vec<Edit>, PlanError> {
    let output = plan
        .handoffs
        .output(&key)
        .ok_or_else(|| PlanError::refused(format!("unknown output {key}")))?;
    if !planner && !output.output.issuer.eq_ignore_ascii_case(issuer) {
        return Err(PlanError::refused(format!(
            "{issuer} cannot withdraw {key}"
        )));
    }
    let old = for_output(&plan.handoffs.observations, &key, |o| &o.claim.output);
    let mut new = old.clone();
    for observation in &mut new {
        observation.withdrawn = true;
    }
    if old == new {
        return Ok(Vec::new());
    }
    Ok(vec![(
        Value::Observations {
            key: key.clone(),
            value: old,
        },
        Value::Observations { key, value: new },
    )])
}

fn journal(
    edits: Vec<Edit>,
    actor: &str,
    program: &str,
    at_ms: i64,
) -> Result<Vec<Event>, PlanError> {
    edits
        .into_iter()
        .map(|(before, after)| {
            let text = |value: &Value| {
                serde_json::to_string(value).map_err(|error| PlanError::refused(error.to_string()))
            };
            Ok(Event {
                command: JOURNAL.to_owned(),
                item: program.to_owned(),
                by: actor.to_owned(),
                at_ms,
                from: Some(text(&before)?),
                to: Some(text(&after)?),
                ..Event::default()
            })
        })
        .collect()
}

fn edit_time(store: &mut dyn ProgramStore, program: &str) -> Result<i64, PlanError> {
    use crate::factory::event::Payload;
    use crate::factory::log::FactoryLog;
    use crate::factory::model::ProgramId;

    let unavailable = |error: crate::factory::error::FactoryError| {
        PlanError::new(PlanCode::Store, error.to_string())
    };
    let id = ProgramId::new(program).map_err(unavailable)?;
    let events = FactoryLog::new(store, &id).read().map_err(unavailable)?;
    // Different hosts can write successive revisions. Keep their recorded intent in that
    // order if the second host's clock is behind the first.
    let prior = events
        .into_iter()
        .filter_map(|event| match &event.payload {
            Payload::PlanActivityRecorded(recorded) if is_activity(&recorded.activity) => {
                Some(recorded.activity.at_ms)
            }
            _ => None,
        })
        .max();
    let now = now_ms();
    Ok(prior.map_or(now, |at| now.max(at.saturating_add(1))))
}

#[derive(Serialize)]
struct Report<'a> {
    program: &'a str,
    revision: u64,
    at_ms: i64,
    lifecycle: Option<&'a str>,
    outputs: Vec<OutputRow<'a>>,
    projection: Projection,
}

#[derive(Serialize)]
struct OutputRow<'a> {
    declaration: &'a Declaration,
    observations: Vec<&'a Observation>,
    consumers: Vec<&'a Use>,
    downstream: Vec<Vec<super::Operation>>,
}

impl Command {
    #[implements("FR-075-AC-30", "FR-075-AC-31", "FR-075-AC-32")]
    pub(crate) fn run(
        &self,
        program: &ProgramDefinition,
        store: &mut dyn ProgramStore,
        rules: &Rules,
        revision: Option<u64>,
        json: bool,
    ) -> Result<(), PlanError> {
        if let Self::Show {
            provider,
            output,
            consumer,
        } = self
        {
            return show(
                program,
                rules,
                provider.as_deref(),
                output.as_deref(),
                consumer.as_deref(),
                json,
            );
        }
        let revision =
            revision.ok_or_else(|| PlanError::refused("pass --revision for a handoff write"))?;
        if revision != program.revision() {
            return Err(PlanError::new(
                PlanCode::StaleRevision,
                format!(
                    "{} is at revision {}, expected {revision}",
                    program.name(),
                    program.revision()
                ),
            ));
        }
        let actor = program_registry::caller_address().map_err(PlanError::refused)?;
        let planner = [
            program.scope().planner.as_ref(),
            program.scope().coordinator.as_ref(),
        ]
        .into_iter()
        .flatten()
        .any(|who| who.eq_ignore_ascii_case(&actor));
        let plan = &program.scope().plan;
        let at = edit_time(store, program.name())?;
        let edits = match self {
            Self::Set { file } if planner => {
                let next = revision
                    .checked_add(1)
                    .ok_or_else(|| PlanError::refused("program revision exhausted"))?;
                declarations(plan, rules, read(file)?, next)?
            }
            Self::Set { .. } => {
                return Err(PlanError::refused(
                    "only the verified program planner or coordinator can declare handoffs",
                ));
            }
            Self::Attest { file } => attest(plan, &actor, read(file)?, at)?,
            Self::Revoke { provider, output } => revoke(
                plan,
                &actor,
                planner,
                OutputId {
                    provider: provider.clone(),
                    output: output.clone(),
                },
            )?,
            Self::Show { .. } => return Err(PlanError::refused("show is read-only")),
        };
        let events = journal(edits, &actor, program.name(), at)?;
        let revision = if events.is_empty() {
            let current = program_registry::fetch(store, program.name())?;
            if current.revision() != revision {
                return Err(PlanError::new(
                    PlanCode::StaleRevision,
                    format!(
                        "{} is at revision {}, expected {revision}",
                        program.name(),
                        current.revision()
                    ),
                ));
            }
            revision
        } else {
            let write = Write {
                program: program.name(),
                command: JOURNAL,
                by: &actor,
                revision: Some(revision),
                events: true,
            };
            write_plan(store, rules, &write, |editor| {
                for event in &events {
                    apply_activity(&mut editor.plan, event, true);
                    editor.plan.history.push(event.clone());
                }
                Ok(())
            })?
            .revision
        };
        if json {
            println!(
                "{}",
                serde_json::json!({"program": program.name(), "revision": revision, "events": events})
            );
        } else {
            println!(
                "{} revision {revision}: {} handoff changes",
                program.name(),
                events.len()
            );
        }
        Ok(())
    }
}

fn show(
    program: &ProgramDefinition,
    rules: &Rules,
    provider: Option<&str>,
    output: Option<&str>,
    consumer: Option<&str>,
    json: bool,
) -> Result<(), PlanError> {
    let plan = &program.scope().plan;
    let lifecycle = rules.of(Kind::Change).ok().map(|kind| &kind.lifecycle);
    let at = now_ms();
    let graph = Graph::new(plan, &plan.handoffs, lifecycle, at);
    let mut projection = graph.projection();
    if let Some(consumer) = consumer {
        projection
            .operations
            .retain(|row| row.operation.change == consumer);
    }
    let outputs = plan
        .handoffs
        .outputs
        .iter()
        .filter(|decl| {
            provider.is_none_or(|provider| provider == decl.output.id.provider)
                && output.is_none_or(|output| output == decl.output.id.output)
        })
        .filter_map(|declaration| {
            let consumers: Vec<_> = plan
                .handoffs
                .uses
                .iter()
                .filter(|usage| usage.input == declaration.output.id)
                .collect();
            let downstream = graph.downstream(&declaration.output.id);
            if consumer.is_some_and(|consumer| {
                !downstream
                    .iter()
                    .any(|path| path.last().is_some_and(|op| op.change == consumer))
            }) {
                return None;
            }
            let observations = plan
                .handoffs
                .observations
                .iter()
                .filter(|observation| observation.claim.output == declaration.output.id)
                .collect();
            Some(OutputRow {
                declaration,
                observations,
                consumers,
                downstream,
            })
        })
        .collect();
    let report = Report {
        program: program.name(),
        revision: program.revision(),
        at_ms: at,
        lifecycle: lifecycle.map(|life| life.fingerprint()),
        outputs,
        projection,
    };
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report)
                .map_err(|error| PlanError::refused(error.to_string()))?
        );
    } else {
        println!("{} revision {}", report.program, report.revision);
        if let Some(lifecycle) = report.lifecycle {
            println!("Lifecycle identity {lifecycle}");
        }
        for row in report.outputs {
            println!(
                "{} at revision {} supplied by {} ({:?})",
                row.declaration.output.id,
                row.declaration.revision,
                row.declaration.output.owner,
                row.declaration.output.scope
            );
            for usage in row.consumers {
                println!("  required at {}", usage.operation);
            }
            for path in row.downstream {
                println!(
                    "  affected {}",
                    path.iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(" → ")
                );
            }
        }
        for row in report.projection.operations {
            let state = match (row.completed, row.wave) {
                (true, _) => "recorded complete".to_owned(),
                (_, Some(wave)) if row.holds.is_empty() => {
                    format!("wave {wave}; handoffs available")
                }
                (_, Some(wave)) => format!("wave {wave}; held"),
                _ => "unplaced".to_owned(),
            };
            println!("{} · {state}", row.operation);
            for hold in row.holds {
                println!("  {hold}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
