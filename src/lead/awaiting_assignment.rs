// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The no-ticket native main Stop, before tracker-dependent scoped evaluation.

use std::{
    collections::BTreeMap,
    os::unix::fs::MetadataExt,
    path::Path,
    time::{Duration, Instant},
};

use ix_trace_rs::implements;
use relay_work_wire::{Binding, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    Event, Target, declared_child,
    declared_policy::{self, Decision, EffectResult, Input, Resolution, TrackerRead},
};
use crate::{
    agents::lead_eval::{self, NativeChildHookCaller},
    fleet::{FleetConfig, WhenRelayUnreachable, ledger::declared_cases::CaseStore},
    role_state::{DeclaredDeclaration, Role, TurnResult},
};

#[cfg(test)]
#[path = "../../tests/support/relay.rs"]
mod test_relay;

const RULE: &str = "LaneAwaitingFleetAssignment";
const MAX_INITIAL_ROLLOUT_BYTES: u64 = 4 * 1024 * 1024;
const IO_TIMEOUT: Duration = Duration::from_millis(400);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Origin {
    binding: Binding,
    generation: u64,
    turn_id: String,
    assistant_item_id: String,
}

#[derive(Eq, PartialEq)]
struct NativeProof {
    origin: Origin,
    first_model_turn: String,
    rollout: RolloutRevision,
}

/// Exact protected native record generation, held only while qualifying the Stop.
#[derive(Eq, PartialEq)]
struct RolloutRevision {
    device: u64,
    inode: u64,
    bytes: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl RolloutRevision {
    fn read(path: &Path) -> Result<Self, &'static str> {
        let record = std::fs::symlink_metadata(path)
            .map_err(|_| "verified native parent rollout unavailable")?;
        if !record.is_file() || record.len() > MAX_INITIAL_ROLLOUT_BYTES {
            return Err("complete initial native Stop history is unavailable");
        }
        Ok(Self {
            device: record.dev(),
            inode: record.ino(),
            bytes: record.len(),
            modified: (record.mtime(), record.mtime_nsec()),
            changed: (record.ctime(), record.ctime_nsec()),
        })
    }
}

#[implements("FR-057-AC-25")]
pub(super) fn response(target: &Target, event: &Event, deadline: Instant) -> Option<Value> {
    let policy = declared_policy::embedded().ok()?;
    if !policy.rule_ids().any(|rule| rule == RULE) {
        return None;
    }
    respond_with_work(super::read_work(target, Some(event)), |work| {
        verify_and_commit(target, event, work, deadline, policy)
    })
}

fn respond_with_work(
    work: Result<Snapshot, &'static str>,
    on_empty: impl FnOnce(&Snapshot) -> Result<(), &'static str>,
) -> Option<Value> {
    let work = match work {
        Ok(work) => work,
        Err(reason) => return Some(refusal(reason)),
    };
    if work.scope.is_some() {
        return None;
    }
    Some(match on_empty(&work) {
        Ok(()) => {
            let declaration = DeclaredDeclaration {
                role: Role::CodeLead,
                state: "awaiting_assignment".into(),
                result: TurnResult::Waiting,
                next_move: None,
            };
            let status = serde_json::to_string(&declaration).ok()?;
            json!({"systemMessage":format!("Declared ROLE_STATE {status}.")})
        }
        Err(reason) => refusal(reason),
    })
}

fn exact_empty_work(target: &Target, work: &Snapshot) -> Result<(), &'static str> {
    if work.version != relay_work_wire::SNAPSHOT_VERSION
        || !super::fresh_ms(crate::coordinator::now_ms(), work.observed_at_ms, 10_000)
        || work.binding.address != target.lane
        || work.binding.kind != "codex"
        || work.scope.is_some()
        || work.paused.is_some()
        || !work.assignments.is_empty()
    {
        return Err("current native lane has unverified or existing work authority");
    }
    Ok(())
}

