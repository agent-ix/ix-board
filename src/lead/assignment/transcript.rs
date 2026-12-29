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

    fn claude_turn_matches(tail: &[u8], session: &str, message: &str) -> Option<bool> {
        use std::collections::BTreeSet;

        use crate::fleet::contract::transcript::{
            is_interrupt, is_pending_opener, is_typed_prompt,
        };

        let mut active = false;
        let mut leaf = None;
        let mut final_text = None;
        let mut seen = BTreeSet::new();
        for line in tail.split(|byte| *byte == b'\n') {
            let record: Value = serde_json::from_slice(line).ok()?;
            let kind = record["type"].as_str()?;
            if !matches!(kind, "user" | "assistant" | "system" | "attachment")
                || record["isSidechain"] == true
            {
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
                    } else if is_typed_prompt(&record) || is_pending_opener(&record) {
                        active = true;
                    }
                }
                "assistant" => {
                    if record["message"]["role"] != "assistant" {
                        return None;
                    }
                    final_text = if active && record["message"]["stop_reason"] == "end_turn" {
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
                _ => final_text = None,
            }
        }
        Some(active && final_text.as_deref() == Some(message))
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
