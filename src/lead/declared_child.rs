// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Authenticated declarations for direct code-lead children.
//!
//! The dispatch envelope is data in Codex's native spawn message. Only the
//! exact parent session, turn and tool call can reserve and complete it; ticket
//! attribution never comes from a child's task prose or working directory.

use std::{
    collections::BTreeSet,
    io::{Read, Seek, SeekFrom},
    path::Path,
    time::Duration,
};

use ix_trace_rs::implements;
use relay_core::CodexWakeChildGuard;
use relay_work_wire::{AssignmentEpochs, Binding, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    epochs::{AssignmentRevision, Epochs},
    native,
};
use crate::{agents::lead_eval::NativeChildHookCaller, program_registry};

#[cfg(test)]
#[path = "../../tests/support/relay.rs"]
mod test_relay;

const FORMAT: &str = "aidlc-child-dispatch/1";
const MAX_HOOK_BYTES: usize = 128 * 1024;
const MAX_MESSAGE_BYTES: usize = 32 * 1024;
const MAX_TASK_BYTES: usize = 24 * 1024;
const MAX_TRANSCRIPT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_BINDINGS: usize = 512;
const RECORD_TTL_SECONDS: usize = 7 * 24 * 60 * 60;

pub(super) mod callback;
pub(super) mod coverage;
mod journal;
mod store;

/// The bounded declaration passed to a native `spawn_agent` call.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    /// One ticket assigned to one child.
    Delivery,
    /// A declared audit over a unique subset of current tickets.
    Audit,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Dispatch {
    kind: Kind,
    tickets: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    format: String,
    kind: Kind,
    tickets: Vec<String>,
    /// Free task instructions are deliberately separate from the typed facts.
    task: String,
}

#[derive(Clone, Debug, Deserialize)]
struct HookEvent {
    hook_event_name: String,
    session_id: String,
    turn_id: String,
    tool_use_id: String,
    tool_name: String,
    tool_input: Option<SpawnInput>,
    tool_response: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpawnInput {
    message: String,
    task_name: Option<String>,
    agent_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpawnReceipt {
    agent_id: String,
    nickname: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Parent {
    program: String,
    binding: Binding,
    assignment: AssignmentRevision,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Call {
    session_id: String,
    turn_id: String,
    tool_use_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Prepared {
    schema: u8,
    parent: Parent,
    call: Call,
    dispatch: Dispatch,
    envelope_sha256: String,
}

/// A ticket set bound to one exact direct child of a verified lead session.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeclaredBinding {
    schema: u8,
    parent: Parent,
    /// Exact native child UUID returned by `spawn_agent` or observed in repair.
    pub(crate) child_id: String,
    /// Delivery or audit intent from the typed declaration.
    pub(crate) kind: Kind,
    /// Complete normalized scope subset owned by this child.
    pub(crate) tickets: Vec<String>,
    source: Source,
    /// Paired native hook identity. Repairs have no fabricated call receipt.
    call: Option<Call>,
    envelope_sha256: String,
    committed_at_ms: i64,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    NativeSpawn,
    DeclaredRepair,
}

/// Complete view for one current verified native child inventory.
#[derive(Clone, Debug, Default)]
pub(crate) struct Projection {
    pub(crate) bindings: Vec<DeclaredBinding>,
    pub(super) terminal_bindings: Vec<DeclaredBinding>,
    /// Exact active direct worker IDs that lack a valid current declaration.
    pub(crate) unbound_child_ids: Vec<String>,
    /// Protected occupancy includes live children whose ticket bindings remain provisional.
    pub(super) occupied_slots: Option<usize>,
    pub(super) provisional: bool,
    pub(super) fence: Option<JournalFence>,
}

#[derive(Clone, Debug)]
pub(crate) struct JournalFence {
    cut: store::Cut,
    parent: Parent,
}

/// Bounded diagnostic for a protected journal observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum ObservationError {
    #[error("{0}")]
    Unavailable(&'static str),
    #[error("protected child journal coverage is missing")]
    Missing,
    #[error("protected child journal is malformed")]
    Malformed,
    #[error("protected child journal has an unresolved native operation")]
    Pending,
    #[error("protected child journal contains conflicting evidence")]
    Conflict,
    #[error("protected child journal version {0} is unsupported")]
    Unsupported(u64),
}

impl From<&'static str> for ObservationError {
    fn from(reason: &'static str) -> Self {
        Self::Unavailable(reason)
    }
}

impl From<ObservationError> for String {
    fn from(error: ObservationError) -> Self {
        error.to_string()
    }
}

impl From<journal::Error> for ObservationError {
    fn from(error: journal::Error) -> Self {
        match error {
            journal::Error::Malformed => Self::Malformed,
            journal::Error::Pending => Self::Pending,
            journal::Error::Conflict | journal::Error::Replay => Self::Conflict,
            journal::Error::Unsupported(version) => Self::Unsupported(version),
            journal::Error::Capacity => {
                Self::Unavailable("protected child journal capacity exhausted")
            }
        }
    }
}

#[cfg(test)]
pub(super) fn encode_empty_wake_journal_fixture(
    program: &str,
    binding: &Binding,
    hook_digest: &str,
) -> Result<String, String> {
    journal::Journal::new(journal::Coverage {
        program: program.to_owned(),
        binding: binding.clone(),
        hook_digest: hook_digest.to_owned(),
        established_at_ms: 1,
    })
    .encode()
    .map_err(|error| error.to_string())
}

#[cfg(test)]
pub(super) fn encode_occupied_wake_journal_fixture(
    program: &str,
    binding: &Binding,
    assignment: &AssignmentRevision,
    hook_digest: &str,
) -> String {
    let raw = encode_empty_wake_journal_fixture(program, binding, hook_digest).unwrap();
    let mut journal = journal::Journal::decode(&raw).unwrap();
    let parent = Parent {
        program: program.to_owned(),
        binding: binding.clone(),
        assignment: assignment.clone(),
    };
    let call = Call {
        session_id: binding.session.clone(),
        turn_id: "turn".into(),
        tool_use_id: "spawn".into(),
    };
    let operation = journal::Operation::Spawn {
        dispatch: Dispatch {
            kind: Kind::Delivery,
            tickets: assignment.tickets.keys().cloned().collect(),
        },
        envelope_digest: "b".repeat(64),
    };
    journal
        .reserve(parent.clone(), call.clone(), operation.clone(), 2)
        .unwrap();
    journal
        .complete(
            &parent,
            &call,
            &operation,
            journal::Observation {
                outcome: journal::Outcome::Spawned {
                    child: "00000000-0000-4000-8000-000000000002".into(),
                },
                observed_at_ms: 3,
            },
        )
        .unwrap();
    journal.encode().unwrap()
}

#[cfg(test)]
pub(super) fn load_wake_fence_fixture(
    connection: &mut redis::Connection,
    prefix: &str,
    program: &str,
    binding: &Binding,
    assignment: &AssignmentRevision,
    hook_digest: &str,
) -> Result<JournalFence, ObservationError> {
    let cut = store::load(connection, prefix, program, binding, hook_digest)?;
    Ok(JournalFence {
        cut,
        parent: Parent {
            program: program.to_owned(),
            binding: binding.clone(),
            assignment: assignment.clone(),
        },
    })
}

pub(super) fn verify_empty_journal(
    conn: &mut redis::Connection,
    prefix: &str,
    program: &str,
    binding: &Binding,
) -> Result<(), &'static str> {
    let role = coverage::role(program, binding)
        .map_err(|_| "verified native child role is unavailable")?;
    let cut = store::load(conn, prefix, program, binding, &role.digest)
        .map_err(|_| "protected native child journal is unavailable")?;
    if !cut
        .journal
        .occupancy()
        .map_err(|_| "protected child journal is pending or conflicting")?
        .is_empty()
    {
        return Err("protected child journal has a live child");
    }
    Ok(())
}

#[implements("FR-057-AC-30")]
pub(super) fn occupancy(program: &str, binding: &Binding) -> Result<usize, ObservationError> {
    let role = coverage::role(program, binding)
        .map_err(|_| "protected child Fleet role is unavailable")?;
    let (prefix, mut conn) = connect()?;
    let cut = store::load(&mut conn, &prefix, program, binding, &role.digest)?;
    Ok(cut.occupancy()?.len())
}

impl JournalFence {
    /// Qualify this cut as known empty for its current parent and assignment.
    #[implements("FR-058-AC-2", "FR-058-AC-5")]
    pub(super) fn verify_empty_for(
        &self,
        program: &str,
        binding: &Binding,
        assignment: &AssignmentRevision,
    ) -> Result<(), &'static str> {
        if self.parent.program != program
            || &self.parent.binding != binding
            || &self.parent.assignment != assignment
        {
            return Err("protected child wake journal does not match the current assignment");
        }
        if !self
            .cut
            .journal
            .occupancy()
            .map_err(|_| "protected child wake journal is pending or conflicting")?
            .is_empty()
        {
            return Err("protected child wake journal has a live child");
        }
        Ok(())
    }

    /// Use the cut's exact bytes only for its current parent and assignment.
    #[implements("FR-058-AC-2", "FR-058-AC-5")]
    pub(super) fn with_wake_guard<T>(
        &self,
        program: &str,
        binding: &Binding,
        assignment: &AssignmentRevision,
        effect: impl FnOnce(CodexWakeChildGuard<'_>) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        self.verify_empty_for(program, binding, assignment)?;
        let scope = AssignmentEpochs {
            revision: assignment.revision.clone(),
            set_at_ms: assignment.set_at_ms,
            tickets: assignment.tickets.clone(),
        };
        effect(CodexWakeChildGuard {
            journal_json: self.cut.raw(),
            scope: &scope,
        })
    }

    #[implements("FR-057-AC-31")]
    pub(crate) fn watch(
        &self,
        connection: &mut redis::Connection,
        prefix: &str,
        program_revision: u64,
    ) -> Result<(), &'static str> {
        let key = format!("{prefix}program:{}", self.parent.program);
        redis::cmd("WATCH")
            .arg(&key)
            .exec(connection)
            .map_err(|_| "protected child Stop program authority is unavailable")?;
        let revision: Option<u64> = redis::cmd("HGET")
            .arg(key)
            .arg("revision")
            .query(connection)
            .map_err(|_| "protected child Stop program authority is unavailable")?;
        if revision != Some(program_revision) {
            return Err("protected child Stop program authority changed");
        }
        self.cut.watch(connection, prefix, &self.parent)
    }
}

impl Projection {
    pub(crate) fn binding_for(&self, child_id: &str) -> Option<&DeclaredBinding> {
        self.bindings
            .iter()
            .chain(&self.terminal_bindings)
            .find(|binding| binding.child_id == child_id)
    }
}

/// Dispatch a managed hook invocation from stdin to its PRE or POST phase.
pub(super) fn handle_hook(
    program: &str,
    work: &Snapshot,
    epochs: &Epochs,
    callback: &NativeChildHookCaller,
    raw_event: &[u8],
) -> Result<Value, &'static str> {
    let event = parse_hook(raw_event)?;
    match event.hook_event_name.as_str() {
        "PreToolUse" => prepare(program, work, epochs, callback, raw_event),
        "PostToolUse" => complete(program, work, epochs, callback, raw_event).and_then(|binding| {
            serde_json::to_value(binding).map_err(|_| "declared child binding serialization failed")
        }),
        _ => Err("expected a native spawn PreToolUse or PostToolUse event"),
    }
}