fn verify_and_commit(
    target: &Target,
    event: &Event,
    work: &Snapshot,
    deadline: Instant,
    policy: &declared_policy::Policy,
) -> Result<(), &'static str> {
    exact_empty_work(target, work)?;
    let binding = super::codex_wake::work_binding(&work.binding)
        .ok_or("native Relay work binding is invalid")?;
    let (callback, spawn_granted) = lead_eval::lead_stop_caller(&target.program, &work.binding)?;
    let native = authenticated_native_stop(target, work, event, &callback, spawn_granted)?;
    let settings = crate::settings_value().map_err(|_| "fleet settings unavailable")?;
    let (fleet, definition) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(&target.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "registered fleet program unavailable")?;
    let definition = definition
        .filter(|program| {
            program.name() == target.program && program.lane_addresses().contains(&target.lane)
        })
        .ok_or("target lane is not registered in the exact fleet program")?;
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "protected Relay settings unavailable")?;
    let prefix = &settings.prefix.value;
    let url = settings.url.value.as_str();
    let mut relay = relay_core::Relay::connect(url, IO_TIMEOUT)
        .map_err(|_| "protected assignment source unavailable")?
        .with_prefix(prefix.clone());
    exact_unassigned(&mut relay, &target.lane)?;
    let mut cases =
        CaseStore::for_fleet(&fleet).map_err(|_| "protected case source unavailable")?;
    if !cases.lane_case_absent(&target.program, &target.lane)? {
        return Err("protected lane case exists");
    }
    let selected = decision(policy)?;
    let client = redis::Client::open(url).map_err(|_| "protected Stop journal unavailable")?;
    let mut conn = client
        .get_connection_with_timeout(IO_TIMEOUT)
        .map_err(|_| "protected Stop journal unavailable")?;
    conn.set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|_| "protected Stop journal unavailable")?;
    conn.set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|_| "protected Stop journal unavailable")?;
    cases.with_lane_case_absent(&target.program, &target.lane, || {
        commit(
            &mut conn,
            prefix,
            target,
            definition.revision(),
            &native,
            &selected,
            || {
                exact_unassigned(&mut relay, &target.lane)?;
                let fresh = recheck_work(&mut relay, target, &binding)?;
                if fresh.binding != native.origin.binding
                    || authenticated_native_stop(target, &fresh, event, &callback, spawn_granted)?
                        != native
                    || Instant::now() >= deadline
                {
                    return Err("native Stop proof changed or expired before commit");
                }
                callback.check_current()
            },
        )
    })
}

fn recheck_work(
    relay: &mut relay_core::Relay,
    target: &Target,
    binding: &relay_core::work::WorkBinding,
) -> Result<Snapshot, &'static str> {
    let now = relay
        .relay_now_ms()
        .map_err(|_| "protected Relay clock unavailable")?;
    let work = relay
        .work_snapshot(binding, now)
        .map_err(|_| "protected Relay work snapshot unavailable")?;
    exact_empty_work(target, &work)?;
    Ok(work)
}

fn exact_unassigned(relay: &mut relay_core::Relay, lane: &str) -> Result<(), &'static str> {
    if relay
        .lane_scope_versioned(lane)
        .map_err(|_| "protected assignment source unavailable")?
        != (None, 0)
    {
        return Err(
            "Relay lane assignment is present or its empty generation is no longer initial",
        );
    }
    Ok(())
}

