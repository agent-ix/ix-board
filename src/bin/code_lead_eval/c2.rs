// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::time::Duration;

use relay_core::{
    CodexWakeCompletionV2, CodexWakeTerminalAdmission, Message,
    config::{CoreFlags, load_core},
};
use serde_json::Value;
use sha2::Digest;

use super::c1::{WaitProof, wire};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegistrationPhase {
    Running,
    Queued,
}

pub(super) fn registration_start_matches(
    request: &Value,
    running: i64,
    phase: RegistrationPhase,
) -> bool {
    let observed = &request["running_at_ms"];
    observed.as_i64() == Some(running) || (phase == RegistrationPhase::Queued && observed.is_null())
}

/// Verify the delivery for an independently verified native wait.
pub(crate) fn evaluate_with_wait(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    watcher_jsonl: &str,
    rollout: &str,
    receipts: &Value,
    wake_record: &(String, Message),
    mut proof: WaitProof,
    phase: RegistrationPhase,
    build_status: Option<&Value>,
) -> Result<(WaitProof, &'static str), String> {
    let terminal = exact_terminal(program, lane, ticket, &proof, watcher_jsonl, phase)?;
    let request = &terminal["codex_wake"]["request"];
    let wake = &terminal["codex_wake"];
    let recipient = &wake["recipient"];
    if request["program"] != program
        || request["lane"] != lane
        || request["ticket"] != ticket
        || (!wire::v2(wake) && request["attempt_sha256"] != wake["attempt_sha256"])
        || (!wire::v2(wake)
            && !registration_start_matches(request, proof.request_started_at_ms, phase))
        || recipient["address"] != lane
        || recipient["session"] != session
        || recipient["kind"] != "codex"
    {
        return Err("terminal wake is outside the verified native session and assignment".into());
    }
    if wake["accepted_stop"]["observed_at_ms"].as_i64() != Some(proof.stop_at_ms) {
        return Err("terminal wake does not point to the accepted waiting Stop".into());
    }
    let stop_id = wake["accepted_stop"]["stream_id"]
        .as_str()
        .ok_or("terminal wake has no accepted Stop stream ID")?;
    if proof.stop_stream_id(board, program, lane, session)? != Some(stop_id) {
        return Err("accepted Stop stream ID is absent from the exact Board session".into());
    }
    if wire::v2(wake) {
        let observations = board["halt_declarations"]
            .as_array()
            .ok_or("Board has no halt stream")?;
        let mut rows = observations.iter().filter(|row| row["id"] == stop_id);
        let row = rows
            .next()
            .ok_or("protected v2 Stop stream record is absent")?;
        if rows.next().is_some() {
            return Err("protected v2 Stop stream record is ambiguous".into());
        }
        let stop = wire::stop_v2(
            &row["data"]["event"],
            ticket,
            lane,
            session,
            &proof.request_id,
            &proof.wake,
            proof.stop_at_ms,
        )?;
        if !wire::stop_matches_wake(stop, wake)
            || (stop["observation"]["phase"] == "queued") != (phase == RegistrationPhase::Queued)
        {
            return Err(
                "terminal wake conflicts with the protected v2 Stop phase or identity".into(),
            );
        }
        verify_v2_completion(
            wake,
            stop,
            build_status.ok_or("v2 wake needs independent terminal ix-build status")?,
            proof.completed_at_ms,
        )?;
    }
    let message = &wake_record.1;
    let original_id = recovery_original_id(receipts)?;
    let supplied_original = watcher_original(&terminal)?;
    if let Some(exact) = supplied_original
        && original_id != exact
    {
        return Err("terminal watcher and exact Relay original IDs disagree".into());
    }
    let finished_at_ms = wake["completion"]["finished_at_ms"]
        .as_i64()
        .ok_or("terminal wake has no completion time")?;
    if wake_record.0 != original_id
        || message.from.as_str() != "ix-board-recovery"
        || message.forwarded
        || !wake_message_matches(&message.text, program, lane, ticket, wake)
        || message.sent_at_ms < finished_at_ms
    {
        return Err("original wake message does not match the covered recovery receipt".into());
    }
    let expected_target = session_target(
        recipient["machine"]
            .as_str()
            .ok_or("wake recipient has no machine")?,
        session,
    );
    if message.to.to_string() != lane {
        return Err("wake message destination does not match the assigned lane".into());
    }
    let delivered_at_ms = verify_receipt_chain(
        receipts,
        original_id,
        message.sent_at_ms,
        finished_at_ms,
        &expected_target,
    )?;
    let rendered = message.render_from("unverified");
    verify_native_resume_with_send_time(
        rollout,
        session,
        &proof.turn_id,
        proof.completed_at_ms,
        delivered_at_ms,
        &rendered,
        false,
        Some(message.sent_at_ms),
    )?;
    proof.terminal_state = wake["completion"]["terminal_state"]
        .as_str()
        .map(str::to_owned);
    proof.delivered_at_ms = Some(delivered_at_ms);
    proof.finished_at_ms = wake["completion"]["finished_at_ms"].as_i64();
    Ok((
        proof,
        if supplied_original.is_some() {
            "watcher Relay ID"
        } else {
            "content"
        },
    ))
}

