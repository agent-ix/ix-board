// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use clap::Subcommand;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use super::{
    Claim, Declaration, ForwardPath, Graph, Observation, OperationSubject, Output, OutputId,
    Projection, Scope, Use,
    bindings::{Bindings, Effect},
};
use crate::{
    factory::model::{
        Timestamp,
        handoff::{DeliveryWave, Environment, EvidenceSource, Reservation, ResourceNeed, Window},
    },
    plan::{
        PlanCode, PlanError,
        cli::{Write, write_plan},
        delivery,
        document::{Batch, Event, Kind, Plan, Radius, Status},
        rules::Rules,
    },
    program_registry::{self, ProgramDefinition},
    program_store::ProgramStore,
    work_scope::now_ms,
};

const JOURNAL: &str = "handoff edit";

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Replace named handoff declarations from a JSON document.
    Set {
        file: PathBuf,
        /// Upgrade this program after its log readers support the operation model.
        #[arg(long)]
        operation_model: bool,
    },
    /// Attest the exact output in a JSON observation using the caller's verified identity.
    Attest { file: PathBuf },
    /// Withdraw current observations of an output.
    Revoke { provider: String, output: String },
    /// Confirm an environment window from its approved booking source.
    Book { file: PathBuf },
    /// Withdraw a window as its approved environment owner.
    WithdrawBooking { booking: String },
    /// Inspect declarations, their consumers and operation decisions.
    Show {
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        output: Option<String>,
        #[arg(long)]
        consumer: Option<String>,
    },
    /// Answer one host-pinned protected runtime whether an operation's named inputs are met.
    #[cfg(target_os = "linux")]
    #[command(hide = true)]
    ProtectedProvider {
        /// Owner-only JSON file defining the socket, runtime peer and scope.
        #[arg(long)]
        config: PathBuf,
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
    #[serde(default)]
    waves: Option<Vec<DeliveryWave>>,
    #[serde(default)]
    environments: Option<Vec<Environment>>,
    #[serde(default)]
    resource_needs: Option<Vec<ResourceNeed>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplaceLegacy {
    consumer: String,
    provider: String,
}

/// Reversible intent, one field per entry to preserve the log's event size limit.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "record", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Value {
    OperationModel {
        enabled: bool,
    },
    Admission {
        operation: super::Operation,
        admitted: bool,
    },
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
    Waves {
        value: Vec<DeliveryWave>,
    },
    Environments {
        value: Vec<Environment>,
    },
    ResourceNeeds {
        value: Vec<ResourceNeed>,
    },
    Reservation {
        booking: String,
        value: Option<Box<Reservation>>,
    },
    Deliverable {
        key: String,
        value: Option<Box<delivery::Deliverable>>,
    },
    Delivers {
        key: String,
        value: Vec<delivery::Delivers>,
    },
    TicketDelivery {
        key: String,
        value: Option<Box<delivery::TicketDelivery>>,
        delivers: Vec<delivery::Delivers>,
        needs: Vec<delivery::Need>,
    },
    DependencyEdge {
        key: String,
        value: Option<Box<delivery::DependencyEdge>>,
    },
    ReasonKinds {
        key: String,
        value: Vec<delivery::ReasonKind>,
    },
    Needs {
        key: String,
        value: Vec<delivery::Need>,
    },
    Milestone {
        key: String,
        value: Option<Box<delivery::Milestone>>,
    },
    Target {
        key: String,
        value: Option<Box<delivery::Target>>,
    },
    Marks {
        key: String,
        value: Vec<delivery::Mark>,
    },
}

/// Puts `value` in place of the entries of `list` with the key, keeping the list in key order.
fn replace<T>(
    list: &mut Vec<T>,
    key: &str,
    value: impl IntoIterator<Item = T>,
    read: fn(&T) -> &String,
) {
    list.retain(|entry| read(entry) != key);
    let at = list
        .iter()
        .position(|entry| read(entry).as_str() > key)
        .unwrap_or(list.len());
    list.splice(at..at, value);
}

