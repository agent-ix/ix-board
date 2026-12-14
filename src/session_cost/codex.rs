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

/// What started a thread.
#[derive(Clone, Debug, PartialEq)]
enum Origin {
    /// Not yet read.
    Unknown,
    /// A user-started thread.
    Main,
    /// A spawned subagent with its agent path and parent thread.
    Spawned { path: String, parent: String },
    /// Any other subagent, such as an approval guardian.
    Other,
}

/// Per-file reading state.
#[derive(Debug)]
pub(super) struct CodexFile {
    /// Byte offset of the next unread line.
    pub(super) offset: u64,
    /// Lines that start before this offset set attribution only and are not counted.
    pub(super) count_from: u64,
    thread: Option<String>,
    origin: Origin,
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
            model: String::new(),
            last: Totals::default(),
            pending: String::new(),
            attribution: None,
        }
    }

    /// Reads the file from its offset. `programs` maps a main thread id to its program, so a
    /// spawned subagent naming no ticket keeps its parent's program.
    #[implements("FR-065-AC-2", "FR-065-AC-3")]
    pub(super) fn read(
        &mut self,
        path: &Path,
        keys: &TrackerKeys,
        programs: &mut HashMap<String, String>,
        calls: &mut Vec<Call>,
    ) -> std::io::Result<()> {
        let offset = super::collector::for_each_line(path, self.offset, |start, line| {
            self.line(keys, programs, start, line, calls);
        })?;
        self.offset = offset;
        Ok(())
    }

    fn line(
        &mut self,
        keys: &TrackerKeys,
        programs: &mut HashMap<String, String>,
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
            "session_meta" => self.meta(&payload),
            "turn_context" => {
                if let Some(model) = payload.get("model").and_then(|m| m.as_str()) {
                    model.clone_into(&mut self.model);
                }
            }
            "response_item" if self.attribution.is_none() => {
                if payload.get("type").and_then(|t| t.as_str()) == Some("message")
                    && payload.get("role").and_then(|r| r.as_str()) == Some("user")
                {
                    let text = payload
                        .get("content")
                        .and_then(|c| c.as_array())
                        .into_iter()
                        .flatten()
                        .filter_map(|block| block.get("text").and_then(|t| t.as_str()))
                        .collect::<Vec<_>>()
                        .join("\n");
                    push_dispatch_text(&mut self.pending, &text);
                }
            }
            "event_msg" if payload.get("type").and_then(|t| t.as_str()) == Some("token_count") => {
                let Some(total) = payload
                    .get("info")
                    .and_then(|i| i.get("total_token_usage"))
                    .and_then(|t| Totals::deserialize(t).ok())
                else {
                    return;
                };
                self.count(
                    keys,
                    programs,
                    start,
                    total,
                    super::line_time(timestamp.as_deref()),
                    calls,
                );
            }
            _ => {}
        }
    }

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
                None => Origin::Other,
            },
            None => Origin::Other,
        };
    }

    fn count(
        &mut self,
        keys: &TrackerKeys,
        programs: &mut HashMap<String, String>,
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
                programs.get(parent).map(String::as_str),
            ),
            Origin::Other => Attribution {
                program: programs
                    .get(self.thread.as_deref().unwrap_or_default())
                    .cloned()
                    .unwrap_or_else(|| super::UNATTRIBUTED_PROGRAM.to_owned()),
                ticket: None,
                role: Role::Unknown,
            },
            Origin::Main | Origin::Unknown => main_attribution(keys, &self.pending),
        });
        self.pending = String::new();
        if matches!(self.origin, Origin::Main)
            && let Some(thread) = &self.thread
        {
            programs.insert(thread.clone(), attribution.program.clone());
        }
        if start < self.count_from {
            return;
        }
        calls.push(Call {
            key: SeriesKey {
                program: attribution.program.clone(),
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
