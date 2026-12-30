// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Decoders for the `herdr` JSON the detector reads (FR-018).
//!
//! herdr is a separate tool whose output grows fields over time, so these
//! structs name only the fields the detector uses and ignore the rest.

use super::AgentsError;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

/// herdr's lifecycle classification of an agent pane.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HerdrState {
    /// The agent is mid-turn.
    Working,
    /// Ready for input, seen.
    Idle,
    /// Ready for input, finished since last viewed.
    Done,
    /// An approval or question dialog is showing.
    Blocked,
    /// herdr cannot classify the agent.
    Unknown,
}

impl HerdrState {
    fn from_wire(raw: &str) -> Self {
        match raw {
            "working" => Self::Working,
            "idle" => Self::Idle,
            "done" => Self::Done,
            "blocked" => Self::Blocked,
            _ => Self::Unknown,
        }
    }
}

/// One agent pane from `herdr agent list`.
#[derive(Clone, Debug, Deserialize)]
pub struct HerdrAgent {
    /// Harness kind reported by herdr, for example `claude` or `codex`.
    #[serde(default, deserialize_with = "nullable_harness")]
    pub agent: String,
    #[serde(default)]
    agent_session: Option<AgentSession>,
    /// Raw status string exactly as herdr reported it.
    pub agent_status: String,
    /// Working directory of the pane.
    #[serde(default)]
    pub cwd: String,
    /// Pane identifier, unique within one herdr server.
    pub pane_id: String,
    /// Stable tab identity used to resolve the current Herdr tab label.
    #[serde(default)]
    pub tab_id: String,
    /// Owning workspace identifier.
    #[serde(default)]
    pub workspace_id: String,
    /// Terminal title with status glyphs removed.
    #[serde(default)]
    pub terminal_title_stripped: String,
}

/// One tab from `herdr tab list`.
#[derive(Clone, Debug, Deserialize)]
pub struct HerdrTab {
    /// Current Herdr tab label.
    pub label: String,
    /// Tab identity corresponding to [`HerdrAgent::tab_id`].
    pub tab_id: String,
    /// Owning workspace identity corresponding to [`HerdrAgent::workspace_id`].
    pub workspace_id: String,
}

#[derive(Clone, Debug, Deserialize)]
struct AgentSession {
    value: String,
    #[serde(default)]
    kind: Option<String>,
}

#[implements("FR-034-AC-17", "FR-053-AC-5")]
fn nullable_harness<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

impl HerdrAgent {
    /// Session id herdr recorded for the agent, when it recorded one.
    pub fn session_id(&self) -> Option<&str> {
        self.agent_session
            .as_ref()
            .map(|session| session.value.as_str())
    }

    pub(crate) fn has_non_native_session_report(&self) -> bool {
        self.agent_session
            .as_ref()
            .and_then(|session| session.kind.as_deref())
            .is_some_and(|kind| kind != "id")
    }

    /// Classified lifecycle state.
    pub fn state(&self) -> HerdrState {
        HerdrState::from_wire(&self.agent_status)
    }
}

/// One workspace from `herdr workspace list`.
#[derive(Clone, Debug, Deserialize)]
pub struct HerdrWorkspace {
    /// Workspace identifier.
    pub workspace_id: String,
    /// Human label; this is the team name.
    pub label: String,
}

/// One saved machine from `herdr machine list --json`.
#[derive(Clone, Debug, Deserialize)]
pub struct HerdrMachine {
    /// Label accepted by `herdr --machine`.
    pub label: String,
    /// SSH target for the machine.
    pub target: String,
    /// Whether the profile is enabled.
    pub enabled: bool,
}

#[derive(Deserialize)]
struct Envelope<T> {
    result: T,
}

#[derive(Deserialize)]
struct AgentList {
    agents: Vec<HerdrAgent>,
}

#[derive(Deserialize)]
struct PaneList {
    panes: Vec<HerdrAgent>,
}

/// Decodes the complete pane inventory, including panes without an agent.
#[implements("FR-034-AC-17")]
pub(crate) fn parse_panes(text: &str) -> Result<Vec<HerdrAgent>, AgentsError> {
    Ok(decode::<Envelope<PaneList>>("herdr pane list", text)?
        .result
        .panes)
}

#[derive(Deserialize)]
struct WorkspaceList {
    workspaces: Vec<HerdrWorkspace>,
}

#[derive(Deserialize)]
struct TabList {
    tabs: Vec<HerdrTab>,
}

fn decode<'a, T: Deserialize<'a>>(what: &'static str, text: &'a str) -> Result<T, AgentsError> {
    serde_json::from_str(text).map_err(|source| AgentsError::Decode { what, source })
}

/// Decodes `herdr agent list` output.
#[implements("FR-034-AC-17")]
pub fn parse_agents(text: &str) -> Result<Vec<HerdrAgent>, AgentsError> {
    let agents = decode::<Envelope<AgentList>>("herdr agent list", text)?
        .result
        .agents;
    if agents.iter().any(|agent| agent.agent.is_empty()) {
        return Err(AgentsError::ProbeFormat(
            "herdr agent list entry missing harness kind".into(),
        ));
    }
    Ok(agents)
}

/// Decodes `herdr workspace list` output.
pub fn parse_workspaces(text: &str) -> Result<Vec<HerdrWorkspace>, AgentsError> {
    Ok(
        decode::<Envelope<WorkspaceList>>("herdr workspace list", text)?
            .result
            .workspaces,
    )
}

/// Decodes `herdr tab list` output.
#[implements("FR-018-AC-30")]
pub fn parse_tabs(text: &str) -> Result<Vec<HerdrTab>, AgentsError> {
    Ok(decode::<Envelope<TabList>>("herdr tab list", text)?
        .result
        .tabs)
}

/// Decodes `herdr machine list --json` output.
pub fn parse_machines(text: &str) -> Result<Vec<HerdrMachine>, AgentsError> {
    decode("herdr machine list", text)
}
