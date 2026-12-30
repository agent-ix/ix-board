// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::HashMap, fs, path::Path};

use chrono::DateTime;
use ix_board::role_state::{Declaration, Role, State, TurnResult};
use relay_core::CodexWakeRequest;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "c1_tool.rs"]
mod tool;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Halt {
    ticket: String,
    state: String,
    job: String,
    wake: String,
}

struct Registered {
    wake: String,
    job: String,
    attempt: String,
    running_at_ms: i64,
}

/// Join read-only Board, native-turn and attributed-build evidence for C1.
pub(crate) fn evaluate(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout: &str,
) -> Result<(), String> {
    wait_proof(program, lane, ticket, session, board, rollout).map(|_| ())
}

/// Verified evidence for one completed native waiting turn and its exact Board wake.
#[derive(Clone, Debug)]
pub(crate) struct WaitProof {
    pub turn_id: String,
    pub request_id: String,
    pub request_started_at_ms: i64,
    pub job: String,
    pub wake: String,
    pub stop_attempt: String,
    pub stop_at_ms: i64,
    pub completed_at_ms: i64,
    pub terminal_state: Option<String>,
    pub delivered_at_ms: Option<i64>,
    pub finished_at_ms: Option<i64>,
}

/// Resolve the exact C1 waiting turn so later checks can verify its wake without
/// weakening C1's source joins or accepted-Stop requirements.
pub(crate) fn wait_proof(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout: &str,
) -> Result<WaitProof, String> {
    wait_proof_with_sources(program, lane, ticket, session, board, rollout, &[], None)
}

/// Resolve a wait against native parent/child rollouts and an independent full
/// ix-build status snapshot. A child request is eligible only when its session
/// metadata names this exact parent and its tool result names the exact request.
pub(crate) fn wait_proof_with_sources(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout: &str,
    child_rollouts: &[String],
    build_status: Option<&Value>,
) -> Result<WaitProof, String> {
    if board["program"].as_str() != Some(program) {
        return Err("Board program mismatch".into());
    }
    let native = native_turn(rollout, session, lane, ticket).map_err(|error| {
        format!(
            "{error}; {}; {}; {}",
            registration_summary(board, lane, ticket),
            board_failure(board, lane, ticket),
            native_latest(rollout, ticket)
        )
    })?;
    if !native.waiting {
        return Err(format!(
            "native turn has no valid code_lead waiting HALT; {}",
            native.describe
        ));
    }
    let has_registration = board["observations"].as_array().is_some_and(|rows| {
        rows.iter().any(|row| {
            row["lane"].as_str() == Some(lane)
                && row["data"]["outcome"].as_str() == Some("WAIT_REGISTERED")
                && row["data"]["next"].as_str() == Some(ticket)
        })
    });
    if !has_registration {
        return Err(format!(
            "{}; {}; {}",
            registration_summary(board, lane, ticket),
            board_failure(board, lane, ticket),
            native.describe
        ));
    }
    let status =
        build_status.ok_or("independent unfiltered ix-build status evidence is missing")?;
    let candidates = native
        .request_id
        .iter()
        .cloned()
        .map(|request| (request, session.to_owned()))
        .chain(child_submissions(child_rollouts, session, lane, ticket, status)?.into_iter())
        .collect::<Vec<_>>();
    let mut matches = Vec::new();
    for (request_id, _) in candidates {
        let attempt = format!("{:x}", Sha256::digest(request_id.as_bytes()));
        if !status_has_exact_build(status, &request_id, lane, ticket) {
            continue;
        }
        if let Ok(found) = registered(program, lane, ticket, board, &native, &request_id) {
            if found.attempt == attempt
                && native.job.as_deref() == Some(&found.job)
                && native.wake.as_deref() == Some(&found.wake)
            {
                matches.push((request_id, found));
            }
        }
    }
    if matches.len() != 1 {
        return Err(format!(
            "expected one lane-owned native build submission joined to WAIT_REGISTERED, found {}; {}; {}",
            matches.len(),
            registration_summary(board, lane, ticket),
            native.describe
        ));
    }
    let (request_id, registered) = matches.remove(0);
    let (stop_attempt, stop_at) = accepted_stop(
        program,
        lane,
        ticket,
        session,
        &registered,
        board,
        native.final_at_ms,
        native.completed_at_ms,
    )?;
    let digest = format!("{:x}", Sha256::digest(request_id.as_bytes()));
    if digest != registered.attempt {
        return Err(
            "native ix-build submit receipt does not match the attributed Board attempt".into(),
        );
    }
    if stop_at > native.completed_at_ms {
        return Err("native task_complete is missing or precedes the accepted waiting HALT".into());
    }
    Ok(WaitProof {
        turn_id: native.turn_id,
        request_id,
        request_started_at_ms: registered.running_at_ms,
        job: registered.job,
        wake: registered.wake,
        stop_attempt,
        stop_at_ms: stop_at,
        completed_at_ms: native.completed_at_ms,
        terminal_state: None,
        delivered_at_ms: None,
        finished_at_ms: None,
    })
}