#[implements("FR-057-AC-25")]
fn commit(
    conn: &mut redis::Connection,
    prefix: &str,
    target: &Target,
    revision: u64,
    proof: &NativeProof,
    selected: &Decision,
    recheck: impl FnOnce() -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let unavailable = |_| "protected Stop journal unavailable";
    let scope = format!("{prefix}lane:scope");
    let scope_versions = super::epochs::scope_versions_key(prefix);
    let program_key = format!("{prefix}program:{}", target.program);
    let program = target.program.to_ascii_lowercase();
    let lane = target.lane.to_ascii_lowercase();
    let session = &proof.origin.binding.session;
    // Exact source keys from Relay's work_snapshot, including both pause producers.
    let incarnation = proof.origin.binding.key();
    let work = format!("{prefix}work:{incarnation}");
    let activity = format!("{prefix}work-activity:{incarnation}");
    let operator_pause = format!("{prefix}lane:pause");
    let child = format!("{prefix}board:declared-child:v2:{program}:{lane}:{session}");
    let initial_key =
        format!("{prefix}board:halt:awaiting-assignment:v1:{program}:{lane}:{session}");
    let turn_key = format!("{initial_key}:{}", proof.origin.turn_id);
    let stream = format!("{prefix}board:halt:events:v1:{program}");
    redis::cmd("WATCH")
        .arg(&[
            &scope,
            &scope_versions,
            &work,
            &activity,
            &operator_pause,
            &program_key,
            &child,
            &initial_key,
            &turn_key,
            &stream,
        ])
        .exec(conn)
        .map_err(unavailable)?;
    let (actual_revision, (epoch_revision, epoch), child_exists, initial, prior, stream_type): (
        Option<u64>,
        (Option<String>, Option<String>),
        bool,
        Option<String>,
        Option<String>,
        String,
    ) = redis::pipe()
        .hget(&program_key, "revision")
        .cmd("HMGET")
        .arg(&scope_versions)
        .arg(target.lane.to_lowercase())
        .arg(format!("epoch:{}", target.lane.to_lowercase()))
        .exists(&child)
        .get(&initial_key)
        .get(&turn_key)
        .cmd("TYPE")
        .arg(&stream)
        .query(conn)
        .map_err(unavailable)?;
    if actual_revision != Some(revision)
        || epoch_revision.is_some()
        || epoch.is_some()
        || child_exists
        || !matches!(stream_type.as_str(), "none" | "stream")
    {
        return Err(
            "program, scope, or structured native work authority changed before Stop commit",
        );
    }
    let initial = initial
        .as_deref()
        .map(serde_json::from_str::<Origin>)
        .transpose()
        .map_err(|_| "initial awaiting-assignment Stop proof is malformed")?;
    let origin = &proof.origin;
    let first = origin.turn_id == proof.first_model_turn;
    if !initial_admits(initial.as_ref(), proof) {
        return Err("complete initial native work authority is unavailable for this Stop");
    }
    let encoded =
        serde_json::to_string(origin).map_err(|_| "native Stop proof cannot be encoded")?;
    let mut pipe = redis::pipe();
    pipe.atomic();
    match prior.as_deref() {
        Some(prior) if prior == encoded => {
            pipe.cmd("PING").ignore();
        }
        Some(_) => return Err("another native Stop already committed for this exact turn"),
        None => {
            if first {
                pipe.set(&initial_key, &encoded).ignore();
            }
            pipe.set(&turn_key, &encoded).ignore();
            let data = json!({
                "v":1, "attempt":format!("{session}:{}", origin.turn_id),
                "program":target.program, "lane":target.lane, "session":session, "child":null,
                "observed_ms":crate::coordinator::now_ms(),
                "event":{
                    "decision_point":"lane_awaiting_assignment", "rule_id":selected.rule_id,
                    "result":selected.effect.result, "resolution":selected.resolution,
                    "tracker_read":selected.effect.tracker_read, "scope_revision":0,
                    "program_revision":revision, "origin":origin,
                    "action":"allow_stop", "outcome":"awaiting_assignment"
                }
            });
            pipe.cmd("XADD")
                .arg(&stream)
                .arg("MAXLEN")
                .arg("~")
                .arg(10_000)
                .arg("*")
                .arg("data")
                .arg(data.to_string())
                .ignore();
        }
    }
    recheck()?;
    pipe.query::<Option<()>>(conn)
        .map_err(unavailable)?
        .ok_or("assignment or protected Stop authority changed during commit")
}

fn initial_admits(initial: Option<&Origin>, current: &NativeProof) -> bool {
    let origin = &current.origin;
    match initial {
        None => origin.turn_id == current.first_model_turn,
        Some(initial) => {
            initial.turn_id == current.first_model_turn
                && initial.binding == origin.binding
                && initial.generation == origin.generation
                && (origin.turn_id != current.first_model_turn || initial == origin)
        }
    }
}

fn refusal(reason: &str) -> Value {
    json!({"decision":"block","reason":format!("Declared lead awaiting assignment refused. {reason}")})
}

