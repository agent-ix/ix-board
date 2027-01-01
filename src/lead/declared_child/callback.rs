// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Authenticated spawn and close callback admission for the protected journal.

use ix_trace_rs::implements;
use relay_work_wire::Snapshot;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{halt::Context, lead::attempt};

use super::journal::{self, Observation, Operation, Outcome, Receipt};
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

#[derive(Debug)]
enum PreFailure {
    Refused(&'static str),
    MissingReceipt,
    PendingClose(Operation),
    Journal(journal::Error),
}

impl From<journal::Error> for PreFailure {
    fn from(error: journal::Error) -> Self {
        Self::Journal(error)
    }
}

impl PreFailure {
    fn decision(&self) -> (&'static str, String, Option<&'static str>) {
        match self {
            Self::Refused(reason) => ("refuse", (*reason).into(), None),
            Self::MissingReceipt => (
                "cannot_decide",
                "native close has no live protected child receipt".into(),
                Some("protected_child_receipt"),
            ),
            Self::PendingClose(_) => Self::Journal(journal::Error::Pending).decision(),
            Self::Journal(error) => {
                let reason = error.to_string();
                match error {
                    journal::Error::Capacity | journal::Error::Replay => ("refuse", reason, None),
                    journal::Error::Pending
                    | journal::Error::Malformed
                    | journal::Error::Unsupported(_)
                    | journal::Error::Conflict => {
                        ("cannot_decide", reason, Some("protected_child_journal"))
                    }
                }
            }
        }
    }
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
    refuse_terminal_post(event.phase(), prior)?;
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
    let retain_pending_denial = |conn: &mut redis::Connection, parent: &Parent, operation| {
        let mut terminal = observed.journal.clone();
        let retained = terminal
            .retain_pending_refusal(
                parent.clone(),
                call.clone(),
                operation,
                callback.generation(),
                now,
            )
            .map_err(|error| error.to_string())
            .and_then(|()| observed.replace(conn, &prefix, parent, &terminal, &verify));
        let pending = PreFailure::Journal(journal::Error::Pending);
        if let Err(reason) = retained {
            eprintln!("Native child PRE refusal could not be retained. {reason}");
        } else {
            project(
                parent,
                &call,
                "child-refusal",
                [(attempt::Phase::Admission, refusal_event(&event, &pending))],
            );
        }
        pending.decision().1
    };
    let operation = operation_for(
        &event,
        prior,
        current.as_ref().map(|(_, tickets)| tickets.as_slice()),
        &observed.journal,
    );
    let operation = match operation {
        Err(PreFailure::PendingClose(operation)) => {
            let (parent, _) = current
                .as_ref()
                .ok_or("native child admission requires current assignment")?;
            return Err(retain_pending_denial(&mut conn, parent, operation));
        }
        other => other,
    };
    let mut refuse = |failure: PreFailure| {
        project_pre_failure(
            &event,
            prior,
            current.as_ref().map(|(parent, _)| parent),
            failure,
            |parent| {
                observed
                    .confirm(&mut conn, &prefix, parent, &verify)
                    .is_ok()
            },
            |parent, event| {
                project(
                    parent,
                    &call,
                    "child-refusal",
                    [(attempt::Phase::Admission, event)],
                )
            },
        )
    };
    let operation = operation.map_err(&mut refuse)?;
    match event.phase() {
        Phase::PreToolUse => {
            let (parent, _) = current
                .as_ref()
                .ok_or("native child admission requires current assignment")?;
            let original = if let Some(prior) = prior {
                if prior.terminal_pre_refusal() {
                    observed
                        .journal
                        .verify_refused_replay(parent, &call, &operation, callback.generation())
                        .map_err(|error| error.to_string())?;
                    observed.confirm(&mut conn, &prefix, parent, verify)?;
                    return Err(refused_replay_reason(parent, &call));
                }
                observed
                    .journal
                    .verify_pending_replay(parent, &call, &operation, callback.generation())
                    .map_err(|error| error.to_string())?;
                observed.confirm(&mut conn, &prefix, parent, verify)?;
                Some(prior)
            } else {
                match next.reserve(parent.clone(), call.clone(), operation.clone(), now) {
                    Ok(()) => {}
                    Err(journal::Error::Pending) => {
                        return Err(retain_pending_denial(&mut conn, parent, operation));
                    }
                    Err(error) => return Err(refuse(error.into())),
                }
                next.bind_original_generation(&call, callback.generation())
                    .map_err(|error| refuse(error.into()))?;
                observed.replace(&mut conn, &prefix, parent, &next, verify)?;
                next.find(&call)
            };
            if let Some(original) = original {
                project_receipt(original);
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
            if let Some(receipt) = next.find(&call) {
                project_receipt(receipt);
            }
            result
        }
    }
}

#[implements("FR-057-AC-33")]
fn refuse_terminal_post(phase: Phase, original: Option<&Receipt>) -> Result<(), &'static str> {
    if phase == Phase::PostToolUse && original.is_some_and(Receipt::terminal_pre_refusal) {
        return Err("native child outcome cannot apply to a refused admission");
    }
    Ok(())
}

fn refused_replay_reason(parent: &Parent, call: &Call) -> String {
    const UNKNOWN: &str = "native child admission was refused; original reason unavailable";
    let deadline = std::time::Instant::now() + attempt::SUPERVISOR_AUDIT_WINDOW;
    attempt::connect_bounded(deadline)
        .and_then(|(prefix, mut conn)| refusal_reason_on(&mut conn, &prefix, parent, call))
        .ok()
        .flatten()
        .unwrap_or_else(|| UNKNOWN.into())
}

fn refusal_reason_on(
    conn: &mut redis::Connection,
    prefix: &str,
    parent: &Parent,
    call: &Call,
) -> Result<Option<String>, &'static str> {
    let id = attempt_id(parent, call, "child-refusal")?;
    let records = attempt::read(conn, prefix, &parent.program, &parent.binding.address, &id)?;
    let pending = journal::Error::Pending.to_string();
    Ok(records
        .into_iter()
        .find(|row| {
            row.phase == attempt::Phase::Admission
                && row.event["decision"]["missing_fact"] == "protected_child_journal"
                && row.event["decision"]["resolution"] == pending
        })
        .map(|_| pending))
}