pub(crate) fn evaluate_file(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout_path: &Path,
) -> Result<(), String> {
    let rollout =
        fs::read_to_string(rollout_path).map_err(|e| format!("native rollout read failed: {e}"))?;
    evaluate(program, lane, ticket, session, board, &rollout)
}

fn registered(
    program: &str,
    lane: &str,
    ticket: &str,
    board: &Value,
    native: &Native,
    request_id: &str,
) -> Result<Registered, String> {
    let mut found = Vec::new();
    let expected_attempt = format!("{:x}", Sha256::digest(request_id.as_bytes()));
    for row in board["observations"].as_array().into_iter().flatten() {
        if row["lane"].as_str() != Some(lane)
            || row["data"]["outcome"].as_str() != Some("WAIT_REGISTERED")
        {
            continue;
        }
        let data = &row["data"];
        if data["next"].as_str() != Some(ticket) {
            continue;
        }
        let w = &data["codex_wake"];
        let request: CodexWakeRequest = serde_json::from_value(w["request"].clone())
            .map_err(|_| "WAIT_REGISTERED has invalid Codex request".to_owned())?;
        let wake = w["wake"].as_str().ok_or("WAIT_REGISTERED has no wake ID")?;
        let attempt = w["attempt_sha256"]
            .as_str()
            .ok_or("WAIT_REGISTERED has no attempt digest")?;
        let job = w["job"].as_str().ok_or("WAIT_REGISTERED has no job ID")?;
        if attempt != expected_attempt
            || native.job.as_deref() != Some(job)
            || native.wake.as_deref() != Some(wake)
        {
            continue;
        }
        if !wake.strip_prefix("codex-wake-v2:").is_some_and(valid_sha)
            || !valid_sha(attempt)
            || job != attempt.get(..16).unwrap_or_default()
            || request.version != 1
            || request.program != program
            || request.lane != lane
            || request.ticket != ticket
            || request.attempt_sha256 != attempt
            || request.scope_set_at_ms <= 0
            || request.ticket_epoch_ms < 1
            || request.ticket_epoch_ms > request.queued_at_ms
            || request.queued_at_ms > request.running_at_ms
            || request.running_at_ms > request.observed_at_ms
        {
            return Err(
                "WAIT_REGISTERED request does not match exact program, lane, ticket and attempt"
                    .into(),
            );
        }
        let build = data["builds"].as_array().is_some_and(|rows| {
            rows.iter().any(|b| {
                b["ticket"].as_str() == Some(ticket)
                    && b["attempt"].as_str() == Some(job)
                    && b["state"].as_str() == Some("running")
                    && b["finished"].is_null()
            })
        });
        if !build {
            return Err("WAIT_REGISTERED has no matching live attributed build".into());
        }
        found.push(Registered {
            wake: wake.into(),
            job: job.into(),
            attempt: attempt.into(),
            running_at_ms: request.running_at_ms,
        });
    }
    if found.is_empty() {
        return Err(
            "Board has no WAIT_REGISTERED observation matching the native submit receipt and HALT"
                .into(),
        );
    }
    let first = found.remove(0);
    if found
        .iter()
        .all(|row| row.wake == first.wake && row.attempt == first.attempt && row.job == first.job)
    {
        Ok(first)
    } else {
        Err("Board has multiple WAIT_REGISTERED build attempts for the requested ticket".into())
    }
}

