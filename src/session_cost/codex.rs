// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Codex rollout files: one thread per file, with cumulative `token_count` events.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{
    Attribution, Call, Harness, Role, SeriesKey, TrackerKeys, Usage, main_attribution, model_label,
    push_dispatch_text, subagent_attribution,
};

/// The parts of a rollout line the collector reads; other fields are ignored because the
/// rollout format grows between Codex versions.
#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: Option<String>,
    payload: Option<serde_json::Value>,
    timestamp: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
struct Totals {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    cached_input_tokens: u64,
    #[serde(default)]
    cache_write_input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
}

/// Starts of the user messages Codex adds itself: project instructions and the environment.
const INJECTED_CONTEXT: [&str; 3] = [
    "# AGENTS.md instructions",
    "<environment_context>",
    "<user_instructions>",
];

/// What started a thread, from the rollout's first `session_meta`.
#[derive(Clone, Debug, PartialEq)]
enum Origin {
    /// Not yet read.
    Unknown,
    /// A user-started thread.
    Main,
    /// A spawned subagent with its agent path and parent thread.
    Spawned { path: String, parent: String },
    /// An approval guardian, which judges another agent's action.
    Guardian,
    /// Any other subagent.
    Other,
}

/// Per-file reading state.
#[derive(Clone, Debug)]
pub(super) struct CodexFile {
    /// Byte offset of the next unread line.
    pub(super) offset: u64,
    /// Lines that start before this offset set attribution only and are not counted.
    pub(super) count_from: u64,
    thread: Option<String>,
    origin: Origin,
    /// A spawned thread's own items start at its first `agent_message` addressed to its own
    /// agent path; what comes before is the parent's history it inherited.
    own_started: bool,
    model: String,
    last: Totals,
    pending: String,
    attribution: Option<Attribution>,
}

impl CodexFile {
    pub(super) fn new(count_from: u64) -> Self {
        Self {
            offset: 0,
            count_from,
            thread: None,
            origin: Origin::Unknown,
            own_started: false,
            model: String::new(),
            last: Totals::default(),
            pending: String::new(),
            attribution: None,
        }
    }

    /// The thread id and tracker key, once the thread's first call fixed its attribution. A
    /// spawned thread with no ticket keeps the key of the thread that started it.
    pub(super) fn thread_key(&self) -> Option<(String, String)> {
        if matches!(self.origin, Origin::Other | Origin::Guardian) {
            return None;
        }
        Some((self.thread.clone()?, self.attribution.as_ref()?.key.clone()))
    }

    /// Reads the file from its offset. `thread_keys` maps a thread id to its tracker key, so a
    /// spawned subagent naming no ticket keeps its parent's key. A read that fails part-way
    /// leaves the file state and `calls` as they were, so the next read neither loses nor
    /// recounts a delta.
    #[implements("FR-065-AC-2", "FR-065-AC-3")]
    pub(super) fn read(
        &mut self,
        path: &Path,
        keys: &TrackerKeys,
        thread_keys: &mut HashMap<String, String>,
        calls: &mut Vec<Call>,
    ) -> std::io::Result<()> {
        let before = self.clone();
        let emitted = calls.len();
        let result = super::collector::for_each_line(path, self.offset, |start, line| {
            self.line(keys, thread_keys, start, line, calls);
        });
        match result {
            Ok(offset) => {
                self.offset = offset;
                Ok(())
            }
            Err(error) => {
                *self = before;
                calls.truncate(emitted);
                Err(error)
            }
        }
    }

    fn line(
        &mut self,
        keys: &TrackerKeys,
        thread_keys: &mut HashMap<String, String>,
        start: u64,
        line: &str,
        calls: &mut Vec<Call>,
    ) {
        let wanted = line.contains("\"token_count\"")
            || line.contains("\"session_meta\"")
            || line.contains("\"turn_context\"")
            || (self.attribution.is_none() && line.contains("\"response_item\""));
        if !wanted {
            return;
        }
        let Ok(Line {
            kind: Some(kind),
            payload: Some(payload),
            timestamp,
        }) = serde_json::from_str::<Line>(line)
        else {
            return;
        };
        match kind.as_str() {
            "session_meta" if self.origin == Origin::Unknown => self.meta(&payload),
            "turn_context" => {
                if let Some(model) = payload.get("model").and_then(|m| m.as_str()) {
                    model.clone_into(&mut self.model);
                }
            }
            "response_item" if self.attribution.is_none() => self.dispatch_text(&payload),
            "event_msg" if payload.get("type").and_then(|t| t.as_str()) == Some("token_count") => {
                let Some(total) = payload
                    .get("info")
                    .and_then(|i| i.get("total_token_usage"))
                    .and_then(|t| Totals::deserialize(t).ok())
                else {
                    return;
                };
                if matches!(self.origin, Origin::Spawned { .. }) && !self.own_started {
                    // Inherited from the parent: a base, never this thread's usage.
                    self.last = total;
                    return;
                }
                let at = super::line_time(timestamp.as_deref());
                self.count(keys, thread_keys, start, total, at, calls);
            }
            _ => {}
        }
    }