/// Validate and reserve a native PreToolUse spawn call.
///
/// The raw input must be the event passed by the managed native hook. The
/// function rereads the verified role rollout and checks that the exact call
/// already exists in the active parent turn before reserving it.
#[implements("FR-057-AC-22")]
pub(super) fn prepare(
    program: &str,
    work: &Snapshot,
    epochs: &Epochs,
    callback: &NativeChildHookCaller,
    raw_event: &[u8],
) -> Result<Value, &'static str> {
    let event = parse_hook(raw_event)?;
    if event.hook_event_name != "PreToolUse" {
        return Err("expected a native PreToolUse event");
    }
    let message = spawn_input(&event)?;
    let (parent, scope_tickets) = verified_parent(program, work, epochs, true)?;
    let call = call_from(&event, work)?;
    let (dispatch, envelope_sha256) = parse_envelope(message, &scope_tickets)?;
    verify_parent_call(work, &call, message, None, true)?;
    let prepared = Prepared {
        schema: 1,
        parent,
        call,
        dispatch,
        envelope_sha256,
    };
    let (prefix, mut conn) = connect()?;
    callback.check_current()?;
    reserve(&mut conn, &prefix, &prepared)?;
    Ok(json!({"reserved":true,"envelope_sha256":prepared.envelope_sha256}))
}

/// Complete a paired native PostToolUse call and atomically store its full ticket set.
#[implements("FR-057-AC-22")]
pub(super) fn complete(
    program: &str,
    work: &Snapshot,
    epochs: &Epochs,
    callback: &NativeChildHookCaller,
    raw_event: &[u8],
) -> Result<DeclaredBinding, &'static str> {
    let event = parse_hook(raw_event)?;
    if event.hook_event_name != "PostToolUse" {
        return Err("expected a native PostToolUse event");
    }
    let message = spawn_input(&event)?;
    let output = event
        .tool_response
        .as_deref()
        .ok_or("native spawn response is missing")?;
    let (parent, scope_tickets) = verified_parent(program, work, epochs, true)?;
    let call = call_from(&event, work)?;
    let (dispatch, envelope_sha256) = parse_envelope(message, &scope_tickets)?;
    verify_parent_call(work, &call, message, Some(output), false)?;
    let child_id = returned_agent_id(output)?;
    let prepared = Prepared {
        schema: 1,
        parent,
        call,
        dispatch,
        envelope_sha256,
    };
    let binding = DeclaredBinding {
        schema: 1,
        parent: prepared.parent.clone(),
        child_id: child_id.clone(),
        kind: prepared.dispatch.kind,
        tickets: prepared.dispatch.tickets.clone(),
        source: Source::NativeSpawn,
        call: Some(prepared.call.clone()),
        envelope_sha256: prepared.envelope_sha256.clone(),
        committed_at_ms: crate::work_scope::now_ms(),
    };
    let (prefix, mut conn) = connect()?;
    callback.check_current()?;
    commit(&mut conn, &prefix, &prepared, &binding)?;
    Ok(binding)
}