pub(super) fn watcher_original(terminal: &Value) -> Result<Option<&str>, String> {
    let mut ids = [
        terminal.get("relay_original_id"),
        terminal["codex_wake"].get("relay_original_id"),
    ]
    .into_iter()
    .flatten();
    let Some(first) = ids.next() else {
        return Ok(None);
    };
    let first = first
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("watcher has a malformed Relay original ID")?;
    if ids.any(|id| id != first) {
        return Err("watcher has conflicting Relay original IDs".into());
    }
    Ok(Some(first))
}

/// Reads exactly one persisted relay message named by its scoped receipt.
pub(crate) fn read_wake_message(
    program: &str,
    original_id: &str,
) -> Result<(String, Message), String> {
    read_wake_message_at(program, original_id, false)
}

pub(crate) fn read_wake_message_at(
    program: &str,
    original_id: &str,
    scoped: bool,
) -> Result<(String, Message), String> {
    use redis::streams::StreamRangeReply;

    let stream_id = original_id
        .strip_suffix("/1")
        .ok_or("recovery receipt original ID has an unsupported suffix")?;
    let settings = load_core(CoreFlags::default()).map_err(|e| format!("relay config: {e}"))?;
    let client = redis::Client::open(settings.url.value.as_str())
        .map_err(|e| format!("relay client: {e}"))?;
    let mut connection = client
        .get_connection_with_timeout(Duration::from_secs(2))
        .map_err(|e| format!("relay connection: {e}"))?;
    connection
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| format!("relay read timeout: {e}"))?;
    let key = if scoped {
        format!("{}codex-build-wake:{program}:log", settings.prefix.value)
    } else {
        format!("{}log", settings.prefix.value)
    };
    let reply: StreamRangeReply = redis::cmd("XRANGE")
        .arg(key)
        .arg(stream_id)
        .arg(stream_id)
        .query(&mut connection)
        .map_err(|e| format!("scoped wake stream read: {e}"))?;
    let [row] = reply.ids.as_slice() else {
        return Err(format!(
            "wake message for {program} is missing or ambiguous in the configured relay log"
        ));
    };
    if row.id != stream_id {
        return Err("wake message stream identity does not match its receipt".into());
    }
    let raw = row
        .get::<String>("msg")
        .ok_or("scoped wake stream record has no msg field")?;
    let message =
        serde_json::from_str(&raw).map_err(|e| format!("invalid stored wake message: {e}"))?;
    Ok((original_id.to_owned(), message))
}