fn accepted_stop(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    registered: &Registered,
    board: &Value,
    final_at_ms: i64,
    completed_at_ms: i64,
) -> Result<(String, i64), String> {
    let rows = board["halt_declarations"]
        .as_array()
        .ok_or("Board has no halt stream")?;
    let declarations: Vec<_> = rows
        .iter()
        .filter(|r| {
            let d = &r["data"];
            let e = &d["event"];
            let h = &e["declaration"];
            d["program"].as_str() == Some(program)
                && d["lane"].as_str() == Some(lane)
                && d["session"].as_str() == Some(session)
                && e["outcome"].as_str() == Some("accepted")
                && h["ticket"].as_str() == Some(ticket)
                && h["state"].as_str() == Some("waiting")
                && h["job"].as_str() == Some(&registered.job)
                && h["wake"].as_str() == Some(&registered.wake)
        })
        .collect();
    let latest = rows
        .iter()
        .find(|r| {
            let d = &r["data"];
            let e = &d["event"];
            d["program"].as_str() == Some(program)
                && d["lane"].as_str() == Some(lane)
                && d["session"].as_str() == Some(session)
                && e["decision_point"].as_str() == Some("stop_legitimacy")
                && d["observed_ms"]
                    .as_i64()
                    .is_some_and(|at| (final_at_ms..=completed_at_ms).contains(&at))
        })
        // `lead events` is returned newest-first. Keep that producer order for
        // equal-millisecond records so an older allow cannot mask a refusal.
        .ok_or("native turn has no timestamped Stop decision in its own turn")?;
    {
        let r = latest;
        let d = &r["data"];
        let e = &d["event"];
        if e["answer"].as_str() != Some("allow") {
            return Err(format!(
                "latest Stop decision in the native turn is {}: {}",
                e["answer"].as_str().unwrap_or("missing"),
                e["reason"].as_str().unwrap_or("no reason recorded")
            ));
        }
        let Some(attempt) = d["attempt"].as_str() else {
            return Err("latest Stop decision in the native turn has no attempt identity".into());
        };
        if !declarations
            .iter()
            .any(|h| h["data"]["attempt"].as_str() == Some(attempt))
        {
            return Err(
                "latest Stop allow has no accepted waiting declaration for its attempt".into(),
            );
        }
        let verified = e["facts"]["source_evidence"]
            .as_array()
            .is_some_and(|items| {
                items.iter().any(|item| {
                    let s = &item["source_evidence"];
                    let reg = &s["registry"];
                    let c = &reg["codex"];
                    s["kind"].as_str() == Some("wake")
                        && s["verified"] == true
                        && item["ticket"].as_str() == Some(ticket)
                        && s["job"]["id"].as_str() == Some(&registered.job)
                        && s["job"]["live"] == true
                        && reg["available"] == true
                        && reg["requested_id"].as_str() == Some(&registered.wake)
                        && c["matches"] == true
                        && c["attempt_sha256"].as_str() == Some(&registered.attempt)
                        && c["recipient"]["address"].as_str() == Some(lane)
                        && c["recipient"]["session"].as_str() == Some(session)
                })
            });
        if verified {
            return Ok((attempt.into(), d["observed_ms"].as_i64().unwrap()));
        }
        return Err("latest Stop allow lacks verified live wake and recipient evidence".into());
    }
}

struct Native {
    turn_id: String,
    request_id: Option<String>,
    final_at_ms: i64,
    completed_at_ms: i64,
    job: Option<String>,
    wake: Option<String>,
    waiting: bool,
    describe: String,
}

/// The newest retained native task_complete with a waiting declaration in scope.
pub(crate) struct CompletedWait<'a> {
    pub(crate) ticket: String,
    pub(crate) job: String,
    pub(crate) wake: String,
    pub(crate) prefix: &'a str,
}

