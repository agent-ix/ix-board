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
    BORN_LABEL, CALLS_METRIC, COUNTING_SINCE_METRIC, Call, Counts, DISPATCHES_METRIC,
    FIRST_CALL_METRIC, Harness, MIN_RETENTION_SECS, RETENTION_METRIC, SOURCE_UP_METRIC, Seen,
    SeenRequest, SeriesKey, TOKENS_METRIC, TokenKind, TrackerKeys,
};

/// Version of the persisted collector state.
const STATE_VERSION: u32 = 2;

fn default_max_series() -> usize {
    4_000
}

fn default_down_hold_secs() -> u64 {
    900
}

fn default_retention_seconds() -> u64 {
    30 * 86_400
}

/// The exporter's `session_cost` object (FR-065).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionCostConfig {
    /// Persisted counters, read positions, request identity and counting start.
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
    /// Seconds a harness stays down after a pass that could not count every call, so a scrape
    /// sees it.
    #[serde(default = "default_down_hold_secs")]
    pub down_hold_secs: u64,
    /// Seconds a series that stopped growing, and a request id no longer seen, are kept; at
    /// least [`MIN_RETENTION_SECS`], and above any retro `cost.lookback` plus one day.
    #[serde(default = "default_retention_seconds")]
    pub retention_seconds: u64,
}

impl SessionCostConfig {
    /// Rejects a retention below [`MIN_RETENTION_SECS`]: a shorter one could drop a series a
    /// retro still reads.
    ///
    /// # Errors
    ///
    /// `retention_seconds` is below the minimum.
    #[implements("FR-065-AC-7")]
    pub fn validate(&self) -> Result<(), SessionCostError> {
        if self.retention_seconds < MIN_RETENTION_SECS {
            return Err(SessionCostError::Retention {
                found: self.retention_seconds,
            });
        }
        Ok(())
    }

    fn root(&self, harness: Harness) -> Option<PathBuf> {
        let configured = match harness {
            Harness::Claude => &self.claude_projects,
            Harness::Codex => &self.codex_sessions,
        };
        configured.clone().or_else(|| super::default_root(harness))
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
    /// The series retention is below the minimum.
    #[error(
        "session_cost.retention_seconds is {found}; it must be at least {MIN_RETENTION_SECS} so a series a retro reads is never dropped inside its range"
    )]
    Retention {
        /// Configured retention.
        found: u64,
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
    /// A durable record has an unsupported format.
    #[error("session cost records {path}: format {found:?} is not token-record/2")]
    RecordFormat {
        /// Record file.
        path: PathBuf,
        /// Format found.
        found: String,
    },
}

/// Accumulated counters of one label set.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Totals {
    pub(super) counts: Counts,
    grew_at: i64,
    /// When this series began counting; exported as the `born` label.
    born: i64,
}

/// Read position of one session file. It is kept while the file exists, whatever its age, so
/// a file that changes again is read on from where it was left.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Mark {
    /// Byte offset after the last line read.
    offset: u64,
    /// File identity (the inode on Unix); another identity at the same path is a replacement.
    id: u64,
    /// A Codex thread's id and tracker key, so a thread it spawns keeps the key after a
    /// restart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thread_key: Option<(String, String)>,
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
    #[serde(default)]
    host: Option<String>,
    counting_since: i64,
    saved_at: i64,
    series: Vec<SavedSeries>,
    files: BTreeMap<PathBuf, Mark>,
    seen: BTreeMap<String, SeenRequest>,
    down_until: BTreeMap<Harness, i64>,
}

#[derive(Deserialize)]
struct SavedVersion {
    version: u32,
}

/// How a file changed since its mark.
#[derive(Clone, Copy, Debug)]
enum Change {
    /// Same identity and length; `offset` is where reading stopped.
    Unchanged { offset: u64 },
    /// Longer; lines before `count_from` were read already.
    Grew { count_from: u64 },
    /// Not seen before and created after the collector started counting.
    New,
    /// Found by the first run, with no saved state: read for its request ids and thread keys,
    /// and nothing in it is counted.
    Baseline { len: u64 },
    /// Shorter than its mark, or replaced: nothing in it is counted, and the harness is held
    /// down because calls may have been lost.
    Reset { len: u64 },
}