pub(super) fn exact_terminal(
    program: &str,
    lane: &str,
    ticket: &str,
    proof: &WaitProof,
    watcher_jsonl: &str,
    phase: RegistrationPhase,
) -> Result<Value, String> {
    let attempt = format!("{:x}", sha2::Sha256::digest(proof.request_id.as_bytes()));
    let mut matches = Vec::new();
    for (index, line) in watcher_jsonl.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("ix-board:") {
            continue;
        }
        let frame: Value = serde_json::from_str(line)
            .map_err(|e| format!("watcher frame {} malformed: {e}", index + 1))?;
        if frame["status"].as_str() == Some("UNKNOWN") {
            return Err(format!(
                "watcher returned UNKNOWN: {}",
                frame["reason"].as_str().unwrap_or("no reason recorded")
            ));
        }
        if frame["program"].as_str() != Some(program) || frame["complete"] != true {
            return Err("watcher frame has incomplete or different program scope".into());
        }
        for row in frame["recovery"].as_array().into_iter().flatten() {
            if row["lane"].as_str() != Some(lane)
                || row["ticket"].as_str() != Some(ticket)
                || row["outcome"].as_str() != Some("QUEUED")
            {
                continue;
            }
            let wake = &row["codex_wake"];
            if wire::matches_request(wake, &proof.request_id)
                && wire::v2(wake) == proof.uses_request_v2()
                && wake["job"].as_str() == Some(&proof.job)
                && wake["wake"].as_str() == Some(&proof.wake)
                && matches!(
                    wake["completion"]["terminal_state"].as_str(),
                    Some(
                        "succeeded"
                            | "failed"
                            | "timed_out"
                            | "cancelled"
                            | "refused"
                            | "supervisor_lost"
                    )
                )
                && row["action"].as_str()
                    == Some(
                        if wake["completion"]["terminal_state"].as_str() == Some("succeeded") {
                            "CHECK_WORK"
                        } else {
                            "CHECK_BUILD"
                        },
                    )
            {
                if wire::v2(wake) {
                    let request = wire::verify_v2_request(wake)?;
                    let completion = completion_v2(wake)?;
                    if completion.request_id != request.request_id
                        || completion.provider != request.provider
                        || completion.finished_at_ms <= proof.completed_at_ms
                    {
                        return Err(
                            "terminal v2 wake conflicts with its exact request or native wait"
                                .into(),
                        );
                    }
                } else {
                    if wake["completion"]["attempt_sha256"].as_str() != Some(&attempt)
                        || wake["completion"]["lease_id"].as_str()
                            != proof.wake.strip_prefix("codex-wake-v2:")
                        || !registration_start_matches(
                            &wake["request"],
                            proof.request_started_at_ms,
                            phase,
                        )
                    {
                        return Err(
                            "terminal wake carries a contradictory registration start or attempt"
                                .into(),
                        );
                    }
                    if !wake["completion"]["finished_at_ms"]
                        .as_i64()
                        .is_some_and(|at| at >= proof.request_started_at_ms)
                    {
                        return Err(
                            "terminal wake predates the independently verified command start"
                                .into(),
                        );
                    }
                }
                matches.push(row.clone());
            }
        }
    }
    let Some(first) = matches.first().cloned() else {
        return Err("no terminal successful wake matches the exact waiting turn".into());
    };
    if matches.iter().any(|row| row != &first) {
        return Err("conflicting terminal wakes match the exact waiting turn".into());
    }
    Ok(first)
}

pub(super) fn wake_message_matches(
    text: &str,
    program: &str,
    lane: &str,
    ticket: &str,
    wake: &Value,
) -> bool {
    if wire::v2(wake) {
        let Some(lease) = wake["wake"].as_str() else {
            return false;
        };
        text.starts_with(&format!(
            "Recheck {ticket} with this command.\nix-board lead check --program {program} --lane '{}' --build-wake {lease}\n",
            lane.replace('\'', "'\\''")
        ))
    } else {
        text.starts_with(&format!(
            "Recheck {ticket} with ix-board lead check --program {program} --lane "
        ))
    }
}

fn completion_v2(wake: &Value) -> Result<CodexWakeCompletionV2, String> {
    serde_json::from_value(wake["completion"].clone())
        .map_err(|_| "terminal v2 watcher has malformed provider completion".into())
}