fn decision(policy: &declared_policy::Policy) -> Result<Decision, &'static str> {
    let input = Input::Lane {
        facts: [
            ("lane_unassigned_verified".into(), Some(true)),
            ("lane_case_absence_verified".into(), Some(true)),
            ("lane_native_stop_verified".into(), Some(true)),
            ("lane_authority_missing".into(), Some(false)),
            ("live_child_unbound".into(), Some(false)),
        ]
        .into(),
        scope: vec![],
        unbound_children: vec![],
        case_moves: BTreeMap::new(),
        missing_case_evidence: BTreeMap::new(),
        missing_halt: vec![],
        missing_lane_source: None,
    };
    let result = policy
        .evaluate(&input)
        .map_err(|_| "verified empty lane policy evaluation failed")?;
    if result.rule_id.as_deref() != Some(RULE)
        || result.resolution != Resolution::Matched
        || result.effect.result != EffectResult::AwaitAssignment
        || result.effect.tracker_read != Some(TrackerRead::None)
    {
        return Err("pinned policy did not authorize an awaiting-assignment Stop");
    }
    Ok(result)
}

fn authenticated_native_stop(
    target: &Target,
    work: &Snapshot,
    event: &Event,
    callback: &NativeChildHookCaller,
    spawn_granted: bool,
) -> Result<NativeProof, &'static str> {
    let binding = &work.binding;
    let turn = event
        .turn_id
        .as_ref()
        .and_then(Value::as_str)
        .filter(|turn| relay_core::scope::is_uuid(turn))
        .ok_or("native Stop turn identity unavailable")?;
    let message = event
        .halt
        .last_assistant_message()
        .filter(|message| !message.is_empty())
        .ok_or("native final assistant message unavailable")?;
    let files = super::eval_sources::role_files(binding)
        .map_err(|_| "verified native parent rollout unavailable")?;
    if binding.session != event.session_id
        || event
            .transcript_path
            .as_ref()
            .and_then(Value::as_str)
            .map(Path::new)
            != Some(files.parent.as_path())
        || !relay_core::scope::is_uuid(&binding.session)
        || !files.children.is_empty()
    {
        return Err("native Stop parent or complete initial history is unverified");
    }
    verify_generated_hooks(&files.home, target, spawn_granted)?;
    let (records, rollout) = native_history(&files.parent)?;
    let (first_model_turn, assistant_item_id) =
        verified_turn(&records, &binding.session, turn, message)
            .ok_or("native Stop or complete empty work evidence is unverified")?;
    callback.check_current()?;
    Ok(NativeProof {
        origin: Origin {
            binding: binding.clone(),
            generation: callback.generation(),
            turn_id: turn.to_owned(),
            assistant_item_id,
        },
        first_model_turn,
        rollout,
    })
}

fn native_history(path: &Path) -> Result<(Vec<Value>, RolloutRevision), &'static str> {
    let before = RolloutRevision::read(path)?;
    let records = declared_child::read_parent_records(path)?;
    if RolloutRevision::read(path)? != before {
        return Err("native parent rollout changed during the exact Stop read");
    }
    Ok((records, before))
}

fn verify_generated_hooks(
    home: &Path,
    target: &Target,
    spawn_granted: bool,
) -> Result<(), &'static str> {
    let pin = std::fs::read_link(home.join(".role-bin/ix-board"))
        .map_err(|_| "pinned native Stop unavailable")?;
    let board = pin
        .to_str()
        .filter(|_| pin.is_absolute())
        .ok_or("pinned native Stop unavailable")?;
    let binary = std::fs::canonicalize(&pin).map_err(|_| "pinned native Stop unavailable")?;
    if std::env::current_exe().ok().as_ref() != Some(&binary) {
        return Err("pinned native Stop differs from this Board");
    }
    let hooks = declared_child::read_role_manifest(&home.join("hooks.json"))?;
    let word = |value: &str| format!("'{}'", value.replace('\'', "'\\''"));
    let lane = word(&target.lane);
    let program = &target.program;
    let stop = format!(
        "{} lead stop --program {program} --lane {lane} --enforce --require-halt --role-state code_lead",
        word(board)
    );
    let stop_group = hooks["hooks"]["Stop"]
        .as_array()
        .filter(|groups| groups.len() == 1)
        .and_then(|groups| groups[0]["hooks"].as_array())
        .and_then(|commands| commands.last())
        .ok_or("pinned native Stop handler unavailable")?;
    if stop_group["type"] != "command"
        || stop_group["timeout"] != 8
        || stop_group["command"] != stop
    {
        return Err("pinned native Stop handler changed");
    }
    if !spawn_granted {
        return Ok(());
    }
    let handlers = |phase: &str| {
        hooks["hooks"][phase]
            .as_array()
            .ok_or("native hook list unavailable")
    };
    let exact = |phase| {
        let candidates = handlers(phase)?;
        let mut spawn = candidates
            .iter()
            .filter(|handler| handler["matcher"] == "spawn_agent");
        let handler = spawn
            .next()
            .ok_or("pinned native spawn match unavailable")?;
        if spawn.next().is_some() {
            return Err("pinned native spawn match is ambiguous");
        }
        let command = handler["hooks"]
            .as_array()
            .filter(|commands| commands.len() == 1)
            .and_then(|commands| commands.first())
            .filter(|command| command["type"] == "command" && command["timeout"] == 8)
            .and_then(|command| command["command"].as_str())
            .ok_or("pinned native child admission is malformed")?;
        Ok(command)
    };
    let expected = format!(
        "{} lead child-hook --program {program} --lane {lane}",
        word(board)
    );
    if exact("PreToolUse")? != expected || exact("PostToolUse")? != expected {
        return Err("pinned native spawn admission or receipt hook changed");
    }
    Ok(())
}