/// A record before and after.
pub(crate) type Edit = (Value, Value);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BatchTopology {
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
    pub(crate) fn apply(self, plan: &mut Plan) {
        let delivery = &mut plan.delivery;
        let handoffs = &mut plan.handoffs;
        match self {
            Self::Deliverable { key, value } => {
                replace(&mut delivery.deliverables, &key, value.map(|v| *v), |d| {
                    &d.name
                });
            }
            Self::Delivers { key, value } => {
                replace(&mut delivery.delivers, &key, value, |d| &d.ticket);
            }
            Self::TicketDelivery {
                key,
                value,
                delivers,
                needs,
            } => {
                replace(
                    &mut delivery.ticket_delivery,
                    &key,
                    value.map(|v| *v),
                    |row| &row.ticket,
                );
                replace(&mut delivery.delivers, &key, delivers, |row| &row.ticket);
                replace(&mut delivery.needs, &key, needs, |row| &row.ticket);
            }
            Self::DependencyEdge { key, value } => replace(
                &mut delivery.dependency_edges,
                &key,
                value.map(|v| *v),
                |row| &row.id,
            ),
            Self::ReasonKinds { key, value } => {
                replace(&mut delivery.reason_kinds, &key, value, |kind| &kind.id)
            }
            Self::Needs { key, value } => replace(&mut delivery.needs, &key, value, |n| &n.ticket),
            Self::Milestone { key, value } => {
                replace(&mut delivery.milestones, &key, value.map(|v| *v), |m| {
                    &m.name
                });
            }
            Self::Target { key, value } => {
                replace(&mut delivery.targets, &key, value.map(|v| *v), |t| &t.name);
            }
            Self::Marks { key, value } => {
                replace(&mut delivery.marks, &key, value, |m| &m.deliverable);
            }
            Self::OperationModel { enabled } => handoffs.operation_model = enabled,
            Self::Admission {
                operation,
                admitted,
            } => {
                handoffs.admitted.retain(|entry| *entry != operation);
                handoffs.admitted.extend(admitted.then_some(operation));
                handoffs.admitted.sort();
            }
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
            Self::Waves { value } => handoffs.waves = value,
            Self::Environments { value } => handoffs.environments = value,
            Self::ResourceNeeds { value } => handoffs.resource_needs = value,
            Self::Reservation { booking, value } => {
                handoffs
                    .reservations
                    .retain(|current| current.window.booking != booking);
                handoffs.reservations.extend(value.map(|item| *item));
                handoffs
                    .reservations
                    .sort_by(|a, b| a.window.booking.cmp(&b.window.booking));
            }
        }
    }
}

pub(crate) fn is_activity(event: &Event) -> bool {
    event.command == JOURNAL
}

pub(crate) fn typed_activity(
    event: &Event,
    revision: u64,
) -> Result<crate::factory::event::HandoffRecorded, crate::factory::error::FactoryError> {
    use crate::factory::error::{FactoryError, FactoryErrorCode};
    let read = |text: Option<&str>| {
        text.and_then(|text| serde_json::from_str(text).ok())
            .ok_or_else(|| {
                FactoryError::new(FactoryErrorCode::Payload, "invalid handoff journal record")
            })
    };
    Ok(crate::factory::event::HandoffRecorded {
        revision,
        issuer: event.by.clone(),
        before: read(event.from.as_deref())?,
        after: read(event.to.as_deref())?,
    })
}

#[implements("FR-075-AC-31", "FR-088-AC-25", "FR-097-AC-9")]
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
    for operation in after
        .handoffs
        .admitted
        .iter()
        .filter(|operation| !before.handoffs.admitted.contains(operation))
    {
        edits.push((
            Value::Admission {
                operation: operation.clone(),
                admitted: false,
            },
            Value::Admission {
                operation: operation.clone(),
                admitted: true,
            },
        ));
    }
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
    let change_bindings = plan
        .handoffs
        .operation_model
        .then(|| {
            rules
                .of(Kind::Change)
                .ok()
                .and_then(|kind| Bindings::load(kind).ok())
        })
        .flatten();
    let bindings = paths
        .iter()
        .any(|path| !path.admissions.is_empty())
        .then(|| {
            Bindings::load(rules.of(Kind::Batch)?)
                .map_err(|reason| PlanError::new(PlanCode::Handoff, reason))
        })
        .transpose()?;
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
        if path
            .change_binding_revision
            .as_ref()
            .is_some_and(|expected| {
                change_bindings
                    .as_ref()
                    .is_none_or(|bindings| &bindings.revision != expected)
            })
        {
            return Err(PlanError::refused(format!(
                "{} change binding changed",
                path.change
            )));
        }
        path.change_binding_revision = change_bindings
            .as_ref()
            .map(|bindings| bindings.revision.clone());
        let mut from = lifecycle.start();
        let mut states = BTreeSet::from([from]);
        for op in &path.operations {
            if !op.subject.is_change()
                || op.change != path.change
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
        if !path.admissions.is_empty() {
            let bindings = bindings.as_ref().expect("admissions require bindings");
            if path
                .admission_revision
                .as_ref()
                .is_some_and(|revision| revision != &bindings.revision)
            {
                return Err(PlanError::refused(format!(
                    "{} admission binding changed",
                    path.change
                )));
            }
            let mut seen = BTreeSet::new();
            for op in &path.admissions {
                if op.change != path.change
                    || op.subject != OperationSubject::BatchMember
                    || !seen.insert(op)
                    || bindings.matching(op).is_none()
                {
                    return Err(PlanError::refused(format!("invalid batch admission {op}")));
                }
            }
            path.admission_revision = Some(bindings.revision.clone());
        } else if path.admission_revision.is_some() {
            return Err(PlanError::refused(
                "admission revision has no batch operation",
            ));
        }
    }
    Ok(())
}

