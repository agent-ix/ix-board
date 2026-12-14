// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Per-ticket token usage read from local Claude Code and Codex session files (FR-065).
//!
//! [`Collector`] reads the session files incrementally, attributes every model call to a
//! program, ticket, role, model and harness, and renders Prometheus counters. The retro `cost`
//! family ([`crate::retro::cost`]) reads those counters back from Prometheus.

mod claude;
mod codex;
mod collector;
mod local;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

pub use collector::{Collector, SessionCostConfig, SessionCostError};
pub use local::{LocalRoots, LocalUsage, read_local};

/// Counter of tokens by kind.
pub const TOKENS_METRIC: &str = "ix_session_tokens_total";
/// Counter of model calls.
pub const CALLS_METRIC: &str = "ix_session_calls_total";
/// Counter of dispatches whose first call was observed.
pub const DISPATCHES_METRIC: &str = "ix_session_dispatches_total";
/// Counter of the context tokens of each dispatch's first call.
pub const FIRST_CALL_METRIC: &str = "ix_session_first_call_input_tokens_total";
/// Gauge, 1 while a harness source was read completely in the last pass.
pub const SOURCE_UP_METRIC: &str = "ix_session_cost_source_up";
/// Gauge, the Unix second from which the collector has counted usage.
pub const COUNTING_SINCE_METRIC: &str = "ix_session_cost_counting_since_seconds";

/// Program label of usage whose session names no configured tracker key.
pub const UNATTRIBUTED_PROGRAM: &str = "unattributed";

/// Agent harness that wrote a session file.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Harness {
    /// Claude Code.
    Claude,
    /// Codex.
    Codex,
}

impl Harness {
    /// Every harness, in label order.
    pub const ALL: [Self; 2] = [Self::Claude, Self::Codex];

    /// The label value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }
}

/// Role of the agent that made a call.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Coder dispatch.
    Coder,
    /// Reviewer dispatch.
    Reviewer,
    /// Fix round on an open pull request.
    FixRound,
    /// Disposition pass over review findings.
    Disposition,
    /// Code lead.
    Lead,
    /// Program coordinator, minder or orchestrator.
    Coordinator,
    /// No rule matched.
    Unknown,
}

impl Role {
    /// The label value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Coder => "coder",
            Self::Reviewer => "reviewer",
            Self::FixRound => "fix_round",
            Self::Disposition => "disposition",
            Self::Lead => "lead",
            Self::Coordinator => "coordinator",
            Self::Unknown => "unknown",
        }
    }

    /// Parses a label value.
    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Coder,
            Self::Reviewer,
            Self::FixRound,
            Self::Disposition,
            Self::Lead,
            Self::Coordinator,
            Self::Unknown,
        ]
        .into_iter()
        .find(|role| role.as_str() == text)
    }
}

/// Kind of token a counter holds.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TokenKind {
    /// Input not read from or written to the prompt cache.
    Input,
    /// Input written to the prompt cache.
    CacheWrite,
    /// Input read from the prompt cache.
    CacheRead,
    /// Output, including reasoning.
    Output,
}

impl TokenKind {
    /// Every kind, in label order.
    pub const ALL: [Self; 4] = [Self::Input, Self::CacheWrite, Self::CacheRead, Self::Output];

    /// The label value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::CacheWrite => "cache_write",
            Self::CacheRead => "cache_read",
            Self::Output => "output",
        }
    }

    /// Parses a label value.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == text)
    }
}

/// Token counts of one call or a sum of calls.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    /// Fresh input tokens.
    pub input: u64,
    /// Cache-write input tokens.
    pub cache_write: u64,
    /// Cache-read input tokens.
    pub cache_read: u64,
    /// Output tokens.
    pub output: u64,
}

impl Usage {
    /// The tokens of one kind.
    pub fn get(&self, kind: TokenKind) -> u64 {
        match kind {
            TokenKind::Input => self.input,
            TokenKind::CacheWrite => self.cache_write,
            TokenKind::CacheRead => self.cache_read,
            TokenKind::Output => self.output,
        }
    }

    /// Context of a call: every input token, fresh or cached.
    pub fn context(&self) -> u64 {
        self.input
            .saturating_add(self.cache_write)
            .saturating_add(self.cache_read)
    }

    /// True when every kind is zero.
    pub fn is_zero(&self) -> bool {
        TokenKind::ALL.iter().all(|kind| self.get(*kind) == 0)
    }

    fn add(&mut self, other: &Self) {
        self.input = self.input.saturating_add(other.input);
        self.cache_write = self.cache_write.saturating_add(other.cache_write);
        self.cache_read = self.cache_read.saturating_add(other.cache_read);
        self.output = self.output.saturating_add(other.output);
    }
}

/// The label set of one exported series, without the token kind.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SeriesKey {
    /// Program name.
    pub program: String,
    /// Tracker id, empty for usage that names no ticket.
    pub ticket: String,
    /// Role of the agent.
    pub role: Role,
    /// Model id.
    pub model: String,
    /// Harness.
    pub harness: Harness,
}

/// Who a session file's calls belong to, fixed at its first own call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Attribution {
    pub(crate) program: String,
    pub(crate) ticket: Option<String>,
    pub(crate) role: Role,
}

/// One counted model call.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Call {
    pub(crate) key: SeriesKey,
    pub(crate) usage: Usage,
    pub(crate) first_of_dispatch: bool,
    /// Unix seconds of the line, when it carries a readable `timestamp`.
    pub(crate) at: Option<f64>,
}

/// Counts accumulated for one label set.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    /// Tokens by kind.
    pub usage: Usage,
    /// Model calls.
    pub calls: u64,
    /// Dispatches whose first call was counted.
    pub dispatches: u64,
    /// Context tokens of the counted first calls.
    pub first_call_input: u64,
}