fn operation_for(
    event: &Event,
    prior: Option<&Receipt>,
    assigned: Option<&[String]>,
    journal: &journal::Journal,
) -> Result<Operation, PreFailure> {
    match event.tool_name.as_str() {
        "spawn_agent" => {
            let input: SpawnInput = serde_json::from_value(event.tool_input.clone())
                .map_err(|_| PreFailure::Refused("native spawn input is malformed"))?;
            let allowed = if let Some(prior) = prior {
                let Operation::Spawn { dispatch, .. } = &prior.operation else {
                    return Err(PreFailure::Refused(
                        "native spawn conflicts with the original operation",
                    ));
                };
                // Preserve dispatch order from the authenticated original operation.
                let mut allowed = dispatch.tickets.clone();
                allowed.extend(
                    prior
                        .parent
                        .assignment
                        .tickets
                        .keys()
                        .filter(|id| !dispatch.tickets.contains(id))
                        .cloned(),
                );
                allowed
            } else {
                assigned
                    .ok_or(PreFailure::Refused(
                        "native spawn has no protected admission",
                    ))?
                    .to_vec()
            };
            let (dispatch, envelope_digest) =
                parse_envelope(&input.message, &allowed).map_err(PreFailure::Refused)?;
            Ok(Operation::Spawn {
                dispatch,
                envelope_digest,
            })
        }
        "multi_agent_v1close_agent" => {
            let input: CloseInput = serde_json::from_value(event.tool_input.clone())
                .map_err(|_| PreFailure::Refused("native close input is malformed"))?;
            if !valid_child_id(&input.target) {
                return Err(PreFailure::Refused("native close target is invalid"));
            }
            let spawn_call = if let Some(prior) = prior {
                let Operation::Close { spawn_call, .. } = &prior.operation else {
                    return Err(PreFailure::Refused(
                        "native close conflicts with the original operation",
                    ));
                };
                spawn_call.clone()
            } else {
                match journal.occupancy() {
                    Ok(live) => live
                        .get(input.target.as_str())
                        .ok_or(PreFailure::MissingReceipt)?
                        .call
                        .clone(),
                    Err(journal::Error::Pending) if event.phase() == Phase::PreToolUse => {
                        let spawn_call = journal
                            .pending_close_denial_anchor(&input.target)?
                            .ok_or(PreFailure::MissingReceipt)?;
                        return Err(PreFailure::PendingClose(Operation::Close {
                            child: input.target,
                            spawn_call,
                        }));
                    }
                    Err(error) => return Err(error.into()),
                }
            };
            Ok(Operation::Close {
                child: input.target,
                spawn_call,
            })
        }
        _ => Err(PreFailure::Refused(
            "native child operation is not authorized",
        )),
    }
}