/// Reads local session files and keeps per-ticket counters (FR-065).
pub struct Collector {
    config: SessionCostConfig,
    host: String,
    keys: TrackerKeys,
    retention_secs: i64,
    counting_since: i64,
    saved_at: Option<i64>,
    passes: u64,
    pub(super) series: BTreeMap<SeriesKey, Totals>,
    marks: BTreeMap<PathBuf, Mark>,
    seen: Seen,
    claude: BTreeMap<PathBuf, ClaudeSession>,
    codex: BTreeMap<PathBuf, CodexFile>,
    thread_keys: HashMap<String, String>,
    down_until: BTreeMap<Harness, i64>,
    up: BTreeMap<Harness, bool>,
}

impl Collector {
    /// Opens the collector, restoring counters, read positions, request identity and held
    /// source events from `state_path` when present.
    ///
    /// # Errors
    ///
    /// The retention is below the minimum, or the state file exists but cannot be read, is
    /// invalid, or has another version.
    #[implements("FR-065-AC-6")]
    pub fn open(
        config: SessionCostConfig,
        keys: TrackerKeys,
        now: i64,
    ) -> Result<Self, SessionCostError> {
        config.validate()?;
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
        let host = saved
            .as_ref()
            .and_then(|saved| saved.host.clone())
            .or_else(local_host)
            .unwrap_or_else(|| "unknown".to_owned());
        let mut collector = Self {
            retention_secs: i64::try_from(config.retention_seconds).unwrap_or(i64::MAX),
            config,
            host,
            keys,
            counting_since: now,
            saved_at: None,
            passes: 0,
            series: BTreeMap::new(),
            marks: BTreeMap::new(),
            seen: Seen::new(),
            claude: BTreeMap::new(),
            codex: BTreeMap::new(),
            thread_keys: HashMap::new(),
            down_until: BTreeMap::new(),
            up: BTreeMap::new(),
        };
        if let Some(saved) = saved {
            collector.counting_since = saved.counting_since;
            collector.saved_at = Some(saved.saved_at);
            collector.thread_keys = saved
                .files
                .values()
                .filter_map(|mark| mark.thread_key.clone())
                .collect();
            collector.marks = saved.files;
            collector.seen = saved.seen.into_iter().collect();
            collector.down_until = saved.down_until;
            collector.series = saved
                .series
                .into_iter()
                .map(|s| (s.key, s.totals))
                .collect();
        }
        Ok(collector)
    }

    /// Reads every session file that changed since its mark, adds the new calls, drops series
    /// and request ids not seen within the retention, holds a harness down after a pass that
    /// could not count every call, and saves the state.
    ///
    /// # Errors
    ///
    /// The state file cannot be written. Source failures mark the harness down instead.
    #[implements("FR-065-AC-1", "FR-065-AC-5", "FR-065-AC-6", "FR-065-AC-16")]
    pub fn pass(&mut self, now: i64) -> Result<(), SessionCostError> {
        let oldest = now.saturating_sub(self.retention_secs);
        let mut calls = Vec::new();
        let claude_ok = self.read_claude(now, oldest, &mut calls);
        let codex_ok = self.read_codex(oldest, &mut calls);
        let mut complete =
            BTreeMap::from([(Harness::Claude, claude_ok), (Harness::Codex, codex_ok)]);
        for call in calls {
            let harness = call.key.harness;
            if !self.add(call, now) {
                complete.insert(harness, false);
            }
        }
        // A series leaving the retention is appended to the durable record first; if that
        // fails the series stays and the pass fails.
        let expired: Vec<TokenRecord> = self
            .series
            .iter()
            .filter(|(_, totals)| totals.grew_at < oldest)
            .map(|(key, totals)| TokenRecord::of(key, totals, &self.host))
            .collect();
        self.append_records(&expired)?;
        self.series.retain(|_, totals| totals.grew_at >= oldest);
        self.seen.retain(|_, request| request.at >= oldest);
        let hold = i64::try_from(self.config.down_hold_secs).unwrap_or(i64::MAX);
        for (harness, complete) in complete {
            if !complete {
                self.down_until.insert(harness, now.saturating_add(hold));
            }
            let held = self
                .down_until
                .get(&harness)
                .is_some_and(|until| now < *until);
            self.up.insert(harness, complete && !held);
        }
        self.down_until.retain(|_, until| now < *until);
        self.passes += 1;
        self.save(now)
    }