/// Repair one already-live direct child with a fresh, explicit declaration.
/// This has distinct provenance and does not fabricate a previous native call.
#[implements("FR-057-AC-22")]
pub(super) fn repair(
    program: &str,
    work: &Snapshot,
    epochs: &Epochs,
    child_id: &str,
    message: &str,
    sample: &native::Evidence,
    now_ms: i64,
) -> Result<DeclaredBinding, &'static str> {
    let (parent, scope_tickets) = verified_parent(program, work, epochs, true)?;
    if !sample.matches(work, now_ms) {
        return Err("native child repair parent is unavailable");
    }
    let (dispatch, envelope_sha256) = parse_envelope(message, &scope_tickets)?;
    let binding = DeclaredBinding {
        schema: 2,
        parent,
        child_id: child_id.to_owned(),
        kind: dispatch.kind,
        tickets: dispatch.tickets,
        source: Source::DeclaredRepair,
        call: None,
        envelope_sha256,
        committed_at_ms: now_ms,
    };
    let (prefix, mut conn) = connect()?;
    let role = coverage::role(program, &work.binding)
        .map_err(|_| "protected repair role is unavailable")?;
    let cut = store::load(&mut conn, &prefix, program, &work.binding, &role.digest)
        .map_err(|_| "protected repair journal is unavailable")?;
    let occupancy = cut
        .journal
        .occupancy()
        .map_err(|_| "protected repair inventory is unavailable")?;
    let origin = occupancy
        .get(child_id)
        .ok_or("protected repair requires a live child")?;
    let original = native_spawn_binding(child_id, origin)?;
    let records = read_parent_records(&role.rollout)?;
    if !confirmed_original(&original, &records)? {
        return Err("protected repair requires exact native spawn output");
    }
    let mut next = cut.journal.clone();
    let repaired = next
        .repair(binding)
        .map_err(|_| "protected child repair conflicts")?;
    cut.replace(&mut conn, &prefix, &repaired.parent, &next, || {
        let fresh =
            coverage::role(program, &work.binding).map_err(|_| "protected repair role changed")?;
        if fresh.digest != role.digest
            || fresh.rollout != role.rollout
            || !confirmed_original(&original, &read_parent_records(&fresh.rollout)?)?
        {
            return Err("protected repair authority changed");
        }
        Ok(())
    })
    .map_err(|_| "protected child repair commit refused")?;
    Ok(repaired)
}

/// Read all declarations for the exact current parent assignment and reconcile
/// them against complete native direct-child evidence.
#[implements("FR-057-AC-22", "FR-057-AC-24", "FR-057-AC-30")]
pub(crate) fn project(
    program: &str,
    work: &Snapshot,
    sample: &native::Evidence,
    now_ms: i64,
    _stop_child: Option<&str>,
) -> Result<Projection, ObservationError> {
    if !sample.matches(work, now_ms) {
        return Err("native child inventory parent identity is unavailable".into());
    }
    let epochs = sample.epochs_for_declared_child(work)?;
    let (parent, _) = verified_parent(program, work, &epochs, false)?;
    let role = coverage::role(program, &work.binding)
        .map_err(|_| "native child role coverage is unavailable")?;
    let (prefix, mut conn) = connect()?;
    let cut = store::load(&mut conn, &prefix, program, &work.binding, &role.digest)?;
    let live = cut.occupancy()?;
    let mut projection = Projection {
        occupied_slots: Some(live.len()),
        fence: Some(JournalFence {
            cut: cut.clone(),
            parent: parent.clone(),
        }),
        ..Projection::default()
    };
    if live.is_empty() {
        return Ok(projection);
    }
    let records = read_parent_records(&role.rollout)?;
    for (id, receipt) in live {
        if receipt.recovered {
            projection.unbound_child_ids.push(id.to_owned());
            continue;
        }
        let binding = native_spawn_binding(id, receipt)?;
        if !confirmed_original(&binding, &records)? {
            projection.provisional = true;
            continue;
        }
        if let Some(repaired) = cut.journal.repair_for(&parent, id) {
            projection.bindings.push(repaired.clone());
            continue;
        }
        if receipt.parent.assignment != parent.assignment {
            projection.unbound_child_ids.push(id.to_owned());
            continue;
        }
        projection.bindings.push(binding);
    }
    Ok(projection)
}

fn native_spawn_binding(
    id: &str,
    receipt: &journal::Receipt,
) -> Result<DeclaredBinding, &'static str> {
    let journal::Operation::Spawn {
        dispatch,
        envelope_digest,
    } = &receipt.operation
    else {
        return Err("protected child journal has conflicting spawn evidence");
    };
    Ok(DeclaredBinding {
        schema: 2,
        parent: receipt.parent.clone(),
        child_id: id.to_owned(),
        kind: dispatch.kind,
        tickets: dispatch.tickets.clone(),
        source: Source::NativeSpawn,
        call: Some(receipt.call.clone()),
        envelope_sha256: envelope_digest.clone(),
        committed_at_ms: receipt
            .result
            .as_ref()
            .ok_or("protected native spawn is unresolved")?
            .observed_at_ms,
    })
}

fn confirmed_original(binding: &DeclaredBinding, records: &[Value]) -> Result<bool, &'static str> {
    let mut allowed = binding.tickets.clone();
    allowed.extend(
        binding
            .parent
            .assignment
            .tickets
            .keys()
            .filter(|id| !binding.tickets.contains(id))
            .cloned(),
    );
    binding_confirmed(binding, records, &allowed)
}

#[cfg(test)]
fn project_legacy_fixture(
    program: &str,
    work: &Snapshot,
    sample: &native::Evidence,
    now_ms: i64,
    stop_child: Option<&str>,
) -> Result<Projection, &'static str> {
    if !sample.matches(work, now_ms) || sample.unavailable().is_some() {
        return Err("native child inventory unavailable");
    }
    let epochs = sample.epochs_for_declared_child(work)?;
    let (parent, assigned) = verified_parent(program, work, &epochs, false)?;
    let assigned_ids: BTreeSet<_> = assigned.iter().collect();
    let mut current = Vec::new();
    let mut seen = BTreeSet::new();
    for worker in sample.workers.iter().filter(|worker| {
        worker.role == crate::agents::WorkerRole::Worker
            && worker
                .parent_id
                .as_ref()
                .is_some_and(|parent| parent.0 == work.binding.session)
            && (worker.state.is_active()
                || stop_child == Some(worker.id.0.as_str())
                || worker
                    .state_changed_at
                    .and_then(|at| i64::try_from(at).ok())
                    .and_then(|at| at.checked_mul(1000))
                    .is_some_and(|at| super::fresh_ms(now_ms, at, super::REPORT_AGE_MS)))
    }) {
        if !seen.insert(worker.id.0.clone())
            || !valid_child_id(&worker.id.0)
            || worker.declared_depth.is_some_and(|depth| depth != 1)
            || !worker.descendants_complete
            || !worker.issues.is_empty()
            || worker.observed_at.checked_mul(1000).is_none_or(|at| {
                i64::try_from(at)
                    .ok()
                    .is_none_or(|at| !super::fresh_ms(now_ms, at, super::REPORT_AGE_MS))
            })
        {
            return Err("native direct child identity is incomplete or conflicting");
        }
        current.push(worker);
    }
    if current.is_empty() {
        return Ok(Projection::default());
    }
    if current.len() > MAX_BINDINGS {
        return Err("native direct-child inventory exceeds its bounded declaration limit");
    }

    let (prefix, mut conn) = connect()?;
    let key = children_key(&prefix, &parent)?;
    let mut command = redis::cmd("HMGET");
    command.arg(key);
    for worker in &current {
        command.arg(&worker.id.0);
    }
    let rows: Vec<Option<String>> = command
        .query(&mut conn)
        .map_err(|_| "declared child ledger unavailable")?;
    if rows.len() != current.len() {
        return Err("declared child ledger returned an incomplete child read");
    }
    let mut projection = Projection::default();
    let mut rollout = None;
    for (worker, row) in current.into_iter().zip(rows) {
        let Some(row) = row else {
            if worker.state.is_active() {
                projection.unbound_child_ids.push(worker.id.0.clone());
            }
            continue;
        };
        let binding: DeclaredBinding =
            serde_json::from_str(&row).map_err(|_| "declared child ledger is malformed")?;
        if binding.schema != 1
            || binding.parent != parent
            || binding.child_id != worker.id.0
            || binding.tickets.is_empty()
            || (binding.kind == Kind::Delivery && binding.tickets.len() != 1)
            || binding
                .tickets
                .iter()
                .any(|ticket| !assigned_ids.contains(ticket))
            || binding.tickets.iter().collect::<BTreeSet<_>>().len() != binding.tickets.len()
        {
            return Err("declared child declaration conflicts with the current assignment");
        }
        if binding.source == Source::NativeSpawn {
            let (_, records) = match &mut rollout {
                Some(rollout) => rollout,
                None => {
                    let files = crate::lead::eval_sources::parent_files(&work.binding).map_err(
                        |_| "verified native parent rollout unavailable for child binding",
                    )?;
                    let records = read_parent_records(&files.parent)?;
                    rollout.insert((files, records))
                }
            };
            if !binding_confirmed(&binding, records, &assigned)? {
                if worker.state.is_active() {
                    projection.unbound_child_ids.push(worker.id.0.clone());
                }
                continue;
            }
        }
        if worker.state.is_active() {
            projection.bindings.push(binding);
        } else {
            projection.terminal_bindings.push(binding);
        }
    }
    if let Some((files, _)) = rollout {
        let after = crate::lead::eval_sources::parent_files(&work.binding)
            .map_err(|_| "verified native parent changed during child binding confirmation")?;
        if after.parent != files.parent || after.socket != files.socket || after.home != files.home
        {
            return Err("verified native parent changed during child binding confirmation");
        }
    }
    projection
        .bindings
        .sort_by(|a, b| a.child_id.cmp(&b.child_id));
    projection.unbound_child_ids.sort();
    Ok(projection)
}

