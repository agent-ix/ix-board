// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Claude Code transcript JSONL (`~/.claude/projects/**/<session>.jsonl`).
//!
//! `user`, `assistant` and `system` records drive the turn facts; other record types are
//! counted. A non-interrupt, non-tool-result-only user record opens a turn; an assistant record
//! opens one when none is open. A `system` `turn_duration` record or an interruption closes it.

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

/// Whether this Claude record can open a turn when no turn is currently open.
#[implements("FR-053-AC-6")]
pub(crate) fn opens_turn(record: &Value) -> bool {
    match record["type"].as_str() {
        Some("user") => !is_interrupt(record) && !is_tool_result_only(record),
        Some("assistant") => true,
        _ => false,
    }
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
                facts.open_calls.clear();
                facts.last_turn_closed_at = facts.last_turn_closed_at.max(at);
            }
            "user" => {
                if opens_turn(&record) && facts.open_turn.is_none() {
                    seen_open = true;
                    facts.open_turn = Some(at);
                }
                for block in blocks.into_iter().flatten() {
                    if let Some(id) = block["tool_use_id"].as_str() {
                        facts.open_calls.remove(id);
                    }
                }
            }
            "assistant" => {
                if opens_turn(&record) && facts.open_turn.is_none() {
                    seen_open = true;
                    facts.open_turn = Some(at);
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
                if facts.open_turn.is_none() && (window == Window::Head || seen_open || seen_close)
                {
                    return Err(Violation::new(
                        Rule::TranscriptTurnCloseWithoutOpen,
                        &format!("line {index}: turn_duration with no turn-opening record"),
                    ));
                }
                facts.open_turn = None;
                facts.open_calls.clear();
                facts.last_turn_closed_at = facts.last_turn_closed_at.max(at);
                seen_close = true;
            }
            _ => {}
        }
    }
    Ok(facts)
}