fn verified_turn(
    records: &[Value],
    session: &str,
    target: &str,
    message: &str,
) -> Option<(String, String)> {
    let header = records.first()?;
    if header["type"] != "session_meta"
        || header["payload"]["id"] != session
        || !header["payload"]["forked_from_id"].is_null()
    {
        return None;
    }
    let mut current = None;
    let mut first_model = None;
    let mut model = false;
    let mut user_input = false;
    let mut pending = BTreeMap::new();
    let mut assistant = None;
    for record in &records[1..] {
        let payload = &record["payload"];
        match (record["type"].as_str()?, payload["type"].as_str()) {
            ("session_meta", _) => return None,
            ("event_msg", Some("task_started" | "turn_started")) => {
                if current.is_some() {
                    return None;
                }
                current = Some(payload["turn_id"].as_str()?);
                model = false;
                user_input = false;
                assistant = None;
            }
            ("turn_context", _) => {
                let turn = payload["turn_id"].as_str()?;
                if current != Some(turn) {
                    return None;
                }
                first_model.get_or_insert(turn);
                model = true;
            }
            ("event_msg", Some("item_completed")) if payload["item"]["type"] == "UserMessage" => {
                if !model || payload["turn_id"].as_str() != current {
                    return None;
                }
                user_input = true;
                assistant = None;
            }
            ("event_msg", Some("item_completed")) if payload["item"]["type"] == "HookPrompt" => {
                assistant = None;
            }
            ("response_item", Some(kind @ ("function_call" | "custom_tool_call"))) => {
                let expected = if kind == "function_call" {
                    "function_call_output"
                } else {
                    "custom_tool_call_output"
                };
                if !model
                    || payload["namespace"] == "multi_agent_v1"
                    || matches!(
                        payload["name"].as_str(),
                        Some("spawn_agent" | "resume_agent" | "send_input" | "close_agent")
                    )
                    || pending
                        .insert(payload["call_id"].as_str()?, expected)
                        .is_some()
                {
                    return None;
                }
                assistant = None;
            }
            (
                "response_item",
                Some(kind @ ("function_call_output" | "custom_tool_call_output")),
            ) => {
                if pending.remove(payload["call_id"].as_str()?) != Some(kind)
                    || !text_tool_output(&payload["output"])
                {
                    return None;
                }
            }
            ("response_item", Some("message"))
                if payload["role"] == "assistant"
                    && (payload["phase"].is_null() || payload["phase"] == "final_answer") =>
            {
                if !model {
                    return None;
                }
                let turn = &payload["internal_chat_message_metadata_passthrough"]["turn_id"];
                if !turn.is_null() && turn.as_str() != current {
                    return None;
                }
                let final_text: String = payload["content"]
                    .as_array()?
                    .iter()
                    .filter(|block| block["type"] == "output_text")
                    .map(|block| block["text"].as_str())
                    .collect::<Option<_>>()?;
                let id = payload["id"]
                    .as_str()
                    .filter(|id| !id.is_empty() && id.len() <= 256)?;
                assistant = (final_text == message
                    && (payload["status"].is_null() || payload["status"] == "completed"))
                    .then_some(id);
            }
            (
                "event_msg",
                Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled"),
            ) => {
                if current.is_none()
                    || current != payload["turn_id"].as_str()
                    || !pending.is_empty()
                {
                    return None;
                }
                current = None;
            }
            _ => {}
        }
    }
    (current == Some(target) && model && user_input && pending.is_empty())
        .then_some((first_model?.to_owned(), assistant?.to_owned()))
}