    fn add(&mut self, call: Call, now: i64) -> bool {
        if !self.series.contains_key(&call.key) && self.series.len() >= self.config.max_series {
            return false;
        }
        let totals = self
            .series
            .entry(call.key.clone())
            .or_insert_with(|| Totals {
                born: now,
                ..Totals::default()
            });
        totals.counts.add(&call);
        totals.grew_at = now;
        true
    }

    /// How `path` changed since its mark. On the first run, with no saved state, a file is a
    /// baseline: read to its end and not counted.
    fn change(&mut self, path: &Path, len: u64, id: u64) -> Change {
        match self.marks.get(path) {
            Some(mark) if mark.id != id || len < mark.offset => Change::Reset { len },
            Some(mark) if len == mark.offset => Change::Unchanged {
                offset: mark.offset,
            },
            Some(mark) => Change::Grew {
                count_from: mark.offset,
            },
            // Every file seen since counting began has a mark, so a file without one is new;
            // only the first run, with no state, starts the files it finds at their end.
            None if self.passes > 0 || self.saved_at.is_some() => Change::New,
            None => {
                // Marked at its end first, so a baseline read that fails never leaves the file
                // to be counted from its start later.
                self.marks.insert(
                    path.to_owned(),
                    Mark {
                        offset: len,
                        id,
                        thread_key: None,
                    },
                );
                Change::Baseline { len }
            }
        }
    }

    /// Drops the marks of files under `root` that no longer exist.
    fn prune_marks(&mut self, root: &Path, present: &std::collections::BTreeSet<PathBuf>) {
        self.marks
            .retain(|path, _| !path.starts_with(root) || present.contains(path));
    }

    fn read_claude(&mut self, now: i64, oldest: i64, calls: &mut Vec<Call>) -> bool {
        let Some(root) = self.config.root(Harness::Claude) else {
            return false;
        };
        let Ok(sessions) = list_sessions(&root) else {
            return false;
        };
        let mut complete = true;
        let mut present = std::collections::BTreeSet::new();
        let mut loaded = BTreeMap::new();
        for (key, paths) in sessions {
            let files: Vec<(PathBuf, bool)> = paths
                .main
                .into_iter()
                .map(|p| (p, true))
                .chain(paths.subagents.into_iter().map(|p| (p, false)))
                .collect();
            let mut changes = Vec::new();
            let mut recent = false;
            for (path, main) in files {
                present.insert(path.clone());
                let Some((len, modified, id)) = stat(&path) else {
                    complete = false;
                    continue;
                };
                let change = self.change(&path, len, id);
                complete &= !matches!(change, Change::Reset { .. });
                recent |= modified >= oldest;
                changes.push((path, main, id, change));
            }
            let session = self.claude.remove(&key);
            if changes
                .iter()
                .all(|(.., change)| matches!(change, Change::Unchanged { .. }))
            {
                if recent && let Some(session) = session {
                    loaded.insert(key, session);
                }
                continue;
            }
            // A session not in memory is replayed from the start of every file, so subagents
            // keep the main session's key and request ownership is rebuilt.
            let mut session = session.unwrap_or_default();
            for (path, main, _, change) in &changes {
                match *change {
                    Change::Reset { len } | Change::Baseline { len } => {
                        session.track(path, *main, len);
                    }
                    _ if session.tracks(path) => {}
                    Change::New => session.track(path, *main, 0),
                    Change::Grew { count_from } => session.track(path, *main, count_from),
                    Change::Unchanged { offset } => session.track(path, *main, offset),
                }
            }
            if session
                .read(&self.keys, &mut self.seen, (now, oldest), calls)
                .is_err()
            {
                // The marks stay where they were and the session is replayed next pass; the
                // calls already taken are its own requests then and are not taken again.
                complete = false;
                continue;
            }
            for (path, _, id, _) in &changes {
                if let Some(offset) = session.offset(path) {
                    self.marks.insert(
                        path.clone(),
                        Mark {
                            offset,
                            id: *id,
                            thread_key: None,
                        },
                    );
                }
            }
            loaded.insert(key, session);
        }
        self.claude = loaded;
        self.prune_marks(&root, &present);
        complete
    }