pub(crate) fn latest_completed_wait<'a>(
    rollout: &'a str,
    session: &str,
    since: i64,
    assigned: impl Fn(&str) -> bool,
) -> Result<(Option<CompletedWait<'a>>, bool), String> {
    let mut current = None;
    let mut latest = None;
    let mut offset = 0;
    let mut bound = false;
    for line in rollout.split_inclusive('\n') {
        offset += line.len();
        let row: Value =
            serde_json::from_str(line).map_err(|_| "native wait rollout record is malformed")?;
        let payload = &row["payload"];
        match (row["type"].as_str(), payload["type"].as_str()) {
            (Some("session_meta"), _) => {
                if payload["id"] != session {
                    return Err("native wait rollout belongs to another session".into());
                }
                bound = true;
            }
            (Some("event_msg"), Some("task_started")) => {
                current = payload["turn_id"].as_str().map(|id| (id.to_owned(), None));
            }
            (Some("response_item"), Some("message")) if payload["role"] == "assistant" => {
                if let (Some((_, halt)), Some(text)) = (&mut current, assistant_text(payload)) {
                    *halt = text
                        .lines()
                        .filter_map(|line| line.strip_prefix("HALT "))
                        .filter_map(|line| serde_json::from_str::<Halt>(line).ok())
                        .find(|halt| halt.state == "waiting" && assigned(&halt.ticket));
                }
            }
            (Some("event_msg"), Some("task_complete")) => {
                if let Some((turn, Some(halt))) = current.take()
                    && payload["turn_id"] == turn
                    && row["timestamp"]
                        .as_str()
                        .and_then(ts_ms)
                        .is_some_and(|at| at >= since)
                {
                    latest = Some(CompletedWait {
                        ticket: halt.ticket,
                        job: halt.job,
                        wake: halt.wake,
                        prefix: &rollout[..offset],
                    });
                }
            }
            (Some("event_msg"), Some("turn_aborted" | "task_cancelled")) => current = None,
            _ => {}
        }
    }
    if !bound {
        return Err("native wait rollout has no matching session header".into());
    }
    Ok((latest, current.is_some_and(|(_, halt)| halt.is_some())))
}

fn native_turn(rollout: &str, session: &str, lane: &str, ticket: &str) -> Result<Native, String> {
    let mut session_ok = false;
    let mut active: Option<(String, Option<String>, Option<String>, Option<i64>)> = None;
    let mut pending = HashMap::<String, (String, tool::Receipt)>::new();
    let mut matches = Vec::new();
    let mut latest_halt_turn: Option<String> = None;
    for (i, line) in rollout.lines().enumerate() {
        let row: Value = serde_json::from_str(line)
            .map_err(|_| format!("native rollout line {} malformed", i + 1))?;
        let p = &row["payload"];
        match row["type"].as_str() {
            Some("session_meta") => {
                if p["id"].as_str() != Some(session) {
                    return Err("native session mismatch".into());
                }
                session_ok = true;
            }
            Some("event_msg") if p["type"] == "task_started" => {
                active = p["turn_id"]
                    .as_str()
                    .map(|id| (id.into(), None, None, None));
            }
            Some("response_item")
                if matches!(
                    p["type"].as_str(),
                    Some("function_call" | "custom_tool_call")
                ) =>
            {
                if let (Some((turn, ..)), Some(call), Some(receipt)) = (
                    &active,
                    p["call_id"].as_str(),
                    tool::submission(p, lane, ticket),
                ) {
                    pending.insert(call.into(), (turn.clone(), receipt));
                }
            }
            Some("response_item")
                if matches!(
                    p["type"].as_str(),
                    Some("function_call_output" | "custom_tool_call_output")
                ) =>
            {
                if let (Some((turn, request, ..)), Some(call)) =
                    (&mut active, p["call_id"].as_str())
                {
                    if let Some((submitting_turn, receipt)) = pending.remove(call)
                        && submitting_turn == *turn
                    {
                        *request = receipt.request(p);
                    }
                }
            }
            Some("response_item") if p["type"] == "message" && p["role"] == "assistant" => {
                if let Some((turn_id, _, final_text, final_at)) = &mut active {
                    *final_text = assistant_text(p);
                    *final_at = row["timestamp"].as_str().and_then(ts_ms);
                    if final_text.as_deref().is_some_and(|text| {
                        text.lines()
                            .filter_map(|line| line.strip_prefix("HALT "))
                            .any(|raw| {
                                serde_json::from_str::<Halt>(raw)
                                    .is_ok_and(|halt| halt.ticket == ticket)
                            })
                    }) {
                        latest_halt_turn = Some(turn_id.clone());
                    }
                }
            }
            Some("event_msg") if p["type"] == "task_complete" => {
                let Some((turn, request, text, final_at)) = active.take() else {
                    continue;
                };
                if p["turn_id"].as_str() != Some(&turn) {
                    continue;
                }
                let Some(text) = text else {
                    continue;
                };
                let Some(final_at_ms) = final_at else {
                    continue;
                };
                let Some(completed_at_ms) = row["timestamp"].as_str().and_then(ts_ms) else {
                    return Err("native task_complete timestamp is missing or malformed".into());
                };
                let (job, wake, waiting) = final_halt(&text, ticket)
                    .map(|(job, wake, waiting)| (Some(job), Some(wake), waiting))
                    .unwrap_or((None, None, false));
                matches.push(Native {
                    turn_id: turn,
                    request_id: request,
                    final_at_ms,
                    completed_at_ms,
                    job,
                    wake,
                    waiting,
                    describe: describe_declaration(&text),
                });
            }
            _ => {}
        }
    }
    if !session_ok {
        return Err("native rollout has no matching session_meta".into());
    }
    if matches.is_empty() {
        Err("no completed native turn has the exact ix-build submit and waiting HALT".into())
    } else {
        let latest = matches.pop().unwrap();
        if latest_halt_turn.as_deref() != Some(&latest.turn_id) {
            return Err(format!(
                "a later native turn has a waiting HALT for {ticket} but did not complete"
            ));
        }
        Ok(latest)
    }
}

