// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Claude Code session transcripts: a main `<session>.jsonl` and its subagent files under
//! `<session>/subagents/`, each with an `agent-<id>.meta.json` beside it.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{
    Attribution, Call, Harness, SeriesKey, TrackerKeys, Usage, main_attribution, model_label,
    push_dispatch_text, subagent_attribution,
};

/// The parts of a transcript line the collector reads. Transcript lines carry many other
/// fields that change between Claude Code versions, so unknown fields are ignored.
#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    message: Option<Message>,
    timestamp: Option<String>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    model: Option<String>,
    usage: Option<LineUsage>,
}

#[derive(Deserialize)]
struct LineUsage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
}

#[derive(Deserialize)]
struct UserLine {
    message: Option<UserMessage>,
}

#[derive(Deserialize)]
struct UserMessage {
    content: Option<serde_json::Value>,
}

/// The subagent's `meta.json`.
#[derive(Deserialize)]
struct Meta {
    #[serde(default)]
    description: String,
    #[serde(rename = "spawnDepth", default)]
    spawn_depth: u32,
}

/// Per-file reading state.
#[derive(Debug)]
pub(super) struct ClaudeFile {
    /// Byte offset of the next unread line.
    pub(super) offset: u64,
    /// Lines that start before this offset set attribution only and are not counted.
    pub(super) count_from: u64,
    main: bool,
    description: String,
    depth: u32,
    pending: String,
    attribution: Option<Attribution>,
}

/// One session: its main file, subagent files and the request ids already counted.
#[derive(Debug, Default)]
pub(super) struct ClaudeSession {
    pub(super) files: BTreeMap<PathBuf, ClaudeFile>,
    seen: HashSet<String>,
}

/// Paths of one session: the main file, when present, and every subagent transcript.
pub(super) struct SessionPaths {
    pub(super) main: Option<PathBuf>,
    pub(super) subagents: Vec<PathBuf>,
}

/// Lists sessions under a Claude projects directory, keyed by the session directory or main
/// file stem. Fails when a directory cannot be listed.
pub(super) fn list_sessions(root: &Path) -> std::io::Result<BTreeMap<PathBuf, SessionPaths>> {
    let mut sessions: BTreeMap<PathBuf, SessionPaths> = BTreeMap::new();
    let projects = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(sessions),
        Err(error) => return Err(error),
    };
    for project in projects {
        let project = project?.path();
        if !project.is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(&project)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "jsonl") && path.is_file() {
                let key = path.with_extension("");
                sessions
                    .entry(key)
                    .or_insert_with(|| SessionPaths {
                        main: None,
                        subagents: Vec::new(),
                    })
                    .main = Some(path);
            } else if path.is_dir() {
                let mut subagents = Vec::new();
                collect_agents(&path.join("subagents"), 0, &mut subagents)?;
                if !subagents.is_empty() {
                    sessions
                        .entry(path)
                        .or_insert_with(|| SessionPaths {
                            main: None,
                            subagents: Vec::new(),
                        })
                        .subagents = subagents;
                }
            }
        }
    }
    Ok(sessions)
}

/// Subagent transcripts, including workflow agents one or two directories down.
fn collect_agents(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let path = entry?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() && depth < 2 {
            collect_agents(&path, depth + 1, out)?;
        } else if name.starts_with("agent-") && name.ends_with(".jsonl") {
            out.push(path);
        }
    }
    Ok(())
}

impl ClaudeSession {
    /// Starts tracking a file; `count_from` is the offset from which its calls are counted.
    pub(super) fn track(&mut self, path: &Path, main: bool, count_from: u64) {
        if self.files.contains_key(path) {
            return;
        }
        let (description, depth) = if main {
            (String::new(), 0)
        } else {
            read_meta(path)
        };
        self.files.insert(
            path.to_owned(),
            ClaudeFile {
                offset: 0,
                count_from,
                main,
                description,
                depth,
                pending: String::new(),
                attribution: None,
            },
        );
    }