fn verify_v2_completion(
    wake: &Value,
    stop: &Value,
    status: &Value,
    stopped_at: i64,
) -> Result<(), String> {
    let request = wire::verify_v2_request(wake)?;
    let completion = completion_v2(wake)?;
    let observed = &stop["observation"];
    let mut requests = status["requests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["request_id"] == request.request_id);
    let row = requests
        .next()
        .ok_or("terminal ix-build status lacks the exact v2 request")?;
    if requests.next().is_some() {
        return Err("terminal ix-build status has competing exact v2 requests".into());
    }
    let sequence = status["next_event_sequence"]
        .as_u64()
        .ok_or("terminal ix-build status has no provider event cut")?;
    let event_id = format!(
        "{}:e{}",
        request.provider.store_id, completion.terminal_event_sequence
    );
    let mut events = status["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|event| event["event_id"] == event_id);
    let event = events
        .next()
        .ok_or("terminal ix-build status lacks the exact v2 transition event")?;
    let same_outcome = [
        "request_id",
        "ticket",
        "owner",
        "lifecycle_state",
        "queued_at_ms",
        "admitted_at_ms",
        "running_at_ms",
        "finished_at_ms",
    ]
    .into_iter()
    .all(|key| row.get(key) == event.get(key));
    let admission = wire::admission(wake)?;
    let valid_admission = match (&completion.admission, admission.as_ref()) {
        (CodexWakeTerminalAdmission::Admitted(evidence), Some(bound)) => {
            evidence == bound && wire::admission_matches(bound, row)
        }
        (CodexWakeTerminalAdmission::NeverAdmitted, None) => {
            (completion.terminal_state == "cancelled" || completion.terminal_state == "refused")
                && row.get("admitted_at_ms") == Some(&Value::Null)
                && row.get("running_at_ms") == Some(&Value::Null)
        }
        _ => false,
    };
    if events.next().is_some()
        || status["schema_version"] != 1
        || status["host"] != request.provider.host
        || status["store_id"] != request.provider.store_id
        || completion.request_id != request.request_id
        || completion.provider != request.provider
        || row["owner"] != request.lane
        || row["ticket"] != request.ticket
        || row["suspect"] != false
        || row["queued_at_ms"] != request.queued_at_ms
        || row["lifecycle_state"] != completion.terminal_state
        || row["finished_at_ms"] != completion.finished_at_ms
        || completion.finished_at_ms <= stopped_at
        || completion.terminal_observed_at_ms < completion.finished_at_ms
        || !status["observed_at_ms"]
            .as_i64()
            .is_some_and(|at| completion.terminal_observed_at_ms <= at)
        || observed["observed_at_ms"] != completion.accepted_nonterminal_observed_at_ms
        || observed["next_event_sequence"] != completion.accepted_nonterminal_next_event_sequence
        || !(completion.accepted_nonterminal_next_event_sequence..sequence)
            .contains(&completion.terminal_event_sequence)
        || !same_outcome
        || event["schema_version"] != 1
        || event["host"] != request.provider.host
        || event["observed_at_ms"] != completion.finished_at_ms
        || !(if completion.terminal_state == "refused" {
            event["kind"] == "refused" && event["correction"] == false
        } else {
            event["kind"] == "transition" && event["correction"].is_boolean()
        })
        || !valid_admission
    {
        return Err(
            "terminal v2 wake conflicts with the exact accepted Stop and provider event".into(),
        );
    }
    Ok(())
}

pub(crate) fn recovery_original_id(receipts: &Value) -> Result<&str, String> {
    let events = receipts["events"]
        .as_array()
        .ok_or("scoped receipt has no event list")?;
    let ids: std::collections::BTreeSet<_> = events
        .iter()
        .filter_map(|row| row.get("event"))
        .filter(|event| {
            event["sender"].as_str() == Some("ix-board-recovery")
                && event["outcome"].as_str() == Some("queued")
        })
        .filter_map(|event| event["original_id"].as_str())
        .collect();
    match ids.len() {
        1 => Ok(*ids.iter().next().unwrap()),
        0 => Err("scoped receipt has no original recovery message".into()),
        _ => Err("scoped receipt contains ambiguous recovery message IDs".into()),
    }
}

fn verify_receipt_chain(
    receipts: &Value,
    original_id: &str,
    sent_at_ms: i64,
    finished_at_ms: i64,
    expected_target: &str,
) -> Result<i64, String> {
    let start = receipts["covered_since_ms"].as_i64();
    let end = receipts["covered_until_ms"].as_i64();
    let coverage = start
        .zip(end)
        .filter(|&(start, end)| {
            receipts["complete"] == true && receipts["has_more"] == false && start <= end
        })
        .map(|(start, end)| start..=end)
        .ok_or("scoped wake receipt has no complete certified interval")?;
    // Relay receipt coverage starts at the first instrumented event, which
    // can be this very queue event. The persisted send precedes that event.
    let events = receipts["events"]
        .as_array()
        .ok_or("scoped wake receipt has no event list")?;
    let exact = || {
        events
            .iter()
            .filter_map(|row| row.get("event"))
            .filter(|event| {
                event["original_id"] == original_id
                    && event["sender"] == "ix-board-recovery"
                    && event["target"] == expected_target
            })
    };
    let mut queued = exact().filter(|event| event["outcome"] == "queued");
    let queued_row = queued
        .next()
        .ok_or("scoped wake has no exact queued receipt")?;
    if queued.next().is_some() {
        return Err("scoped wake has competing queued receipts for the same original".into());
    }
    let queued_at = queued_row["event_time_ms"]
        .as_i64()
        .filter(|at| *at >= finished_at_ms && coverage.contains(at))
        .ok_or("queued wake receipt is outside the covered interval after completion")?;
    let queued_observed = queued_row["observed_at_ms"]
        .as_i64()
        .filter(|at| *at >= queued_at && coverage.contains(at))
        .ok_or("queued wake receipt has no covered producer observation")?;
    if !(finished_at_ms..=queued_at).contains(&sent_at_ms) {
        return Err("persisted message send time follows its queued receipt".into());
    }
    let mut delivered = exact()
        .filter(|event| event["outcome"] == "delivered" && event["evidence"] == "codex_queued");
    let delivery = delivered
        .next()
        .ok_or("receipt has no authenticated delivery to this native session")?;
    if delivered.next().is_some() {
        return Err(
            "scoped wake has competing authenticated deliveries for the same original".into(),
        );
    }
    let attempt = delivery["attempt_id"]
        .as_str()
        .filter(|attempt| !attempt.is_empty())
        .ok_or("delivered wake receipt has no attempt identity")?;
    let delivered_at = delivery["observed_at_ms"]
        .as_i64()
        .filter(|at| *at >= queued_observed && coverage.contains(at))
        .ok_or("authenticated wake delivery is outside the covered interval after queueing")?;
    let mut acknowledged = exact()
        .filter(|event| event["outcome"] == "acknowledged" && event["attempt_id"] == attempt);
    let ack = acknowledged
        .next()
        .ok_or("wake delivery has no matching acknowledgement for this session")?;
    if acknowledged.next().is_some() {
        return Err("wake delivery has competing acknowledgements for its exact attempt".into());
    }
    ack["observed_at_ms"]
        .as_i64()
        .filter(|at| *at >= delivered_at && coverage.contains(at))
        .ok_or("wake acknowledgement is outside the covered interval after delivery")?;
    Ok(delivered_at)
}

pub(super) fn verify_native_resume(
    rollout: &str,
    session: &str,
    completed_turn_id: &str,
    completed_at_ms: i64,
    delivered_at_ms: i64,
    expected_message: &str,
    strict_gap: bool,
) -> Result<(), String> {
    verify_native_resume_with_send_time(
        rollout,
        session,
        completed_turn_id,
        completed_at_ms,
        delivered_at_ms,
        expected_message,
        strict_gap,
        None,
    )
}

fn verify_native_resume_with_send_time(
    rollout: &str,
    session: &str,
    completed_turn_id: &str,
    completed_at_ms: i64,
    delivered_at_ms: i64,
    expected_message: &str,
    strict_gap: bool,
    persisted_sent_at_ms: Option<i64>,
) -> Result<(), String> {
    let mut session_ok = false;
    let mut rows = Vec::new();
    for (line_number, line) in rollout.lines().enumerate() {
        let row: Value = serde_json::from_str(line)
            .map_err(|e| format!("native rollout line {} malformed: {e}", line_number + 1))?;
        if row["type"] == "session_meta" {
            if row["payload"]["id"] != session {
                return Err("native wake rollout also contains another session".into());
            }
            session_ok = true;
        }
        rows.push(row);
    }
    if !session_ok {
        return Err("native rollout is not the exact configured session".into());
    }
    let mut closes = rows.iter().enumerate().filter(|(_, row)| {
        row["type"] == "event_msg"
            && row["payload"]["type"] == "task_complete"
            && row["payload"]["turn_id"].as_str() == Some(completed_turn_id)
    });
    let (complete_index, closed) = closes
        .next()
        .ok_or("native waiting task_complete is missing")?;
    if closes.next().is_some() {
        return Err("native waiting turn has competing task_complete records".into());
    }
    if !closed["timestamp"].as_str().is_some_and(|at| {
        chrono::DateTime::parse_from_rfc3339(at)
            .is_ok_and(|time| time.timestamp_millis() == completed_at_ms)
    }) {
        return Err("native waiting task_complete time differs from the accepted wait".into());
    }
    let next_start = rows
        .iter()
        .enumerate()
        .skip(complete_index + 1)
        .find(|(_, row)| row["type"] == "event_msg" && row["payload"]["type"] == "task_started")
        .map(|(index, _)| index)
        .ok_or("same native session has no wake continuation task_started")?;
    let next_turn_id = rows[next_start]["payload"]["turn_id"]
        .as_str()
        .ok_or("wake continuation task_started has no turn ID")?;
    if next_turn_id == completed_turn_id {
        return Err("wake continuation reused the completed native turn ID".into());
    }
    let next_start_ms = rows[next_start]["timestamp"]
        .as_str()
        .and_then(|at| chrono::DateTime::parse_from_rfc3339(at).ok())
        .map(|at| at.timestamp_millis())
        .ok_or("wake continuation task_started has no timestamp")?;
    if next_start_ms <= completed_at_ms || next_start_ms < delivered_at_ms {
        return Err(
            "wake continuation task_started precedes the authenticated delivered receipt".into(),
        );
    }
    if strict_gap && next_start != complete_index + 1 {
        return Err(
            "native rollout has an intermediate record between wait completion and wake start"
                .into(),
        );
    }
    if strict_gap {
        let completed_ordinal = rows[complete_index]["ordinal"]
            .as_u64()
            .ok_or("native waiting task_complete has no stream ordinal")?;
        let started_ordinal = rows[next_start]["ordinal"]
            .as_u64()
            .ok_or("wake continuation task_started has no stream ordinal")?;
        if completed_ordinal.checked_add(1) != Some(started_ordinal) {
            return Err("native records between wait completion and wake start are missing".into());
        }
    }
    if strict_gap
        && rows[complete_index + 1..next_start].iter().any(|row| {
            row["type"] == "token_usage_record" || row["payload"]["type"] == "token_count"
        })
    {
        return Err("native session used tokens between wait completion and wake start".into());
    }
    let input = rows[next_start + 1..]
        .iter()
        .take_while(|row| {
            row["type"] != "event_msg"
                || !matches!(
                    row["payload"]["type"].as_str(),
                    Some("task_started" | "task_complete" | "turn_aborted" | "task_cancelled")
                )
        })
        .find(|row| {
            row["type"] == "response_item"
                && row["payload"]["type"] == "message"
                && row["payload"]["role"] == "user"
        })
        .ok_or("native wake continuation has no user message")?;
    if native_turn_id(input) != Some(next_turn_id) {
        return Err("first native continuation input belongs to a different turn".into());
    }
    let message = input["payload"]["content"]
        .as_array()
        .map(|content| {
            content
                .iter()
                .filter_map(|item| item["text"].as_str())
                .collect::<String>()
        })
        .ok_or("native wake continuation has no user message")?;
    if message != expected_message
        && !delivery_notice_matches(
            &message,
            expected_message,
            persisted_sent_at_ms,
            delivered_at_ms,
        )
    {
        return Err(
            "native continuation message does not match authenticated wake stream record".into(),
        );
    }
    Ok(())
}

fn delivery_notice_matches(
    message: &str,
    expected_message: &str,
    persisted_sent_at_ms: Option<i64>,
    delivered_at_ms: i64,
) -> bool {
    let parsed = (|| {
        let expected_body = expected_message.strip_prefix("[ix-relay] from unverified: ")?;
        let (notice, body) = message
            .strip_prefix("[ix-relay] from unverified (sent ")?
            .split_once("): ")?;
        let (sent, notice) = notice.split_once("; age ")?;
        let (age, checked) = notice.split_once("; checked at ")?;
        let parse_second = |text: &str| {
            chrono::DateTime::parse_from_rfc3339(text)
                .ok()
                .filter(|timestamp| timestamp.timestamp_subsec_nanos() == 0)
                .map(|timestamp| timestamp.timestamp())
        };
        let sent = parse_second(sent)?;
        let checked = parse_second(checked)?;
        let age = age.strip_suffix('s')?.parse::<i64>().ok()?;
        let rounded_age = checked.checked_sub(sent)?;
        let rounding = rounded_age.checked_sub(age)?;
        Some(
            body == expected_body
                && persisted_sent_at_ms.is_none_or(|time| time.div_euclid(1000) == sent)
                && checked <= delivered_at_ms.div_euclid(1000)
                && age >= 0
                && (0..=1).contains(&rounding),
        )
    })();
    parsed == Some(true)
}

pub(super) fn session_target(machine: &str, session: &str) -> String {
    let hex = |value: &str| {
        value
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    format!("session/{}/{}", hex(machine), hex(session))
}

pub(super) fn native_turn_id(row: &Value) -> Option<&str> {
    row["payload"]["turn_id"].as_str().or_else(|| {
        row["payload"]["internal_chat_message_metadata_passthrough"]["turn_id"].as_str()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_terminal_wake_binds_late_admission_to_the_exact_provider_event_and_lease() {
        use serde_json::json;

        let id = "build-store:r781";
        let lane = "titan:swm1500-v2:lead";
        let ticket = "SWM-1510";
        let program = "AIDLC_SW1500_V2";
        let wake_id = format!("codex-wake-v2:{}", "a".repeat(64));
        let provider = json!({"host":"titan","store_id":"build-store"});
        let digest = wire::digest(id);
        let admission = json!({"job_id":&digest[..16],"attempt_sha256":digest,"evidence":{"admitted_at":91_000}});
        let mut wake = json!({
            "job":id,"wake":wake_id,"scope_revision":3,"admission":admission,
            "request":{"version":2,"program":program,"program_revision":7,"lane":lane,
                "scope_set_at_ms":100,"ticket":ticket,"ticket_epoch_ms":100,"case_id":"case-v1-exact",
                "request_id":id,"provider":provider,"queued_at_ms":200,"observed_at_ms":220},
            "completion":{"request_id":id,"provider":provider,"finished_at_ms":93_000,"terminal_state":"succeeded",
                "terminal_observed_at_ms":93_001,"accepted_nonterminal_observed_at_ms":260,
                "accepted_nonterminal_next_event_sequence":29,"terminal_event_sequence":31,
                "admission":{"admitted":admission}}
        });
        let stop = json!({"observation":{"observed_at_ms":260,"next_event_sequence":29}});
        let build = json!({"request_id":id,"owner":lane,"ticket":ticket,"lifecycle_state":"succeeded",
            "suspect":false,"queued_at_ms":200,"admitted_at_ms":91_000,"running_at_ms":92_000,"finished_at_ms":93_000});
        let mut transition = build.clone();
        transition.as_object_mut().unwrap().extend(
            json!({
                "event_id":"build-store:e31","kind":"transition","host":"titan",
                "schema_version":1,"observed_at_ms":93_000,"correction":false
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let mut status = json!({"schema_version":1,"host":"titan","store_id":"build-store",
            "observed_at_ms":93_010,"next_event_sequence":32,"requests":[build],"events":[transition]});
        assert_eq!(verify_v2_completion(&wake, &stop, &status, 400), Ok(()));
        let scoped = format!(
            "Recheck {ticket} with this command.\nix-board lead check --program {program} --lane '{lane}' --build-wake {wake_id}\n"
        );
        assert!(wake_message_matches(&scoped, program, lane, ticket, &wake));
        assert!(!wake_message_matches(
            &scoped.replace(&wake_id, "other-lease"),
            program,
            lane,
            ticket,
            &wake
        ));
        status["events"][0]["owner"] = json!("titan:swm1500-v2:other");
        assert!(verify_v2_completion(&wake, &stop, &status, 400).is_err());
        status["events"][0]["owner"] = json!(lane);
        wake["completion"]["accepted_nonterminal_next_event_sequence"] = json!(28);
        assert!(verify_v2_completion(&wake, &stop, &status, 400).is_err());
    }
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn recovery_original_requires_one_unique_stream_message() {
        let receipts = json!({"events":[
            {"event":{"sender":"ix-board-recovery","outcome":"queued","original_id":"7-0/1"}},
            {"event":{"sender":"ix-board-recovery","outcome":"attempt_started","original_id":"7-0/1"}}
        ]});
        assert_eq!(recovery_original_id(&receipts).unwrap(), "7-0/1");
        let ambiguous = json!({"events":[
            {"event":{"sender":"ix-board-recovery","outcome":"queued","original_id":"7-0/1"}},
            {"event":{"sender":"ix-board-recovery","outcome":"queued","original_id":"8-0/1"}}
        ]});
        assert!(recovery_original_id(&ambiguous).is_err());
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn wake_delivery_needs_same_recipient_ack_and_canonical_delivery_evidence() {
        let receipts = json!({
            "complete":true,"has_more":false,"covered_since_ms":11,"covered_until_ms":20,
            "instrumentation_start_ms":11,
            "events":[
                {"event":{"original_id":"7-0/1","outcome":"queued","sender":"ix-board-recovery","target":"session/6d/73","event_time_ms":11,"observed_at_ms":11}},
                {"event":{"original_id":"7-0/1","outcome":"delivered","attempt_id":"a","sender":"ix-board-recovery","target":"session/6d/73","evidence":"codex_queued","observed_at_ms":12}},
                {"event":{"original_id":"7-0/1","outcome":"acknowledged","attempt_id":"a","sender":"ix-board-recovery","target":"session/6d/73","observed_at_ms":14}}
            ]
        });
        let verify = |export: &Value| verify_receipt_chain(export, "7-0/1", 10, 9, "session/6d/73");
        assert_eq!(verify(&receipts).unwrap(), 12);
        assert!(verify_receipt_chain(&receipts, "7-0/1", 10, 9, "session/6d/74").is_err());
        for (field, value) in [
            ("covered_since_ms", json!(12)),
            ("covered_until_ms", json!(13)),
            ("has_more", json!(true)),
            ("complete", json!(false)),
        ] {
            let mut partial = receipts.clone();
            partial[field] = value;
            assert!(verify(&partial).is_err(), "{field}");
        }
        let mut no_ack = receipts.clone();
        no_ack["events"].as_array_mut().unwrap().pop();
        assert!(verify(&no_ack).is_err());
        for index in 0..3 {
            let mut competing = receipts.clone();
            competing["events"]
                .as_array_mut()
                .unwrap()
                .push(receipts["events"][index].clone());
            assert!(verify(&competing).unwrap_err().contains("competing"));
        }
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn dated_native_delivery_notice_preserves_the_authenticated_message_and_times() {
        let expected = "[ix-relay] from unverified: Recheck SWM-1500";
        let native = "[ix-relay] from unverified (sent 1970-01-01T00:00:22Z; age 0s; checked at 1970-01-01T00:00:23Z): Recheck SWM-1500";
        assert!(delivery_notice_matches(
            native,
            expected,
            Some(22_900),
            23_100
        ));
        assert!(!delivery_notice_matches(
            native,
            expected,
            Some(21_900),
            23_100
        ));
        assert!(!delivery_notice_matches(
            native,
            expected,
            Some(22_900),
            22_999
        ));
        assert!(!delivery_notice_matches(
            &native.replace("SWM-1500", "SWM-1501"),
            expected,
            Some(22_900),
            23_100,
        ));
        assert!(!delivery_notice_matches(
            &native.replace("from unverified", "from foreign"),
            expected,
            Some(22_900),
            23_100,
        ));
    }
}
