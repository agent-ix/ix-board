// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Checkpointed local collection; complete lines only, bounded work per pass.

use super::model::{Event, Kind, text};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

const FILE_BYTES: u64 = 1024 * 1024;
const PASS_BYTES: u64 = 8 * FILE_BYTES;
const MAX_FILES: usize = 4096;
const MAX_STATE_BYTES: u64 = 32 * FILE_BYTES;
const MAX_SESSIONS: usize = 16384;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct State {
    #[serde(default = "version")]
    schema_version: u8,
    cursors: BTreeMap<String, Cursor>,
    lanes: BTreeMap<String, Counters>,
    sessions: BTreeMap<String, Session>,
}

fn version() -> u8 {
    1
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Cursor {
    offset: u64,
    prefix: Vec<u8>,
    discarding: bool,
    session: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Counters {
    lane: String,
    host: String,
    last: f64,
    events: BTreeMap<Kind, u64>,
    input: u64,
    output: u64,
    turns: u64,
    tools: u64,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Session {
    lane_key: String,
    open: bool,
    control_ts: f64,
    input: u64,
    output: u64,
    turns: BTreeSet<String>,
}

#[implements("FR-052-AC-3", "FR-052-AC-4")]
pub(super) fn collect(spool: &Path, sessions: &Path, textfile: &Path) -> io::Result<()> {
    fs::create_dir_all(spool)?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(spool.join("collector.lock"))?;
    lock.try_lock().map_err(io::Error::other)?;
    let checkpoint = spool.join("checkpoint.json");
    let mut state = match File::open(&checkpoint) {
        Ok(file) => {
            if file.metadata()?.len() > MAX_STATE_BYTES {
                return Err(io::Error::other("checkpoint exceeds size limit"));
            }
            let state: State = serde_json::from_reader(file)?;
            if state.schema_version != 1 {
                return Err(io::Error::other("unsupported checkpoint version"));
            }
            state
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => State {
            schema_version: 1,
            ..State::default()
        },
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    discover(spool, false, &mut files, 0, &mut (MAX_FILES * 4))?;
    // Retained rotation precedes the active spool, preserving event order.
    files.sort_by_key(|path| (!path.to_string_lossy().ends_with(".1"), path.clone()));
    let mut budget = PASS_BYTES;
    for file in files {
        tail(&file, false, &mut state, &mut budget)?;
    }
    let mut rollouts = Vec::new();
    discover(sessions, true, &mut rollouts, 0, &mut (MAX_FILES * 4))?;
    rollouts.sort();
    for file in rollouts {
        tail(&file, true, &mut state, &mut budget)?;
    }
    let rendered = metrics(&state);
    let bytes = serde_json::to_vec(&state)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_STATE_BYTES {
        return Err(io::Error::other("checkpoint exceeds size limit"));
    }
    // Commit counters and offsets together before publishing. If publication
    // fails, the next pass regenerates it without counting the input again.
    atomic_write(&checkpoint, &bytes)?;
    atomic_write(textfile, rendered.as_bytes())
}

#[implements("FR-052-AC-4")]
fn discover(
    root: &Path,
    rollout: bool,
    files: &mut Vec<PathBuf>,
    depth: usize,
    entries_left: &mut usize,
) -> io::Result<()> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for (visited, entry) in entries.enumerate() {
        if visited >= MAX_FILES || files.len() >= MAX_FILES || *entries_left == 0 {
            return Err(io::Error::other("event file discovery limit exceeded"));
        }
        *entries_left -= 1;
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() && rollout && depth < 8 {
            discover(&entry.path(), rollout, files, depth + 1, entries_left)?;
        } else if kind.is_file() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if (rollout && name.starts_with("rollout-") && name.ends_with(".jsonl"))
                || (!rollout && (name.ends_with(".jsonl") || name.ends_with(".jsonl.1")))
            {
                files.push(entry.path());
            }
        }
    }
    Ok(())
}

#[implements("FR-052-AC-4")]
fn tail(path: &Path, rollout: bool, state: &mut State, budget: &mut u64) -> io::Result<()> {
    if *budget == 0 {
        return Ok(());
    }
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let metadata = file.metadata()?;
    let id = format!("{}:{}", metadata.dev(), metadata.ino());
    let mut cursor = state.cursors.remove(&id).unwrap_or_default();
    let mut prefix = vec![0; cursor.prefix.len()];
    let read = file.read(&mut prefix)?;
    if metadata.len() < cursor.offset || read != cursor.prefix.len() || prefix != cursor.prefix {
        cursor = Cursor::default();
    }
    if rollout && cursor.offset == 0 && cursor.session.is_empty() {
        // Probe only the metadata prefix before allocating a full tail read.
        // Historical unbound sessions must not starve a later active stream.
        file.seek(SeekFrom::Start(0))?;
        let mut probe = Vec::new();
        Read::by_ref(&mut file)
            .take(4096.min(*budget))
            .read_to_end(&mut probe)?;
        *budget = budget.saturating_sub(u64::try_from(probe.len()).unwrap_or(u64::MAX));
        if let Some(end) = probe.iter().position(|byte| *byte == b'\n')
            && let Ok(value) = serde_json::from_slice::<Value>(&probe[..end])
            && text(&value, "type") == Some("session_meta")
        {
            cursor.session = value
                .pointer("/payload/id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            cursor.prefix = probe[..probe.len().min(128)].to_vec();
        }
    }
    if rollout && !cursor.session.is_empty() && !state.sessions.contains_key(&cursor.session) {
        if state.cursors.len() >= MAX_FILES * 2 && !state.cursors.contains_key(&id) {
            return Err(io::Error::other("checkpoint file limit exceeded"));
        }
        state.cursors.insert(id, cursor);
        return Ok(());
    }
    file.seek(SeekFrom::Start(cursor.offset))?;
    let limit = FILE_BYTES.min(*budget);
    let mut bytes = Vec::new();
    Read::by_ref(&mut file)
        .take(limit)
        .read_to_end(&mut bytes)?;
    *budget = budget.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    let mut consumed = 0;
    let mut unbound = false;
    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        if line.last() != Some(&b'\n') {
            break;
        }
        if cursor.discarding {
            cursor.discarding = false;
        } else if rollout {
            if !rollout_line(line, &mut cursor, state)? {
                unbound = true;
                break;
            }
        } else if let Ok(event) = serde_json::from_slice::<Event>(line)
            && event.schema_version == 1
            && event.ts.is_finite()
            && event.ts >= 0.0
        {
            record(state, &event)?;
        }
        consumed += line.len();
    }
    if !unbound && consumed == 0 && u64::try_from(bytes.len()).unwrap_or(0) == FILE_BYTES {
        // Discard an oversized line in bounded chunks, never interpreting a
        // suffix as a new event. Partial ordinary last lines remain unread.
        cursor.discarding = true;
        consumed = bytes.len();
    }
    cursor.offset = cursor
        .offset
        .saturating_add(u64::try_from(consumed).unwrap_or(0));
    if cursor.prefix.is_empty() && cursor.offset > 0 {
        file.seek(SeekFrom::Start(0))?;
        file.take(cursor.offset.min(128))
            .read_to_end(&mut cursor.prefix)?;
    }
    if state.cursors.len() >= MAX_FILES * 2 && !state.cursors.contains_key(&id) {
        return Err(io::Error::other("checkpoint file limit exceeded"));
    }
    state.cursors.insert(id, cursor);
    Ok(())
}

#[implements("FR-052-AC-3")]
fn record(state: &mut State, event: &Event) -> io::Result<()> {
    let key = format!("{}\0{}", event.lane, event.host);
    let counters = state.lanes.entry(key.clone()).or_insert_with(|| Counters {
        lane: event.lane.clone(),
        host: event.host.clone(),
        ..Counters::default()
    });
    counters.last = counters.last.max(event.ts);
    let count = counters.events.entry(event.kind).or_default();
    *count = count.saturating_add(1);
    if event.kind == Kind::PreToolUse {
        counters.tools = counters.tools.saturating_add(1);
    }
    // No session identity means no guessed rollout association or open turn.
    if event.session.is_empty() {
        return Ok(());
    }
    if state.sessions.len() >= MAX_SESSIONS && !state.sessions.contains_key(&event.session) {
        return Err(io::Error::other("session limit exceeded"));
    }
    let session = state.sessions.entry(event.session.clone()).or_default();
    if !session.lane_key.is_empty() && session.lane_key != key {
        return Err(io::Error::other("ambiguous lane binding for session"));
    }
    session.lane_key = key;
    if matches!(event.kind, Kind::UserPromptSubmit | Kind::Stop) && event.ts >= session.control_ts {
        session.open = event.kind == Kind::UserPromptSubmit;
        session.control_ts = event.ts;
    }
    if event.kind == Kind::UserPromptSubmit {
        let new_turn = match &event.turn {
            Some(turn) => {
                if session.turns.len() >= MAX_SESSIONS && !session.turns.contains(turn) {
                    return Err(io::Error::other("turn identity limit exceeded"));
                }
                session.turns.insert(turn.clone())
            }
            None => true,
        };
        if new_turn {
            counters.turns = counters.turns.saturating_add(1);
        }
    }
    Ok(())
}

#[implements("FR-052-AC-3")]
fn rollout_line(line: &[u8], cursor: &mut Cursor, state: &mut State) -> io::Result<bool> {
    let Ok(value) = serde_json::from_slice::<Value>(line) else {
        return Ok(true);
    };
    let Some(payload) = value.get("payload") else {
        return Ok(true);
    };
    let root = text(&value, "type");
    if root == Some("session_meta") {
        cursor.session = text(payload, "id").unwrap_or_default().to_owned();
        return Ok(true);
    }
    let Some(session) = state.sessions.get(&cursor.session) else {
        return Ok(false);
    };
    let Some(counters) = state.lanes.get(&session.lane_key) else {
        return Ok(false);
    };
    let ts = value
        .get("timestamp")
        .and_then(Value::as_str)
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|time| time.timestamp_millis() as f64 / 1000.0);
    let Some(ts) = ts else { return Ok(true) };
    let kind = match (root, text(payload, "type")) {
        (Some("turn_context"), _) if text(payload, "turn_id").is_some() => Kind::UserPromptSubmit,
        (Some("event_msg"), Some("task_started" | "turn_started" | "user_message")) => {
            Kind::UserPromptSubmit
        }
        (
            Some("event_msg"),
            Some("task_complete" | "turn_complete" | "agent_turn_complete" | "turn_aborted"),
        ) => Kind::Stop,
        (Some("event_msg"), Some("token_count")) => Kind::TokenCount,
        (Some("response_item"), Some("function_call" | "custom_tool_call")) => Kind::PreToolUse,
        (Some("response_item"), Some("function_call_output" | "custom_tool_call_output")) => {
            Kind::PostToolUse
        }
        _ => return Ok(true),
    };
    let turn = text(payload, "turn_id")
        .or_else(|| text(payload, "id"))
        .map(str::to_owned);
    // user_message and task_started describe the same turn. Only explicit
    // lifecycle events count turns; user_message is a notification signal.
    let kind = if text(payload, "type") == Some("user_message") {
        Kind::Notification
    } else {
        kind
    };
    let event = Event {
        schema_version: 1,
        lane: counters.lane.clone(),
        host: counters.host.clone(),
        session: cursor.session.clone(),
        ts,
        kind,
        tool: text(payload, "name").map(str::to_owned),
        turn,
    };
    record(state, &event)?;
    if kind == Kind::TokenCount {
        let input = payload
            .pointer("/info/total_token_usage/input_tokens")
            .and_then(Value::as_u64);
        let output = payload
            .pointer("/info/total_token_usage/output_tokens")
            .and_then(Value::as_u64);
        if let (Some(input), Some(output)) = (input, output)
            && let Some(session) = state.sessions.get_mut(&cursor.session)
            && let Some(counters) = state.lanes.get_mut(&session.lane_key)
        {
            counters.input = counters
                .input
                .saturating_add(input.saturating_sub(session.input));
            counters.output = counters
                .output
                .saturating_add(output.saturating_sub(session.output));
            session.input = session.input.max(input);
            session.output = session.output.max(output);
        }
    }
    Ok(true)
}

#[implements("FR-052-AC-3")]
fn metrics(state: &State) -> String {
    let mut out = String::new();
    for (key, counters) in &state.lanes {
        let labels = format!(
            "lane=\"{}\",host=\"{}\"",
            escape(&counters.lane),
            escape(&counters.host)
        );
        out.push_str(&format!(
            "ix_lane_last_event_timestamp_seconds{{{labels}}} {}\n",
            counters.last
        ));
        for (kind, count) in &counters.events {
            out.push_str(&format!(
                "ix_lane_events_total{{{labels},kind=\"{}\"}} {count}\n",
                kind.label()
            ));
        }
        out.push_str(&format!("ix_lane_tokens_total{{{labels},direction=\"input\"}} {}\nix_lane_tokens_total{{{labels},direction=\"output\"}} {}\nix_lane_turns_total{{{labels}}} {}\nix_lane_tool_calls_total{{{labels}}} {}\n",
            counters.input, counters.output, counters.turns, counters.tools));
        let open = state
            .sessions
            .values()
            .any(|session| session.lane_key == *key && session.open);
        out.push_str(&format!(
            "ix_lane_open_turn{{{labels}}} {}\n",
            u8::from(open)
        ));
    }
    out
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("missing output filename"))?;
    let digest = format!("{:x}", Sha256::digest(name.as_encoded_bytes()));
    let temporary = parent.join(format!(".{digest}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