#[implements("FR-057-AC-24")]
fn binding_confirmed(
    binding: &DeclaredBinding,
    records: &[Value],
    assigned: &[String],
) -> Result<bool, &'static str> {
    let call = binding
        .call
        .as_ref()
        .ok_or("stored native child binding has no call identity")?;
    if call.session_id != binding.parent.binding.session {
        return Err("stored native child binding has a different parent session");
    }
    let Some(parsed) = matching_parent_call(records, &call.turn_id, &call.tool_use_id)? else {
        return Ok(false);
    };
    let (dispatch, digest) = parse_envelope(&parsed.message, assigned)?;
    if dispatch.kind != binding.kind
        || dispatch.tickets != binding.tickets
        || digest != binding.envelope_sha256
    {
        return Err("stored native child binding does not match its protected dispatch envelope");
    }
    match parsed.response {
        Some(output) if returned_agent_id(&output)? == binding.child_id => Ok(true),
        Some(_) => Err("stored native child binding does not match the protected spawn result"),
        None => Ok(false),
    }
}

fn parse_hook(bytes: &[u8]) -> Result<HookEvent, &'static str> {
    if bytes.is_empty() || bytes.len() > MAX_HOOK_BYTES {
        return Err("native hook event is empty or oversized");
    }
    serde_json::from_slice(bytes).map_err(|_| "native hook event is malformed")
}

fn spawn_input(event: &HookEvent) -> Result<&str, &'static str> {
    let input = event
        .tool_input
        .as_ref()
        .ok_or("native spawn input is missing")?;
    if input.message.trim().is_empty()
        || input.message.len() > MAX_MESSAGE_BYTES
        || input
            .task_name
            .as_ref()
            .is_some_and(|name| name.len() > 256)
        || input
            .agent_type
            .as_ref()
            .is_some_and(|kind| kind.len() > 256)
    {
        return Err("native spawn input is invalid or oversized");
    }
    Ok(&input.message)
}

fn call_from(event: &HookEvent, work: &Snapshot) -> Result<Call, &'static str> {
    if event.tool_name != "spawn_agent"
        || event.session_id != work.binding.session
        || event.turn_id.trim().is_empty()
        || event.turn_id.len() > 256
        || event.turn_id.chars().any(char::is_control)
        || event.tool_use_id.trim().is_empty()
        || event.tool_use_id.len() > 256
        || event.tool_use_id.chars().any(char::is_control)
    {
        return Err("native spawn identity does not match the configured parent");
    }
    Ok(Call {
        session_id: event.session_id.clone(),
        turn_id: event.turn_id.clone(),
        tool_use_id: event.tool_use_id.clone(),
    })
}

fn parse_envelope(message: &str, assigned: &[String]) -> Result<(Dispatch, String), &'static str> {
    if message.is_empty() || message.len() > MAX_MESSAGE_BYTES {
        return Err("declared child envelope is empty or oversized");
    }
    let envelope: Envelope = serde_json::from_str(message)
        .map_err(|_| "declared child envelope is malformed or has unknown fields")?;
    if envelope.format != FORMAT
        || envelope.task.trim().is_empty()
        || envelope.task.len() > MAX_TASK_BYTES
        || envelope.task.contains('\0')
    {
        return Err("declared child envelope has an unsupported format or task");
    }
    if envelope.tickets.is_empty() {
        return Err("declared child ticket set is empty");
    }
    if envelope.kind == Kind::Delivery && envelope.tickets.len() != 1 {
        return Err("delivery declaration must name exactly one ticket");
    }
    let allowed: BTreeSet<_> = assigned.iter().map(String::as_str).collect();
    let mut tickets = BTreeSet::new();
    for ticket in &envelope.tickets {
        if !crate::work_scope::is_ticket_identifier(ticket) {
            return Err("declared child ticket identifier is invalid");
        }
        let normalized = ticket.to_ascii_uppercase();
        if !allowed.contains(normalized.as_str()) || !tickets.insert(normalized) {
            return Err("declared child tickets must be unique and in the current lane scope");
        }
    }
    // Store in scope order, independent of caller list order.
    let ordered = assigned
        .iter()
        .filter(|ticket| tickets.contains(ticket.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    if ordered.len() != tickets.len() {
        return Err("declared child ticket set is not represented by the current assignment");
    }
    let dispatch = Dispatch {
        kind: envelope.kind,
        tickets: ordered.clone(),
    };
    let normalized = Envelope {
        format: FORMAT.to_owned(),
        kind: dispatch.kind,
        tickets: ordered,
        task: envelope.task,
    };
    let bytes =
        serde_json::to_vec(&normalized).map_err(|_| "declared child envelope is invalid")?;
    Ok((dispatch, digest(&bytes)))
}

fn returned_agent_id(response: &str) -> Result<String, &'static str> {
    if response.is_empty() || response.len() > 4096 {
        return Err("native spawn response is empty or oversized");
    }
    let receipt: SpawnReceipt =
        serde_json::from_str(response).map_err(|_| "native spawn response is malformed")?;
    let _nickname = receipt.nickname;
    if !valid_child_id(&receipt.agent_id) {
        return Err("native spawn response agent_id is invalid");
    }
    Ok(receipt.agent_id)
}

fn valid_child_id(id: &str) -> bool {
    relay_core::scope::is_uuid(id)
}