    fn read_codex(&mut self, oldest: i64, calls: &mut Vec<Call>) -> bool {
        let Some(root) = self.config.root(Harness::Codex) else {
            return false;
        };
        let Ok(paths) = list_rollouts(&root) else {
            return false;
        };
        let mut complete = true;
        let mut present = std::collections::BTreeSet::new();
        let mut loaded = BTreeMap::new();
        for path in paths {
            present.insert(path.clone());
            let Some((len, modified, id)) = stat(&path) else {
                complete = false;
                continue;
            };
            let change = self.change(&path, len, id);
            let file = self.codex.remove(&path);
            let mut file = match change {
                Change::Unchanged { .. } => {
                    if modified >= oldest
                        && let Some(file) = file
                    {
                        loaded.insert(path, file);
                    }
                    continue;
                }
                Change::Reset { len } => {
                    complete = false;
                    CodexFile::new(len)
                }
                Change::Grew { count_from } => file.unwrap_or_else(|| CodexFile::new(count_from)),
                Change::New => file.unwrap_or_else(|| CodexFile::new(0)),
                Change::Baseline { len } => CodexFile::new(len),
            };
            if file
                .read(&path, &self.keys, &mut self.thread_keys, calls)
                .is_err()
            {
                complete = false;
            } else {
                self.marks.insert(
                    path.clone(),
                    Mark {
                        offset: file.offset,
                        id,
                        thread_key: file.thread_key(),
                    },
                );
            }
            loaded.insert(path, file);
        }
        self.codex = loaded;
        self.prune_marks(&root, &present);
        complete
    }

    /// Where expired series are kept: beside the state file, `<state stem>.records.jsonl`.
    pub fn records_path(&self) -> PathBuf {
        records_path(&self.config.state_path)
    }

    /// Appends records to the durable file, one JSON line each.
    #[implements("FR-065-AC-16")]
    pub(super) fn append_records(&self, records: &[TokenRecord]) -> Result<(), SessionCostError> {
        use std::io::Write as _;
        if records.is_empty() {
            return Ok(());
        }
        let path = self.records_path();
        let io = |source| SessionCostError::Io {
            path: path.clone(),
            source,
        };
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        let mut text = String::new();
        for record in records {
            let line = serde_json::to_string(record).map_err(|source| SessionCostError::Json {
                path: path.clone(),
                source,
            })?;
            text.push_str(&line);
            text.push('\n');
        }
        // A crash mid-write can leave a last line with no newline; end it so the new records
        // start on their own line.
        let torn = std::fs::read(&path)
            .map(|bytes| bytes.last().is_some_and(|b| *b != b'\n'))
            .unwrap_or(false);
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(io)?;
        if torn {
            text.insert(0, '\n');
        }
        file.write_all(text.as_bytes()).map_err(io)?;
        file.sync_data().map_err(io)
    }

