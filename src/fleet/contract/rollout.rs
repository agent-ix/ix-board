// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Codex rollout JSONL (`~/.codex/sessions/**/rollout-*.jsonl`).
//!
//! Declared record and event types drive the turn facts; other types are counted, not fatal.
//! Turn pairing is checked only where the window can show the open.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Rule, Violation, unix_seconds};

/// Declared top-level record types.
pub const RECORD_TYPES: [&str; 6] = [
    "session_meta",
    "event_msg",
    "response_item",
    "turn_context",
    "token_usage_record",
    "compacted",
];

/// Declared `event_msg` types.
pub const EVENT_TYPES: [&str; 10] = [
    "task_started",
    "turn_started",
    "task_complete",
    "turn_complete",
    "turn_aborted",
    "task_cancelled",
    "token_count",
    "item_completed",
    "collab_waiting_begin",
    "collab_waiting_end",
];

/// Where a window of records sits in its file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Window {
    /// The window starts at the file head: a first `session_meta` and every turn open are in it.
    Head,
    /// The window is the file's tail: earlier records, including turn opens, may lie before it.
    Tail,
}

/// An open turn.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenTurn {
    /// Turn identity.
    pub turn_id: String,
    /// Start time, when the window holds the start record.
    pub started_at: Option<u64>,
}

/// A tool call with no output yet.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenCall {
    /// Tool name.
    pub name: String,
    /// Call time.
    pub at: Option<u64>,
}

/// Facts from one rollout window.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RolloutFacts {
    /// Records read.
    pub records: usize,
    /// Thread identity from `session_meta`.
    pub session_id: Option<String>,
    /// Producer version from `session_meta.cli_version`.
    pub cli_version: Option<String>,
    /// The newest turn referenced in the window with no close after it.
    pub open_turn: Option<OpenTurn>,
    /// Time of the newest turn close in the window.
    pub last_turn_closed_at: Option<u64>,
    /// Time of the newest record of any kind.
    pub last_record_at: Option<u64>,
    /// Calls without output, by call id.
    pub open_calls: BTreeMap<String, OpenCall>,
    /// Undeclared record types, counted.
    pub other_record_types: BTreeMap<String, usize>,
    /// Undeclared `event_msg` types, counted.
    pub other_event_types: BTreeMap<String, usize>,
}

/// Checks one rollout window and returns its facts.
///
/// # Errors
/// `rollout_record_decode`, `rollout_session_meta_missing` (head windows) or
/// `rollout_turn_close_without_open`.
#[implements("FR-053-AC-6")]
pub fn check(text: &str, window: Window) -> Result<RolloutFacts, Violation> {
    let mut accumulator = Accumulator::new(window);
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let record: Value = serde_json::from_str(line).map_err(|e| {
            Violation::new(Rule::RolloutRecordDecode, &format!("line {index}: {e}"))
        })?;
        accumulator.observe(index, &record)?;
    }
    Ok(accumulator.finish())
}

/// Checks already decoded records in one rollout window.
pub(crate) struct Accumulator {
    window: Window,
    facts: RolloutFacts,
    opened: BTreeSet<String>,
    closed: BTreeSet<String>,
    current: Option<OpenTurn>,
}

impl Accumulator {
    pub(crate) fn new(window: Window) -> Self {
        Self {
            window,
            facts: RolloutFacts::default(),
            opened: BTreeSet::new(),
            closed: BTreeSet::new(),
            current: None,
        }
    }