    /// Reads every tracked file from its offset: the main file first, then subagents in
    /// ascending spawn depth, so a fork's inherited requests stay with their first owner.
    #[implements("FR-065-AC-1", "FR-065-AC-3")]
    pub(super) fn read(
        &mut self,
        keys: &TrackerKeys,
        calls: &mut Vec<Call>,
    ) -> std::io::Result<()> {
        let mut order: Vec<(bool, u32, PathBuf)> = self
            .files
            .iter()
            .map(|(path, file)| (!file.main, file.depth, path.clone()))
            .collect();
        order.sort();
        let mut session_program = self
            .files
            .values()
            .find(|f| f.main)
            .and_then(|f| f.attribution.as_ref())
            .map(|a| a.program.clone());
        for (_, _, path) in order {
            let Some(mut file) = self.files.remove(&path) else {
                continue;
            };
            let result = super::collector::for_each_line(&path, file.offset, |start, line| {
                self.line(
                    keys,
                    &mut file,
                    session_program.as_deref(),
                    start,
                    line,
                    calls,
                );
            });
            match result {
                Ok(offset) => file.offset = offset,
                Err(error) => {
                    self.files.insert(path, file);
                    return Err(error);
                }
            }
            if file.main && session_program.is_none() {
                session_program = file.attribution.as_ref().map(|a| a.program.clone());
            }
            self.files.insert(path, file);
        }
        Ok(())
    }

    fn line(
        &mut self,
        keys: &TrackerKeys,
        file: &mut ClaudeFile,
        session_program: Option<&str>,
        start: u64,
        line: &str,
        calls: &mut Vec<Call>,
    ) {
        let pending_open = file.attribution.is_none();
        if !pending_open && !line.contains("\"requestId\"") {
            return;
        }
        let Ok(parsed) = serde_json::from_str::<Line>(line) else {
            return;
        };
        match parsed.kind.as_deref() {
            Some("user") if pending_open => {
                if let Ok(user) = serde_json::from_str::<UserLine>(line)
                    && let Some(content) = user.message.and_then(|m| m.content)
                {
                    push_dispatch_text(&mut file.pending, &content_text(&content));
                }
            }
            Some("assistant") => {
                let Some(message) = parsed.message else {
                    return;
                };
                let Some(id) = parsed.request_id.or(message.id) else {
                    return;
                };
                if !self.seen.insert(id) {
                    // A fork repeats the calls it inherited; its own directive follows them.
                    if pending_open {
                        file.pending.clear();
                    }
                    return;
                }
                let model = message.model.unwrap_or_default();
                let Some(usage) = message.usage.filter(|_| model != "<synthetic>") else {
                    return;
                };
                let first_of_dispatch = pending_open;
                let attribution = file.attribution.get_or_insert_with(|| {
                    if file.main {
                        main_attribution(keys, &file.pending)
                    } else {
                        subagent_attribution(
                            keys,
                            &file.description,
                            &file.pending,
                            session_program,
                        )
                    }
                });
                file.pending = String::new();
                if start < file.count_from {
                    return;
                }
                calls.push(Call {
                    key: SeriesKey {
                        program: attribution.program.clone(),
                        ticket: attribution.ticket.clone().unwrap_or_default(),
                        role: attribution.role,
                        model: model_label(&model),
                        harness: Harness::Claude,
                    },
                    usage: Usage {
                        input: usage.input_tokens,
                        cache_write: usage.cache_creation_input_tokens,
                        cache_read: usage.cache_read_input_tokens,
                        output: usage.output_tokens,
                    },
                    first_of_dispatch,
                    at: super::line_time(parsed.timestamp.as_deref()),
                });
            }
            _ => {}
        }
    }
}

/// Text of a user message: a string, or the `text` blocks of a block list.
fn content_text(content: &serde_json::Value) -> String {
    match content {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Description and spawn depth from the `meta.json` beside a subagent transcript.
fn read_meta(transcript: &Path) -> (String, u32) {
    let meta = transcript.with_extension("meta.json");
    std::fs::read(&meta)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Meta>(&bytes).ok())
        .map_or((String::new(), 1), |meta| {
            (meta.description, meta.spawn_depth)
        })
}