/// The stock textual result forms observed in native lead tool settlement.
fn text_tool_output(output: &Value) -> bool {
    output.is_string()
        || output.as_array().is_some_and(|items| {
            !items.is_empty()
                && items
                    .iter()
                    .all(|item| item["type"] == "input_text" && item["text"].is_string())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn native_record(kind: &str, payload: Value) -> Value {
        json!({"type":kind,"payload":payload})
    }

    #[test]
    #[trace("FR-057-AC-25")]
    fn unavailable_first_work_snapshot_returns_a_pre_tracker_refusal() {
        let outcome = respond_with_work(Err("work snapshot unavailable"), |_| {
            panic!("an unavailable work snapshot cannot reach the Stop commit");
        });
        assert_eq!(outcome, Some(refusal("work snapshot unavailable")));
    }

    #[test]
    #[trace("FR-057-AC-25")]
    fn protected_rollout_generation_changes_even_when_the_final_item_does_not() {
        use std::io::Write;

        let mut file = tempfile::NamedTempFile::new().unwrap();
        writeln!(
            file,
            "{}",
            json!({"type":"session_meta","payload":{"id":"session"}})
        )
        .unwrap();
        let (_, first) = native_history(file.path()).unwrap();
        writeln!(
            file,
            "{}",
            json!({"type":"event_msg","payload":{"type":"token_count"}})
        )
        .unwrap();
        let (_, changed) = native_history(file.path()).unwrap();
        assert!(changed != first);
    }

    #[test]
    #[trace("FR-057-AC-25")]
    fn startup_shell_precedes_the_first_model_stop_and_cannot_authorize_one() {
        let r = native_record;
        let mut records = vec![
            r("session_meta", json!({"id":"root"})),
            r(
                "event_msg",
                json!({"type":"task_started","turn_id":"startup"}),
            ),
            r(
                "event_msg",
                json!({"type":"item_completed","turn_id":"startup","item":{"type":"CommandExecution"}}),
            ),
            r(
                "event_msg",
                json!({"type":"task_complete","turn_id":"startup"}),
            ),
            r(
                "event_msg",
                json!({"type":"task_started","turn_id":"model"}),
            ),
            r("turn_context", json!({"turn_id":"model"})),
            r(
                "event_msg",
                json!({"type":"item_completed","turn_id":"model","item":{"type":"UserMessage"}}),
            ),
            r(
                "response_item",
                json!({"type":"custom_tool_call","name":"exec","call_id":"check"}),
            ),
            r(
                "response_item",
                json!({"type":"custom_tool_call_output","call_id":"check","output":[{"type":"input_text","text":"checked"}]}),
            ),
            r(
                "response_item",
                json!({"type":"message","role":"assistant","phase":"final_answer",
                "status":"completed","id":"final","content":[{"type":"output_text","text":"Awaiting assignment"}]}),
            ),
        ];
        assert_eq!(
            verified_turn(&records, "root", "model", "Awaiting assignment"),
            Some(("model".into(), "final".into()))
        );
        assert_eq!(
            verified_turn(&records, "root", "startup", "Awaiting assignment"),
            None
        );
        assert_eq!(verified_turn(&records, "root", "model", "forged"), None);
        let output = records.remove(8);
        assert_eq!(
            verified_turn(&records, "root", "model", "Awaiting assignment"),
            None
        );
        records.insert(8, output);
        let exact_output = records[8]["payload"]["output"].take();
        for invalid in [Value::Null, json!([{"type":"input_text","text":false}])] {
            records[8]["payload"]["output"] = invalid;
            assert_eq!(
                verified_turn(&records, "root", "model", "Awaiting assignment"),
                None
            );
        }
        records[8]["payload"]["output"] = exact_output;
        records[8]["payload"]["type"] = json!("function_call_output");
        assert_eq!(
            verified_turn(&records, "root", "model", "Awaiting assignment"),
            None
        );
        records[8]["payload"]["type"] = json!("custom_tool_call_output");
        records[7]["payload"]["name"] = json!("spawn_agent");
        assert_eq!(
            verified_turn(&records, "root", "model", "Awaiting assignment"),
            None
        );
        records[7]["payload"]["name"] = json!("exec");
        records.push(r(
            "event_msg",
            json!({"type":"item_completed","turn_id":"model","item":{"type":"HookPrompt"}}),
        ));
        assert_eq!(
            verified_turn(&records, "root", "model", "Awaiting assignment"),
            None
        );
    }

    fn native_proof(lane: &str, turn: &str) -> NativeProof {
        NativeProof {
            origin: Origin {
                binding: Binding {
                    machine: "test".into(),
                    pane: "workspace:pane".into(),
                    session: "session".into(),
                    process_id: 42,
                    kind: "codex".into(),
                    address: lane.into(),
                },
                generation: 21,
                turn_id: turn.into(),
                assistant_item_id: format!("final-{turn}"),
            },
            first_model_turn: "first".into(),
            rollout: RolloutRevision {
                device: 1,
                inode: 1,
                bytes: 1,
                modified: (1, 0),
                changed: (1, 0),
            },
        }
    }

    #[test]
    #[trace("FR-057-AC-25")]
    fn later_model_stop_requires_verified_initial_boundary_and_same_generation() {
        let initial = native_proof("test:workspace:lead", "first");
        let mut later = native_proof("test:workspace:lead", "second");
        assert!(initial_admits(None, &initial));
        assert!(!initial_admits(None, &later));
        assert!(initial_admits(Some(&initial.origin), &later));
        later.origin.generation += 1;
        assert!(!initial_admits(Some(&initial.origin), &later));
    }

    #[cfg(feature = "declared-lead-policy")]
    #[test]
    #[trace("FR-057-AC-25")]
    fn scope_publication_between_snapshot_and_exec_prevents_awaiting_stop() {
        let policy = declared_policy::embedded().unwrap();
        if !policy.rule_ids().any(|id| id == RULE) {
            return;
        }
        let relay = test_relay::TestRelay::isolated([]);
        let prefix = &relay.prefix;
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut conn = client.get_connection().unwrap();
        let mut writer = client.get_connection().unwrap();
        let target = Target {
            program: "TST".into(),
            lane: "test:workspace:lead".into(),
        };
        let proof = native_proof(&target.lane, "first");
        let result = decision(policy).unwrap();
        redis::cmd("HSET")
            .arg(format!("{prefix}program:TST"))
            .arg("revision")
            .arg(2)
            .exec(&mut writer)
            .unwrap();
        let stream = format!("{prefix}board:halt:events:v1:tst");
        let length = |conn: &mut redis::Connection| {
            redis::cmd("XLEN").arg(&stream).query::<u32>(conn).unwrap()
        };
        let mut assignment_source = relay_core::Relay::connect(&relay.url, IO_TIMEOUT)
            .unwrap()
            .with_prefix(prefix.clone());
        exact_unassigned(&mut assignment_source, &target.lane).unwrap();
        let rejected = commit(&mut conn, prefix, &target, 2, &proof, &result, || {
            exact_unassigned(&mut assignment_source, &target.lane)?;
            let scope = serde_json::from_value(json!({
                    "refs":[{"kind":"ticket","id":"TST-1"}],"set_by":"test:workspace:coord","set_at_ms":1
            })).unwrap();
            assignment_source
                .set_lane_scope(&target.lane, &scope, 0)
                .unwrap();
            Ok(())
        });
        assert_eq!(
            rejected,
            Err("assignment or protected Stop authority changed during commit")
        );
        assert_eq!(length(&mut writer), 0);
        assert!(exact_unassigned(&mut assignment_source, &target.lane).is_err());

        let target = Target {
            program: "TST".into(),
            lane: "test:workspace:other".into(),
        };
        let proof = native_proof(&target.lane, "first");
        assert!(
            commit(&mut conn, prefix, &target, 2, &proof, &result, || {
                Err("native authority changed")
            })
            .is_err()
        );
        assert_eq!(length(&mut writer), 0);
        // A stopped hook process closes its unwritten connection before a new callback.
        let mut conn = client.get_connection().unwrap();
        let recheck = || exact_unassigned(&mut assignment_source, &target.lane);
        commit(&mut conn, prefix, &target, 2, &proof, &result, recheck).unwrap();
        let recheck = || exact_unassigned(&mut assignment_source, &target.lane);
        commit(&mut conn, prefix, &target, 2, &proof, &result, recheck).unwrap();
        assert_eq!(length(&mut writer), 1);
    }

    #[cfg(feature = "declared-lead-policy")]
    #[test]
    #[trace("FR-057-AC-25")]
    fn work_and_both_pause_producers_veto_the_stop_after_the_final_snapshot() {
        use relay_core::{
            LanePause, LaneWriter, PauseEnd,
            work::{AgentWork, WorkStatus},
        };

        let policy = declared_policy::embedded().unwrap();
        if !policy.rule_ids().any(|id| id == RULE) {
            return;
        }
        let selected = decision(policy).unwrap();
        let fixture = test_relay::TestRelay::isolated([]);
        let prefix = &fixture.prefix;
        let client = redis::Client::open(fixture.url.as_str()).unwrap();
        let mut observer = client.get_connection().unwrap();
        let source = || {
            relay_core::Relay::connect(&fixture.url, IO_TIMEOUT)
                .unwrap()
                .with_prefix(prefix.clone())
        };
        let mut reader = source();
        let mut writer = source();
        redis::cmd("HSET")
            .arg(format!("{prefix}program:TST"))
            .arg("revision")
            .arg(2)
            .exec(&mut observer)
            .unwrap();
        let observed = writer.relay_now_ms().unwrap();
        for (index, lane) in [
            "test:workspace:work",
            "test:workspace:self-pause",
            "test:workspace:operator-pause",
        ]
        .into_iter()
        .enumerate()
        {
            let target = Target {
                program: "TST".into(),
                lane: lane.into(),
            };
            let mut proof = native_proof(lane, "first");
            proof.origin.binding.process_id += u32::try_from(index).unwrap();
            let binding = super::super::codex_wake::work_binding(&proof.origin.binding).unwrap();
            let mut conn = client.get_connection().unwrap();
            let result = commit(&mut conn, prefix, &target, 2, &proof, &selected, || {
                recheck_work(&mut reader, &target, &binding)?;
                match index {
                    0 => writer
                        .report_work_agent(
                            &binding,
                            &AgentWork {
                                agent_id: "assigned-child".into(),
                                name: "child".into(),
                                ticket: "TST-1".parse().unwrap(),
                                role: "coder".into(),
                                status: WorkStatus::Running,
                                pane: None,
                                session: None,
                                reported_at_ms: observed,
                            },
                        )
                        .unwrap(),
                    1 => writer
                        .report_work_activity(
                            &binding,
                            Some(&LanePause {
                                until_ms: None,
                                reason: None,
                                by: lane.into(),
                                at_ms: observed,
                            }),
                        )
                        .unwrap(),
                    _ => {
                        let operator = LaneWriter::new(&binding.machine, None);
                        writer
                            .pause_lane(&operator, lane, PauseEnd::After(60_000), "fixture pause")
                            .unwrap();
                    }
                }
                assert!(recheck_work(&mut reader, &target, &binding).is_err());
                Ok(())
            });
            assert_eq!(
                result,
                Err("assignment or protected Stop authority changed during commit"),
                "{lane}"
            );
            assert!(
                !redis::cmd("EXISTS")
                    .arg(format!(
                        "{prefix}board:halt:awaiting-assignment:v1:tst:{lane}:{}:first",
                        binding.session
                    ))
                    .query::<bool>(&mut observer)
                    .unwrap()
            );
        }
        assert_eq!(
            redis::cmd("XLEN")
                .arg(format!("{prefix}board:halt:events:v1:tst"))
                .query::<u32>(&mut observer)
                .unwrap(),
            0
        );
    }
}