    /// Observe a nonblank record in file order. The caller stops on the first violation.
    #[implements("FR-053-AC-6")]
    pub(crate) fn observe(&mut self, index: usize, record: &Value) -> Result<(), Violation> {
        let Self {
            window,
            facts,
            opened,
            closed,
            current,
        } = self;
        let kind = record.get("type").and_then(Value::as_str).ok_or_else(|| {
            Violation::new(Rule::RolloutRecordDecode, &format!("line {index}: no type"))
        })?;
        facts.records += 1;
        if *window == Window::Head && facts.records == 1 && kind != "session_meta" {
            return Err(Violation::new(
                Rule::RolloutSessionMetaMissing,
                &format!("first record type {kind}"),
            ));
        }
        let at = record
            .get("timestamp")
            .and_then(Value::as_str)
            .and_then(unix_seconds);
        facts.last_record_at = facts.last_record_at.max(at);
        let payload = &record["payload"];
        let payload_type = payload["type"].as_str();
        let turn_id = payload["turn_id"].as_str().map(str::to_owned);
        if !RECORD_TYPES.contains(&kind) {
            *facts.other_record_types.entry(kind.to_owned()).or_insert(0) += 1;
            return Ok(());
        }
        match (kind, payload_type) {
            ("session_meta", _) if facts.session_id.is_none() => {
                facts.session_id = payload["id"].as_str().map(str::to_owned);
                facts.cli_version = payload["cli_version"].as_str().map(str::to_owned);
            }
            ("event_msg", Some("task_started" | "turn_started")) => {
                if let Some(id) = &turn_id {
                    opened.insert(id.clone());
                    closed.remove(id);
                }
                *current = Some(OpenTurn {
                    turn_id: turn_id.unwrap_or_default(),
                    started_at: at,
                });
            }
            (
                "event_msg",
                Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled"),
            ) => {
                let known = match &turn_id {
                    Some(id) => {
                        opened.contains(id) || current.as_ref().is_some_and(|t| &t.turn_id == id)
                    }
                    None => current.is_some(),
                };
                let before_first_open = *window == Window::Tail && opened.is_empty();
                if !known && !before_first_open {
                    return Err(Violation::new(
                        Rule::RolloutTurnCloseWithoutOpen,
                        &format!(
                            "line {index}: close of turn {}",
                            turn_id.unwrap_or_default()
                        ),
                    ));
                }
                if let Some(id) = &turn_id {
                    closed.insert(id.clone());
                }
                if current
                    .as_ref()
                    .is_some_and(|t| turn_id.as_ref().is_none_or(|id| &t.turn_id == id))
                {
                    *current = None;
                }
                facts.open_calls.clear();
                facts.last_turn_closed_at = facts.last_turn_closed_at.max(at);
            }
            ("event_msg", Some(other)) if !EVENT_TYPES.contains(&other) => {
                *facts.other_event_types.entry(other.to_owned()).or_insert(0) += 1;
            }
            ("response_item", Some("function_call" | "custom_tool_call")) => {
                if let Some(id) = payload["call_id"].as_str() {
                    facts.open_calls.insert(
                        id.to_owned(),
                        OpenCall {
                            name: payload["name"].as_str().unwrap_or_default().to_owned(),
                            at,
                        },
                    );
                }
            }
            ("response_item", Some("function_call_output" | "custom_tool_call_output")) => {
                if let Some(id) = payload["call_id"].as_str() {
                    facts.open_calls.remove(id);
                }
            }
            _ => {}
        }
        // In a tail window a turn is visible through any record that names it.
        if current.is_none()
            && let Some(id) = turn_id_of(record)
            && !closed.contains(id)
        {
            *current = Some(OpenTurn {
                turn_id: id.to_owned(),
                started_at: None,
            });
        }
        Ok(())
    }

    fn finish(mut self) -> RolloutFacts {
        self.facts.open_turn = self
            .current
            .filter(|turn| !self.closed.contains(&turn.turn_id));
        self.facts
    }
}

/// The turn a record belongs to, from the payload or its chat metadata.
fn turn_id_of(record: &Value) -> Option<&str> {
    let payload = &record["payload"];
    payload["turn_id"]
        .as_str()
        .or_else(|| payload["internal_chat_message_metadata_passthrough"]["turn_id"].as_str())
}