fn verified_parent(
    program: &str,
    work: &Snapshot,
    epochs: &Epochs,
    require_current_role_home: bool,
) -> Result<(Parent, Vec<String>), &'static str> {
    if work.version != relay_work_wire::SNAPSHOT_VERSION
        || work.binding.kind != "codex"
        || work.binding.process_id == 0
        || work.binding.session.trim().is_empty()
        || work.scope.as_ref().is_none_or(|scope| {
            scope.set_at_ms <= 0
                || !crate::relay_address::is_valid(&work.binding.address)
                || !super::fresh_ms(crate::work_scope::now_ms(), work.observed_at_ms, 10_000)
        })
    {
        return Err("current configured code-lead lane identity is unavailable");
    }
    let assignment = epochs
        .assignment_revision(work)
        .ok_or("current lane assignment revision is incomplete")?;
    let scope = work
        .scope
        .as_ref()
        .ok_or("current lane scope is unavailable")?;
    let assigned = scope
        .refs
        .iter()
        .map(|reference| reference.id.to_ascii_uppercase())
        .collect::<Vec<_>>();
    let mut unique = BTreeSet::new();
    if assigned.is_empty() || assigned.iter().any(|ticket| !unique.insert(ticket.clone())) {
        return Err("current lane ticket scope is empty or ambiguous");
    }
    verify_role_manifest(program, &work.binding, require_current_role_home)?;
    let mut registry = program_registry::connect_within(Duration::from_millis(350))
        .map_err(|_| "program registry unavailable")?;
    let definition = program_registry::fetch(&mut registry, program)
        .map_err(|_| "program registry unavailable")?;
    if definition.name() != program
        || !definition
            .scope()
            .lanes
            .iter()
            .any(|lane| lane.address.eq_ignore_ascii_case(&work.binding.address))
    {
        return Err("lane is not configured for this program");
    }
    Ok((
        Parent {
            program: program.to_owned(),
            binding: work.binding.clone(),
            assignment,
        },
        assigned,
    ))
}

fn verify_role_manifest(
    program: &str,
    binding: &Binding,
    require_current_role_home: bool,
) -> Result<(), &'static str> {
    if require_current_role_home && !crate::agents::RoleHomeScope::current_matches(&binding.address)
    {
        return Err("configured role home does not match the live lane");
    }
    let files = crate::lead::eval_sources::parent_files(binding)
        .map_err(|_| "configured role files unavailable")?;
    let value = read_role_manifest(&files.home.join(".codex-role-lane.json"))?;
    let hooks = value["hooks"]
        .as_array()
        .ok_or("role hook grant list unavailable")?;
    if value["role"] != "code_lead"
        || value["program"].as_str() != Some(program)
        || value["lane"].as_str() != Some(binding.address.as_str())
        || value["socket"].as_str().map(Path::new) != Some(files.socket.as_path())
        || !hooks.iter().any(|hook| hook == "board_stop")
        || !hooks.iter().any(|hook| hook == "child_dispatch")
    {
        return Err("role manifest lacks the exact code-lead child-dispatch grant");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn read_role_manifest(path: &Path) -> Result<Value, &'static str> {
    use std::{fs::File, os::unix::fs::MetadataExt};

    use rustix::fs::{Mode, OFlags, open};

    let before = std::fs::symlink_metadata(path).map_err(|_| "role manifest unavailable")?;
    if !before.is_file()
        || before.len() > 4096
        || before.uid() != rustix::process::geteuid().as_raw()
        || before.mode() & 0o077 != 0
    {
        return Err("role manifest is not a protected bounded file");
    }
    let fd = open(
        path,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(|_| "role manifest unavailable")?;
    let mut file = File::from(fd);
    let opened = file.metadata().map_err(|_| "role manifest unavailable")?;
    if !same_file(&before, &opened) {
        return Err("role manifest changed before read");
    }
    let mut bytes = Vec::new();
    (&mut file)
        .take(4097)
        .read_to_end(&mut bytes)
        .map_err(|_| "role manifest unavailable")?;
    let after = file.metadata().map_err(|_| "role manifest unavailable")?;
    if bytes.len() > 4096 || !same_file(&opened, &after) {
        return Err("role manifest changed or exceeded its bound");
    }
    serde_json::from_slice(&bytes).map_err(|_| "role manifest is malformed")
}

#[cfg(not(target_os = "linux"))]
fn read_role_manifest(_: &Path) -> Result<Value, &'static str> {
    Err("verified role manifest read requires Linux")
}

fn verify_parent_call(
    work: &Snapshot,
    call: &Call,
    message: &str,
    tool_response: Option<&str>,
    require_unanswered: bool,
) -> Result<(), &'static str> {
    #[cfg(target_os = "linux")]
    {
        let files = crate::lead::eval_sources::parent_files(&work.binding)
            .map_err(|_| "verified native parent rollout unavailable")?;
        let records = read_parent_records(&files.parent)?;
        let parsed = matching_parent_call(&records, &call.turn_id, &call.tool_use_id)?
            .ok_or("exact native spawn call is missing")?;
        if !parsed.active
            || parsed.message != message
            || (require_unanswered && parsed.response.is_some())
            || parsed
                .response
                .as_deref()
                .is_some_and(|response| tool_response.is_some_and(|expected| expected != response))
        {
            return Err("native spawn call does not match the exact hook event");
        }
        // Re-resolve through the verified resident process after the read. A
        // reused pane or replaced rollout cannot complete this check.
        let after = crate::lead::eval_sources::parent_files(&work.binding)
            .map_err(|_| "verified native parent changed during call validation")?;
        if after.parent != files.parent || after.socket != files.socket {
            return Err("verified native parent changed during call validation");
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (work, call, message, tool_response, require_unanswered);
        Err("declared child dispatch requires the matching local Linux host")
    }
}

struct ParentCall {
    message: String,
    response: Option<String>,
    #[cfg(any(target_os = "linux", test))]
    active: bool,
}

fn matching_parent_call(
    records: &[Value],
    expected_turn: &str,
    expected_call: &str,
) -> Result<Option<ParentCall>, &'static str> {
    let mut active_turn = None::<String>;
    let mut matches = Vec::<(String, Option<String>)>::new();
    for record in records {
        let kind = record["type"].as_str().unwrap_or_default();
        let payload = &record["payload"];
        match (kind, payload["type"].as_str()) {
            ("event_msg", Some("task_started")) => {
                active_turn = payload["turn_id"].as_str().map(str::to_owned);
            }
            ("event_msg", Some("task_complete" | "turn_aborted")) => {
                if payload["turn_id"].as_str() == active_turn.as_deref() {
                    active_turn = None;
                }
            }
            ("turn_context", _) if payload["turn_id"].is_string() => {
                active_turn = payload["turn_id"].as_str().map(str::to_owned);
            }
            ("response_item", Some("function_call"))
                if payload["call_id"].as_str() == Some(expected_call)
                    && payload["name"].as_str() == Some("spawn_agent")
                    && active_turn.as_deref() == Some(expected_turn) =>
            {
                let arguments = payload["arguments"]
                    .as_str()
                    .ok_or("native spawn arguments are unavailable")?;
                let input: Value = serde_json::from_str(arguments)
                    .map_err(|_| "native spawn arguments are malformed")?;
                let message = input["message"]
                    .as_str()
                    .ok_or("native spawn message is missing")?;
                matches.push((message.to_owned(), None));
            }
            ("response_item", Some("function_call_output"))
                if payload["call_id"].as_str() == Some(expected_call) =>
            {
                if let Some((_, output)) = matches.last_mut() {
                    let raw = payload["output"]
                        .as_str()
                        .ok_or("protected spawn output is malformed")?;
                    if output.replace(raw.to_owned()).is_some() {
                        return Err("protected spawn output is ambiguous");
                    }
                }
            }
            _ => {}
        }
    }
    match matches.as_slice() {
        [] => Ok(None),
        [(message, response)] => Ok(Some(ParentCall {
            message: message.clone(),
            response: response.clone(),
            #[cfg(any(target_os = "linux", test))]
            active: active_turn.as_deref() == Some(expected_turn),
        })),
        _ => Err("exact native spawn call is ambiguous"),
    }
}

