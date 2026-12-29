// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Match the native Stop message against the same session's current local transcript.

#[cfg(unix)]
use ix_trace_rs::implements;

use super::{AssignmentHarness, Event};

#[cfg(unix)]
mod local {
    use std::fs::File;
    use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
    use std::path::Path;

    use ix_trace_rs::implements;
    use rustix::fs::{Mode, OFlags, open};
    use serde_json::Value;

    const HEADER_LIMIT: u64 = 1024 * 1024;
    const TAIL_LIMIT: u64 = 4 * 1024 * 1024;

    fn snapshot(path: &Path, flags: OFlags, session_header: Option<&str>) -> Option<Vec<u8>> {
        if !path.is_absolute() {
            return None;
        }
        let fd = open(
            path,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | flags,
            Mode::empty(),
        )
        .ok()?;
        let file = File::from(fd);
        let info = file.metadata().ok()?;
        if !info.is_file() {
            return None;
        }
        let mut reader = BufReader::new(file);
        if let Some(session) = session_header {
            let mut header = Vec::new();
            reader
                .by_ref()
                .take(HEADER_LIMIT)
                .read_until(b'\n', &mut header)
                .ok()?;
            let header: Value = serde_json::from_slice(header.strip_suffix(b"\n")?).ok()?;
            if header["type"] != "session_meta" || header["payload"]["id"].as_str() != Some(session)
            {
                return None;
            }
        }

        let extent = info.len();
        let offset = extent.saturating_sub(TAIL_LIMIT + 1);
        reader.seek(SeekFrom::Start(offset)).ok()?;
        let mut bytes = Vec::new();
        reader
            .by_ref()
            .take(extent - offset)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 != extent - offset
            || reader.get_ref().metadata().ok()?.len() != extent
        {
            return None;
        }

        bytes.strip_suffix(b"\n")?;
        bytes.pop();
        // The extra byte lets a window that starts at a record boundary retain that record.
        if offset > 0 {
            let boundary = bytes.iter().position(|byte| *byte == b'\n')?;
            bytes.drain(..=boundary);
        }
        Some(bytes)
    }

    pub(super) fn codex_matches(
        path: &Path,
        session: &str,
        turn: &str,
        message: &str,
    ) -> Option<bool> {
        if turn.is_empty() {
            return None;
        }
        let tail = snapshot(path, OFlags::empty(), Some(session))?;
        latest_turn_matches(&tail, turn, message)
    }

    pub(super) fn claude_matches(path: &Path, session: &str, message: &str) -> Option<bool> {
        if path.file_name()?.to_str()? != format!("{session}.jsonl") {
            return None;
        }
        let tail = snapshot(path, OFlags::NOFOLLOW, None)?;
        claude_turn_matches(&tail, session, message)
    }

    #[derive(Default)]
    enum StopWitness {
        #[default]
        None,
        FinalAnswer,
        Feedback,
        BlockingAttachment(String),
    }