impl Counts {
    fn add(&mut self, call: &Call) {
        self.usage.add(&call.usage);
        self.calls = self.calls.saturating_add(1);
        if call.first_of_dispatch {
            self.dispatches = self.dispatches.saturating_add(1);
            self.first_call_input = self.first_call_input.saturating_add(call.usage.context());
        }
    }
}

/// Unix seconds of a transcript line's `timestamp`.
fn line_time(timestamp: Option<&str>) -> Option<f64> {
    crate::drift::timestamp_epoch(timestamp?).ok()
}

/// The session directory of a harness under `$HOME`.
fn default_root(harness: Harness) -> Option<std::path::PathBuf> {
    let home = std::path::PathBuf::from(std::env::var_os("HOME")?);
    Some(match harness {
        Harness::Claude => home.join(".claude").join("projects"),
        Harness::Codex => home.join(".codex").join("sessions"),
    })
}

/// Tracker keys of the configured programs: `(key, program)`.
#[derive(Clone, Debug, Default)]
pub struct TrackerKeys {
    keys: Vec<(String, String)>,
}

impl TrackerKeys {
    /// Keys from `(tracker key, program name)` pairs, such as each program's Linear team key.
    /// When programs share a key, the first pair names the program.
    pub fn new(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut seen = std::collections::HashSet::new();
        let keys: Vec<(String, String)> = pairs
            .into_iter()
            .filter(|(key, _)| !key.is_empty() && seen.insert(key.clone()))
            .collect();
        Self { keys }
    }

    /// The earliest tracker id in `text` with its program, such as `("SWM-899", "SWM")`.
    #[implements("FR-065-AC-3")]
    pub fn first_ticket(&self, text: &str) -> Option<(String, String)> {
        let bytes = text.as_bytes();
        let mut best: Option<(usize, String, String)> = None;
        for (key, program) in &self.keys {
            let mut from = 0;
            while let Some(found) = text[from..].find(key.as_str()) {
                let start = from + found;
                from = start + key.len();
                let before_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
                if !before_ok || bytes.get(from) != Some(&b'-') {
                    continue;
                }
                let digits = bytes[from + 1..]
                    .iter()
                    .take_while(|b| b.is_ascii_digit())
                    .count();
                let end = from + 1 + digits;
                let after_ok = bytes.get(end).is_none_or(|b| !b.is_ascii_alphanumeric());
                if (1..=7).contains(&digits) && after_ok {
                    if best.as_ref().is_none_or(|(at, _, _)| start < *at) {
                        best = Some((start, text[start..end].to_owned(), program.clone()));
                    }
                    break;
                }
            }
        }
        best.map(|(_, ticket, program)| (ticket, program))
    }
}

/// The role a dispatch text names; the first matching rule wins. A skill counts when it is
/// invoked as `/<skill>` or named with its plugin as `<plugin>:<skill>`.
#[implements("FR-065-AC-4")]
pub fn role_from_text(text: &str) -> Role {
    let lower = text.to_lowercase();
    let skill = |names: &[&str]| {
        names
            .iter()
            .any(|name| lower.contains(&format!("/{name}")) || lower.contains(&format!(":{name}")))
    };
    if lower.contains("fix round") || lower.contains("fix-round") {
        Role::FixRound
    } else if lower.contains("disposition") {
        Role::Disposition
    } else if skill(&["reviewer"]) {
        Role::Reviewer
    } else if skill(&["coder"]) {
        Role::Coder
    } else if skill(&["code-lead"]) {
        Role::Lead
    } else if skill(&[
        "program-manager",
        "team-minder",
        "fleet-orchestrator",
        "qsl-minder",
    ]) {
        Role::Coordinator
    } else {
        Role::Unknown
    }
}

/// Largest dispatch text kept while waiting for a file's first own call.
const DISPATCH_TEXT_LIMIT: usize = 64 * 1024;

/// Appends user-authored text to a bounded dispatch buffer.
fn push_dispatch_text(buffer: &mut String, text: &str) {
    let room = DISPATCH_TEXT_LIMIT.saturating_sub(buffer.len());
    if room == 0 {
        return;
    }
    let mut cut = text.len().min(room);
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    buffer.push_str(&text[..cut]);
    buffer.push('\n');
}

/// Attribution of a subagent from its dispatch description and text.
fn subagent_attribution(
    keys: &TrackerKeys,
    description: &str,
    text: &str,
    session_program: Option<&str>,
) -> Attribution {
    let found = keys
        .first_ticket(description)
        .or_else(|| keys.first_ticket(text));
    let role = role_from_text(&format!("{description}\n{text}"));
    match found {
        Some((ticket, program)) => Attribution {
            program,
            ticket: Some(ticket),
            role,
        },
        None => Attribution {
            program: session_program.unwrap_or(UNATTRIBUTED_PROGRAM).to_owned(),
            ticket: None,
            role,
        },
    }
}

/// Attribution of a main session from its first prompt: lead overhead, no ticket.
fn main_attribution(keys: &TrackerKeys, text: &str) -> Attribution {
    Attribution {
        program: keys
            .first_ticket(text)
            .map_or_else(|| UNATTRIBUTED_PROGRAM.to_owned(), |(_, program)| program),
        ticket: None,
        role: role_from_text(text),
    }
}

/// A label-safe model id: at most 64 characters of letters, digits and `._:-`.
fn model_label(model: &str) -> String {
    let cleaned: String = model
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "._:-".contains(*c))
        .take(64)
        .collect();
    if cleaned.is_empty() {
        "unknown".to_owned()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests;
