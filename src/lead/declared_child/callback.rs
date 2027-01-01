// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Authenticated spawn and close callback admission for the protected journal.

use ix_trace_rs::implements;
use relay_work_wire::Snapshot;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{halt::Context, lead::attempt};

use super::journal::{Observation, Operation, Outcome, Receipt};
use super::{
    Call, Epochs, NativeChildHookCaller, Parent, SpawnInput, call_key, connect, coverage,
    parse_envelope, read_parent_records, returned_agent_id, store, valid_child_id, verified_parent,
};

#[derive(Deserialize)]
struct Event {
    hook_event_name: Phase,
    session_id: String,
    turn_id: String,
    tool_use_id: String,
    tool_name: String,
    transcript_path: std::path::PathBuf,
    tool_input: Value,
    tool_response: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
enum Phase {
    PreToolUse,
    PostToolUse,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CloseInput {
    target: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CloseResponse {
    previous_status: PreviousStatus,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PreviousStatus {
    State(String),
    Completed { completed: String },
}

impl PreviousStatus {
    fn verified(&self) -> bool {
        match self {
            Self::State(state) => {
                matches!(state.as_str(), "pending_init" | "running" | "interrupted")
            }
            Self::Completed { completed } => completed.len() <= 32 * 1024,
        }
    }
}

impl Event {
    fn call(&self, work: &Snapshot) -> Result<Call, &'static str> {
        let valid = |id: &str| {
            !id.trim().is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)
        };
        if self.session_id != work.binding.session
            || !valid(&self.turn_id)
            || !valid(&self.tool_use_id)
        {
            return Err("native child call does not match the authenticated parent");
        }
        Ok(Call {
            session_id: self.session_id.clone(),
            turn_id: self.turn_id.clone(),
            tool_use_id: self.tool_use_id.clone(),
        })
    }
}

/// Authenticate the exact persisted native call. The hook may precede the
/// transcript output, and that output is independently needed for ticket binding.
fn verify_call(records: &[Value], event: &Event, call: &Call) -> Result<(), &'static str> {
    let expected = match event.tool_name.as_str() {
        "spawn_agent" => "spawn_agent",
        "multi_agent_v1close_agent" => "close_agent",
        "multi_agent_v1resume_agent" => "resume_agent",
        _ => return Err("native child operation is not authorized"),
    };
    let mut turn = None;
    let mut matched = false;
    let mut answered = false;
    for record in records {
        let item = &record["payload"];
        match (record["type"].as_str(), item["type"].as_str()) {
            (Some("event_msg"), Some("task_started")) | (Some("turn_context"), _) => {
                turn = item["turn_id"].as_str();
            }
            (Some("event_msg"), Some("task_complete" | "turn_aborted"))
                if item["turn_id"].as_str() == turn =>
            {
                turn = None;
            }
            (Some("response_item"), Some("function_call"))
                if turn == Some(call.turn_id.as_str())
                    && item["call_id"].as_str() == Some(call.tool_use_id.as_str()) =>
            {
                let namespace = item["namespace"].as_str();
                let namespace_matches = namespace == Some("multi_agent_v1")
                    || (expected == "spawn_agent" && namespace.is_none());
                let input = item["arguments"]
                    .as_str()
                    .and_then(|raw| serde_json::from_str::<Value>(raw).ok());
                if matched
                    || item["name"].as_str() != Some(expected)
                    || !namespace_matches
                    || input.as_ref() != Some(&event.tool_input)
                {
                    return Err("native child call conflicts with protected transcript");
                }
                matched = true;
            }
            (Some("response_item"), Some("function_call_output"))
                if turn == Some(call.turn_id.as_str())
                    && item["call_id"].as_str() == Some(call.tool_use_id.as_str()) =>
            {
                if !matched || answered || event.tool_response.as_deref() != item["output"].as_str()
                {
                    return Err("native child outcome conflicts with protected transcript");
                }
                answered = true;
            }
            _ => {}
        }
    }
    if !matched
        || turn != Some(call.turn_id.as_str())
        || (answered && event.phase() == Phase::PreToolUse)
    {
        return Err("native child call is not active in the protected parent turn");
    }
    Ok(())
}

impl Event {
    fn phase(&self) -> Phase {
        self.hook_event_name
    }
}

#[implements(
    "FR-057-AC-24",
    "FR-057-AC-30",
    "FR-057-AC-31",
    "FR-057-AC-33",
    "FR-057-AC-36"
)]
pub(in crate::lead) fn handle(
    program: &str,
    work: &Snapshot,
    epochs: Option<&Epochs>,
    callback: &NativeChildHookCaller,
    raw: &[u8],
) -> Result<(), String> {
    let event: Event =
        serde_json::from_slice(raw).map_err(|_| "native child callback is malformed")?;
    let current = epochs.and_then(|epochs| verified_parent(program, work, epochs, true).ok());
    if event.phase() == Phase::PreToolUse && current.is_none() {
        return Err("native child admission requires the exact current assignment".into());
    }
    let role = coverage::role(program, &work.binding)?;
    if event.transcript_path != role.rollout {
        return Err(
            "native child callback transcript does not match the authenticated parent".into(),
        );
    }
    let call = event.call(work)?;
    verify_call(&read_parent_records(&role.rollout)?, &event, &call)?;

    let (prefix, mut conn) = connect()?;
    let observed = store::load(&mut conn, &prefix, program, &work.binding, &role.digest)?;
    let mut next = observed.journal.clone();
    let now = crate::work_scope::now_ms();
    let prior = observed.journal.find(&call);
    let verify = || {
        callback.check_current()?;
        let fresh = coverage::role(program, &work.binding)
            .map_err(|_| "native child role changed before commit")?;
        if fresh.digest != role.digest || fresh.rollout != role.rollout {
            return Err("native child role changed before commit");
        }
        verify_call(&read_parent_records(&fresh.rollout)?, &event, &call)
    };
    if event.phase() == Phase::PostToolUse
        && event.tool_name == "multi_agent_v1resume_agent"
        && event
            .tool_response
            .as_deref()
            .and_then(|body| serde_json::from_str::<Value>(body).ok())
            .is_some_and(|body| body["status"] == "pending_init")
    {
        next.invalidate();
        observed.retain_original(&mut conn, &prefix, program, &work.binding, &next, verify)?;
        return Err("unexpected successful native child resume invalidated the inventory".into());
    }
    let operation = match event.tool_name.as_str() {
        "spawn_agent" => {
            let input: SpawnInput = serde_json::from_value(event.tool_input.clone())
                .map_err(|_| "native spawn input is malformed")?;
            let original_tickets;
            let allowed = if let Some(prior) = prior {
                original_tickets = prior
                    .parent
                    .assignment
                    .tickets
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>();
                // The assignment orders ticket epochs. Preserve original dispatch ordering
                // across the authenticated Post of a live operation.
                if let Operation::Spawn { dispatch, .. } = &prior.operation {
                    let mut allowed = dispatch.tickets.clone();
                    allowed.extend(
                        original_tickets
                            .into_iter()
                            .filter(|id| !dispatch.tickets.contains(id)),
                    );
                    allowed
                } else {
                    return Err("native spawn conflicts with the original operation".into());
                }
            } else {
                current
                    .as_ref()
                    .ok_or("native spawn has no protected admission")?
                    .1
                    .clone()
            };
            let (dispatch, envelope_digest) = match parse_envelope(&input.message, &allowed) {
                Ok(parsed) => parsed,
                Err(reason) => {
                    if event.phase() == Phase::PreToolUse
                        && prior.is_none()
                        && let Some((parent, _)) = current.as_ref()
                        && observed.confirm(&mut conn, &prefix, parent, verify).is_ok()
                    {
                        project(
                            parent,
                            &call,
                            attempt::Phase::Admission,
                            json!({"result":"refuse","resolution":reason}),
                        );
                    }
                    return Err(reason.into());
                }
            };
            Operation::Spawn {
                dispatch,
                envelope_digest,
            }
        }
        "multi_agent_v1close_agent" => {
            let input: CloseInput = serde_json::from_value(event.tool_input.clone())
                .map_err(|_| "native close input is malformed")?;
            if !valid_child_id(&input.target) {
                return Err("native close target is invalid".into());
            }
            let spawn_call = if let Some(prior) = prior {
                let Operation::Close { spawn_call, .. } = &prior.operation else {
                    return Err("native close conflicts with the original operation".into());
                };
                spawn_call.clone()
            } else {
                observed
                    .journal
                    .occupancy()
                    .map_err(|error| error.to_string())?
                    .get(input.target.as_str())
                    .ok_or("native close has no live protected child receipt")?
                    .call
                    .clone()
            };
            Operation::Close {
                child: input.target,
                spawn_call,
            }
        }
        _ => return Err("native child operation is not authorized".into()),
    };
    match event.phase() {
        Phase::PreToolUse => {
            let (parent, _) = current
                .as_ref()
                .ok_or("native child admission requires current assignment")?;
            let original = if let Some(prior) = prior {
                observed
                    .journal
                    .verify_pending_replay(parent, &call, &operation, callback.generation())
                    .map_err(|error| error.to_string())?;
                observed.confirm(&mut conn, &prefix, parent, verify)?;
                Some(prior)
            } else {
                next.reserve(parent.clone(), call.clone(), operation, now)
                    .map_err(|error| error.to_string())?;
                next.bind_original_generation(&call, callback.generation())
                    .map_err(|error| error.to_string())?;
                observed.replace(&mut conn, &prefix, parent, &next, verify)?;
                next.find(&call)
            };
            if let Some(original) = original {
                project_admission(original);
            }
            Ok(())
        }
        Phase::PostToolUse => {
            let original =
                prior.ok_or("native child outcome has no matching protected reservation")?;
            if original.parent.binding != work.binding
                || original.process_generation != Some(callback.generation())
            {
                return Err(
                    "native callback cannot settle an operation from another incarnation".into(),
                );
            }
            let response = event
                .tool_response
                .as_deref()
                .ok_or("native child outcome is unavailable")?;
            let outcome = match &operation {
                Operation::Spawn { .. } => Outcome::Spawned {
                    child: returned_agent_id(response)?,
                },
                Operation::Close { .. } => {
                    let result: CloseResponse = serde_json::from_str(response)
                        .map_err(|_| "native close outcome remains unresolved")?;
                    if !result.previous_status.verified() {
                        return Err("native close outcome remains unresolved".into());
                    }
                    Outcome::Closed
                }
            };
            if let Err(error) = next.record_provider_outcome(
                &original.parent,
                &call,
                &operation,
                callback.generation(),
                Observation {
                    outcome,
                    observed_at_ms: now,
                },
            ) {
                next.invalidate();
                observed.retain_original(
                    &mut conn,
                    &prefix,
                    program,
                    &original.parent.binding,
                    &next,
                    verify,
                )?;
                return Err(error.to_string());
            }
            observed.retain_original(
                &mut conn,
                &prefix,
                program,
                &original.parent.binding,
                &next,
                verify,
            )?;
            let result = (|| {
                if let Some((parent, _)) = current.as_ref() {
                    let durable =
                        store::load(&mut conn, &prefix, program, &work.binding, &role.digest)?;
                    let mut settled = durable.journal.clone();
                    if settled
                        .settle_provider_outcome(
                            &call,
                            original.parent.assignment != parent.assignment,
                        )
                        .map_err(|error| error.to_string())?
                    {
                        durable.replace(&mut conn, &prefix, parent, &settled, verify)?;
                    }
                }
                Ok(())
            })();
            if let Some(receipt) = next.find(&call)
                && let Some(outcome) = receipt.original_outcome()
            {
                project(
                    &receipt.parent,
                    &call,
                    attempt::Phase::Outcome,
                    json!({"result":"observed","resolution":outcome}),
                );
            }
            result
        }
    }
}

fn project_admission(receipt: &Receipt) {
    project(
        &receipt.parent,
        &receipt.call,
        attempt::Phase::Admission,
        json!({"result":"allow","resolution":"reserved","operation":receipt.operation,
            "reserved_ms":receipt.reserved_at_ms}),
    );
}

fn project(parent: &Parent, call: &Call, phase: attempt::Phase, event: Value) {
    let result = (|| {
        let id = attempt::Id::parse(&format!("child-{}", call_key(parent, call)?))
            .ok_or("invalid child attempt ID")?;
        let context = Context {
            program: &parent.program,
            lane: &parent.binding.address,
            session: &call.session_id,
            child: None,
        };
        let deadline = std::time::Instant::now() + attempt::SUPERVISOR_AUDIT_WINDOW;
        let (prefix, mut conn) = attempt::connect_bounded(deadline)?;
        let row = attempt::Record::new(
            &context,
            &id,
            phase,
            json!({"decision_point":"native_child_operation","call":call,"decision":event}),
        );
        attempt::write(&mut conn, &prefix, &row)
    })();
    if let Err(reason) = result {
        eprintln!("Native child attempt audit unavailable. {reason}");
    }
}
