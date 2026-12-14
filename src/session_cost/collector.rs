// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The incremental session collector, its persisted state and its Prometheus text.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;

use super::claude::{ClaudeSession, list_sessions};
use super::codex::{CodexFile, list_rollouts};
use super::{
    CALLS_METRIC, COUNTING_SINCE_METRIC, Call, DISPATCHES_METRIC, FIRST_CALL_METRIC, Harness,
    SOURCE_UP_METRIC, SeriesKey, TOKENS_METRIC, TokenKind, TrackerKeys, Usage,
};

/// Version of the persisted collector state.
const STATE_VERSION: u32 = 1;

fn default_max_series() -> usize {
    4_000
}

/// The exporter's `session_cost` object (FR-065).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionCostConfig {
    /// Persisted counters, offsets and counting start.
    pub state_path: PathBuf,
    /// Claude projects directory; defaults to `$HOME/.claude/projects`.
    #[serde(default)]
    pub claude_projects: Option<PathBuf>,
    /// Codex sessions directory; defaults to `$HOME/.codex/sessions`.
    #[serde(default)]
    pub codex_sessions: Option<PathBuf>,
    /// Largest number of label sets kept.
    #[serde(default = "default_max_series")]
    pub max_series: usize,
}

impl SessionCostConfig {
    fn root(&self, harness: Harness) -> Option<PathBuf> {
        let configured = match harness {
            Harness::Claude => &self.claude_projects,
            Harness::Codex => &self.codex_sessions,
        };
        configured.clone().or_else(|| {
            let home = PathBuf::from(std::env::var_os("HOME")?);
            Some(match harness {
                Harness::Claude => home.join(".claude").join("projects"),
                Harness::Codex => home.join(".codex").join("sessions"),
            })
        })
    }
}

/// Failures loading or saving the collector state.
#[derive(Debug, ThisError)]
pub enum SessionCostError {
    /// The state file could not be read or written.
    #[error("session cost state {path}: {source}")]
    Io {
        /// State file.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The state file is not valid.
    #[error("session cost state {path}: invalid: {source}")]
    Json {
        /// State file.
        path: PathBuf,
        /// Decoder error.
        source: serde_json::Error,
    },
    /// The state file has another version; it is refused unchanged.
    #[error(
        "session cost state {path} has version {found}; this exporter reads version {STATE_VERSION} only: delete the file to reset it"
    )]
    Version {
        /// State file.
        path: PathBuf,
        /// Version found.
        found: u32,
    },
}

/// Accumulated counters of one label set.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Totals {
    pub(super) usage: Usage,
    pub(super) calls: u64,
    pub(super) dispatches: u64,
    pub(super) first_call_input: u64,
    grew_at: i64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SavedSeries {
    key: SeriesKey,
    totals: Totals,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    version: u32,
    counting_since: i64,
    saved_at: i64,
    series: Vec<SavedSeries>,
    offsets: BTreeMap<PathBuf, u64>,
}

#[derive(Deserialize)]
struct SavedVersion {
    version: u32,
}

/// Reads local session files and keeps per-ticket counters (FR-065).
pub struct Collector {
    config: SessionCostConfig,
    keys: TrackerKeys,
    retention_secs: i64,
    counting_since: i64,
    saved_at: Option<i64>,
    restored: BTreeMap<PathBuf, u64>,
    passes: u64,
    pub(super) series: BTreeMap<SeriesKey, Totals>,
    claude: BTreeMap<PathBuf, ClaudeSession>,
    codex: BTreeMap<PathBuf, CodexFile>,
    codex_programs: HashMap<String, String>,
    up: BTreeMap<Harness, bool>,
}