    #[implements("FR-057-AC-21")]
    fn claude_turn_matches(tail: &[u8], session: &str, message: &str) -> Option<bool> {
        use std::collections::BTreeSet;

        use crate::fleet::contract::transcript::{
            is_interrupt, is_pending_opener, is_typed_prompt,
        };

        let mut active = false;
        let mut leaf = None;
        let mut final_text = None;
        let mut seen = BTreeSet::new();
        let mut witness = StopWitness::None;
        for line in tail.split(|byte| *byte == b'\n') {
            let record: Value = serde_json::from_slice(line).ok()?;
            let kind = record["type"].as_str()?;
            if !matches!(kind, "user" | "assistant" | "system" | "attachment")
                || record["isSidechain"] == true
            {
                if matches!(
                    witness,
                    StopWitness::Feedback | StopWitness::BlockingAttachment(_)
                ) {
                    active = false;
                    witness = StopWitness::None;
                } else if record["isSidechain"] == true {
                    witness = StopWitness::None;
                }
                continue;
            }
            if record["sessionId"].as_str() != Some(session)
                || record["isSidechain"] != false
                || !record["session_id"].is_null() && record["session_id"].as_str() != Some(session)
            {
                return None;
            }
            let uuid = record["uuid"]
                .as_str()
                .filter(|uuid| relay_core::scope::is_uuid(uuid))?;
            let parent = record["parentUuid"].as_str();
            if active && parent != leaf.as_deref() || !seen.insert(uuid.to_owned()) {
                return None;
            }
            leaf = Some(uuid.to_owned());
            // These rows must be adjacent in the active main chain. The ordinary
            // closing summary can only keep it open when it acknowledges this refusal.
            let previous_final = match std::mem::take(&mut witness) {
                StopWitness::Feedback => {
                    if let Some(tool_use_id) = stop_blocking_tool(&record) {
                        witness = StopWitness::BlockingAttachment(tool_use_id.to_owned());
                    } else {
                        active = false;
                    }
                    continue;
                }
                StopWitness::BlockingAttachment(tool_use_id) => {
                    active &= kind == "system"
                        && record["subtype"] == "stop_hook_summary"
                        && record["toolUseID"].as_str() == Some(tool_use_id.as_str())
                        && record["preventedContinuation"] == false
                        && record["hasOutput"] == true;
                    continue;
                }
                StopWitness::FinalAnswer => true,
                StopWitness::None => false,
            };
            match kind {
                "user" => {
                    final_text = None;
                    let content = &record["message"]["content"];
                    if record["message"]["role"] != "user"
                        || !(content.is_string() || content.is_array())
                    {
                        return None;
                    }
                    if is_interrupt(&record) || record["isCompactSummary"] == true {
                        active = false;
                    } else if record["hookFeedback"]["event"] == "Stop" {
                        active &= previous_final
                            && record["isMeta"] == true
                            && record["rowSource"] == "hook"
                            && content.is_string();
                        if active {
                            witness = StopWitness::Feedback;
                        }
                    } else if is_typed_prompt(&record) || is_pending_opener(&record) {
                        active = true;
                    }
                }
                "assistant" => {
                    if record["message"]["role"] != "assistant" {
                        return None;
                    }
                    final_text = if active && record["message"]["stop_reason"] == "end_turn" {
                        witness = StopWitness::FinalAnswer;
                        Some(claude_final_text(&record["message"]["content"])?)
                    } else {
                        None
                    };
                }
                "system"
                    if matches!(
                        record["subtype"].as_str(),
                        Some("turn_duration" | "stop_hook_summary")
                    ) =>
                {
                    active = false;
                    final_text = None;
                }
                "attachment" if record["attachment"]["type"] == "prompt_snapshot" => {
                    if previous_final {
                        witness = StopWitness::FinalAnswer;
                    }
                    final_text = None;
                }
                "attachment"
                    if record["attachment"]["type"] == "hook_blocking_error"
                        && (record["attachment"]["hookEvent"] == "Stop"
                            || record["attachment"]["hookName"] == "Stop") =>
                {
                    active = false;
                    final_text = None;
                }
                _ => final_text = None,
            }
        }
        Some(active && final_text.as_deref() == Some(message))
    }

    fn stop_blocking_tool(record: &Value) -> Option<&str> {
        let attachment = &record["attachment"];
        let error = &attachment["blockingError"];
        if record["type"] == "attachment"
            && attachment["type"] == "hook_blocking_error"
            && attachment["hookEvent"] == "Stop"
            && attachment["hookName"] == "Stop"
            && ["blockingError", "command"].into_iter().all(|field| {
                error[field]
                    .as_str()
                    .is_some_and(|value| !value.trim().is_empty())
            })
        {
            attachment["toolUseID"]
                .as_str()
                .filter(|id| relay_core::scope::is_uuid(id))
        } else {
            None
        }
    }

    #[cfg(test)]
    mod tests {
        use ix_trace_rs::trace;
        use serde_json::json;

        use super::*;

        #[test]
        #[trace("FR-057-AC-21")]
        fn claude_stop_continuation_requires_a_matching_native_refusal() {
            let uuid = |n| format!("00000000-0000-4000-8000-{n:012}");
            let session = uuid(90);
            let tool_use = uuid(91);
            let first = "Initial incomplete reply";
            let correction = r#"HALT {"ticket":"QSL-123","state":"blocked","reason":"Coordinator input required"}"#;
            let assistant = |text| {
                json!({"type":"assistant", "message":{
                    "role":"assistant", "stop_reason":"end_turn", "content":[{"type":"text", "text":text}]
                }})
            };
            let chain = [
                json!({"type":"user", "message":{"role":"user", "content":"Continue"}}),
                assistant(first),
                json!({"type":"attachment", "attachment":{"type":"prompt_snapshot"}}),
                json!({"type":"user", "isMeta":true, "rowSource":"hook", "hookFeedback":{"event":"Stop"},
                    "message":{"role":"user", "content":"Stop hook feedback"}}),
                json!({"type":"attachment", "attachment":{"type":"hook_blocking_error", "hookEvent":"Stop",
                    "hookName":"Stop", "blockingError":{"blockingError":"missing HALT", "command":"ix-board"},
                    "toolUseID":tool_use}}),
                json!({"type":"system", "subtype":"stop_hook_summary", "toolUseID":tool_use,
                    "preventedContinuation":false, "hasOutput":true}),
                assistant(correction),
            ];
            let match_turn = |rows: &[Value], message| {
                let tail: String = rows
                    .iter()
                    .cloned()
                    .enumerate()
                    .map(|(index, mut row)| {
                        row["uuid"] = json!(uuid(index + 1));
                        if row["parentUuid"].is_null() && index > 0 {
                            row["parentUuid"] = json!(uuid(index));
                        }
                        if row["sessionId"].is_null() {
                            row["sessionId"] = json!(session);
                        }
                        if row["isSidechain"].is_null() {
                            row["isSidechain"] = json!(false);
                        }
                        format!("{row}\n")
                    })
                    .collect();
                claude_turn_matches(tail.trim_end().as_bytes(), &session, message) == Some(true)
            };

            assert!(match_turn(&chain, correction));
            assert!(!match_turn(&chain, first));
            assert!(!match_turn(&chain[..6], first), "refused text stays stale");
            for removed in [1, 3, 4, 5] {
                let mut rows = chain.to_vec();
                rows.remove(removed);
                assert!(!match_turn(&rows, correction), "missing row {removed}");
            }
            for (index, field, value) in [
                (3, "/isMeta", json!(false)),
                (4, "/attachment/hookName", json!("SubagentStop")),
                (4, "/attachment/blockingError", json!("missing HALT")),
                (4, "/attachment/blockingError", json!({})),
                (
                    4,
                    "/attachment/blockingError",
                    json!({"unrelated":"missing HALT"}),
                ),
                (4, "/attachment/blockingError/command", json!("")),
                (4, "/attachment/blockingError/blockingError", json!("  ")),
                (5, "/toolUseID", json!(uuid(92))),
                (5, "/preventedContinuation", json!(true)),
                (5, "/hasOutput", json!(false)),
            ] {
                let mut rows = chain.to_vec();
                *rows[index].pointer_mut(field).unwrap() = value;
                assert!(!match_turn(&rows, correction), "mismatched {field}");
            }
            for (field, value) in [
                ("parentUuid", json!(uuid(3))),
                ("sessionId", json!(uuid(93))),
                ("isSidechain", json!(true)),
            ] {
                let mut rows = chain.clone();
                rows[5][field] = value;
                assert!(!match_turn(&rows, correction), "foreign summary {field}");
            }
            let mut terminal = chain.to_vec();
            terminal
                .push(json!({"type":"system", "subtype":"stop_hook_summary", "hasOutput":true}));
            assert!(
                !match_turn(&terminal, correction),
                "ordinary summary closes the turn"
            );
        }
    }