fn validate_inputs(plan: &Plan, rules: &Rules, input: &Input) -> Result<(), PlanError> {
    let operations: BTreeSet<_> = input
        .paths
        .iter()
        .flat_map(ForwardPath::all_operations)
        .collect();
    let batch = input
        .uses
        .iter()
        .any(|usage| !usage.operation.subject.is_change())
        .then(|| {
            Bindings::load(rules.of(Kind::Batch)?)
                .map_err(|reason| PlanError::new(PlanCode::Handoff, reason))
        })
        .transpose()?;
    let changes = (plan.handoffs.operation_model
        && input
            .uses
            .iter()
            .any(|usage| usage.operation.subject.is_change()))
    .then(|| {
        rules.of(Kind::Change).and_then(|kind| {
            Bindings::load(kind).map_err(|reason| PlanError::new(PlanCode::Handoff, reason))
        })
    })
    .transpose()?;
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
        let bindings = if usage.operation.subject.is_change() {
            changes.as_ref()
        } else {
            batch.as_ref()
        };
        if let Some(bindings) = bindings {
            let allowed = bindings.matching(&usage.operation).is_some_and(|binding| {
                input
                    .outputs
                    .iter()
                    .any(|output| output.id == usage.input && binding.accepts(&output.scope))
            });
            if !allowed {
                return Err(PlanError::refused(format!(
                    "{} has an incompatible input kind",
                    usage.operation
                )));
            }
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
    if !plan.handoffs.operation_model
        && (input.waves.is_some()
            || input.environments.is_some()
            || input.resource_needs.is_some()
            || input.paths.iter().any(|path| {
                !path.admissions.is_empty()
                    || path.change_binding_revision.is_some()
                    || path.admission_revision.is_some()
            }))
    {
        return Err(PlanError::refused(
            "enable the operation model on plan handoff set first",
        ));
    }
    add_code_admission_alternatives(rules, &mut input)?;
    validate_paths(plan, rules, &mut input.paths)?;
    validate_inputs(plan, rules, &input)?;
    let mut edits = Vec::new();
    planning_records(plan, &input, &mut edits)?;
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

#[implements("FR-089-AC-9", "FR-075-AC-33")]
fn add_code_admission_alternatives(rules: &Rules, input: &mut Input) -> Result<(), PlanError> {
    if !input
        .uses
        .iter()
        .any(|usage| !usage.operation.subject.is_change())
    {
        return Ok(());
    }
    let bindings = Bindings::load(rules.of(Kind::Batch)?)
        .map_err(|reason| PlanError::new(PlanCode::Handoff, reason))?;
    let stage = serde_json::json!({"stage":"code"});
    let uses = input.uses.clone();
    for usage in uses {
        if usage.operation.subject.is_change()
            || !bindings
                .matching(&usage.operation)
                .is_some_and(|binding| binding.triggered("plan.dispatch_recorded", &stage))
        {
            continue;
        }
        let path = input
            .paths
            .iter_mut()
            .find(|path| path.change == usage.operation.change)
            .ok_or_else(|| PlanError::refused("member admission needs its ticket path"))?;
        for binding in bindings
            .for_effect(Effect::Dispatch, OperationSubject::BatchMember)
            .filter(|binding| binding.triggered("plan.dispatch_recorded", &stage))
        {
            let operation = binding.operation(&path.change);
            if !path.admissions.contains(&operation) {
                path.admissions.push(operation.clone());
            }
            let use_at = Use {
                input: usage.input.clone(),
                operation,
            };
            if !input.uses.contains(&use_at) {
                input.uses.push(use_at);
            }
        }
    }
    Ok(())
}

fn planning_records(plan: &Plan, input: &Input, edits: &mut Vec<Edit>) -> Result<(), PlanError> {
    let handoffs = &plan.handoffs;
    if let Some(waves) = &input.waves {
        let mut ids = BTreeSet::new();
        let mut order = BTreeSet::new();
        let mut tickets = BTreeSet::new();
        for wave in waves {
            if !ids.insert(&wave.id)
                || !order.insert(wave.order)
                || !exact(&[&wave.name, &wave.purpose, &wave.milestone])
                || wave
                    .members
                    .iter()
                    .any(|ticket| plan.change(ticket.as_str()).is_none() || !tickets.insert(ticket))
            {
                return Err(PlanError::refused(format!(
                    "invalid delivery wave {}",
                    wave.id
                )));
            }
        }
        if waves != &handoffs.waves {
            edits.push((
                Value::Waves {
                    value: handoffs.waves.clone(),
                },
                Value::Waves {
                    value: waves.clone(),
                },
            ));
        }
    }
    let environments = input
        .environments
        .as_ref()
        .unwrap_or(&handoffs.environments);
    let needs = input
        .resource_needs
        .as_ref()
        .unwrap_or(&handoffs.resource_needs);
    let operations: BTreeSet<_> = input
        .paths
        .iter()
        .flat_map(ForwardPath::all_operations)
        .collect();
    let mut resources = BTreeSet::new();
    if environments.iter().any(|entry| {
        !resources.insert(&entry.id)
            || !crate::relay_address::is_valid(&entry.owner)
            || !exact(&[&entry.source])
    }) {
        return Err(PlanError::refused("invalid environment owner or source"));
    }
    let mut unique_needs = BTreeSet::new();
    if needs.iter().any(|need| {
        !resources.contains(&need.resource)
            || !operations.contains(&need.operation)
            || !unique_needs.insert((&need.operation, &need.resource))
    }) {
        return Err(PlanError::refused("invalid operation resource requirement"));
    }
    if handoffs.reservations.iter().any(|booking| {
        booking.withdrawn_at.is_none()
            && (!needs.contains(&booking.window.need)
                || !environments.iter().any(|resource| {
                    resource.id == booking.window.need.resource
                        && resource.owner.eq_ignore_ascii_case(&booking.owner)
                        && resource.source == booking.window.source
                }))
    }) {
        return Err(PlanError::refused(
            "withdraw the confirmed window before changing its requirement or source",
        ));
    }
    if environments != &handoffs.environments {
        edits.push((
            Value::Environments {
                value: handoffs.environments.clone(),
            },
            Value::Environments {
                value: environments.clone(),
            },
        ));
    }
    if needs != &handoffs.resource_needs {
        edits.push((
            Value::ResourceNeeds {
                value: handoffs.resource_needs.clone(),
            },
            Value::ResourceNeeds {
                value: needs.clone(),
            },
        ));
    }
    Ok(())
}

fn booking(
    plan: &Plan,
    issuer: &str,
    key: String,
    window: Option<Window>,
    at_ms: i64,
) -> Result<Vec<Edit>, PlanError> {
    let at =
        Timestamp::from_millis(at_ms).map_err(|error| PlanError::refused(error.to_string()))?;
    let handoffs = &plan.handoffs;
    let old = handoffs
        .reservations
        .iter()
        .find(|entry| entry.window.booking == key);
    let updated = if let Some(window) = window {
        if !exact(&[&key])
            || window.from >= window.until
            || window.until <= at
            || window.observed_at > at
            || !handoffs.resource_needs.contains(&window.need)
            || !handoffs.environments.iter().any(|resource| {
                resource.id == window.need.resource
                    && resource.owner.eq_ignore_ascii_case(issuer)
                    && resource.source == window.source
            })
        {
            return Err(PlanError::refused("unverified booking or invalid window"));
        }
        if let Some(old) = old {
            if old.withdrawn_at.is_none() && old.window == window {
                return Ok(Vec::new());
            }
            return Err(PlanError::refused("booking reference already recorded"));
        }
        if handoffs.reservations.iter().any(|entry| {
            entry.withdrawn_at.is_none()
                && entry.window.need.resource == window.need.resource
                && entry.window.from < window.until
                && window.from < entry.window.until
        }) {
            return Err(PlanError::refused(
                "exclusive environment already booked for part of that window",
            ));
        }
        Reservation {
            window,
            owner: issuer.to_owned(),
            recorded_at: at,
            withdrawn_at: None,
        }
    } else {
        let mut previous = old
            .cloned()
            .ok_or_else(|| PlanError::refused("unknown booking"))?;
        if !previous.owner.eq_ignore_ascii_case(issuer) {
            return Err(PlanError::refused(
                "only the environment owner can withdraw its booking",
            ));
        }
        if previous.withdrawn_at.is_some() {
            return Ok(Vec::new());
        }
        previous.withdrawn_at = Some(at);
        previous
    };
    Ok(vec![(
        Value::Reservation {
            booking: key.clone(),
            value: old.cloned().map(Box::new),
        },
        Value::Reservation {
            booking: key,
            value: Some(Box::new(updated)),
        },
    )])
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
        || claim.occurred_at.is_some_and(|when| when.millis() > at)
        || !source_matches(&claim)
        || (claim.source.is_none() || claim.occurred_at.is_none())
            && plan.handoffs.requires_provenance(&key)
        || !plan.handoffs.operation_model && (claim.source.is_some() || claim.occurred_at.is_some())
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

pub(super) fn source_matches(claim: &Claim) -> bool {
    match (&claim.scope, &claim.source) {
        (_, None) => true,
        (Scope::AgreedInterface { .. }, Some(EvidenceSource::Decision { record })) => {
            exact(&[record])
        }
        (
            Scope::LandedCode {
                repository,
                revision,
                ..
            },
            Some(EvidenceSource::Repository {
                pull_request,
                revision: landed,
            }),
        ) => {
            pull_request.number > 0
                && pull_request.repository.as_str() == repository
                && landed.as_str() == revision
        }
        (
            Scope::WitnessedProof { case, .. },
            Some(EvidenceSource::Case {
                case: source,
                revision,
                generation,
                record,
            }),
        ) => source.as_str() == case && *revision > 0 && *generation > 0 && exact(&[record]),
        _ => false,
    }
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

/// The plan events of `edits`, each naming its record before and after.
pub(crate) fn journal(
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
    use crate::factory::{event::Payload, log::FactoryLog, model::ProgramId};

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
            Payload::PlanHandoffRecorded(_) => event.event_time.map(Timestamp::millis),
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
            Self::Set {
                file,
                operation_model,
            } if planner => {
                let next = revision
                    .checked_add(1)
                    .ok_or_else(|| PlanError::refused("program revision exhausted"))?;
                if *operation_model && !plan.handoffs.operation_model {
                    let mut upgraded = plan.clone();
                    upgraded.handoffs.operation_model = true;
                    let mut edits = declarations(&upgraded, rules, read(file)?, next)?;
                    edits.insert(
                        0,
                        (
                            Value::OperationModel { enabled: false },
                            Value::OperationModel { enabled: true },
                        ),
                    );
                    edits
                } else {
                    declarations(plan, rules, read(file)?, next)?
                }
            }
            Self::Set { .. } => {
                return Err(PlanError::refused(
                    "only the verified program planner or coordinator can declare handoffs",
                ));
            }
            Self::Attest { file } => attest(plan, &actor, read(file)?, at)?,
            Self::Book { file } => {
                let window: Window = read(file)?;
                if window.program.as_str() != program.name() {
                    return Err(PlanError::refused("booking belongs to a different program"));
                }
                booking(plan, &actor, window.booking.clone(), Some(window), at)?
            }
            Self::WithdrawBooking { booking: key } => booking(plan, &actor, key.clone(), None, at)?,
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
            #[cfg(target_os = "linux")]
            Self::ProtectedProvider { .. } => {
                return Err(PlanError::refused("the protected provider is read-only"));
            }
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
    let graph = Graph::new(plan, &plan.handoffs, lifecycle, at)
        .with_admissions(rules.of(Kind::Batch).ok(), rules.of(Kind::Change).ok());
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