impl Collector {
    /// Opens the collector, restoring counters and offsets from `state_path` when present.
    ///
    /// # Errors
    ///
    /// The state file exists but cannot be read, is invalid, or has another version.
    #[implements("FR-065-AC-6")]
    pub fn open(
        config: SessionCostConfig,
        keys: TrackerKeys,
        retention_secs: u64,
        now: i64,
    ) -> Result<Self, SessionCostError> {
        let path = config.state_path.clone();
        let saved = match std::fs::read(&path) {
            Ok(bytes) => {
                let version: SavedVersion =
                    serde_json::from_slice(&bytes).map_err(|source| SessionCostError::Json {
                        path: path.clone(),
                        source,
                    })?;
                if version.version != STATE_VERSION {
                    return Err(SessionCostError::Version {
                        path,
                        found: version.version,
                    });
                }
                Some(serde_json::from_slice::<Saved>(&bytes).map_err(|source| {
                    SessionCostError::Json {
                        path: path.clone(),
                        source,
                    }
                })?)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(source) => return Err(SessionCostError::Io { path, source }),
        };
        let mut collector = Self {
            config,
            keys,
            retention_secs: i64::try_from(retention_secs).unwrap_or(i64::MAX),
            counting_since: now,
            saved_at: None,
            restored: BTreeMap::new(),
            passes: 0,
            series: BTreeMap::new(),
            claude: BTreeMap::new(),
            codex: BTreeMap::new(),
            codex_programs: HashMap::new(),
            up: BTreeMap::new(),
        };
        if let Some(saved) = saved {
            collector.counting_since = saved.counting_since;
            collector.saved_at = Some(saved.saved_at);
            collector.restored = saved.offsets;
            collector.series = saved
                .series
                .into_iter()
                .map(|s| (s.key, s.totals))
                .collect();
        }
        Ok(collector)
    }

    /// Reads every session file changed within the retention, adds the new calls, drops
    /// series that stopped growing, and saves the state.
    ///
    /// # Errors
    ///
    /// The state file cannot be written. Source failures mark the harness down instead.
    #[implements("FR-065-AC-5", "FR-065-AC-6")]
    pub fn pass(&mut self, now: i64) -> Result<(), SessionCostError> {
        let oldest = now.saturating_sub(self.retention_secs);
        let mut calls = Vec::new();
        let claude_up = self.read_claude(oldest, &mut calls);
        let codex_up = self.read_codex(oldest, &mut calls);
        let mut truncated = BTreeMap::new();
        for call in calls {
            if !self.add(call.clone(), now) {
                truncated.insert(call.key.harness, true);
            }
        }
        self.series.retain(|_, totals| totals.grew_at >= oldest);
        self.up.insert(
            Harness::Claude,
            claude_up && !truncated.contains_key(&Harness::Claude),
        );
        self.up.insert(
            Harness::Codex,
            codex_up && !truncated.contains_key(&Harness::Codex),
        );
        self.passes += 1;
        self.restored.clear();
        self.save(now)
    }

    fn add(&mut self, call: Call, now: i64) -> bool {
        if !self.series.contains_key(&call.key) && self.series.len() >= self.config.max_series {
            return false;
        }
        let totals = self.series.entry(call.key).or_default();
        totals.usage.add(&call.usage);
        totals.calls = totals.calls.saturating_add(1);
        if call.first_of_dispatch {
            totals.dispatches = totals.dispatches.saturating_add(1);
            totals.first_call_input = totals.first_call_input.saturating_add(call.usage.context());
        }
        totals.grew_at = now;
        true
    }

    /// The offset from which a newly tracked file is counted.
    fn count_from(&self, path: &Path, len: u64, modified: i64) -> u64 {
        if let Some(offset) = self.restored.get(path) {
            return (*offset).min(len);
        }
        if self.passes > 0 || self.saved_at.is_some_and(|saved| modified > saved) {
            0
        } else {
            len
        }
    }

    fn read_claude(&mut self, oldest: i64, calls: &mut Vec<Call>) -> bool {
        let Some(root) = self.config.root(Harness::Claude) else {
            return false;
        };
        let Ok(sessions) = list_sessions(&root) else {
            return false;
        };
        let mut up = true;
        let mut live = BTreeMap::new();
        for (key, paths) in sessions {
            let files: Vec<(PathBuf, bool)> = paths
                .main
                .into_iter()
                .map(|p| (p, true))
                .chain(paths.subagents.into_iter().map(|p| (p, false)))
                .collect();
            let mut session = self.claude.remove(&key).unwrap_or_default();
            let mut any = false;
            for (path, main) in files {
                let Some((len, modified)) = stat(&path) else {
                    up = false;
                    continue;
                };
                if modified < oldest {
                    session.files.remove(&path);
                    continue;
                }
                any = true;
                let count_from = self.count_from(&path, len, modified);
                session.track(&path, main, count_from);
            }
            if any {
                if session.read(&self.keys, calls).is_err() {
                    up = false;
                }
                live.insert(key, session);
            }
        }
        self.claude = live;
        up
    }

    fn read_codex(&mut self, oldest: i64, calls: &mut Vec<Call>) -> bool {
        let Some(root) = self.config.root(Harness::Codex) else {
            return false;
        };
        let Ok(paths) = list_rollouts(&root) else {
            return false;
        };
        let mut up = true;
        let mut live = BTreeMap::new();
        for path in paths {
            let Some((len, modified)) = stat(&path) else {
                up = false;
                continue;
            };
            if modified < oldest {
                continue;
            }
            let mut file = match self.codex.remove(&path) {
                Some(file) => file,
                None => CodexFile::new(self.count_from(&path, len, modified)),
            };
            if file
                .read(&path, &self.keys, &mut self.codex_programs, calls)
                .is_err()
            {
                up = false;
            }
            live.insert(path, file);
        }
        self.codex = live;
        up
    }

    fn save(&self, now: i64) -> Result<(), SessionCostError> {
        let path = &self.config.state_path;
        let io = |source| SessionCostError::Io {
            path: path.clone(),
            source,
        };
        let offsets = self
            .claude
            .values()
            .flat_map(|s| s.files.iter().map(|(p, f)| (p.clone(), f.offset)))
            .chain(self.codex.iter().map(|(p, f)| (p.clone(), f.offset)))
            .collect();
        let saved = Saved {
            version: STATE_VERSION,
            counting_since: self.counting_since,
            saved_at: now,
            series: self
                .series
                .iter()
                .map(|(key, totals)| SavedSeries {
                    key: key.clone(),
                    totals: totals.clone(),
                })
                .collect(),
            offsets,
        };
        let bytes = serde_json::to_vec(&saved).map_err(|source| SessionCostError::Json {
            path: path.clone(),
            source,
        })?;
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        let temporary = path.with_extension("tmp");
        std::fs::write(&temporary, bytes).map_err(io)?;
        std::fs::rename(&temporary, path).map_err(io)
    }

    /// The counters and source gauges in Prometheus text format. Before the first pass no
    /// source gauge is written, so a reader sees the sources as absent rather than up.
    #[implements("FR-065-AC-5")]
    pub fn render(&self) -> String {
        let mut text = String::new();
        let label_set = |key: &SeriesKey| {
            format!(
                "program=\"{}\",ticket=\"{}\",role=\"{}\",model=\"{}\",harness=\"{}\"",
                escape(&key.program),
                escape(&key.ticket),
                key.role.as_str(),
                escape(&key.model),
                key.harness.as_str()
            )
        };
        let _ = writeln!(text, "# TYPE {TOKENS_METRIC} counter");
        for (key, totals) in &self.series {
            for kind in TokenKind::ALL {
                let _ = writeln!(
                    text,
                    "{TOKENS_METRIC}{{{},kind=\"{}\"}} {}",
                    label_set(key),
                    kind.as_str(),
                    totals.usage.get(kind)
                );
            }
        }
        for (name, value) in [
            (CALLS_METRIC, (|t: &Totals| t.calls) as fn(&Totals) -> u64),
            (DISPATCHES_METRIC, |t: &Totals| t.dispatches),
            (FIRST_CALL_METRIC, |t: &Totals| t.first_call_input),
        ] {
            let _ = writeln!(text, "# TYPE {name} counter");
            for (key, totals) in &self.series {
                let _ = writeln!(text, "{name}{{{}}} {}", label_set(key), value(totals));
            }
        }
        if !self.up.is_empty() {
            let _ = writeln!(text, "# TYPE {SOURCE_UP_METRIC} gauge");
            for (harness, up) in &self.up {
                let _ = writeln!(
                    text,
                    "{SOURCE_UP_METRIC}{{harness=\"{}\"}} {}",
                    harness.as_str(),
                    u8::from(*up)
                );
            }
            let _ = writeln!(text, "# TYPE {COUNTING_SINCE_METRIC} gauge");
            let _ = writeln!(text, "{COUNTING_SINCE_METRIC} {}", self.counting_since);
        }
        text
    }
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// Length and modification time in Unix seconds.
fn stat(path: &Path) -> Option<(u64, i64)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some((meta.len(), i64::try_from(modified).ok()?))
}

/// Calls `f` with the start offset and text of every complete line from `offset`, and returns
/// the offset after the last complete line. A trailing line without a newline is left for the
/// next read.
pub(super) fn for_each_line(
    path: &Path,
    offset: u64,
    mut f: impl FnMut(u64, &str),
) -> std::io::Result<u64> {
    let mut file = std::fs::File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut reader = BufReader::with_capacity(1 << 16, file);
    let mut position = offset;
    let mut buffer = Vec::new();
    loop {
        buffer.clear();
        let read = reader.read_until(b'\n', &mut buffer)?;
        if read == 0 || buffer.last() != Some(&b'\n') {
            break;
        }
        if let Ok(text) = std::str::from_utf8(&buffer[..read - 1]) {
            f(position, text);
        }
        position += read as u64;
    }
    Ok(position)
}
