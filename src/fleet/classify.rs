// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Relay hook evidence and the class vocabulary used by `fleet::state`.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// One relay activity event kind.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HookKind {
    /// A session started.
    SessionStart,
    /// The user submitted a prompt.
    Prompt,
    /// A tool call is about to run.
    PreTool,
    /// A tool call finished.
    PostTool,
    /// The harness waits on a permission prompt.
    Blocked,
    /// The harness reported an idle prompt.
    Idle,
    /// The turn ended.
    Stop,
    /// The turn ended with a final message that asks the user something.
    Question,
    /// The session ended.
    SessionEnd,
}

impl HookKind {
    /// The kind named by a relay event, if known.
    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "session_start" => Self::SessionStart,
            "prompt" => Self::Prompt,
            "pre_tool" => Self::PreTool,
            "post_tool" => Self::PostTool,
            "blocked" => Self::Blocked,
            "idle" => Self::Idle,
            "stop" => Self::Stop,
            "session_end" => Self::SessionEnd,
            _ => return None,
        })
    }
}

/// One hook event with relay server time.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct HookEvent {
    /// Relay server time, Unix milliseconds.
    pub server_ms: i64,
    /// Event kind.
    pub kind: HookKind,
}

/// Thresholds resolved for one lane from relay configuration and ix-board policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Thresholds {
    /// Relay working window.
    pub working_window: Option<Duration>,
    /// Relay `max_tool_runtime`.
    pub max_tool_runtime: Option<Duration>,
    /// Relay `no_events_after`.
    pub no_events_after: Option<Duration>,
    /// ix-board `loop_stops`.
    pub loop_stops: u32,
    /// ix-board `dead_after`.
    pub dead_after: Duration,
    /// ix-board turn-silence threshold.
    pub stuck_after: Duration,
    /// Largest tolerated future skew for a host transcript timestamp.
    pub max_clock_skew: Duration,
    /// Window for corroboration that contradicts IDLE or STUCK.
    pub contradiction_window: Option<Duration>,
}

/// Relay evidence retained until the session and host facts are joined.
#[derive(Clone, Debug)]
pub struct LaneInput {
    /// `server:workspace:tab`.
    pub addr: String,
    /// The relay registry lease is stale; it never means the host is unreachable.
    pub stale: bool,
    /// Hook events sorted by relay time.
    pub events: Vec<HookEvent>,
    /// Failure reading relay activity for this report; absent means the stream read succeeded.
    pub activity_unavailable: Option<String>,
    /// Failure reading relay registration facts for this report.
    pub registration_unavailable: Option<String>,
    /// Age of the relay registration, when present.
    pub registered_age: Option<Duration>,
    /// Whether Herdr has a pane for the lane, when known.
    pub has_pane: Option<bool>,
}

/// One evidence item behind the final state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    /// What was observed.
    pub item: String,
    /// Relay server time in milliseconds, when timed.
    pub ts_ms: Option<i64>,
    /// Which source supplied it.
    pub source: String,
}

/// The final lane class.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ClassKind {
    /// Current turn activity.
    #[serde(rename = "WORKING")]
    Working,
    /// The session ended or pane disappeared.
    #[serde(rename = "DEAD")]
    Dead,
    /// Human input is required.
    #[serde(rename = "BLOCKED")]
    Blocked,
    /// Waiting on owned work or a named dependency.
    #[serde(rename = "WAITING")]
    Waiting,
    /// Repeated identical stops.
    #[serde(rename = "LOOP")]
    Loop,
    /// Turn silence exceeded the configured threshold.
    #[serde(rename = "STUCK")]
    Stuck,
    /// Closed turn with known empty work sources.
    #[serde(rename = "IDLE")]
    Idle,
    /// Sources cannot establish a class.
    #[serde(rename = "UNKNOWN")]
    Unknown,
    /// Host probe failed without fresh positive evidence.
    #[serde(rename = "UNREACHABLE")]
    Unreachable,
    /// An operator pause of the lane is in force at relay time.
    #[serde(rename = "PAUSED")]
    Paused,
}

/// Age of a relay event at `now_ms`, never negative.
pub(crate) fn age(now_ms: i64, ts_ms: i64) -> Duration {
    Duration::from_millis(u64::try_from(now_ms.saturating_sub(ts_ms)).unwrap_or(0))
}