pub(super) fn read_parent_records(path: &Path) -> Result<Vec<Value>, &'static str> {
    use std::{fs::File, os::unix::fs::MetadataExt};

    use rustix::fs::{Mode, OFlags, open};

    let before =
        std::fs::symlink_metadata(path).map_err(|_| "native parent rollout unavailable")?;
    if !before.is_file() || before.len() == 0 || before.mode() & 0o022 != 0 {
        return Err("native parent rollout is not a protected regular file");
    }
    let fd = open(
        path,
        OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map_err(|_| "native parent rollout unavailable")?;
    let mut file = File::from(fd);
    let opened = file
        .metadata()
        .map_err(|_| "native parent rollout unavailable")?;
    if !same_file(&before, &opened) {
        return Err("native parent rollout changed before read");
    }
    let offset = if opened.len() > MAX_TRANSCRIPT_BYTES {
        let tail = MAX_TRANSCRIPT_BYTES + 1;
        file.seek(SeekFrom::End(-(tail as i64)))
            .map_err(|_| "native parent rollout unavailable")?;
        opened.len() - tail
    } else {
        file.seek(SeekFrom::Start(0))
            .map_err(|_| "native parent rollout unavailable")?;
        0
    };
    let mut bytes = Vec::with_capacity(opened.len().min(MAX_TRANSCRIPT_BYTES) as usize);
    (&mut file)
        .take(MAX_TRANSCRIPT_BYTES + 2)
        .read_to_end(&mut bytes)
        .map_err(|_| "native parent rollout unavailable")?;
    if bytes.len() as u64 > MAX_TRANSCRIPT_BYTES + 1 {
        return Err("native parent rollout exceeds its read bound");
    }
    let after = file
        .metadata()
        .map_err(|_| "native parent rollout unavailable")?;
    if !same_file(&opened, &after) {
        return Err("native parent rollout changed during read");
    }
    if offset > 0 {
        let newline = bytes
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or("native parent rollout tail has no complete record")?;
        bytes.drain(..=newline);
    }
    if bytes.len() as u64 > MAX_TRANSCRIPT_BYTES {
        return Err("native parent rollout tail exceeds its read bound");
    }
    let mut records = Vec::new();
    for line in bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        records.push(
            serde_json::from_slice(line)
                .map_err(|_| "native parent rollout record is malformed")?,
        );
    }
    Ok(records)
}

fn same_file(left: &std::fs::Metadata, right: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    (
        left.dev(),
        left.ino(),
        left.len(),
        left.mtime(),
        left.ctime(),
    ) == (
        right.dev(),
        right.ino(),
        right.len(),
        right.mtime(),
        right.ctime(),
    )
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn parent_key(parent: &Parent) -> Result<String, &'static str> {
    let bytes = serde_json::to_vec(parent).map_err(|_| "declared parent identity is invalid")?;
    Ok(digest(&bytes))
}

fn call_key(parent: &Parent, call: &Call) -> Result<String, &'static str> {
    let bytes =
        serde_json::to_vec(&(parent, call)).map_err(|_| "native call identity is invalid")?;
    Ok(digest(&bytes))
}

fn connect() -> Result<(String, redis::Connection), &'static str> {
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "declared child ledger settings unavailable")?;
    let timeout = Duration::from_millis(350);
    let client = redis::Client::open(settings.url.value.as_str())
        .map_err(|_| "declared child ledger unavailable")?;
    let conn = client
        .get_connection_with_timeout(timeout)
        .map_err(|_| "declared child ledger unavailable")?;
    conn.set_read_timeout(Some(timeout))
        .map_err(|_| "declared child ledger unavailable")?;
    conn.set_write_timeout(Some(timeout))
        .map_err(|_| "declared child ledger unavailable")?;
    Ok((settings.prefix.value, conn))
}

fn reservation_key(prefix: &str, prepared: &Prepared) -> Result<String, &'static str> {
    let parent = parent_key(&prepared.parent)?;
    let call = call_key(&prepared.parent, &prepared.call)?;
    Ok(format!(
        "{prefix}board:lead:declared-child:v1:{parent}:call:{call}"
    ))
}

fn children_key(prefix: &str, parent: &Parent) -> Result<String, &'static str> {
    Ok(format!(
        "{prefix}board:lead:declared-child:v1:{}:children",
        parent_key(parent)?
    ))
}

/// Relay changes the revision and ticket epochs in the same scope write. Hold a
/// WATCH on that hash from the exact lane read until the child ledger EXEC.
#[implements("FR-057-AC-24")]
fn watch_assignment(
    conn: &mut redis::Connection,
    prefix: &str,
    parent: &Parent,
) -> Result<(), &'static str> {
    let key = super::epochs::scope_versions_key(prefix);
    redis::cmd("WATCH")
        .arg(&key)
        .exec(conn)
        .map_err(|_| "native child assignment fence unavailable")?;
    let (version, record) = super::epochs::read_scope_version(conn, &key, &parent.binding.address)
        .map_err(|_| "native child assignment fence unavailable")?;
    if !parent
        .assignment
        .matches_scope_version(version.as_deref(), record.as_deref())
    {
        redis::cmd("UNWATCH")
            .exec(conn)
            .map_err(|_| "native child assignment fence unavailable")?;
        return Err("native child assignment revision or ticket epochs changed");
    }
    Ok(())
}

fn exec_watched<T: redis::FromRedisValue>(
    conn: &mut redis::Connection,
    pipe: &redis::Pipeline,
) -> Result<T, &'static str> {
    pipe.query::<Option<T>>(conn)
        .map_err(|_| "declared child ledger unavailable")?
        .ok_or("Relay scope data changed during the child ledger write")
}

fn reserve(
    conn: &mut redis::Connection,
    prefix: &str,
    prepared: &Prepared,
) -> Result<(), &'static str> {
    let key = reservation_key(prefix, prepared)?;
    let encoded = serde_json::to_string(prepared).map_err(|_| "native reservation is invalid")?;
    if encoded.len() > MAX_HOOK_BYTES {
        return Err("native reservation exceeds its bound");
    }
    watch_assignment(conn, prefix, &prepared.parent)?;
    let mut pipe = redis::pipe();
    pipe.atomic()
        .cmd("SET")
        .arg(&key)
        .arg(&encoded)
        .arg("NX")
        .arg("EX")
        .arg(RECORD_TTL_SECONDS)
        .get(&key);
    let (inserted, existing): (Option<String>, Option<String>) = exec_watched(conn, &pipe)?;
    if inserted.is_some() || existing.as_deref() == Some(encoded.as_str()) {
        Ok(())
    } else {
        Err("native spawn tuple is already reserved by a different declaration")
    }
}

const COMMIT: &str = r#"
local prior = redis.call('GET', KEYS[1])
local existing = redis.call('HGET', KEYS[2], ARGV[2])
if prior == ARGV[3] then
  if existing == ARGV[3] then return 2 else return -2 end
end
if prior ~= ARGV[1] then return -1 end
if existing and existing ~= ARGV[3] then return -2 end
if not existing and redis.call('HLEN', KEYS[2]) >= tonumber(ARGV[4]) then return -3 end
redis.call('HSET', KEYS[2], ARGV[2], ARGV[3])
redis.call('SET', KEYS[1], ARGV[3], 'EX', ARGV[5])
return 1
"#;