#[implements("FR-057-AC-37", "FR-057-AC-33")]
fn project_pre_failure(
    event: &Event,
    prior: Option<&Receipt>,
    parent: Option<&Parent>,
    failure: PreFailure,
    verify: impl FnOnce(&Parent) -> bool,
    publish: impl FnOnce(&Parent, Value),
) -> String {
    if event.phase() == Phase::PreToolUse
        && prior.is_none()
        && let Some(parent) = parent
        && verify(parent)
    {
        // A decision without a protected reservation never supplies an admission.
        publish(parent, refusal_event(event, &failure));
    }
    failure.decision().1
}

fn refusal_event(event: &Event, failure: &PreFailure) -> Value {
    let (result, reason, missing_fact) = failure.decision();
    json!({"result":result, "resolution":reason,
        "missing_fact":missing_fact, "tool":event.tool_name})
}

#[implements("FR-057-AC-37", "FR-057-AC-36")]
fn project_receipt(receipt: &Receipt) {
    project(
        &receipt.parent,
        &receipt.call,
        "child",
        receipt_phases(receipt),
    );
}

fn receipt_phases(receipt: &Receipt) -> impl Iterator<Item = (attempt::Phase, Value)> {
    let admission = json!({"result":"allow","resolution":"reserved","operation":receipt.operation,
        "reserved_ms":receipt.reserved_at_ms});
    std::iter::once((attempt::Phase::Admission, admission)).chain(receipt.original_outcome().map(
        |outcome| {
            (
                attempt::Phase::Outcome,
                json!({"result":"observed","resolution":outcome}),
            )
        },
    ))
}

fn project(
    parent: &Parent,
    call: &Call,
    branch: &str,
    phases: impl IntoIterator<Item = (attempt::Phase, Value)>,
) {
    let deadline = std::time::Instant::now() + attempt::SUPERVISOR_AUDIT_WINDOW;
    let result = attempt::connect_bounded(deadline).and_then(|(prefix, mut conn)| {
        project_on(&mut conn, &prefix, parent, call, branch, phases)
    });
    if let Err(reason) = result {
        eprintln!("Native child attempt audit unavailable. {reason}");
    }
}

fn project_on(
    conn: &mut redis::Connection,
    prefix: &str,
    parent: &Parent,
    call: &Call,
    branch: &str,
    phases: impl IntoIterator<Item = (attempt::Phase, Value)>,
) -> Result<(), &'static str> {
    let id = attempt_id(parent, call, branch)?;
    let context = Context {
        program: &parent.program,
        lane: &parent.binding.address,
        session: &call.session_id,
        child: None,
    };
    for (phase, event) in phases {
        let row = attempt::Record::new(
            &context,
            &id,
            phase,
            json!({"decision_point":"native_child_operation","call":call,"decision":event}),
        );
        attempt::write(conn, prefix, &row)?;
    }
    Ok(())
}