    fn save(&self, now: i64) -> Result<(), SessionCostError> {
        let path = &self.config.state_path;
        let io = |source| SessionCostError::Io {
            path: path.clone(),
            source,
        };
        let saved = Saved {
            version: STATE_VERSION,
            host: Some(self.host.clone()),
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
            files: self.marks.clone(),
            seen: self
                .seen
                .iter()
                .map(|(id, request)| (id.clone(), *request))
                .collect(),
            down_until: self.down_until.clone(),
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
        let label_set = |key: &SeriesKey, totals: &Totals| {
            format!(
                "key=\"{}\",ticket=\"{}\",role=\"{}\",model=\"{}\",harness=\"{}\",{BORN_LABEL}=\"{}\"",
                escape(&key.key),
                escape(&key.ticket),
                key.role.as_str(),
                escape(&key.model),
                key.harness.as_str(),
                totals.born
            )
        };
        let _ = writeln!(text, "# TYPE {TOKENS_METRIC} counter");
        for (key, totals) in &self.series {
            for kind in TokenKind::ALL {
                let _ = writeln!(
                    text,
                    "{TOKENS_METRIC}{{{},kind=\"{}\"}} {}",
                    label_set(key, totals),
                    kind.as_str(),
                    totals.counts.usage.get(kind)
                );
            }
        }
        for (name, value) in [
            (
                CALLS_METRIC,
                (|t: &Totals| t.counts.calls) as fn(&Totals) -> u64,
            ),
            (DISPATCHES_METRIC, |t: &Totals| t.counts.dispatches),
            (FIRST_CALL_METRIC, |t: &Totals| t.counts.first_call_input),
        ] {
            let _ = writeln!(text, "# TYPE {name} counter");
            for (key, totals) in &self.series {
                let _ = writeln!(
                    text,
                    "{name}{{{}}} {}",
                    label_set(key, totals),
                    value(totals)
                );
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
            let _ = writeln!(text, "# TYPE {RETENTION_METRIC} gauge");
            let _ = writeln!(text, "{RETENTION_METRIC} {}", self.retention_secs);
        }
        text
    }
}

/// The durable record of one series that left the collector's retention: the tokens a ticket,
/// role and model used, kept after Prometheus and the collector state forget them.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TokenRecord {
    /// Contract version.
    pub format: String,
    /// Host whose local sessions were collected.
    pub host: String,
    /// Tickets served by this series; empty for unattributed usage.
    pub tickets: Vec<String>,
    /// The series labels.
    pub series: SeriesKey,
    /// Tokens by kind, model calls and dispatches.
    pub counts: Counts,
    /// Unix second the series began counting.
    pub born: i64,
    /// Unix second of the last pass in which the series grew.
    pub last_grew: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyTokenRecord {
    series: SeriesKey,
    counts: Counts,
    born: i64,
    last_grew: i64,
}

impl From<LegacyTokenRecord> for TokenRecord {
    fn from(record: LegacyTokenRecord) -> Self {
        Self {
            format: "token-record/2".to_owned(),
            host: "unknown".to_owned(),
            tickets: if record.series.ticket.is_empty() {
                Vec::new()
            } else {
                vec![record.series.ticket.clone()]
            },
            series: record.series,
            counts: record.counts,
            born: record.born,
            last_grew: record.last_grew,
        }
    }
}

impl TokenRecord {
    /// Exact fields accepted by the `token-record/2` line reader.
    pub(crate) const FIELDS: &'static [&'static str] = &[
        "format",
        "host",
        "tickets",
        "series",
        "counts",
        "born",
        "last_grew",
    ];
}

impl TokenRecord {
    fn of(key: &SeriesKey, totals: &Totals, host: &str) -> Self {
        Self {
            format: "token-record/2".to_owned(),
            host: host.to_owned(),
            tickets: if key.ticket.is_empty() {
                Vec::new()
            } else {
                vec![key.ticket.clone()]
            },
            series: key.clone(),
            counts: totals.counts.clone(),
            born: totals.born,
            last_grew: totals.grew_at,
        }
    }
}

fn records_path(state_path: &Path) -> PathBuf {
    state_path.with_extension("records.jsonl")
}

/// Reads the durable token records next to a collector state file. A series life (its labels and
/// `born`) written twice, after a crash between the append and the state save, is returned once,
/// with the later record; a line torn by a crash is skipped.
///
/// # Errors
///
/// The file exists but cannot be read.
#[implements("FR-065-AC-16")]
pub fn read_token_records(state_path: &Path) -> Result<Vec<TokenRecord>, SessionCostError> {
    let path = records_path(state_path);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(SessionCostError::Io { path, source }),
    };
    let mut records: Vec<TokenRecord> = Vec::new();
    let mut at: HashMap<(String, SeriesKey, i64), usize> = HashMap::new();
    let terminated = text.ends_with('\n');
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let value = match serde_json::from_str::<serde_json::Value>(line) {
            Ok(value) => value,
            Err(_) if !terminated && index + 1 == lines.len() => {
                continue;
            }
            Err(source) => {
                return Err(SessionCostError::Json {
                    path: path.clone(),
                    source,
                });
            }
        };
        let has_format = value.get("format").is_some();
        let parsed = if has_format {
            serde_json::from_value::<TokenRecord>(value)
        } else {
            serde_json::from_value::<LegacyTokenRecord>(value).map(TokenRecord::from)
        };
        let record = parsed.map_err(|source| SessionCostError::Json {
            path: path.clone(),
            source,
        })?;
        if record.format != "token-record/2" {
            return Err(SessionCostError::RecordFormat {
                path: path.clone(),
                found: record.format,
            });
        }
        let key = (record.host.clone(), record.series.clone(), record.born);
        match at.get(&key) {
            // The same series life written again after it grew: the later record holds more.
            Some(&index) if records[index].last_grew < record.last_grew => records[index] = record,
            Some(_) => {}
            None => {
                at.insert(key, records.len());
                records.push(record);
            }
        }
    }
    Ok(records)
}

