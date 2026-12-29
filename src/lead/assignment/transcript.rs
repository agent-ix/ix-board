// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Match the native Stop message against the same session's current local rollout.

#[cfg(unix)]
use ix_trace_rs::implements;

use super::Event;

#[cfg(unix)]
mod local {
    use std::fs::File;
    use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
    use std::path::Path;

    use rustix::fs::{Mode, OFlags, open};
    use serde_json::Value;

    const HEADER_LIMIT: u64 = 1024 * 1024;
    const TAIL_LIMIT: u64 = 4 * 1024 * 1024;

    pub(super) fn matches(path: &Path, session: &str, turn: &str, message: &str) -> Option<bool> {
        if !path.is_absolute() || turn.is_empty() {
            return None;
        }
        let fd = open(
            path,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok()?;
        let file = File::from(fd);
        let info = file.metadata().ok()?;
        if !info.is_file() {
            return None;
        }
        let mut reader = BufReader::new(file);
        let mut header = Vec::new();
        reader
            .by_ref()
            .take(HEADER_LIMIT)
            .read_until(b'\n', &mut header)
            .ok()?;
        let header: Value = serde_json::from_slice(header.strip_suffix(b"\n")?).ok()?;
        if header["type"] != "session_meta" || header["payload"]["id"].as_str() != Some(session) {
            return None;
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

        let tail = bytes.strip_suffix(b"\n")?;
        // The extra byte lets a window that starts at a record boundary retain that record.
        let tail = if offset == 0 {
            tail
        } else {
            let boundary = tail.iter().position(|byte| *byte == b'\n')?;
            &tail[boundary + 1..]
        };
        latest_turn_matches(tail, turn, message)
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
                    if active && item["role"] == "assistant" =>
                {
                    if item["phase"].is_null() || item["phase"] == "final_answer" {
                        matches = assistant_message_matches(item, turn, message)?;
                    }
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
#[implements("FR-057-AC-19")]
pub(super) fn records_message(event: &Event, message: &str) -> bool {
    use std::path::Path;

    let Some(path) = event
        .transcript_path
        .as_ref()
        .and_then(serde_json::Value::as_str)
    else {
        return false;
    };
    let Some(turn) = event.turn_id.as_ref().and_then(serde_json::Value::as_str) else {
        return false;
    };
    local::matches(Path::new(path), &event.session_id, turn, message) == Some(true)
}

#[cfg(not(unix))]
pub(super) fn records_message(_: &Event, _: &str) -> bool {
    false
}