fn commit(
    conn: &mut redis::Connection,
    prefix: &str,
    prepared: &Prepared,
    binding: &DeclaredBinding,
) -> Result<(), &'static str> {
    let call = reservation_key(prefix, prepared)?;
    let children = children_key(prefix, &prepared.parent)?;
    let prepared_json =
        serde_json::to_string(prepared).map_err(|_| "native reservation is invalid")?;
    let binding_json =
        serde_json::to_string(binding).map_err(|_| "declared child binding is invalid")?;
    watch_assignment(conn, prefix, &prepared.parent)?;
    let mut pipe = redis::pipe();
    pipe.atomic()
        .cmd("EVAL")
        .arg(COMMIT)
        .arg(2)
        .arg(call)
        .arg(children)
        .arg(prepared_json)
        .arg(&binding.child_id)
        .arg(&binding_json)
        .arg(MAX_BINDINGS)
        .arg(RECORD_TTL_SECONDS);
    let (result,): (i32,) = exec_watched(conn, &pipe)?;
    script_result(result)
}

const REPAIR: &str = r#"
local existing = redis.call('HGET', KEYS[1], ARGV[1])
if existing == ARGV[2] then return 2 end
if existing then return -2 end
if redis.call('HLEN', KEYS[1]) >= tonumber(ARGV[3]) then return -3 end
redis.call('HSET', KEYS[1], ARGV[1], ARGV[2])
return 1
"#;

fn commit_repair(
    conn: &mut redis::Connection,
    prefix: &str,
    binding: &DeclaredBinding,
) -> Result<(), &'static str> {
    let children = children_key(prefix, &binding.parent)?;
    let encoded =
        serde_json::to_string(binding).map_err(|_| "declared child binding is invalid")?;
    let result: i32 = redis::cmd("EVAL")
        .arg(REPAIR)
        .arg(1)
        .arg(children)
        .arg(&binding.child_id)
        .arg(encoded)
        .arg(MAX_BINDINGS)
        .query(conn)
        .map_err(|_| "declared child ledger unavailable")?;
    script_result(result)
}