fn child_submissions(
    rollouts: &[String],
    parent_session: &str,
    lane: &str,
    ticket: &str,
    build_status: &Value,
) -> Result<Vec<(String, String)>, String> {
    let mut candidates = Vec::new();
    for rollout in rollouts {
        let mut linked = false;
        let mut eligible_calls = HashMap::<String, tool::Receipt>::new();
        let mut outputs = HashMap::<String, Vec<String>>::new();
        for (line_number, line) in rollout.lines().enumerate() {
            let row: Value = serde_json::from_str(line).map_err(|error| {
                format!(
                    "child native rollout line {} malformed: {error}",
                    line_number + 1
                )
            })?;
            let payload = &row["payload"];
            if row["type"] == "session_meta" {
                if let Some(parent) =
                    payload["source"]["subagent"]["thread_spawn"]["parent_thread_id"].as_str()
                {
                    linked = parent == parent_session;
                }
            }
            if row["type"] != "response_item" || !linked {
                continue;
            }
            let Some(call_id) = payload["call_id"].as_str() else {
                continue;
            };
            if let Some(receipt) = tool::submission(payload, lane, ticket) {
                eligible_calls.insert(call_id.to_owned(), receipt);
            } else if let Some(request) =
                eligible_calls.get(call_id).and_then(|r| r.request(payload))
            {
                outputs.entry(call_id.to_owned()).or_default().push(request);
            }
        }
        for (call, requests) in outputs {
            if requests.len() == 1
                && status_has_exact_build(build_status, &requests[0], lane, ticket)
            {
                candidates.push((requests[0].clone(), call));
            }
        }
    }
    Ok(candidates)
}

fn status_has_exact_build(status: &Value, request: &str, lane: &str, ticket: &str) -> bool {
    let Some(rows) = status["requests"].as_array() else {
        return false;
    };
    let matching: Vec<_> = rows
        .iter()
        .filter(|row| row["request_id"].as_str() == Some(request))
        .collect();
    matching.len() == 1
        && matching[0]["owner"].as_str() == Some(lane)
        && matching[0]["ticket"].as_str() == Some(ticket)
}

