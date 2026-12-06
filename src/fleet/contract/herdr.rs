// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Herdr topology lists (`herdr agent|tab|workspace list`, `herdr machine list --json`).
//!
//! Unknown fields are accepted. Required fields must be present, and `agent_status` is a closed
//! set. The typed decoders are the shared ones in [`crate::agents`]; this adapter adds the
//! required-field and closed-status checks on the raw document.

use ix_trace_rs::implements;
use serde_json::Value;

use super::{Rule, Violation};
use crate::agents::{HerdrAgent, HerdrMachine, HerdrTab, HerdrWorkspace};

/// Agent fields Herdr 0.9.1 always writes.
pub const AGENT_REQUIRED: [&str; 6] = [
    "pane_id",
    "agent",
    "agent_status",
    "tab_id",
    "workspace_id",
    "cwd",
];

/// The declared `agent_status` values.
pub const AGENT_STATUSES: [&str; 5] = ["working", "idle", "done", "blocked", "unknown"];

fn decode_error(what: &str, error: impl std::fmt::Display) -> Violation {
    Violation::new(Rule::HerdrListDecode, &format!("{what}: {error}"))
}

/// Decodes and checks `herdr agent list`.
///
/// # Errors
/// `herdr_list_decode` for undecodable JSON or a missing required field;
/// `herdr_agent_status_unknown` for a status outside [`AGENT_STATUSES`].
#[implements("FR-053-AC-5")]
pub fn agents(text: &str) -> Result<Vec<HerdrAgent>, Violation> {
    let raw: Value = serde_json::from_str(text).map_err(|e| decode_error("herdr agent list", e))?;
    let rows = raw
        .pointer("/result/agents")
        .and_then(Value::as_array)
        .ok_or_else(|| decode_error("herdr agent list", "missing result.agents"))?;
    validate_agents(rows, "agents", false)?;
    crate::agents::parse_agents(text).map_err(|e| decode_error("herdr agent list", e))
}

/// Decodes `herdr pane list`, the complete pane inventory used to close registrations.
#[implements("FR-053-AC-1", "FR-053-AC-5")]
pub fn panes(text: &str) -> Result<Vec<HerdrAgent>, Violation> {
    let raw: Value = serde_json::from_str(text).map_err(|e| decode_error("herdr pane list", e))?;
    let rows = raw
        .pointer("/result/panes")
        .and_then(Value::as_array)
        .ok_or_else(|| decode_error("herdr pane list", "missing result.panes"))?;
    validate_agents(rows, "panes", true)?;
    crate::agents::parse_panes(text).map_err(|e| decode_error("herdr pane list", e))
}

#[implements("FR-053-AC-5")]
fn validate_agents(
    rows: &[Value],
    collection: &str,
    allow_absent_harness: bool,
) -> Result<(), Violation> {
    for (index, row) in rows.iter().enumerate() {
        for field in AGENT_REQUIRED {
            if allow_absent_harness && field == "agent" && row.get(field).is_none_or(Value::is_null)
            {
                continue;
            }
            if !row.get(field).is_some_and(Value::is_string) {
                return Err(decode_error(
                    "herdr agent list",
                    format_args!("{collection}[{index}] missing required field {field}"),
                ));
            }
        }
        let status = row["agent_status"].as_str().unwrap_or_default();
        if !AGENT_STATUSES.contains(&status) {
            return Err(Violation::new(
                Rule::HerdrAgentStatusUnknown,
                &format!(
                    "{collection}[{index}] pane={} agent_status={status}",
                    row["pane_id"].as_str().unwrap_or_default()
                ),
            ));
        }
    }
    Ok(())
}

/// Decodes `herdr tab list`.
///
/// # Errors
/// `herdr_list_decode` for undecodable JSON or a missing required field.
#[implements("FR-053-AC-5")]
pub fn tabs(text: &str) -> Result<Vec<HerdrTab>, Violation> {
    crate::agents::parse_tabs(text).map_err(|e| decode_error("herdr tab list", e))
}

/// Decodes `herdr workspace list`.
///
/// # Errors
/// `herdr_list_decode` for undecodable JSON or a missing required field.
#[implements("FR-053-AC-5")]
pub fn workspaces(text: &str) -> Result<Vec<HerdrWorkspace>, Violation> {
    crate::agents::parse_workspaces(text).map_err(|e| decode_error("herdr workspace list", e))
}

/// Decodes `herdr machine list --json`.
///
/// # Errors
/// `herdr_list_decode` for undecodable JSON or a missing required field.
#[implements("FR-053-AC-5")]
pub fn machines(text: &str) -> Result<Vec<HerdrMachine>, Violation> {
    crate::agents::parse_machines(text).map_err(|e| decode_error("herdr machine list", e))
}