/// Reads the live series a collector state file holds, as the records they become when they
/// leave retention. A series life read here and later in the durable records has the same labels
/// and `born`, so a reader that keys on both counts it once. A missing or empty file holds none.
///
/// # Errors
///
/// The file exists but cannot be read, is invalid, or has another version.
#[implements("FR-065-AC-16")]
pub fn read_token_state(state_path: &Path) -> Result<Vec<TokenRecord>, SessionCostError> {
    let bytes = match std::fs::read(state_path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => {
            return Err(SessionCostError::Io {
                path: state_path.to_path_buf(),
                source,
            });
        }
    };
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(Vec::new());
    }
    let json = |source| SessionCostError::Json {
        path: state_path.to_path_buf(),
        source,
    };
    let version: SavedVersion = serde_json::from_slice(&bytes).map_err(json)?;
    if version.version != STATE_VERSION {
        return Err(SessionCostError::Version {
            path: state_path.to_path_buf(),
            found: version.version,
        });
    }
    let saved: Saved = serde_json::from_slice(&bytes).map_err(json)?;
    let host = saved_host(&saved);
    Ok(saved
        .series
        .iter()
        .map(|series| TokenRecord::of(&series.key, &series.totals, &host))
        .collect())
}

fn saved_host(saved: &Saved) -> String {
    saved
        .host
        .clone()
        .or_else(local_host)
        .unwrap_or_else(|| "unknown".to_owned())
}

fn local_host() -> Option<String> {
    let configured = std::env::var("IX_BOARD_HOST").ok();
    let hostname = std::env::var("HOSTNAME").ok();
    #[cfg(unix)]
    let system = Some(
        rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned(),
    );
    #[cfg(not(unix))]
    let system: Option<String> = None;
    [configured, hostname, system]
        .into_iter()
        .flatten()
        .find_map(|name| {
            let label = name
                .split('.')
                .next()
                .unwrap_or_default()
                .trim()
                .to_lowercase();
            (!label.is_empty()).then_some(label)
        })
}

fn escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

/// Length, modification time in Unix seconds, and file identity (the inode on Unix, 0
/// elsewhere).
pub(super) fn stat(path: &Path) -> Option<(u64, i64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    #[cfg(unix)]
    let id = std::os::unix::fs::MetadataExt::ino(&meta);
    #[cfg(not(unix))]
    let id = 0;
    Some((meta.len(), i64::try_from(modified).ok()?, id))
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
