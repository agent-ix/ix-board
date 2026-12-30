// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::time::Duration;

use relay_core::{
    Message,
    config::{CoreFlags, load_core},
};
use serde_json::Value;
use sha2::Digest;

use super::c1::{WaitProof, wait_proof_with_sources};

/// Validate the exact build wake that continues a completed code-lead wait.
pub(crate) fn evaluate(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    watcher_jsonl: &str,
    rollout: &str,
    receipts: &Value,
    wake_record: &(String, Message),
    child_rollouts: &[String],
    build_status: &Value,
) -> Result<WaitProof, String> {
    let proof = wait_proof_with_sources(
        program,
        lane,
        ticket,
        session,
        board,
        rollout,
        child_rollouts,
        Some(build_status),
    )?;
    evaluate_with_wait(
        program,
        lane,
        ticket,
        session,
        board,
        watcher_jsonl,
        rollout,
        receipts,
        wake_record,
        proof,
    )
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
) -> Result<WaitProof, String> {
    let request_digest = format!("{:x}", sha2::Sha256::digest(proof.request_id.as_bytes()));
    if request_digest.len() != 64 {
        return Err("native request digest is malformed".into());
    }
    let terminal = exact_terminal(program, lane, ticket, &proof, watcher_jsonl)?;
    let request = &terminal["codex_wake"]["request"];
    let wake = &terminal["codex_wake"];
    let recipient = &wake["recipient"];
    if wake["attempt_sha256"].as_str() != Some(&request_digest)
        || request["attempt_sha256"].as_str() != Some(&request_digest)
    {
        return Err("terminal wake does not match the native build request".into());
    }
    if request["program"] != program
        || request["lane"] != lane
        || request["ticket"] != ticket
        || request["running_at_ms"].as_i64() != Some(proof.request_started_at_ms)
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
    let message = &wake_record.1;
    let original_id = recovery_original_id(receipts)?;
    let finished_at_ms = wake["completion"]["finished_at_ms"]
        .as_i64()
        .ok_or("terminal wake has no completion time")?;
    if wake_record.0 != original_id
        || message.from.as_str() != "ix-board-recovery"
        || message.forwarded
        || !message.text.starts_with(&format!(
            "Recheck {ticket} with ix-board lead check --program {program} --lane "
        ))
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
    Ok(proof)
}

/// Reads exactly one persisted relay message named by its scoped receipt.
pub(crate) fn read_wake_message(
    program: &str,
    original_id: &str,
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
    let key = format!("{}log", settings.prefix.value);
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
            if wake["attempt_sha256"].as_str() == Some(&attempt)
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
                && wake["completion"]["attempt_sha256"].as_str() == Some(&attempt)
                && wake["completion"]["lease_id"].as_str()
                    == proof.wake.strip_prefix("codex-wake-v2:")
                && wake["completion"]["finished_at_ms"]
                    .as_i64()
                    .is_some_and(|at| {
                        at >= wake["request"]["running_at_ms"]
                            .as_i64()
                            .unwrap_or(i64::MAX)
                    })
            {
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