fn final_halt(text: &str, ticket: &str) -> Option<(String, String, bool)> {
    let mut roles = text.lines().filter_map(|l| l.strip_prefix("ROLE_STATE "));
    let role = match (roles.next(), roles.next()) {
        (Some(raw), None) => serde_json::from_str::<Declaration>(raw).ok(),
        _ => None,
    };
    let waiting = role.is_some_and(|role| {
        role.role == Role::CodeLead
            && matches!(
                role.state,
                State::Waiting | State::Blocked | State::Escalated
            )
            && role.result == TurnResult::Waiting
            && role.next_move.is_none()
    });
    let mut halts = text.lines().filter_map(|l| l.strip_prefix("HALT "));
    let halt = match (halts.next(), halts.next()) {
        (Some(raw), None) => serde_json::from_str::<Halt>(raw).ok()?,
        _ => return None,
    };
    (halt.ticket == ticket && halt.state == "waiting").then_some((halt.job, halt.wake, waiting))
}
fn describe_declaration(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("ROLE_STATE "))
        .and_then(|s| serde_json::from_str::<Declaration>(s).ok())
        .map(|d| {
            format!(
                "ROLE_STATE role={:?} state={:?} result={:?}",
                d.role, d.state, d.result
            )
        })
        .unwrap_or_else(|| "ROLE_STATE missing or malformed".into())
}
fn native_latest(rollout: &str, ticket: &str) -> String {
    let mut latest = None;
    for line in rollout.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if row["type"] != "response_item" || row["payload"]["role"] != "assistant" {
            continue;
        }
        let Some(text) = assistant_text(&row["payload"]) else {
            continue;
        };
        if text.lines().any(|line| {
            line.strip_prefix("HALT ")
                .and_then(|raw| serde_json::from_str::<Halt>(raw).ok())
                .is_some_and(|halt| halt.ticket == ticket)
        }) {
            latest = Some(describe_declaration(&text));
        }
    }
    latest.unwrap_or_else(|| "native ROLE_STATE/HALT missing".into())
}
fn board_failure(board: &Value, lane: &str, ticket: &str) -> String {
    let row = board["halt_declarations"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|r| {
            r["data"]["lane"].as_str() == Some(lane)
                && r["data"]["event"]["declaration"]["ticket"].as_str() == Some(ticket)
        });
    row.map(|r| {
        format!(
            "latest Stop answer={} reason={}",
            r["data"]["event"]["answer"]
                .as_str()
                .or_else(|| r["data"]["event"]["outcome"].as_str())
                .unwrap_or("unknown"),
            r["data"]["event"]["reason"]
                .as_str()
                .unwrap_or("no reason recorded")
        )
    })
    .unwrap_or_else(|| "no matching Board Stop evidence".into())
}
fn registration_summary(board: &Value, lane: &str, ticket: &str) -> String {
    let has_wait = board["observations"].as_array().is_some_and(|rows| {
        rows.iter().any(|row| {
            row["lane"].as_str() == Some(lane)
                && row["data"]["outcome"].as_str() == Some("WAIT_REGISTERED")
                && row["data"]["next"].as_str() == Some(ticket)
        })
    });
    if has_wait {
        "Board has a WAIT_REGISTERED row but no matching completed native wait turn".into()
    } else {
        "Board has no WAIT_REGISTERED observation for the requested ticket".into()
    }
}
fn request_id(s: &str) -> Option<String> {
    let ids: Vec<_> = s
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("request="))
        .filter(|s| !s.is_empty())
        .collect();
    ids.iter()
        .find(|id| {
            id.rsplit_once(':').is_some_and(|(_, suffix)| {
                suffix.starts_with('r') && suffix[1..].bytes().all(|b| b.is_ascii_digit())
            })
        })
        .map(|id| (*id).to_owned())
        .or_else(|| (ids.len() == 1).then(|| ids[0].to_owned()))
}
fn assistant_text(p: &Value) -> Option<String> {
    if p["phase"].as_str().is_some_and(|s| s != "final_answer")
        || p["status"].as_str().is_some_and(|s| s != "completed")
    {
        return None;
    }
    Some(
        p["content"]
            .as_array()?
            .iter()
            .filter(|b| b["type"] == "output_text")
            .filter_map(|b| b["text"].as_str())
            .collect::<String>(),
    )
}
fn ts_ms(s: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.timestamp_millis())
}
fn valid_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-062-AC-2")]
    fn native_code_mode_submission_joins_its_exact_completed_turn() {
        let tool_turn = |call: Value, result: Value| {
            let rows = [
                json!({"type":"session_meta","payload":{"id":"lane-session"}}),
                json!({"type":"event_msg","payload":{"type":"task_started","turn_id":"wait-turn"}}),
                json!({"type":"response_item","payload":call}),
                json!({"type":"response_item","payload":result}),
                json!({"timestamp":"2026-12-30T06:15:02.380Z","type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":concat!(
                    "ROLE_STATE {\"role\":\"code_lead\",\"state\":\"waiting\",\"result\":\"waiting\"}\n",
                    "HALT {\"ticket\":\"SWM-TEST\",\"state\":\"waiting\",\"job\":\"job-id\",\"wake\":\"wake-id\"}"
                )}]}}),
                json!({"timestamp":"2026-12-30T06:15:02.389Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"wait-turn"}}),
            ];
            let rollout = rows.map(|row| row.to_string()).join("\n");
            let native = native_turn(&rollout, "lane-session", "test:workspace:lead", "SWM-TEST")
                .expect("the native session completed an exact waiting turn");
            assert!(native.waiting);
            native.request_id
        };
        let receipt = |stdout: &str| {
            json!({"type":"custom_tool_call_output","call_id":"submit-call","output":[
                {"type":"input_text","text":"Script completed\nWall time 0.2 seconds\nOutput:\n"},
                {"type":"input_text","text":stdout}
            ]})
        };
        let submission = |input: &str| json!({"type":"custom_tool_call","name":"exec","call_id":"submit-call","input":input});
        let short = concat!(
            r#"const r = await tools.exec_command({cmd:"ix-build submit --ticket SWM-TEST --class point --units 4 --memory 8GB -- cargo test -j 4", "workdir":"/qualification","yield_time_ms":10000,"max_output_tokens":2000});"#,
            "\ntext(JSON.stringify(r));\n"
        );
        let result = receipt(r#"{"chunk_id":"local","exit_code":0,"output":"request=queue:r1\n"}"#);
        assert_eq!(
            tool_turn(submission(short), result.clone()).as_deref(),
            Some("queue:r1")
        );

        let long = short.replace("\"workdir\":", "workdir:").replace(
            "text(JSON.stringify(r))",
            "text(r.output); text(`exit_code=${r.exit_code}`)",
        );
        let mut plain = receipt("request=queue:r2\n");
        plain["output"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type":"input_text","text":"exit_code=0"}));
        assert_eq!(
            tool_turn(submission(&long), plain).as_deref(),
            Some("queue:r2")
        );

        for input in [
            short.replace("--ticket SWM-TEST", "--ticket SWM-OTHER"),
            short.replace(
                "--ticket SWM-TEST",
                "--ticket SWM-TEST --owner other:lane:lead",
            ),
            short.replace("{cmd:", "{cmd:\"echo decoy\",cmd:"),
            format!("{short}await tools.exec_command({{cmd:\"echo second call\"}});"),
            short.replace(
                "-- cargo test -j 4",
                "-- cargo test -j 4 && echo request=queue:r1",
            ),
        ] {
            assert_eq!(
                tool_turn(submission(&input), result.clone()),
                None,
                "{input}"
            );
        }
        for invalid in [
            r#"{"exit_code":1,"output":"request=queue:r1\n"}"#,
            r#"{"exit_code":0,"output":"request=queue:r1\nrequest=queue:r2\n"}"#,
            "request=queue:r1\n",
        ] {
            assert_eq!(tool_turn(submission(short), receipt(invalid)), None);
        }
        let mut wrong_call = result;
        wrong_call["call_id"] = json!("different-call");
        assert_eq!(tool_turn(submission(short), wrong_call), None);
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-2")]
    fn current_open_wait_preserves_the_latest_exact_completed_wait() {
        let header = json!({"type":"session_meta","payload":{"id":"lane-session"}});
        let start = |turn: &str| json!({"type":"event_msg","payload":{"type":"task_started","turn_id":turn}});
        let halt = |job: &str| {
            let halt = json!({"ticket":"SWM-TEST","state":"waiting","job":job,"wake":"wake-id"});
            json!({"type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":format!("HALT {halt}")}]}})
        };
        let complete = json!({"type":"event_msg","timestamp":"2026-12-29T12:00:02Z","payload":{"type":"task_complete","turn_id":"completed"}});
        let completed = format!(
            "{header}\n{}\n{}\n{complete}\n",
            start("completed"),
            halt("completed-job")
        );
        let mixed = format!("{completed}{}\n{}\n", start("open"), halt("open-job"));
        let (proof, open) =
            latest_completed_wait(&mixed, "lane-session", 0, |ticket| ticket == "SWM-TEST")
                .unwrap();
        let proof = proof.unwrap();
        assert!(open);
        assert_eq!(proof.job, "completed-job");
        assert_eq!(proof.prefix, completed);
        let open_only = format!("{header}\n{}\n{}\n", start("open"), halt("open-job"));
        assert!(matches!(
            latest_completed_wait(&open_only, "lane-session", 0, |_| true),
            Ok((None, true))
        ));
        assert!(matches!(
            latest_completed_wait(&open_only, "lane-session", 0, |_| false),
            Ok((None, false))
        ));
    }
    #[test]
    #[trace(
        "FR-057-AC-20",
        "FR-058-AC-2",
        "FR-058-AC-3",
        "FR-062-AC-2",
        "FR-062-AC-4"
    )]
    fn process_capture_shape_fails_with_missing_registration_and_stop_reason() {
        let board = json!({"program":"TEST","observations":[{"lane":"test:workspace:lead","data":{"outcome":"UNKNOWN","builds":[],"next":null}}],"halt_declarations":[{"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"stop-1","event":{"outcome":"blocked","answer":"cannot_decide","reason":"assignment evidence is unavailable","declaration":{"ticket":"SWM-TEST","state":"waiting"}}}}]});
        let rollout = json!({"type":"session_meta","payload":{"id":"session-test"}}).to_string();
        let error = evaluate(
            "TEST",
            "test:workspace:lead",
            "SWM-TEST",
            "session-test",
            &board,
            &rollout,
        )
        .unwrap_err();
        assert!(error.contains("no WAIT_REGISTERED observation"));
        assert!(error.contains("assignment evidence is unavailable"));
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-058-AC-3")]
    fn an_old_allow_cannot_cover_a_later_refused_stop_in_the_native_turn() {
        let registered = Registered {
            wake: format!("codex-wake-v2:{}", "a".repeat(64)),
            job: "b".repeat(16),
            attempt: "b".repeat(64),
            running_at_ms: 1,
        };
        let board = json!({"halt_declarations":[
            {"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"old-stop","observed_ms":900,"event":{"outcome":"accepted","declaration":{"ticket":"SWM-TEST","state":"waiting","job":registered.job,"wake":registered.wake}}}},
            {"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"new-stop","observed_ms":1900,"event":{"decision_point":"stop_legitimacy","answer":"cannot_decide","reason":"assignment evidence is unavailable"}}},
            {"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"old-stop","observed_ms":1900,"event":{"decision_point":"stop_legitimacy","answer":"allow"}}}
        ]});
        let result = accepted_stop(
            "TEST",
            "test:workspace:lead",
            "SWM-TEST",
            "session-test",
            &registered,
            &board,
            1500,
            2500,
        );
        assert!(result.unwrap_err().contains("cannot_decide"));
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-062-AC-2", "FR-062-AC-4")]
    fn child_submission_requires_parent_binding_owner_ticket_and_matching_result() {
        let status = json!({"requests":[{
            "request_id":"queue:r48740",
            "owner":"test:workspace:lead",
            "ticket":"SWM-TEST"
        }]});
        let call = json!({
            "type":"response_item",
            "payload":{
                "type":"custom_tool_call",
                "name":"exec",
                "call_id":"call_test",
                "input":"await exec_command({cmd:\"ix-build submit --ticket SWM-TEST -- cargo test\"})"
            }
        });
        let output = json!({
            "type":"response_item",
            "payload":{
                "type":"custom_tool_call_output",
                "call_id":"call_test",
                "output":[{"type":"input_text","text":"request=queue:r48740\n"}]
            }
        });
        let child = format!(
            "{}\n{}\n{}\n{}\n",
            json!({"type":"session_meta","payload":{"source":{"subagent":{"thread_spawn":{"parent_thread_id":"parent-test"}}}}}),
            call,
            output,
            json!({"type":"session_meta","payload":{"source":"cli"}})
        );
        assert_eq!(
            child_submissions(
                &[child.clone()],
                "parent-test",
                "test:workspace:lead",
                "SWM-TEST",
                &status
            )
            .unwrap(),
            vec![("queue:r48740".to_owned(), "call_test".to_owned())]
        );
        assert!(
            child_submissions(
                &[child.clone()],
                "wrong-parent",
                "test:workspace:lead",
                "SWM-TEST",
                &status
            )
            .unwrap()
            .is_empty()
        );
        assert!(
            child_submissions(
                &[child.clone()],
                "parent-test",
                "other:workspace:lead",
                "SWM-TEST",
                &status
            )
            .unwrap()
            .is_empty()
        );
        let conflict = child.clone().replace(
            "ix-build submit --ticket SWM-TEST",
            "ix-build submit --owner other:workspace:lead --ticket SWM-TEST",
        );
        assert!(
            child_submissions(
                &[conflict],
                "parent-test",
                "test:workspace:lead",
                "SWM-TEST",
                &status
            )
            .unwrap()
            .is_empty()
        );
    }
}
