// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Claude Code session transcripts: a main `<session>.jsonl` and its subagent files under
//! `<session>/subagents/`, each with an `agent-<id>.meta.json` beside it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{
    Attribution, Call, Harness, Seen, SeenRequest, SeriesKey, TrackerKeys, Usage, main_attribution,
    model_label, push_dispatch_text, subagent_attribution,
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
    /// Stable hash of the path, the owner tag of the requests this file shows first.
    tag: u64,
    main: bool,
    description: String,
    depth: u32,
    pending: String,
    attribution: Option<Attribution>,
}

/// One session: its main file and subagent files.
#[derive(Debug, Default)]
pub(super) struct ClaudeSession {
    pub(super) files: BTreeMap<PathBuf, ClaudeFile>,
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
    /// Starts tracking a file, or restarts it when it was replaced. Lines that start before
    /// `count_from` are read for attribution and request identity but not counted.
    pub(super) fn track(&mut self, path: &Path, main: bool, count_from: u64) {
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
                tag: super::fnv1a(path.as_os_str().as_encoded_bytes()),
                main,
                description,
                depth,
                pending: String::new(),
                attribution: None,
            },
        );
    }

    /// Where reading of `path` stopped.
    pub(super) fn offset(&self, path: &Path) -> Option<u64> {
        self.files.get(path).map(|file| file.offset)
    }

    /// True when the session already tracks `path`.
    pub(super) fn tracks(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }

    /// Reads every tracked file from its offset: the main file first, then subagents in
    /// ascending spawn depth, so a fork's inherited requests stay with their first owner.
    /// `seen` is the host-wide request identity; `now` refreshes the sightings, and a call whose
    /// own timestamp is before `oldest` (the id retention) is never counted, because its id may
    /// have expired from `seen`.
    #[implements("FR-065-AC-1", "FR-065-AC-3")]
    pub(super) fn read(
        &mut self,
        keys: &TrackerKeys,
        seen: &mut Seen,
        (now, oldest): (i64, i64),
        calls: &mut Vec<Call>,
    ) -> std::io::Result<()> {
        let mut order: Vec<(bool, u32, PathBuf)> = self
            .files
            .iter()
            .map(|(path, file)| (!file.main, file.depth, path.clone()))
            .collect();
        order.sort();
        let mut session_key = self
            .files
            .values()
            .find(|f| f.main)
            .and_then(|f| f.attribution.as_ref())
            .map(|a| a.key.clone());
        for (_, _, path) in order {
            let Some(mut file) = self.files.remove(&path) else {
                continue;
            };
            let mut pass = Pass {
                keys,
                seen: &mut *seen,
                now,
                oldest,
                calls: &mut *calls,
            };
            let result = super::collector::for_each_line(&path, file.offset, |start, line| {
                line_of(&mut pass, &mut file, session_key.as_deref(), start, line);
            });
            match result {
                Ok(offset) => file.offset = offset,
                Err(error) => {
                    self.files.insert(path, file);
                    return Err(error);
                }
            }
            if file.main && session_key.is_none() {
                session_key = file.attribution.as_ref().map(|a| a.key.clone());
            }
            self.files.insert(path, file);
        }
        Ok(())
    }
}

/// What one read of a session shares across its files.
struct Pass<'a> {
    keys: &'a TrackerKeys,
    seen: &'a mut Seen,
    now: i64,
    oldest: i64,
    calls: &'a mut Vec<Call>,
}

/// One transcript line. A request id counts once on the host, in the file that shows it first;
/// the same id in another file is an inherited or copied request and closes that file's
/// dispatch prefix. Lines before `count_from` are replayed: they set attribution and identity
/// but are not counted, and so are calls whose own timestamp is before the id retention.
fn line_of(
    pass: &mut Pass<'_>,
    file: &mut ClaudeFile,
    session_key: Option<&str>,
    start: u64,
    line: &str,
) {
    let Pass {
        keys,
        seen,
        now,
        oldest,
        calls,
    } = pass;
    let now = *now;
    let oldest = *oldest;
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
            let at = super::line_time(parsed.timestamp.as_deref());
            let expired = at.is_some_and(|at| at < oldest as f64);
            let replay = start < file.count_from || expired;
            match seen.get_mut(&id) {
                Some(request) if request.owner != file.tag => {
                    // Shown first by another file: a fork's inherited call, whose own dispatch
                    // follows it, or a resumed session's copy, which keeps its prompt.
                    request.at = now;
                    if pending_open && !file.main {
                        file.pending.clear();
                    }
                    return;
                }
                Some(request) => {
                    // Already this file's: a repeated line, or a replay after a restart.
                    request.at = now;
                    if !replay || !pending_open {
                        return;
                    }
                }
                None => {
                    seen.insert(
                        id,
                        SeenRequest {
                            owner: file.tag,
                            at: now,
                        },
                    );
                }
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
                    subagent_attribution(keys, &file.description, &file.pending, session_key)
                }
            });
            file.pending = String::new();
            if replay {
                return;
            }
            calls.push(Call {
                key: SeriesKey {
                    key: attribution.key.clone(),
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
                at,
            });
        }
        _ => {}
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