fn attempt_id(parent: &Parent, call: &Call, branch: &str) -> Result<attempt::Id, &'static str> {
    attempt::Id::parse(&format!("{branch}-{}", call_key(parent, call)?))
        .ok_or("invalid child attempt ID")
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::lead::declared_child::{journal::tests::fixture, test_relay::TestRelay};

    #[test]
    #[trace("FR-057-AC-37", "FR-057-AC-36")]
    fn matched_child_post_repairs_a_failed_pre_audit_from_the_original_receipt() {
        let relay = TestRelay::with_programs([]);
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut conn = client.get_connection().unwrap();
        let prefix = &relay.prefix;
        let (mut journal, parent, call, operation) = fixture();
        journal
            .reserve(parent.clone(), call.clone(), operation.clone(), 2)
            .unwrap();
        journal.bind_original_generation(&call, 7).unwrap();
        let id = attempt_id(&parent, &call, "child").unwrap();
        let context = Context {
            program: &parent.program,
            lane: &parent.binding.address,
            session: &call.session_id,
            child: None,
        };
        let admission = attempt::Record::new(&context, &id, attempt::Phase::Admission, json!({}));
        let key = admission.key(prefix);
        redis::cmd("SET")
            .arg(&key)
            .arg("wrong Redis type")
            .exec(&mut conn)
            .unwrap();
        let protected = journal.find(&call).unwrap();
        assert!(
            project_on(
                &mut conn,
                prefix,
                &parent,
                &call,
                "child",
                receipt_phases(protected)
            )
            .is_err()
        );
        drop(conn);
        let mut conn = client.get_connection().unwrap();
        redis::cmd("DEL").arg(&key).exec(&mut conn).unwrap();
        assert!(
            attempt::read(&mut conn, prefix, context.program, context.lane, &id)
                .unwrap()
                .is_empty()
        );

        for observed_at_ms in [3, 30] {
            journal
                .record_provider_outcome(
                    &parent,
                    &call,
                    &operation,
                    7,
                    Observation {
                        outcome: Outcome::Spawned {
                            child: "01a2b3c4-d5e6-47f8-9012-3456789abcd0".into(),
                        },
                        observed_at_ms,
                    },
                )
                .unwrap();
            let protected = journal.find(&call).unwrap();
            project_on(
                &mut conn,
                prefix,
                &parent,
                &call,
                "child",
                receipt_phases(protected),
            )
            .unwrap();
        }
        let phases = attempt::read(&mut conn, prefix, context.program, context.lane, &id).unwrap();
        assert_eq!(
            phases.iter().map(|row| row.phase).collect::<Vec<_>>(),
            [attempt::Phase::Admission, attempt::Phase::Outcome]
        );
        assert_eq!(phases[0].event["decision"]["reserved_ms"], 2);
        assert_eq!(
            phases[1].event["decision"]["resolution"]["observed_at_ms"],
            3
        );
        let recent: usize = redis::cmd("XLEN")
            .arg(admission.stream(prefix))
            .query(&mut conn)
            .unwrap();
        assert_eq!(recent, 2);
    }

    #[test]
    #[trace("FR-057-AC-37", "FR-057-AC-33")]
    fn child_pre_audit_retains_missing_receipts_and_refusals_only_when_verified() {
        let relay = TestRelay::with_programs([]);
        let mut conn = redis::Client::open(relay.url.as_str())
            .unwrap()
            .get_connection()
            .unwrap();
        let prefix = &relay.prefix;
        let (journal, parent, call, _) = fixture();
        let mut event = Event {
            hook_event_name: Phase::PreToolUse,
            session_id: call.session_id.clone(),
            turn_id: call.turn_id.clone(),
            tool_use_id: call.tool_use_id.clone(),
            tool_name: "multi_agent_v1close_agent".into(),
            transcript_path: std::path::PathBuf::new(),
            tool_input: json!({"target":"01a2b3c4-d5e6-47f8-9012-3456789abcd0"}),
            tool_response: None,
        };
        let failure = operation_for(&event, None, Some(&[]), &journal).unwrap_err();
        let reason = project_pre_failure(
            &event,
            None,
            Some(&parent),
            failure,
            |verified| verified == &parent,
            |parent, value| {
                project_on(
                    &mut conn,
                    prefix,
                    parent,
                    &call,
                    "child-refusal",
                    [(attempt::Phase::Admission, value)],
                )
                .unwrap()
            },
        );
        assert_eq!(reason, "native close has no live protected child receipt");
        let id = attempt_id(&parent, &call, "child-refusal").unwrap();
        let phases = attempt::read(
            &mut conn,
            prefix,
            &parent.program,
            &parent.binding.address,
            &id,
        )
        .unwrap();
        assert_eq!(phases[0].event["decision"]["result"], "cannot_decide");
        assert_eq!(
            phases[0].event["decision"]["missing_fact"],
            "protected_child_receipt"
        );
        assert!(journal.find(&call).is_none());

        let mut published = None;
        project_pre_failure(
            &event,
            None,
            Some(&parent),
            journal::Error::Capacity.into(),
            |_| true,
            |_, value| published = Some(value),
        );
        assert_eq!(published.unwrap()["result"], "refuse");
        project_pre_failure(
            &event,
            None,
            Some(&parent),
            PreFailure::MissingReceipt,
            |_| false,
            |_, _| panic!("unverified PRE must not publish"),
        );
        event.hook_event_name = Phase::PostToolUse;
        project_pre_failure(
            &event,
            None,
            Some(&parent),
            PreFailure::MissingReceipt,
            |_| panic!("unmatched POST must not enter admission verification"),
            |_, _| panic!("unmatched POST must not publish"),
        );
    }

    #[test]
    #[trace("FR-057-AC-33")]
    fn terminal_pending_pre_refusal_survives_settlement_and_keeps_new_calls_eligible() {
        let relay = TestRelay::with_programs([]);
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut conn = client.get_connection().unwrap();
        let prefix = &relay.prefix;
        let (mut journal, parent, first, operation) = fixture();
        journal
            .reserve(parent.clone(), first.clone(), operation.clone(), 2)
            .unwrap();
        journal.bind_original_generation(&first, 7).unwrap();
        let original = journal.find(&first).unwrap().clone();
        let coverage = journal.coverage.clone();
        let key = store::journal_key(prefix, &parent.program, &parent.binding);
        redis::cmd("SET")
            .arg(&key)
            .arg(journal.encode().unwrap())
            .exec(&mut conn)
            .unwrap();
        let lane = &parent.binding.address;
        redis::cmd("HSET")
            .arg(crate::lead::epochs::scope_versions_key(prefix))
            .arg(lane)
            .arg(&parent.assignment.revision)
            .arg(format!("epoch:{lane}"))
            .arg(serde_json::to_string(&parent.assignment).unwrap())
            .exec(&mut conn)
            .unwrap();
        let read_cut = |conn: &mut redis::Connection| {
            store::load(
                conn,
                prefix,
                &parent.program,
                &parent.binding,
                &coverage.hook_digest,
            )
            .unwrap()
        };

        let refused = Call {
            tool_use_id: "second".into(),
            ..first.clone()
        };
        let cut = read_cut(&mut conn);
        let mut next = cut.journal.clone();
        assert_eq!(
            next.reserve(parent.clone(), refused.clone(), operation.clone(), 3),
            Err(journal::Error::Pending)
        );
        next.retain_pending_refusal(parent.clone(), refused.clone(), operation.clone(), 7, 3)
            .unwrap();
        cut.replace(&mut conn, prefix, &parent, &next, || Ok(()))
            .unwrap();
        let cut = read_cut(&mut conn);
        assert_eq!(cut.journal.find(&first), Some(&original));
        assert_eq!(
            refusal_reason_on(&mut conn, prefix, &parent, &refused).unwrap(),
            None
        );
        let reason = journal::Error::Pending.to_string();
        project_on(
            &mut conn,
            prefix,
            &parent,
            &refused,
            "child-refusal",
            [(
                attempt::Phase::Admission,
                json!({"result":"cannot_decide",
                "resolution":reason, "missing_fact":"protected_child_journal"}),
            )],
        )
        .unwrap();
        assert_eq!(
            refusal_reason_on(&mut conn, prefix, &parent, &refused).unwrap(),
            Some(reason)
        );

        let mut paired = cut.journal.clone();
        paired
            .record_provider_outcome(
                &parent,
                &first,
                &operation,
                7,
                Observation {
                    outcome: Outcome::Spawned {
                        child: "01a2b3c4-d5e6-47f8-9012-3456789abcd0".into(),
                    },
                    observed_at_ms: 4,
                },
            )
            .unwrap();
        cut.retain_original(
            &mut conn,
            prefix,
            &parent.program,
            &parent.binding,
            &paired,
            || Ok(()),
        )
        .unwrap();
        let cut = read_cut(&mut conn);
        let mut settled = cut.journal.clone();
        assert!(settled.settle_provider_outcome(&first, false).unwrap());
        cut.replace(&mut conn, prefix, &parent, &settled, || Ok(()))
            .unwrap();

        let cut = read_cut(&mut conn);
        let denied = cut.journal.find(&refused).unwrap();
        assert!(denied.terminal_pre_refusal());
        assert_eq!(denied.result.as_ref().unwrap().observed_at_ms, 3);
        assert!(denied.original_outcome().is_none());
        assert_eq!(cut.occupancy().unwrap().len(), 1);
        assert!(!cut.journal.find(&first).unwrap().terminal_pre_refusal());
        assert!(
            cut.journal
                .find(&first)
                .unwrap()
                .original_outcome()
                .is_some()
        );
        cut.journal
            .verify_refused_replay(&parent, &refused, &operation, 7)
            .unwrap();
        assert!(
            cut.journal
                .verify_refused_replay(&parent, &refused, &operation, 8)
                .is_err()
        );
        cut.confirm(&mut conn, prefix, &parent, || Ok(())).unwrap();
        assert!(refuse_terminal_post(Phase::PostToolUse, Some(denied)).is_err());
        assert_eq!(read_cut(&mut conn).raw(), cut.raw());

        let mut next = cut.journal.clone();
        assert_eq!(
            next.reserve(parent.clone(), refused, operation.clone(), 5),
            Err(journal::Error::Replay)
        );
        let distinct = Call {
            tool_use_id: "third".into(),
            ..first
        };
        next.reserve(parent.clone(), distinct.clone(), operation, 5)
            .unwrap();
        next.bind_original_generation(&distinct, 7).unwrap();
        cut.replace(&mut conn, prefix, &parent, &next, || Ok(()))
            .unwrap();
        assert!(
            read_cut(&mut conn)
                .journal
                .find(&distinct)
                .unwrap()
                .result
                .is_none()
        );
    }

    #[test]
    #[trace("FR-057-AC-33")]
    fn pending_close_denial_uses_the_committed_spawn_and_survives_unrelated_settlement() {
        let (mut journal, parent, spawn, spawn_operation) = fixture();
        let child = "01a2b3c4-d5e6-47f8-9012-3456789abcd0";
        journal
            .reserve(parent.clone(), spawn.clone(), spawn_operation.clone(), 2)
            .unwrap();
        journal.bind_original_generation(&spawn, 7).unwrap();
        journal
            .record_provider_outcome(
                &parent,
                &spawn,
                &spawn_operation,
                7,
                Observation {
                    outcome: Outcome::Spawned {
                        child: child.into(),
                    },
                    observed_at_ms: 3,
                },
            )
            .unwrap();
        assert!(journal.settle_provider_outcome(&spawn, false).unwrap());
        let unrelated = Call {
            tool_use_id: "unrelated-spawn".into(),
            ..spawn.clone()
        };
        journal
            .reserve(
                parent.clone(),
                unrelated.clone(),
                spawn_operation.clone(),
                4,
            )
            .unwrap();
        journal.bind_original_generation(&unrelated, 7).unwrap();
        let close = Call {
            tool_use_id: "close-1".into(),
            ..spawn.clone()
        };
        let mut event = Event {
            hook_event_name: Phase::PreToolUse,
            session_id: close.session_id.clone(),
            turn_id: close.turn_id.clone(),
            tool_use_id: close.tool_use_id.clone(),
            tool_name: "multi_agent_v1close_agent".into(),
            transcript_path: std::path::PathBuf::new(),
            tool_input: json!({"target":"01a2b3c4-d5e6-47f8-9012-3456789abcd1"}),
            tool_response: None,
        };
        assert!(matches!(
            operation_for(&event, None, Some(&[]), &journal),
            Err(PreFailure::MissingReceipt)
        ));
        event.tool_input = json!({"target":child});
        let Err(PreFailure::PendingClose(operation)) =
            operation_for(&event, None, Some(&[]), &journal)
        else {
            panic!("the committed spawn is an anchor for a denial alone");
        };
        assert_eq!(
            operation,
            Operation::Close {
                child: child.into(),
                spawn_call: spawn.clone()
            }
        );
        assert_eq!(
            journal.reserve(parent.clone(), close.clone(), operation.clone(), 5),
            Err(journal::Error::Pending)
        );
        journal
            .retain_pending_refusal(parent.clone(), close.clone(), operation.clone(), 7, 5)
            .unwrap();
        journal = journal::Journal::decode(&journal.encode().unwrap()).unwrap();

        journal
            .record_provider_outcome(
                &parent,
                &unrelated,
                &spawn_operation,
                7,
                Observation {
                    outcome: Outcome::Rejected,
                    observed_at_ms: 6,
                },
            )
            .unwrap();
        assert!(journal.settle_provider_outcome(&unrelated, false).unwrap());
        assert!(!journal.find(&unrelated).unwrap().terminal_pre_refusal());
        assert!(journal.occupancy().unwrap().contains_key(child));
        let denied = journal.find(&close).unwrap();
        assert!(denied.terminal_pre_refusal());
        assert!(denied.original_outcome().is_none());
        assert!(refuse_terminal_post(Phase::PostToolUse, Some(denied)).is_err());
        let replay = operation_for(&event, Some(denied), Some(&[]), &journal).unwrap();
        assert_eq!(replay, operation);
        journal
            .verify_refused_replay(&parent, &close, &replay, 7)
            .unwrap();
        assert_eq!(
            journal.reserve(parent.clone(), close.clone(), replay, 7),
            Err(journal::Error::Replay)
        );
        let distinct = Call {
            tool_use_id: "close-2".into(),
            ..close
        };
        event.tool_use_id.clone_from(&distinct.tool_use_id);
        let permitted = operation_for(&event, None, Some(&[]), &journal).unwrap();
        journal
            .reserve(parent, distinct.clone(), permitted, 7)
            .unwrap();
        assert!(journal.find(&distinct).unwrap().result.is_none());
    }
}