fn script_result(result: i32) -> Result<(), &'static str> {
    match result {
        1 | 2 => Ok(()),
        -1 => Err("native PostToolUse does not match its reserved PreToolUse"),
        -2 => Err("native child already has a conflicting declaration"),
        -3 => Err("declared child ledger is full"),
        _ => Err("declared child ledger returned an invalid response"),
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;
    use redis::Commands;

    use super::*;

    fn assigned() -> Vec<String> {
        vec!["SWM-1389".into(), "SWM-1474".into(), "SWM-1308".into()]
    }

    fn envelope(kind: &str, tickets: &[&str]) -> String {
        serde_json::json!({
            "format": FORMAT,
            "kind":kind,
            "tickets":tickets,
            "task":"Run the separately declared task instructions."
        })
        .to_string()
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn delivery_is_one_ticket_and_audit_is_a_unique_scope_subset() {
        let delivery = parse_envelope(&envelope("delivery", &["SWM-1389"]), &assigned())
            .unwrap()
            .0;
        assert_eq!(delivery.kind, Kind::Delivery);
        assert_eq!(delivery.tickets, ["SWM-1389"]);

        let audit = parse_envelope(&envelope("audit", &["SWM-1308", "SWM-1389"]), &assigned())
            .unwrap()
            .0;
        assert_eq!(audit.kind, Kind::Audit);
        assert_eq!(audit.tickets, ["SWM-1389", "SWM-1308"]);
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn envelope_digest_is_normalized_but_keeps_the_separate_task_text() {
        let first = r#"{"format":"aidlc-child-dispatch/1","kind":"audit","tickets":["SWM-1308","SWM-1389"],"task":"Audit both assignments."}"#;
        let reordered = r#"{ "task":"Audit both assignments.","tickets":["SWM-1389","SWM-1308"],"kind":"audit","format":"aidlc-child-dispatch/1" }"#;
        let changed_task = r#"{"format":"aidlc-child-dispatch/1","kind":"audit","tickets":["SWM-1389","SWM-1308"],"task":"Audit the two assignments."}"#;
        let (_, first_digest) = parse_envelope(first, &assigned()).unwrap();
        let (_, reordered_digest) = parse_envelope(reordered, &assigned()).unwrap();
        let (_, changed_task_digest) = parse_envelope(changed_task, &assigned()).unwrap();
        assert_eq!(first_digest, reordered_digest);
        assert_ne!(first_digest, changed_task_digest);
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn malformed_overscoped_duplicate_and_wrong_kind_envelopes_refuse() {
        assert!(
            parse_envelope(
                &envelope("delivery", &["SWM-1389", "SWM-1474"]),
                &assigned()
            )
            .is_err()
        );
        assert!(
            parse_envelope(&envelope("audit", &["SWM-1389", "SWM-1389"]), &assigned()).is_err()
        );
        assert!(parse_envelope(&envelope("audit", &["SWM-9999"]), &assigned()).is_err());
        assert!(parse_envelope(
            r#"{"format":"aidlc-child-dispatch/1","kind":"delivery","tickets":["SWM-1389"],"task":"x","extra":true}"#,
            &assigned(),
        ).is_err());
        assert!(parse_envelope(
            r#"{"format":"aidlc-child-dispatch/2","kind":"delivery","tickets":["SWM-1389"],"task":"x"}"#,
            &assigned(),
        ).is_err());
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn native_response_requires_an_exact_json_agent_id() {
        assert_eq!(
            returned_agent_id(
                r#"{"agent_id":"01a2b3c4-d5e6-47f8-9012-3456789abcde","nickname":"coder"}"#
            )
            .unwrap(),
            "01a2b3c4-d5e6-47f8-9012-3456789abcde"
        );
        for response in [
            "failed to spawn",
            r#"{"agent_id":"01a2b3c4-d5e6-47f8-9012-3456789abcde","extra":"x"}"#,
            r#"{"agent_id":"/root/id"}"#,
            r#"{"agent_name":"id"}"#,
            r#"{"agent_id":"01a2b3c4-d5e6-47f8-9012-3456789abcde","nickname":7}"#,
            r#"{"agent_id":"01a2b3c4-d5e6-47f8-9012-3456789abcde","agent_id":"01a2b3c4-d5e6-47f8-9012-3456789abcde"}"#,
        ] {
            assert!(returned_agent_id(response).is_err(), "{response}");
        }
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn stock_spawn_inputs_with_and_without_optional_native_fields_are_accepted() {
        let message = envelope("delivery", &["SWM-1389"]);
        for input in [
            json!({"message":message.clone()}),
            json!({"message":message.clone(),"task_name":"coder","agent_type":"worker"}),
        ] {
            let event: HookEvent = serde_json::from_value(json!({
                "hook_event_name":"PreToolUse","session_id":"parent","turn_id":"turn-1",
                "tool_use_id":"call-1","tool_name":"spawn_agent","tool_input":input
            }))
            .unwrap();
            assert_eq!(spawn_input(&event).unwrap(), message);
        }
        let event = serde_json::from_value::<HookEvent>(json!({
            "hook_event_name":"PreToolUse","session_id":"parent","turn_id":"turn-1",
            "tool_use_id":"call-1","tool_name":"spawn_agent",
            "tool_input":{"message":message,"untrusted_ticket":"SWM-1474"}
        }));
        assert!(event.is_err(), "unknown hook fields must be rejected");
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[trace("FR-057-AC-22")]
    fn exact_native_pre_call_is_enough_when_post_output_is_not_in_rollout_yet() {
        let message = envelope("delivery", &["SWM-1389"]);
        let records = vec![
            json!({"type":"event_msg","payload":{"type":"task_started","turn_id":"turn-1"}}),
            json!({
                "type":"response_item","payload":{
                    "type":"function_call","call_id":"call-1","name":"spawn_agent",
                    "arguments":json!({"message":message,"task_name":"coder"}).to_string()
                }
            }),
        ];
        let call = matching_parent_call(&records, "turn-1", "call-1")
            .unwrap()
            .unwrap();
        assert!(call.active);
        assert!(call.response.is_none());
        assert_eq!(call.message, message);
        assert!(
            matching_parent_call(&records, "turn-2", "call-1")
                .unwrap()
                .is_none()
        );
        assert!(
            matching_parent_call(&records, "turn-1", "call-2")
                .unwrap()
                .is_none()
        );
    }

    fn test_child_binding(message: &str, assigned: &[String]) -> DeclaredBinding {
        let (dispatch, digest) = parse_envelope(message, assigned).unwrap();
        DeclaredBinding {
            schema: 1,
            parent: Parent {
                program: "AIDLC".into(),
                binding: test_work().binding,
                assignment: AssignmentRevision {
                    revision: "1".into(),
                    set_at_ms: 1,
                    tickets: [("SWM-1389".into(), 1)].into(),
                },
            },
            child_id: "01a2b3c4-d5e6-47f8-9012-3456789abcde".into(),
            kind: dispatch.kind,
            tickets: dispatch.tickets,
            source: Source::NativeSpawn,
            call: Some(Call {
                session_id: "parent".into(),
                turn_id: "turn-1".into(),
                tool_use_id: "call-1".into(),
            }),
            envelope_sha256: digest,
            committed_at_ms: 1,
        }
    }

    #[test]
    #[trace("FR-057-AC-24")]
    fn native_callback_receipt_is_provisional_until_exact_protected_output() {
        let assigned = assigned();
        let message = envelope("delivery", &["SWM-1389"]);
        let mut binding = test_child_binding(&message, &assigned);
        let mut records = vec![
            json!({"type":"event_msg","payload":{"type":"task_started","turn_id":"turn-1"}}),
            json!({"type":"response_item","payload":{"type":"function_call","call_id":"call-1","name":"spawn_agent",
                "arguments":json!({"message":message}).to_string()}}),
        ];
        assert_eq!(binding_confirmed(&binding, &records, &assigned), Ok(false));
        let output = json!({"type":"response_item","payload":{"type":"function_call_output","call_id":"call-1",
            "output":json!({"agent_id":binding.child_id}).to_string()}});
        records.push(output.clone());
        records.push(
            json!({"type":"event_msg","payload":{"type":"task_complete","turn_id":"turn-1"}}),
        );
        assert!(
            !matching_parent_call(&records, "turn-1", "call-1")
                .unwrap()
                .unwrap()
                .active
        );
        assert_eq!(binding_confirmed(&binding, &records, &assigned), Ok(true));
        let mut earlier_child = binding.clone();
        earlier_child.call.as_mut().unwrap().turn_id = "earlier-turn".into();
        earlier_child.call.as_mut().unwrap().tool_use_id = "earlier-call".into();
        earlier_child.child_id = "01a2b3c4-d5e6-47f8-9012-3456789abcdf".into();
        assert_eq!(
            binding_confirmed(&earlier_child, &records, &assigned),
            Ok(false)
        );
        assert_eq!(binding_confirmed(&binding, &records, &assigned), Ok(true));
        binding.child_id = "01a2b3c4-d5e6-47f8-9012-3456789abcdf".into();
        assert!(binding_confirmed(&binding, &records, &assigned).is_err());
        records.push(output);
        assert!(matching_parent_call(&records, "turn-1", "call-1").is_err());
    }

    #[test]
    #[trace("FR-057-AC-24")]
    fn native_callback_ledger_rejects_missing_stale_and_concurrent_revisions() {
        let relay = test_relay::TestRelay::with_programs([]);
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut conn = client.get_connection().unwrap();
        let mut writer = client.get_connection().unwrap();
        let prefix = &relay.prefix;
        let binding = test_child_binding(&envelope("delivery", &["SWM-1389"]), &assigned());
        let prepared = Prepared {
            schema: 1,
            parent: binding.parent.clone(),
            call: binding.call.clone().unwrap(),
            dispatch: Dispatch {
                kind: binding.kind,
                tickets: binding.tickets.clone(),
            },
            envelope_sha256: binding.envelope_sha256.clone(),
        };
        let call = reservation_key(prefix, &prepared).unwrap();
        let children = children_key(prefix, &prepared.parent).unwrap();
        let scope = super::super::epochs::scope_versions_key(prefix);
        let lane = &prepared.parent.binding.address;
        let epoch = format!("epoch:{lane}");
        let set_revision = |writer: &mut redis::Connection, version: &str| {
            let mut record = serde_json::to_value(&prepared.parent.assignment).unwrap();
            record["revision"] = json!(version);
            redis::pipe()
                .atomic()
                .hset(&scope, lane, version)
                .ignore()
                .hset(&scope, &epoch, record.to_string())
                .ignore()
                .exec(writer)
                .unwrap();
        };

        assert!(reserve(&mut conn, prefix, &prepared).is_err());
        assert!(!conn.exists::<_, bool>(&call).unwrap());
        set_revision(&mut writer, "2");
        assert!(reserve(&mut conn, prefix, &prepared).is_err());
        assert!(!conn.exists::<_, bool>(&call).unwrap());
        set_revision(&mut writer, "1");
        reserve(&mut conn, prefix, &prepared).unwrap();
        let reserved = conn.get::<_, String>(&call).unwrap();

        set_revision(&mut writer, "2");
        assert!(commit(&mut conn, prefix, &prepared, &binding).is_err());
        assert_eq!(conn.get::<_, String>(&call).unwrap(), reserved);
        assert!(!conn.exists::<_, bool>(&children).unwrap());

        // A scope write after the matching read must abort the atomic write too.
        set_revision(&mut writer, "1");
        watch_assignment(&mut conn, prefix, &prepared.parent).unwrap();
        set_revision(&mut writer, "2");
        let mut racing_write = redis::pipe();
        racing_write.atomic().set(&call, "changed").ignore();
        assert!(exec_watched::<()>(&mut conn, &racing_write).is_err());
        assert_eq!(conn.get::<_, String>(&call).unwrap(), reserved);

        set_revision(&mut writer, "1");
        commit(&mut conn, prefix, &prepared, &binding).unwrap();
        assert!(
            conn.hexists::<_, _, bool>(&children, &binding.child_id)
                .unwrap()
        );
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn hook_tuple_requires_exact_live_parent_session_and_call_fields() {
        let mut event: HookEvent = serde_json::from_value(json!({
            "hook_event_name":"PreToolUse","session_id":"parent","turn_id":"turn-1",
            "tool_use_id":"call-1","tool_name":"spawn_agent",
            "tool_input":{"message":envelope("audit", &["SWM-1389"])}
        }))
        .unwrap();
        let work = test_work();
        assert_eq!(call_from(&event, &work).unwrap().tool_use_id, "call-1");
        event.session_id = "foreign".into();
        assert!(call_from(&event, &work).is_err());
    }

    fn test_work() -> Snapshot {
        use relay_work_wire::{Binding, LaneScope, ScopeRef};
        Snapshot {
            version: relay_work_wire::SNAPSHOT_VERSION,
            observed_at_ms: 1,
            binding: Binding {
                machine: "titan".into(),
                pane: "w1:p1".into(),
                session: "parent".into(),
                process_id: 1,
                kind: "codex".into(),
                address: "titan:workspace:lead".into(),
            },
            assignments: vec![],
            scope: Some(LaneScope {
                refs: vec![ScopeRef {
                    kind: relay_work_wire::ScopeRefKind::Ticket,
                    id: "SWM-1389".into(),
                    label: None,
                }],
                description: None,
                set_by: "fixture".into(),
                set_at_ms: 1,
            }),
            paused: None,
        }
    }
}
