// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Shared version-one spool contract, used by both writer and reader.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Event {
    pub schema_version: u8,
    pub lane: String,
    pub host: String,
    pub session: String,
    pub ts: f64,
    pub kind: Kind,
    pub tool: Option<String>,
    pub turn: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(super) enum Kind {
    UserPromptSubmit,
    PreToolUse,
    PostToolUse,
    SubagentStop,
    Stop,
    Notification,
    TokenCount,
    Unparsed,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::UserPromptSubmit => "user_prompt_submit",
            Self::PreToolUse => "pre_tool_use",
            Self::PostToolUse => "post_tool_use",
            Self::SubagentStop => "subagent_stop",
            Self::Stop => "stop",
            Self::Notification => "notification",
            Self::TokenCount => "token_count",
            Self::Unparsed => "unparsed",
        }
    }
}

/// Upstream hook payloads are extensible and may contain prompts or tool inputs.
/// Project only the activity fields, without persisting any payload content.
#[implements("FR-052-AC-1")]
pub(super) fn normalize(input: &[u8], lane: &str, host: &str, now: f64) -> Event {
    let value: Value = serde_json::from_slice(input).unwrap_or(Value::Null);
    let mut kind = match value
        .get("hook_event_name")
        .and_then(Value::as_str)
        .or_else(|| value.get("type").and_then(Value::as_str))
    {
        Some("UserPromptSubmit" | "user-prompt-submit" | "turn-started") => Kind::UserPromptSubmit,
        Some("PreToolUse") => Kind::PreToolUse,
        Some("PostToolUse") => Kind::PostToolUse,
        Some("SubagentStop") => Kind::SubagentStop,
        Some("Stop" | "agent-turn-complete") => Kind::Stop,
        Some("Notification") => Kind::Notification,
        _ => Kind::Unparsed,
    };
    let invalid_fields = ["session_id", "thread-id", "tool_name", "turn_id", "turn-id"]
        .iter()
        .any(|key| {
            value
                .get(key)
                .is_some_and(|v| !v.is_null() && v.as_str().is_none_or(|s| s.len() > 1024))
        });
    if invalid_fields {
        kind = Kind::Unparsed;
    }
    Event {
        schema_version: 1,
        lane: lane.to_owned(),
        host: host.to_owned(),
        session: text(&value, "session_id")
            .or_else(|| text(&value, "thread-id"))
            .unwrap_or_default()
            .chars()
            .take(1024)
            .collect(),
        ts: now,
        kind,
        tool: text(&value, "tool_name")
            .filter(|s| s.len() <= 1024)
            .map(str::to_owned),
        turn: text(&value, "turn_id")
            .or_else(|| text(&value, "turn-id"))
            .filter(|s| s.len() <= 1024)
            .map(str::to_owned),
    }
}

pub(super) fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}