    fn claude_final_text(content: &Value) -> Option<String> {
        let mut text = String::new();
        for block in content.as_array()? {
            match block["type"].as_str()? {
                "text" => text.push_str(block["text"].as_str()?),
                "thinking" | "redacted_thinking" => {}
                _ => return None,
            }
        }
        Some(text)
    }

    fn latest_turn_matches(tail: &[u8], turn: &str, message: &str) -> Option<bool> {
        let mut active = false;
        let mut seen = false;
        let mut matches = false;
        for line in tail.split(|byte| *byte == b'\n') {
            let record: Value = serde_json::from_slice(line).ok()?;
            let item = &record["payload"];
            match (record["type"].as_str(), item["type"].as_str()) {
                (Some("event_msg"), Some("task_started" | "turn_started")) => {
                    active = item["turn_id"].as_str() == Some(turn);
                    if active && seen {
                        return None;
                    }
                    seen |= active;
                    matches = false;
                }
                (
                    Some("event_msg"),
                    Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled"),
                ) => {
                    active = false;
                }
                (Some("turn_context"), _) if active && item["turn_id"].as_str() != Some(turn) => {
                    return None;
                }
                (Some("response_item"), Some("message"))
                    if active
                        && item["role"] == "assistant"
                        && (item["phase"].is_null() || item["phase"] == "final_answer") =>
                {
                    matches = assistant_message_matches(item, turn, message)?;
                }
                _ => {}
            }
        }
        Some(active && matches)
    }

    fn assistant_message_matches(item: &Value, turn: &str, message: &str) -> Option<bool> {
        let item_turn = &item["internal_chat_message_metadata_passthrough"]["turn_id"];
        if !item_turn.is_null() && item_turn.as_str() != Some(turn) {
            return None;
        }
        let status = &item["status"];
        if !status.is_null() && status != "completed" {
            return Some(false);
        }
        // Native Codex concatenates output_text content blocks without a separator.
        let text = item["content"]
            .as_array()?
            .iter()
            .filter(|block| block["type"] == "output_text")
            .map(|block| block["text"].as_str())
            .collect::<Option<String>>()?;
        Some(text == message)
    }
}

#[cfg(unix)]
#[implements("FR-057-AC-19", "FR-057-AC-21")]
pub(super) fn records_message(event: &Event, message: &str, harness: AssignmentHarness) -> bool {
    use std::path::Path;

    let Some(path) = event
        .transcript_path
        .as_ref()
        .and_then(serde_json::Value::as_str)
    else {
        return false;
    };
    let path = Path::new(path);
    let matched = match harness {
        AssignmentHarness::Codex => event
            .turn_id
            .as_ref()
            .and_then(serde_json::Value::as_str)
            .and_then(|turn| local::codex_matches(path, &event.session_id, turn, message)),
        AssignmentHarness::Claude if event.turn_id.is_none() => {
            local::claude_matches(path, &event.session_id, message)
        }
        AssignmentHarness::Claude => None,
    };
    matched == Some(true)
}

#[cfg(not(unix))]
pub(super) fn records_message(_: &Event, _: &str, _: AssignmentHarness) -> bool {
    false
}
