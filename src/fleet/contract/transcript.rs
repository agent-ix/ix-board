// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Claude Code transcript JSONL (`~/.claude/projects/**/<session>.jsonl`).
//!
//! `user`, `assistant` and `system` records drive the turn facts; other record types are
//! counted. Typed user prompts open immediately. Meta and relay records become pending openers
//! until an assistant record confirms them. Local command records never open turns.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::rollout::{OpenCall, Window};
use super::{Rule, Violation, unix_seconds};

/// Declared record types.
pub const RECORD_TYPES: [&str; 3] = ["user", "assistant", "system"];

/// Facts from one transcript window.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TranscriptFacts {
    /// Records read.
    pub records: usize,
    /// Session identity.
    pub session_id: Option<String>,
    /// Producer version from the newest record's `version`.
    pub version: Option<String>,
    /// Start time of an open turn; `Some(None)` when its start lies before a tail window.
    pub open_turn: Option<Option<u64>>,
    /// Time of the newest turn close.
    pub last_turn_closed_at: Option<u64>,
    /// Time of the newest record of any kind.
    pub last_record_at: Option<u64>,
    /// `tool_use` blocks without a `tool_result`, by id.
    pub open_calls: BTreeMap<String, OpenCall>,
    /// Undeclared record types, counted.
    pub other_record_types: BTreeMap<String, usize>,
}

/// Whether this user record contains only tool results and therefore cannot open a turn.
#[implements("FR-053-AC-6")]
fn is_tool_result_only(record: &Value) -> bool {
    record["message"]["content"]
        .as_array()
        .is_some_and(|blocks| {
            !blocks.is_empty() && blocks.iter().all(|b| b["type"] == "tool_result")
        })
}

fn message_text_mentions(record: &Value, marker: &str) -> bool {
    let content = &record["message"]["content"];
    content.as_str().is_some_and(|text| text.contains(marker))
        || content.as_array().is_some_and(|blocks| {
            blocks.iter().any(|block| {
                block["text"]
                    .as_str()
                    .is_some_and(|text| text.contains(marker))
            })
        })
}

/// Whether this user record contains a local slash-command lifecycle marker.
#[implements("FR-053-AC-6")]
pub(crate) fn is_local_command(record: &Value) -> bool {
    [
        "<command-name>",
        "<command-message>",
        "<local-command-stdout>",
        "<local-command-stderr>",
        "<local-command-caveat>",
    ]
    .iter()
    .any(|marker| message_text_mentions(record, marker))
}

/// Whether this user record is a typed prompt that opens immediately.
#[implements("FR-053-AC-6")]
pub(crate) fn is_typed_prompt(record: &Value) -> bool {
    record["type"] == "user"
        && record["isMeta"] != true
        && record["isCompactSummary"] != true
        && !is_interrupt(record)
        && !is_tool_result_only(record)
        && !is_local_command(record)
        && !is_pending_opener(record)
}

/// Whether this user record can tentatively open a turn pending an assistant response.
#[implements("FR-053-AC-6")]
pub(crate) fn is_pending_opener(record: &Value) -> bool {
    if record["type"] != "user"
        || record["isCompactSummary"] == true
        || is_interrupt(record)
        || is_tool_result_only(record)
        || is_local_command(record)
    {
        return false;
    }
    record["isMeta"] == true
        || [
            "<task-notification",
            "<agent-message",
            "<cross-session-message",
        ]
        .iter()
        .any(|marker| message_text_mentions(record, marker))
}

/// Whether this user record represents an interrupted turn.
#[implements("FR-053-AC-6")]
pub(crate) fn is_interrupt(record: &Value) -> bool {
    let content = &record["message"]["content"];
    let interrupted = |text: &str| text.starts_with("[Request interrupted by user");
    content.as_str().is_some_and(interrupted)
        || content.as_array().is_some_and(|blocks| {
            blocks
                .iter()
                .any(|block| block["text"].as_str().is_some_and(interrupted))
        })
}

/// Checks one transcript window and returns its facts.
///
/// # Errors
/// `transcript_record_decode`, `transcript_identity_missing` or
/// `transcript_turn_close_without_open`.
#[implements("FR-053-AC-6")]
pub fn check(text: &str, window: Window) -> Result<TranscriptFacts, Violation> {
    let mut facts = TranscriptFacts::default();
    let mut seen_open = false;
    let mut seen_close = false;
    let mut pending_open: Option<u64> = None;
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let record: Value = serde_json::from_str(line).map_err(|e| {
            Violation::new(Rule::TranscriptRecordDecode, &format!("line {index}: {e}"))
        })?;
        let kind = record.get("type").and_then(Value::as_str).ok_or_else(|| {
            Violation::new(
                Rule::TranscriptRecordDecode,
                &format!("line {index}: no type"),
            )
        })?;
        facts.records += 1;
        let at = record
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(unix_seconds);
        facts.last_record_at = facts.last_record_at.max(at);
        if !RECORD_TYPES.contains(&kind) {
            *facts.other_record_types.entry(kind.to_owned()).or_insert(0) += 1;
            continue;
        }
        if let Some(version) = record["version"].as_str() {
            facts.version = Some(version.to_owned());
        }
        if matches!(kind, "user" | "assistant") {
            let session = record["sessionId"].as_str();
            if session.is_none() || at.is_none() {
                return Err(Violation::new(
                    Rule::TranscriptIdentityMissing,
                    &format!("line {index}: {kind} record without sessionId or timestamp"),
                ));
            }
            if facts.session_id.is_none() {
                facts.session_id = session.map(str::to_owned);
            }
        }
        let blocks = record["message"]["content"].as_array();
        match kind {
            "user" if is_interrupt(&record) => {
                facts.open_turn = None;
                pending_open = None;
                facts.open_calls.clear();
                facts.last_turn_closed_at = facts.last_turn_closed_at.max(at);
                seen_close = true;
            }
            "user" => {
                if facts.open_turn.is_none() && is_typed_prompt(&record) {
                    seen_open = true;
                    facts.open_turn = Some(at);
                    pending_open = None;
                } else if facts.open_turn.is_none()
                    && pending_open.is_none()
                    && is_pending_opener(&record)
                {
                    pending_open = at;
                }
                for block in blocks.into_iter().flatten() {
                    if let Some(id) = block["tool_use_id"].as_str() {
                        facts.open_calls.remove(id);
                    }
                }
            }
            "assistant" => {
                if facts.open_turn.is_none() {
                    seen_open = true;
                    facts.open_turn = Some(pending_open.take().or(at));
                }
                for block in blocks.into_iter().flatten() {
                    if block["type"] == "tool_use"
                        && let Some(id) = block["id"].as_str()
                    {
                        facts.open_calls.insert(
                            id.to_owned(),
                            OpenCall {
                                name: block["name"].as_str().unwrap_or_default().to_owned(),
                                at,
                            },
                        );
                    }
                }
            }
            "system" if record["subtype"] == "turn_duration" => {
                if facts.open_turn.is_none()
                    && pending_open.is_none()
                    && (window == Window::Head || seen_open || seen_close)
                {
                    return Err(Violation::new(
                        Rule::TranscriptTurnCloseWithoutOpen,
                        &format!("line {index}: turn_duration with no turn-opening record"),
                    ));
                }
                facts.open_turn = None;
                pending_open = None;
                facts.open_calls.clear();
                facts.last_turn_closed_at = facts.last_turn_closed_at.max(at);
                seen_close = true;
            }
            _ => {}
        }
    }
    Ok(facts)
}