    /// Dispatch text: a main thread's user messages; a spawned thread's `agent_message` items
    /// addressed to it and the user messages after the first of them.
    fn dispatch_text(&mut self, payload: &serde_json::Value) {
        let kind = payload.get("type").and_then(|t| t.as_str());
        let role = payload.get("role").and_then(|r| r.as_str());
        let own_path = match &self.origin {
            Origin::Spawned { path, .. } => Some(path.as_str()),
            _ => None,
        };
        let own = match kind {
            // A fork's copied history holds messages other agents sent to its parent; only a
            // message addressed to this thread's own agent path is its own.
            Some("agent_message") => match own_path {
                Some(path) => {
                    let to_me = payload.get("recipient").and_then(|r| r.as_str()) == Some(path);
                    self.own_started |= to_me;
                    to_me
                }
                None => true,
            },
            Some("message") if role == Some("user") => own_path.is_none() || self.own_started,
            _ => false,
        };
        if !own {
            return;
        }
        let text = payload
            .get("content")
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
            .filter(|block| block.get("type").and_then(|t| t.as_str()) != Some("encrypted_content"))
            .filter_map(|block| block.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
        // Context Codex injects before the first prompt is not a dispatch: it would hide the
        // prompt's own role line and ticket.
        if INJECTED_CONTEXT.iter().any(|p| text.starts_with(p)) {
            return;
        }
        push_dispatch_text(&mut self.pending, &text);
    }

    /// The first `session_meta` names the thread. A fork copies its parent's `session_meta`
    /// after its own; that and any later one are ignored.
    fn meta(&mut self, payload: &serde_json::Value) {
        self.thread = payload
            .get("id")
            .and_then(|i| i.as_str())
            .map(str::to_owned);
        self.origin = match payload.get("source") {
            Some(serde_json::Value::String(_)) => Origin::Main,
            Some(source) => match source.get("subagent").and_then(|s| s.get("thread_spawn")) {
                Some(spawn) => Origin::Spawned {
                    path: spawn
                        .get("agent_path")
                        .and_then(|p| p.as_str())
                        .unwrap_or_default()
                        .to_owned(),
                    parent: spawn
                        .get("parent_thread_id")
                        .and_then(|p| p.as_str())
                        .unwrap_or_default()
                        .to_owned(),
                },
                None if source.pointer("/subagent/other").and_then(|o| o.as_str())
                    == Some("guardian") =>
                {
                    Origin::Guardian
                }
                None => Origin::Other,
            },
            None => Origin::Other,
        };
    }

    fn count(
        &mut self,
        keys: &TrackerKeys,
        thread_keys: &mut HashMap<String, String>,
        start: u64,
        total: Totals,
        at: Option<f64>,
        calls: &mut Vec<Call>,
    ) {
        // A smaller total than the last one starts a new cumulative series.
        let base = if total.input_tokens < self.last.input_tokens
            || total.output_tokens < self.last.output_tokens
            || total.cached_input_tokens < self.last.cached_input_tokens
            || total.cache_write_input_tokens < self.last.cache_write_input_tokens
        {
            Totals::default()
        } else {
            self.last
        };
        self.last = total;
        let input = total.input_tokens - base.input_tokens;
        let cached = total.cached_input_tokens - base.cached_input_tokens;
        let usage = Usage {
            input: input.saturating_sub(cached),
            cache_write: total.cache_write_input_tokens - base.cache_write_input_tokens,
            cache_read: cached,
            output: total.output_tokens - base.output_tokens,
        };
        if usage.is_zero() {
            return;
        }
        let first_of_dispatch = self.attribution.is_none();
        let attribution = self.attribution.get_or_insert_with(|| match &self.origin {
            Origin::Spawned { path, parent } => subagent_attribution(
                keys,
                path,
                &self.pending,
                thread_keys.get(parent).map(String::as_str),
            ),
            Origin::Guardian | Origin::Other => Attribution {
                key: super::UNATTRIBUTED_KEY.to_owned(),
                ticket: None,
                role: if self.origin == Origin::Guardian {
                    Role::Guardian
                } else {
                    Role::Unknown
                },
            },
            Origin::Main | Origin::Unknown => main_attribution(keys, &self.pending),
        });
        self.pending = String::new();
        if matches!(self.origin, Origin::Main | Origin::Spawned { .. })
            && let Some(thread) = &self.thread
        {
            thread_keys
                .entry(thread.clone())
                .or_insert_with(|| attribution.key.clone());
        }
        if start < self.count_from {
            return;
        }
        calls.push(Call {
            key: SeriesKey {
                key: attribution.key.clone(),
                ticket: attribution.ticket.clone().unwrap_or_default(),
                role: attribution.role,
                model: model_label(&self.model),
                harness: Harness::Codex,
            },
            usage,
            first_of_dispatch,
            at,
        });
    }
}

/// The parent thread id a rollout's first line names, when it is a spawned thread's
/// `session_meta`.
pub(super) fn spawn_parent(path: &Path) -> Option<String> {
    use std::io::BufRead as _;
    let file = std::fs::File::open(path).ok()?;
    let mut first = String::new();
    std::io::BufReader::new(file).read_line(&mut first).ok()?;
    let line: Line = serde_json::from_str(first.trim_end()).ok()?;
    if line.kind.as_deref() != Some("session_meta") {
        return None;
    }
    line.payload?
        .pointer("/source/subagent/thread_spawn/parent_thread_id")
        .and_then(|p| p.as_str())
        .map(str::to_owned)
}

/// The thread id in a rollout file name, `rollout-<time>-<thread id>.jsonl`.
pub(super) fn thread_of(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let id = stem.get(stem.len().checked_sub(36)?..)?;
    (id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')).then(|| id.to_owned())
}

/// Every rollout file under a Codex sessions directory, at most three levels down
/// (`YYYY/MM/DD`). A missing directory has none.
pub(super) fn list_rollouts(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    walk(root, 0, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && depth == 0 => {
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() && depth < 3 {
            walk(&path, depth + 1, out)?;
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            out.push(path);
        }
    }
    Ok(())
}
