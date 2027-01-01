// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read-only bounded Rust collection, shared by local and remote probes.

use super::AgentsError;
#[cfg(unix)]
mod codex_cache;
#[cfg(all(test, unix))]
mod role_home_tests;
#[cfg(not(unix))]
mod codex_cache {
    use super::{Budget, Lifecycle};
    use std::path::{Path, PathBuf};

    pub(super) struct CodexTerminalCache;
    pub(super) struct FileStamp;

    impl FileStamp {
        pub(super) fn same_file(&self, _: &Self) -> bool {
            false
        }
    }

    impl CodexTerminalCache {
        pub(super) fn open(
            _: &Path,
            _: &str,
            _: Vec<PathBuf>,
            _: &Path,
            _: &mut Budget,
        ) -> Option<Self> {
            None
        }
        pub(super) fn get(&self, _: &Path, _: u64) -> Option<Lifecycle> {
            None
        }
        pub(super) fn snapshot(&self, _: &Path) -> Option<FileStamp> {
            None
        }
        pub(super) fn retain_current(&mut self, _: &[PathBuf]) {}
        pub(super) fn insert(&mut self, _: &Path, _: &FileStamp, _: &Lifecycle, _: u64) {}
        pub(super) fn ticket_binding(
            &self,
            _: &str,
            _: &str,
            _: &FileStamp,
        ) -> Option<(String, u64)> {
            None
        }
        pub(super) fn ticket_binding_matches_file(
            &self,
            _: &str,
            _: &str,
            _: &FileStamp,
        ) -> Option<bool> {
            None
        }
        pub(super) fn remember_ticket_binding(
            &mut self,
            _: &str,
            _: &str,
            _: &str,
            _: u64,
            _: &FileStamp,
        ) {
        }
        pub(super) fn forget_ticket_binding(&mut self, _: &str, _: &str) {}
        pub(super) fn save(&mut self, _: &mut Budget) {}
    }
}
mod request_ancestors;
mod role_homes;
mod worktree;
use super::harness::{Harness, HarnessKind, adapter_for};
use super::lifecycle::{
    AgentId, Availability, EvidenceSource, Lifecycle, WorkerObservation, WorkerRole, WorkerState,
};
use super::probe::{GitTimes, PaneProcess, Probe, ProbeRequest, SessionFiles, run};
use crate::fleet::contract::{Rule, rollout};
use ix_trace_rs::implements;
use memchr::memmem;
pub(crate) use request_ancestors::{CodexRequestRoot, codex_request_root};
pub(crate) use role_homes::RoleHomeScope;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Maximum bytes replayed per transcript, enforced before parsing.
const MAX_TRANSCRIPT: u64 = 64 * 1024 * 1024;
/// Aggregate file-byte budget for up to 128 lanes (64 MiB each), including retries.
/// Streaming replay keeps this I/O bound independent of resident memory.
const MAX_READ_BYTES: u64 = 8 * 1024 * 1024 * 1024;
/// Identity prepass is part of, and bounded separately within, the total budget.
const MAX_IDENTITY_READ_BYTES: u64 = 16 * 1024 * 1024;
/// Maximum discovered entries, pending directory paths and retained headers.
const MAX_FILES: usize = 20_000;
/// Maximum workers per requested graph.
const MAX_WORKERS: usize = 1024;

struct Budget {
    remaining: u64,
    record_limit: u64,
    deadline: Instant,
}
impl Budget {
    fn check(&self) -> Result<(), &'static str> {
        if Instant::now() >= self.deadline {
            Err("collection_timeout")
        } else {
            Ok(())
        }
    }
    fn take(&mut self, bytes: u64) -> Result<(), &'static str> {
        self.check()?;
        self.remaining = self
            .remaining
            .checked_sub(bytes)
            .ok_or("collection_byte_limit")?;
        Ok(())
    }
}
fn epoch_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| t.as_secs())
}
fn mtime(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|t| t.as_secs())
}
fn stamp(path: &Path) -> Result<(u64, SystemTime), &'static str> {
    let meta = fs::metadata(path).map_err(|_| "file_unreadable")?;
    Ok((
        meta.len(),
        meta.modified().map_err(|_| "file_time_unavailable")?,
    ))
}
// A deterministic retry seam: a sample returns None only when it changed while read.
fn retry_sample<T>(
    mut sample: impl FnMut() -> Result<Option<T>, &'static str>,
) -> Result<T, &'static str> {
    for _ in 0..2 {
        if let Some(value) = sample()? {
            return Ok(value);
        }
    }
    Err("file_changed_during_collection")
}
fn read_bytes(path: &Path, limit: u64, budget: &mut Budget) -> Result<Vec<u8>, &'static str> {
    retry_sample(|| {
        let before = stamp(path)?;
        if before.0 > limit {
            return Err("file_size_limit");
        }
        budget.check()?;
        let cap = (limit + 1).min(budget.remaining);
        if cap == 0 || before.0 > cap {
            return Err("collection_byte_limit");
        }
        let mut bytes = Vec::new();
        let result = File::open(path)
            .map_err(|_| "file_unreadable")?
            .take(cap)
            .read_to_end(&mut bytes);
        let read = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        budget.take(read)?;
        if before != stamp(path)? {
            return Ok(None);
        }
        result.map_err(|_| "file_unreadable")?;
        if read > limit {
            return Err("file_size_limit");
        }
        if cap < limit + 1 && read == cap && before.0 == 0 {
            return Err("collection_byte_limit");
        }
        Ok(Some(bytes))
    })
}
fn walk(root: &Path, availability: &mut Availability, budget: &Budget) -> Vec<PathBuf> {
    walk_limited(root, availability, budget, MAX_FILES)
}
fn walk_limited(
    root: &Path,
    availability: &mut Availability,
    budget: &Budget,
    mut max_entries: usize,
) -> Vec<PathBuf> {
    walk_source(root, availability, budget, &mut max_entries, |_| false)
}
fn walk_source(
    root: &Path,
    availability: &mut Availability,
    budget: &Budget,
    entries_left: &mut usize,
    is_known_alias: impl Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    let mut stack = vec![(root.to_owned(), 0)];
    let mut files = Vec::new();
    while let Some((dir, depth)) = stack.pop() {
        if budget.check().is_err() || depth > 16 {
            availability.missing("discovery_limit");
            break;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                availability.missing(if error.kind() == std::io::ErrorKind::NotFound {
                    "source_directory_missing"
                } else {
                    "source_directory_unreadable"
                });
                continue;
            }
        };
        for entry in entries {
            let Some(next) = entries_left.checked_sub(1) else {
                availability.missing("discovery_limit");
                return files;
            };
            *entries_left = next;
            let Ok(entry) = entry else {
                availability.missing("directory_entry_unreadable");
                continue;
            };
            let Ok(kind) = entry.file_type() else {
                availability.missing("file_type_unreadable");
                continue;
            };
            if kind.is_symlink() {
                if !is_known_alias(&entry.path()) {
                    availability.missing("symlink_source_unsupported");
                }
            } else if kind.is_dir() {
                stack.push((entry.path(), depth + 1));
            } else if kind.is_file() && entry.path().extension().is_some_and(|e| e == "jsonl") {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    files
}

#[implements("FR-018-AC-13", "FR-018-AC-20", "FR-057-AC-9")]
fn codex_paths(
    home: &Path,
    role_home: Option<&RoleHomeScope>,
    availability: &mut Availability,
    budget: &mut Budget,
    verified_roots: &mut Vec<PathBuf>,
) -> Vec<PathBuf> {
    let host_root = home.join(".codex/sessions");
    let mut remaining = MAX_FILES;
    let mut files = walk_source(&host_root, availability, budget, &mut remaining, |_| false);
    let Some(scope) = role_home else {
        return files;
    };
    let host_files = files.len();
    let canonical_host_root = host_root.canonicalize().ok();
    let roots = role_homes::session_roots(home, scope, availability, budget);
    verified_roots.extend(roots.iter().cloned());
    #[cfg(unix)]
    if !roots.is_empty()
        && fs::symlink_metadata(home.join(".codex"))
            .ok()
            .zip(fs::symlink_metadata(&host_root).ok())
            .zip(fs::metadata(home).ok())
            .is_some_and(|((codex, sessions), owner)| {
                use std::os::unix::fs::MetadataExt;
                codex.is_dir()
                    && sessions.is_dir()
                    && codex.uid() == owner.uid()
                    && sessions.uid() == owner.uid()
                    && codex.mode() & 0o002 == 0
                    && sessions.mode() & 0o002 == 0
            })
        && let Some(root) = canonical_host_root.clone()
    {
        verified_roots.push(root);
    }
    for root in roots {
        let known_alias = |path: &Path| {
            let Ok(relative) = path.strip_prefix(&root) else {
                return false;
            };
            // The generator links the exact host rollout at the same relative path.
            // Read the host copy once and never follow the role home's symlink.
            let expected = host_root.join(relative);
            files[..host_files].binary_search(&expected).is_ok()
                && fs::read_link(path).is_ok_and(|target| {
                    target == expected
                        || canonical_host_root
                            .as_ref()
                            .is_some_and(|canonical| target == canonical.join(relative))
                })
        };
        let extra = walk_source(&root, availability, budget, &mut remaining, known_alias);
        files.extend(extra);
    }
    files
}

/// Discover the exact thread and direct children using the same alias and
/// ancestry rules as the live native probe.
#[cfg(target_os = "linux")]
pub(super) fn evaluation_rollouts(
    home: &Path,
    scope: &RoleHomeScope,
    session: &str,
    children_requested: bool,
) -> Result<(PathBuf, Vec<PathBuf>), &'static str> {
    let mut availability = Availability::available();
    let mut budget = Budget {
        remaining: MAX_IDENTITY_READ_BYTES,
        record_limit: 4 * 1024 * 1024,
        deadline: Instant::now() + Duration::from_secs(6),
    };
    let adapter = adapter_for("codex").ok_or("Codex parser unavailable")?;
    let mut parent = None;
    let mut children = BTreeMap::new();
    let paths = codex_paths(
        home,
        Some(scope),
        &mut availability,
        &mut budget,
        &mut Vec::new(),
    );
    let filename_suffix = format!("-{session}.jsonl");
    for path in paths {
        budget.check()?;
        if !children_requested
            && !path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().ends_with(&filename_suffix))
        {
            continue;
        }
        if !matching_rollout_prefix(&path, session) {
            continue;
        }
        let header = match read_header(&path, adapter, &mut budget) {
            Ok(header) => header,
            Err("header_empty") => continue,
            Err(reason) => return Err(reason),
        };
        let Some((id, linked_parent)) = header.identity else {
            continue;
        };
        if id.0 == session && linked_parent.is_none() {
            if parent.replace(path).is_some() {
                return Err("multiple native rollout files claim the same parent session");
            }
        } else if linked_parent.is_some_and(|id| id.0 == session)
            && children.insert(id, path).is_some()
        {
            return Err("multiple rollout files claim the same native child session");
        }
    }
    if !availability.complete || !availability.reasons.is_empty() {
        return Err("native rollout discovery was incomplete");
    }
    Ok((
        parent.ok_or("verified Codex session has no matching native rollout")?,
        children.into_values().collect(),
    ))
}

/// Reuse the established Codex tail collector for one already verified parent.
#[cfg(target_os = "linux")]
pub(super) fn evaluation_interval(
    path: &Path,
    session: &str,
    governed_children: bool,
) -> Result<Probe, &'static str> {
    let started_at = epoch_now();
    let mut budget = Budget {
        remaining: MAX_TRANSCRIPT,
        record_limit: 16 * 1024 * 1024,
        deadline: Instant::now() + Duration::from_secs(5),
    };
    let adapter = if governed_children {
        super::harness::governed_codex()
    } else {
        adapter_for("codex").ok_or("Codex parser unavailable")?
    };
    let parent_lifecycle = read_transcript_tail(path, adapter, &mut budget)?;
    if !matches!(&parent_lifecycle.identity, Some((id, None)) if id.0 == session) {
        return Err("native interval belongs to a different parent session");
    }
    let finished_at = epoch_now();
    Ok(Probe {
        now: finished_at,
        started_at,
        finished_at,
        sessions: [(
            session.to_owned(),
            SessionFiles {
                parent_lifecycle,
                transcript_availability: Availability::available(),
                ..SessionFiles::default()
            },
        )]
        .into_iter()
        .collect(),
        ..Probe::default()
    })
}

#[cfg(target_os = "linux")]
fn matching_rollout_prefix(path: &Path, session: &str) -> bool {
    let parent_filename = format!("-{session}.jsonl");
    if path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().ends_with(&parent_filename))
    {
        return true;
    }
    // Stock Codex writes session and parent IDs near the start of session_meta,
    // ahead of its potentially large instructions. Read full, verified headers
    // only for candidates to avoid exhausting the identity budget on other lanes.
    let mut prefix = Vec::new();
    File::open(path)
        .and_then(|file| file.take(2048).read_to_end(&mut prefix))
        .is_ok()
        && memmem::find(
            &prefix[..prefix
                .iter()
                .position(|byte| *byte == b'\n')
                .unwrap_or(prefix.len())],
            session.as_bytes(),
        )
        .is_some()
}
#[implements("FR-018-AC-20")]
fn first_record(path: &Path, budget: &mut Budget) -> Result<Value, &'static str> {
    retry_sample(|| {
        let before = stamp(path)?;
        budget.check()?;
        let cap = (budget.record_limit + 1).min(budget.remaining);
        if cap == 0 {
            return Err("collection_byte_limit");
        }
        let file = File::open(path).map_err(|_| "header_unreadable")?;
        let mut reader = BufReader::new(file.take(cap));
        let mut bytes = Vec::new();
        let result = reader.read_until(b'\n', &mut bytes);
        // Charge physical buffered reads, including bytes read past the newline.
        let read = cap - reader.into_inner().limit();
        budget.take(read)?;
        if before != stamp(path)? {
            return Ok(None);
        }
        result.map_err(|_| "header_unreadable")?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > budget.record_limit {
            return Err("header_size_limit");
        }
        if cap < budget.record_limit + 1 && bytes.last() != Some(&b'\n') && before.0 > cap {
            return Err("collection_byte_limit");
        }
        if bytes.is_empty() {
            return Err("header_empty");
        }
        let value = serde_json::from_slice(&bytes).map_err(|_| "header_malformed")?;
        Ok(Some(value))
    })
}
fn read_header(
    path: &Path,
    adapter: &dyn Harness,
    budget: &mut Budget,
) -> Result<Lifecycle, &'static str> {
    let value = first_record(path, budget)?;
    if value["type"] != "session_meta" {
        return Err("unsupported_header");
    }
    let mut life = Lifecycle::default();
    adapter.observe_record(&value, &mut life);
    // Full headers, instructions and prompts are dropped here.
    Ok(life)
}
fn claude_identity(path: &Path, budget: &mut Budget) -> Result<Lifecycle, &'static str> {
    let value = first_record(path, budget)?;
    let id = |key: &str| {
        value[key]
            .as_str()
            .filter(|id| id.len() <= 512)
            .map(|id| AgentId(id.into()))
    };
    Ok(Lifecycle {
        record_agent_id: id("agentId"),
        root_session_id: id("sessionId"),
        ..Lifecycle::default()
    })
}
/// Bytes read per backward step when looking for the latest turn start.
const TAIL_WINDOW: u64 = 1024 * 1024;
fn starts_turn(line: &[u8]) -> bool {
    if memmem::find(line, b"task_started").is_none()
        && memmem::find(line, b"turn_started").is_none()
    {
        return false;
    }
    serde_json::from_slice::<Value>(line).is_ok_and(|value| {
        value["type"] == "event_msg"
            && matches!(
                value["payload"]["type"].as_str(),
                Some("task_started" | "turn_started")
            )
    })
}

#[cfg(test)]
mod turn_marker_tests {
    use super::starts_turn;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-018-AC-20", "FR-053-AC-6")]
    fn optimized_turn_marker_prefilter_keeps_json_record_semantics() {
        assert!(starts_turn(
            br#"{"type":"event_msg","payload":{"type":"task_started"}}"#
        ));
        assert!(starts_turn(
            br#"{"type":"event_msg","payload":{"type":"turn_started"}}"#
        ));
        assert!(!starts_turn(
            br#"{"type":"event_msg","payload":{"type":"other","text":"task_started"}}"#
        ));
        assert!(!starts_turn(b"not json task_started"));
    }
}

/// The records from the latest turn start to the end of the file, as the scanned chunks.
struct TailRegion {
    /// File offset of the first record, a record boundary.
    offset: u64,
    /// Scanned chunks, earliest last so they can be popped and freed in order.
    chunks: Vec<Vec<u8>>,
    /// Bytes of the earliest chunk that precede the first record.
    skip: usize,
}

#[implements("FR-053-AC-6")]
fn observe_codex_contract(
    contract: &mut Result<rollout::Accumulator, Rule>,
    index: usize,
    record: &Value,
) {
    if let Ok(accumulator) = contract
        && let Err(violation) = accumulator.observe(index, record)
    {
        *contract = Err(violation.rule);
    }
}

#[implements("FR-053-AC-6")]
fn retain_contract_violation(lifecycle: &mut Lifecycle, rule: Rule, index: usize) {
    if !lifecycle.issues.iter().any(|issue| issue == rule.as_str()) {
        lifecycle.issues.truncate(31);
        let index = index.min(lifecycle.issues.len());
        lifecycle.issues.insert(index, rule.as_str().into());
    }
}

/// Scans backward once over each byte for the latest turn start.
///
/// The bytes read are kept, so the forward replay needs no second read and each
/// byte is charged once. When the whole file is covered without a turn start the
/// region is the whole file. Fails when the tail scan budget is exhausted
/// without finding one.
#[implements("FR-018-AC-20")]
fn read_tail_region(
    path: &Path,
    extent: u64,
    budget: &mut Budget,
) -> Result<TailRegion, &'static str> {
    use std::io::Seek;
    let mut file = File::open(path).map_err(|_| "transcript_unreadable")?;
    let floor = extent.saturating_sub(MAX_TRANSCRIPT - budget.record_limit - 2);
    let mut pos = extent;
    // Chunks hold [start, pos) for each step, latest first. Each is sized exactly, so they
    // total at most the tail scan budget; the replay frees them as it goes.
    let mut chunks: Vec<Vec<u8>> = Vec::new();
    // Head of the line that begins at `pos`, kept until its start is read.
    let mut carry: Vec<u8> = Vec::new();
    loop {
        let start = pos.saturating_sub(TAIL_WINDOW).max(floor);
        // Only the last step needs a look-behind byte, to tell whether `floor` is a boundary.
        let last = start == floor;
        let from = if last { start.saturating_sub(1) } else { start };
        budget.take(pos - from)?;
        file.seek(std::io::SeekFrom::Start(from))
            .map_err(|_| "transcript_unreadable")?;
        let len = usize::try_from(pos - from).map_err(|_| "transcript_size_limit")?;
        let mut buf = vec![0; len];
        file.read_exact(&mut buf)
            .map_err(|_| "transcript_unreadable")?;
        let skip = usize::try_from(start - from).unwrap_or(0);
        chunks.push(buf[skip..].to_vec());
        buf.extend_from_slice(&carry);
        let first_newline = |from_index: usize| {
            buf[from_index..]
                .iter()
                .position(|b| *b == b'\n')
                .map(|at| at + from_index)
        };
        // Index in `buf` where the first complete line begins.
        let line_begin = if start == 0 {
            Some(0)
        } else if last && skip == 1 && buf[0] == b'\n' {
            Some(1)
        } else {
            first_newline(skip).map(|at| at + 1)
        };
        let Some(line_begin) = line_begin else {
            if u64::try_from(buf.len()).unwrap_or(u64::MAX) > budget.record_limit {
                return Err("record_size_limit");
            }
            if last {
                return Err("lifecycle_not_found_within_limit");
            }
            carry = buf.split_off(skip);
            pos = start;
            continue;
        };
        let mut offset = line_begin;
        let mut latest = None;
        for line in buf[line_begin..].split_inclusive(|b| *b == b'\n') {
            if u64::try_from(line.len()).unwrap_or(u64::MAX) > budget.record_limit {
                return Err("record_size_limit");
            }
            if starts_turn(line) {
                latest = Some(offset);
            }
            offset += line.len();
        }
        let found = match latest {
            Some(at) => Some(from + at as u64),
            None if start == 0 => Some(0),
            None => None,
        };
        if let Some(found) = found {
            return Ok(TailRegion {
                offset: found,
                chunks,
                skip: usize::try_from(found - start).unwrap_or(0),
            });
        }
        if last {
            return Err("lifecycle_not_found_within_limit");
        }
        // The unprocessed head of this step belongs to the next one.
        carry = buf[skip..line_begin].to_vec();
        pos = start;
    }
}

/// Replays the region's records chunk by chunk, freeing each chunk once replayed.
///
/// Memory stays at the scanned region: nothing is concatenated, and a record that
/// spans chunks is joined in `pending`, which holds at most the configured record limit bytes.
#[implements("FR-018-AC-20", "FR-018-AC-28", "FR-053-AC-6")]
fn replay_region(
    mut region: TailRegion,
    adapter: &dyn Harness,
    mut life: Lifecycle,
    budget: &Budget,
) -> Result<Lifecycle, &'static str> {
    let mut contract = Ok(rollout::Accumulator::new(rollout::Window::Tail));
    let report_at = life.issues.len();
    let mut index = 0;
    let mut observe = |line: &[u8]| -> Result<(), &'static str> {
        budget.check()?;
        index += 1;
        if line.iter().all(u8::is_ascii_whitespace) {
            return Ok(());
        }
        let value = serde_json::from_slice(line).map_err(|_| "malformed_transcript_record")?;
        observe_codex_contract(&mut contract, index - 1, &value);
        adapter.observe_record(&value, &mut life);
        Ok(())
    };
    let mut pending: Vec<u8> = Vec::new();
    let mut skip = region.skip;
    while let Some(chunk) = region.chunks.pop() {
        let mut data = &chunk[skip..];
        skip = 0;
        while let Some(end) = data.iter().position(|b| *b == b'\n') {
            if u64::try_from(pending.len() + end + 1).unwrap_or(u64::MAX) > budget.record_limit {
                return Err("record_size_limit");
            }
            if pending.is_empty() {
                observe(&data[..end])?;
            } else {
                pending.extend_from_slice(&data[..end]);
                observe(&pending)?;
                pending.clear();
            }
            data = &data[end + 1..];
        }
        pending.extend_from_slice(data);
        if u64::try_from(pending.len()).unwrap_or(u64::MAX) > budget.record_limit {
            return Err("record_size_limit");
        }
    }
    observe(&pending)?;
    if let Err(rule) = contract {
        retain_contract_violation(&mut life, rule, report_at);
    }
    Ok(life)
}

/// Reads the latest lifecycle state from the end of a transcript larger than
/// `MAX_TRANSCRIPT`.
///
/// The replay starts at the latest turn start and is seeded from the
/// `session_meta` header so identity and ancestry survive.
#[implements("FR-018-AC-20", "FR-053-AC-6")]
fn read_transcript_tail(
    path: &Path,
    adapter: &dyn Harness,
    budget: &mut Budget,
) -> Result<Lifecycle, &'static str> {
    retry_sample(|| {
        let before = stamp(path)?;
        let result = (|| {
            let region = read_tail_region(path, before.0, budget)?;
            let mut seed = Lifecycle::default();
            if region.offset > 0 {
                let header = first_record(path, budget)?;
                if header["type"] == "session_meta" {
                    adapter.observe_record(&header, &mut seed);
                }
            }
            replay_region(region, adapter, seed, budget)
        })();
        if before != stamp(path)? {
            return Ok(None);
        }
        result.map(Some)
    })
}
#[implements("FR-018-AC-20", "FR-053-AC-6")]
fn read_transcript(
    path: &Path,
    adapter: &dyn Harness,
    budget: &mut Budget,
) -> Result<Lifecycle, &'static str> {
    // A rollout within the replay limit is read whole, so earlier turns' spawns are kept.
    if adapter.kind() == HarnessKind::Codex && stamp(path)?.0 > MAX_TRANSCRIPT {
        return read_transcript_tail(path, adapter, budget);
    }
    retry_sample(|| {
        let before = stamp(path)?;
        if before.0 > MAX_TRANSCRIPT {
            return Err("transcript_size_limit");
        }
        budget.take(before.0.saturating_add(1))?;
        let file = File::open(path).map_err(|_| "transcript_unreadable")?;
        // Read the sampled extent. Appended bytes belong to the retry, rather
        // than consuming uncharged bytes or exposing a partial new record.
        let mut reader = BufReader::with_capacity(64 * 1024, file.take(before.0));
        let result = (|| {
            let mut life = Lifecycle::default();
            let mut codex_contract = (adapter.kind() == HarnessKind::Codex)
                .then(|| Ok(rollout::Accumulator::new(rollout::Window::Head)));
            let mut claude_text = Vec::new();
            let mut bytes = Vec::new();
            let mut index = 0;
            loop {
                budget.check()?;
                bytes.clear();
                let n = reader
                    .by_ref()
                    .take(budget.record_limit + 1)
                    .read_until(b'\n', &mut bytes)
                    .map_err(|_| "transcript_unreadable")?;
                if n == 0 {
                    break;
                }
                if u64::try_from(n).unwrap_or(u64::MAX) > budget.record_limit {
                    return Err("record_size_limit");
                }
                if bytes.iter().all(u8::is_ascii_whitespace) {
                    continue;
                }
                let value =
                    serde_json::from_slice(&bytes).map_err(|_| "malformed_transcript_record")?;
                if let Some(contract) = &mut codex_contract {
                    observe_codex_contract(contract, index, &value);
                } else {
                    claude_text.extend_from_slice(&bytes);
                }
                adapter.observe_record(&value, &mut life);
                index += 1;
            }
            let violation = match codex_contract {
                Some(contract) => contract.err(),
                None => {
                    let text = String::from_utf8(claude_text)
                        .map_err(|_| "malformed_transcript_record")?;
                    crate::fleet::contract::transcript::check(&text, rollout::Window::Head)
                        .err()
                        .map(|violation| violation.rule)
                }
            };
            if let Some(rule) = violation {
                let report_at = life.issues.len();
                retain_contract_violation(&mut life, rule, report_at);
            }
            Ok(life)
        })();
        if before != stamp(path)? {
            return Ok(None);
        }
        result.map(Some)
    })
}

/// Collects one bounded request against an explicit home, without changing files.
#[implements("FR-018-AC-30", "FR-018-AC-20")]
pub fn collect_probe(home: &Path, request: &ProbeRequest) -> Result<Probe, AgentsError> {
    collect_probe_for(home, request, Duration::from_secs(55), None)
}

#[implements("FR-018-AC-20", "FR-034-AC-25")]
pub(crate) fn collect_probe_for(
    home: &Path,
    request: &ProbeRequest,
    timeout: Duration,
    role_home: Option<&RoleHomeScope>,
) -> Result<Probe, AgentsError> {
    request.validate()?;
    let start = epoch_now();
    let mut probe = Probe {
        now: start,
        started_at: start,
        ..Probe::default()
    };
    let mut budget = Budget {
        record_limit: request.worker_record_limit_bytes,
        remaining: MAX_READ_BYTES,
        deadline: Instant::now() + timeout,
    };
    let mut claude_scan = Availability::available();
    let mut codex_scan = Availability::available();
    let mut verified_role_roots = Vec::new();
    let claude = if request
        .sessions
        .iter()
        .any(|q| q.kind == HarnessKind::Claude)
    {
        walk(&home.join(".claude/projects"), &mut claude_scan, &budget)
    } else {
        Vec::new()
    };
    let codex = if request
        .sessions
        .iter()
        .any(|q| q.kind == HarnessKind::Codex)
    {
        codex_paths(
            home,
            role_home,
            &mut codex_scan,
            &mut budget,
            &mut verified_role_roots,
        )
    } else {
        Vec::new()
    };
    let mut terminal_cache = role_home
        .filter(|_| !verified_role_roots.is_empty())
        .and_then(|scope| {
            codex_cache::CodexTerminalCache::open(
                &scope.role_home,
                &scope.lane,
                verified_role_roots,
                home,
                &mut budget,
            )
        });
    if let Some(cache) = &mut terminal_cache {
        cache.retain_current(&codex);
    }
    let mut headers = BTreeMap::new();
    let mut retained_workers = 0usize;
    if let Some(adapter) = adapter_for("codex") {
        for path in codex {
            if let Err(reason) = budget.check() {
                codex_scan.missing(reason);
                break;
            }
            let cached = terminal_cache
                .as_ref()
                .and_then(|cache| cache.get(&path, budget.record_limit));
            match cached
                .map(Ok)
                .unwrap_or_else(|| read_header(&path, adapter, &mut budget))
            {
                Ok(header) => {
                    headers.insert(path, header);
                }
                // An empty rollout has no identity or lifecycle records. Referenced
                // children and requested parents still require a matching transcript.
                Err("header_empty") => {}
                Err(reason) => codex_scan.missing(reason),
            }
        }
    }
    for query in &request.sessions {
        let mut files = SessionFiles::default();
        if let Err(reason) = budget.check() {
            files.lifecycle_availability.missing(reason);
            files.transcript_availability.missing(reason);
            probe.sessions.insert(query.session_id.clone(), files);
            continue;
        }
        let Some(adapter) = adapter_for(query.kind.as_str()) else {
            files.lifecycle_availability.missing("adapter_unsupported");
            files.transcript_availability.missing("adapter_unsupported");
            probe.sessions.insert(query.session_id.clone(), files);
            continue;
        };
        files.lifecycle_availability = match query.kind {
            HarnessKind::Claude => claude_scan.clone(),
            _ => codex_scan.clone(),
        };
        let candidates: Vec<_> = match query.kind {
            HarnessKind::Claude => claude
                .iter()
                .filter(|p| {
                    p.file_name().and_then(|s| s.to_str())
                        == Some(&format!("{}.jsonl", query.session_id))
                })
                .cloned()
                .collect(),
            _ => headers
                .iter()
                .filter(|(_, h)| {
                    h.identity
                        .as_ref()
                        .is_some_and(|(id, _)| id.0 == query.session_id)
                })
                .map(|(p, _)| p.clone())
                .collect(),
        };
        if candidates.len() != 1 {
            files
                .lifecycle_availability
                .missing("parent_transcript_missing_or_ambiguous");
            files
                .transcript_availability
                .missing("parent_transcript_missing_or_ambiguous");
        } else if let Some(parent) = candidates.first() {
            match read_transcript(parent, adapter, &mut budget) {
                Ok(life) => {
                    files.transcript_availability = Availability::available();
                    for issue in &life.issues {
                        files.transcript_availability.missing(issue.clone());
                    }
                    files.transcript_mtime = mtime(parent);
                    files.parent_lifecycle = life;
                }
                Err(reason) => {
                    files.transcript_availability.missing(reason);
                    files.lifecycle_availability.missing(reason);
                }
            }
            match query.kind {
                HarnessKind::Claude => {
                    collect_claude(parent, &query.session_id, adapter, &mut files, &mut budget)
                }
                _ => collect_codex(
                    &headers,
                    &query.session_id,
                    adapter,
                    &mut files,
                    &mut budget,
                    terminal_cache.as_mut(),
                ),
            }
            reconcile(&mut files, start, adapter.evidence_source());
        }
        let remaining = MAX_WORKERS.saturating_sub(retained_workers);
        if files.workers.len() > remaining {
            files.workers.truncate(remaining);
            files.child_mtimes.truncate(remaining);
            files
                .lifecycle_availability
                .missing("collection_worker_state_limit");
        }
        retained_workers += files.workers.len();
        // Correlation state has served its purpose. Wire only normalized results.
        files.parent_lifecycle.calls.clear();
        files.parent_lifecycle.expected_children.clear();
        files.parent_lifecycle.child_states.clear();
        files.parent_lifecycle.child_owners.clear();
        probe.sessions.insert(query.session_id.clone(), files);
    }
    collect_processes(&mut probe, &mut budget);
    for cwd in &request.cwds {
        let mut times = GitTimes::default();
        let mut coverage = Availability::available();
        if let Ok(text) = run(
            Command::new("git").args([
                "--no-optional-locks",
                "-C",
                cwd,
                "log",
                "-1",
                "--format=%ct",
            ]),
            None,
            budget.deadline.saturating_duration_since(Instant::now()),
        ) {
            times.last_commit = text.trim().parse().ok();
            if times.last_commit.is_none() {
                coverage.missing("git_commit_time_unavailable");
            }
        } else {
            coverage.missing("git_log_unavailable");
        }
        if let Ok(text) = run(
            Command::new("git").args([
                "--no-optional-locks",
                "-C",
                cwd,
                "status",
                "--porcelain=v1",
                "-z",
            ]),
            None,
            budget.deadline.saturating_duration_since(Instant::now()),
        ) {
            let mut paths = text.split('\0');
            while let Some(record) = paths.next() {
                if budget.check().is_err() {
                    coverage.missing("git_collection_timeout");
                    break;
                }
                if let Some(path) = record.get(3..) {
                    times.uncommitted = times
                        .uncommitted
                        .into_iter()
                        .chain(mtime(&Path::new(cwd).join(path)))
                        .max();
                    if record.starts_with('R') || record.starts_with('C') {
                        let _ = paths.next();
                    }
                }
            }
        } else {
            coverage.missing("git_status_unavailable");
        }
        probe.git_availability.insert(cwd.clone(), coverage);
        probe.git.insert(cwd.clone(), times);
    }
    if let Some(cache) = &mut terminal_cache {
        cache.save(&mut budget);
    }
    probe.finished_at = epoch_now();
    probe.now = probe.finished_at;
    Ok(probe)
}
#[derive(Deserialize)]
struct ClaudeMetadata {
    #[serde(rename = "agentType")]
    agent_type: Option<String>,
    #[serde(rename = "parentAgentId")]
    parent_agent_id: Option<String>,
    #[serde(rename = "spawnDepth")]
    spawn_depth: Option<u64>,
    #[serde(default)]
    finished: bool,
    #[serde(default, rename = "stoppedByUser")]
    stopped: bool,
}
#[implements("FR-057-AC-12")]
fn observation(
    id: AgentId,
    life: &Lifecycle,
    adapter: &dyn Harness,
    budget: &mut Budget,
    carried_binding: Option<(String, u64)>,
) -> WorkerObservation {
    let mut provenance = vec!["structured_transcript".into()];
    let active_codex = adapter.evidence_source() == EvidenceSource::Codex && life.state.is_active();
    if let Some(attribution) = worktree::attribution(&life.tool_directories, budget, active_codex) {
        provenance.extend(attribution.provenance());
        if let Some(start) = life.execution_started_at {
            provenance.push(format!("assignment_start:{start}"));
        }
    }
    if let Some((ticket, verified_at)) = carried_binding {
        provenance.push(format!("worktree_ticket:{ticket}"));
        provenance.push(format!("worktree_binding_carried_at:{verified_at}"));
    }
    WorkerObservation {
        id,
        parent_id: life.identity.as_ref().and_then(|(_, p)| p.clone()),
        agent_path: life.agent_path.clone(),
        declared_depth: life.declared_depth,
        role: life.role,
        state: life.state,
        last_activity_at: life.last_activity_at,
        state_changed_at: life.state_changed_at,
        timestamp_unavailable_reason: life
            .state_changed_at
            .is_none()
            .then(|| "lifecycle_timestamp_unavailable".into()),
        observed_at: epoch_now(),
        source: adapter.evidence_source(),
        provenance,
        descendants_complete: true,
        issues: life.issues.clone(),
    }
}
#[implements("FR-057-AC-12")]
fn codex_ticket_binding(
    id: &AgentId,
    life: &Lifecycle,
    mut cache: Option<&mut codex_cache::CodexTerminalCache>,
    file_stamp: Option<&codex_cache::FileStamp>,
    budget: &mut Budget,
) -> Option<(String, u64)> {
    let Some((child, Some(parent))) = life.identity.as_ref() else {
        return None;
    };
    if child != id {
        return None;
    }
    if !life.issues.is_empty() {
        return None;
    }
    if matches!(life.state, WorkerState::Completed | WorkerState::Stopped) {
        if let Some(cache) = cache {
            cache.forget_ticket_binding(&parent.0, &child.0);
        }
        return None;
    }
    if !life.state.is_active() {
        return None;
    }
    let rollout_replaced = cache
        .as_deref()
        .zip(file_stamp)
        .and_then(|(cache, stamp)| cache.ticket_binding_matches_file(&parent.0, &child.0, stamp))
        .is_some_and(|matches| !matches);
    match worktree::ticket_binding(
        &life.tool_directory_history,
        &crate::agents::lifecycle::ToolDirectoryGeneration {
            directories: life.tool_directories.clone(),
            directory_times: life.tool_directory_times.clone(),
        },
        !life.tool_directory_history_overflowed,
        budget,
    ) {
        worktree::TicketBindingEvidence::Verified {
            ticket,
            verified_at,
            carried,
        } if verified_at <= epoch_now() => {
            if carried && rollout_replaced {
                return None;
            }
            if let (Some(cache), Some(file_stamp)) = (cache.as_deref_mut(), file_stamp) {
                cache.remember_ticket_binding(
                    &parent.0,
                    &child.0,
                    &ticket,
                    verified_at,
                    file_stamp,
                );
            }
            carried.then_some((ticket, verified_at))
        }
        worktree::TicketBindingEvidence::Missing => cache
            .zip(file_stamp)
            .and_then(|(cache, file_stamp)| cache.ticket_binding(&parent.0, &child.0, file_stamp))
            .filter(|(_, verified_at)| *verified_at <= epoch_now()),
        worktree::TicketBindingEvidence::Conflict
        | worktree::TicketBindingEvidence::Verified { .. } => None,
    }
}

#[implements("FR-018-AC-20", "FR-057-AC-12")]
fn collect_claude(
    parent: &Path,
    root: &str,
    adapter: &dyn Harness,
    files: &mut SessionFiles,
    budget: &mut Budget,
) {
    let dir = parent.with_extension("").join("subagents");
    match fs::metadata(&dir) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(_) => {
            files
                .lifecycle_availability
                .missing("child_directory_unreadable");
            return;
        }
        Ok(_) => {}
    }
    let mut paths = walk(&dir, &mut files.lifecycle_availability, budget);
    if paths.len() > MAX_WORKERS {
        files.lifecycle_availability.missing("worker_limit");
        paths.truncate(MAX_WORKERS);
    }
    let mut candidates: Vec<_> = paths
        .into_iter()
        .map(|path| {
            let metadata =
                read_bytes(&path.with_extension("meta.json"), 65536, budget).and_then(|bytes| {
                    serde_json::from_slice::<ClaudeMetadata>(&bytes)
                        .map_err(|_| "metadata_unsupported")
                });
            (path, metadata)
        })
        .collect();
    let reserved = budget.remaining.min(MAX_IDENTITY_READ_BYTES);
    let mut identity_budget = Budget {
        record_limit: budget.record_limit,
        remaining: reserved,
        deadline: budget.deadline,
    };
    let mut candidates: Vec<_> = candidates
        .drain(..)
        .map(|(path, metadata)| {
            let identity = claude_identity(&path, &mut identity_budget);
            (path, metadata, identity)
        })
        .collect();
    budget.remaining = budget
        .remaining
        .saturating_sub(reserved - identity_budget.remaining);
    candidates.sort_by(|(a_path, a, _), (b_path, b, _)| {
        let terminal = |meta: &Result<ClaudeMetadata, &'static str>| {
            meta.as_ref()
                .is_ok_and(|meta| meta.finished || meta.stopped)
        };
        (terminal(a), a_path).cmp(&(terminal(b), b_path))
    });
    for (path, metadata, identity) in candidates {
        let Some(id) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("agent-"))
        else {
            continue;
        };
        if id.len() > 512 {
            files.lifecycle_availability.missing("identity_size_limit");
            continue;
        }
        let mut transcript_complete = true;
        let mut life = match read_transcript(&path, adapter, budget) {
            Ok(life) => life,
            Err(reason) => {
                transcript_complete = false;
                // Small identity evidence remains useful even when historical replay
                // cannot fit. It cannot prove the absence of later assignments.
                let mut life = identity.unwrap_or_default();
                life.issue(reason);
                life
            }
        };
        // The prepass only orders work. Re-read authoritative metadata after
        // the transcript so a completion during collection is not missed.
        let metadata =
            match read_bytes(&path.with_extension("meta.json"), 65536, budget).and_then(|bytes| {
                serde_json::from_slice::<ClaudeMetadata>(&bytes).map_err(|_| "metadata_unsupported")
            }) {
                Ok(fresh) => Ok(fresh),
                Err(reason) => {
                    life.issue(reason);
                    metadata
                }
            };
        merge_parent_facts(files, &life);
        let mut worker = observation(AgentId(id.into()), &life, adapter, budget, None);
        worker.descendants_complete = transcript_complete;
        if !transcript_complete {
            worker.provenance = vec!["identity_header".into()];
        }
        if life
            .record_agent_id
            .as_ref()
            .is_none_or(|actual| actual.0 != id)
            || life
                .root_session_id
                .as_ref()
                .is_none_or(|actual| actual.0 != root)
        {
            worker
                .issues
                .push("claude_child_identity_missing_or_conflicting".into());
        }
        match metadata {
            Ok(meta) => {
                worker.declared_depth = meta.spawn_depth;
                if matches!(
                    meta.agent_type.as_deref(),
                    Some("reviewer" | "dev-team:reviewer")
                ) {
                    worker.provenance.push("native_role:reviewer".into());
                }
                worker.role = match meta.agent_type.as_deref() {
                    Some("guardian_review" | "approval" | "internal") => WorkerRole::Internal,
                    Some(_) => WorkerRole::Worker,
                    None => WorkerRole::Unknown,
                };
                worker.parent_id = match (meta.spawn_depth, meta.parent_agent_id) {
                    (Some(1), None) => Some(AgentId(root.into())),
                    (Some(1), Some(id)) if id == root => Some(AgentId(id)),
                    (Some(depth), Some(id)) if depth > 1 && id.len() <= 512 => Some(AgentId(id)),
                    _ => {
                        worker
                            .issues
                            .push("claude_ancestry_missing_or_conflicting".into());
                        None
                    }
                };
                if meta.finished || meta.stopped {
                    if life.assignment_starts > 1 {
                        worker
                            .issues
                            .push("metadata_assignment_order_unresolved".into());
                    }
                    worker.provenance.push("claude_companion_metadata".into());
                    worker.state = if meta.stopped {
                        WorkerState::Stopped
                    } else {
                        WorkerState::Completed
                    };
                    worker.state_changed_at = None;
                    worker.timestamp_unavailable_reason =
                        Some(crate::agents::CLAUDE_METADATA_NO_TIMESTAMP.into());
                }
            }
            Err(reason) => worker.issues.push(reason.into()),
        }
        // Retain only normalized child facts and write ages.
        life.calls.clear();
        if let Some(time) = mtime(&path) {
            files.child_mtimes.push(time);
        }
        files.workers.push(worker);
    }
}
fn merge_parent_facts(files: &mut SessionFiles, life: &Lifecycle) {
    for expected in &life.expected_children {
        if files.parent_lifecycle.expected_children.len() < MAX_WORKERS {
            files
                .parent_lifecycle
                .expected_children
                .insert(expected.clone());
        } else {
            files.lifecycle_availability.missing("child_state_limit");
        }
    }
    for (id, snapshot) in &life.child_states {
        if files.parent_lifecycle.child_states.len() < MAX_WORKERS {
            let old = files.parent_lifecycle.child_states.get(id);
            if old.is_some_and(|old| old.0 == snapshot.0 && old.1 != snapshot.1) {
                files
                    .parent_lifecycle
                    .child_states
                    .insert(id.clone(), (snapshot.0, WorkerState::Unknown));
                continue;
            }
            if old.is_none_or(|old| old.0 < snapshot.0) {
                files
                    .parent_lifecycle
                    .child_states
                    .insert(id.clone(), *snapshot);
                if let Some(owner) = life.child_owners.get(id) {
                    files
                        .parent_lifecycle
                        .child_owners
                        .insert(id.clone(), owner.clone());
                }
            }
        } else {
            files.lifecycle_availability.missing("child_state_limit");
        }
    }
}
#[implements("FR-018-AC-20", "FR-034-AC-25", "FR-057-AC-12")]
fn collect_codex(
    headers: &BTreeMap<PathBuf, Lifecycle>,
    root: &str,
    adapter: &dyn Harness,
    files: &mut SessionFiles,
    budget: &mut Budget,
    mut terminal_cache: Option<&mut codex_cache::CodexTerminalCache>,
) {
    let mut descendants = BTreeSet::from([AgentId(root.into())]);
    loop {
        if let Err(reason) = budget.check() {
            files.lifecycle_availability.missing(reason);
            return;
        }
        let before = descendants.len();
        for header in headers.values() {
            if let Some((id, Some(parent))) = &header.identity
                && descendants.contains(parent)
            {
                descendants.insert(id.clone());
            }
        }
        if descendants.len() == before {
            break;
        }
        if descendants.len() > MAX_WORKERS + 1 {
            files.lifecycle_availability.missing("worker_limit");
            break;
        }
    }
    for (path, header) in headers {
        if let Err(reason) = budget.check() {
            files.lifecycle_availability.missing(reason);
            break;
        }
        let Some((id, _)) = &header.identity else {
            continue;
        };
        if id.0 == root || !descendants.contains(id) {
            continue;
        }
        if files.workers.len() >= MAX_WORKERS {
            files.lifecycle_availability.missing("worker_limit");
            break;
        }
        let mut transcript_complete = true;
        let cached = terminal_cache
            .as_ref()
            .and_then(|cache| cache.get(path, budget.record_limit));
        let stamp = terminal_cache
            .as_ref()
            .and_then(|cache| cache.snapshot(path));
        let cache_miss = cached.is_none();
        let mut life = match cached {
            Some(life) => life,
            None => match read_transcript(path, adapter, budget) {
                Ok(life) => life,
                Err(reason) => {
                    transcript_complete = false;
                    let mut life = header.clone();
                    life.issue(reason);
                    life
                }
            },
        };
        if life.identity != header.identity {
            life.issue("header_changed_during_collection");
        }
        if cache_miss
            && let (Some(cache), Some(stamp)) = (terminal_cache.as_deref_mut(), stamp.as_ref())
        {
            cache.insert(path, stamp, &life, budget.record_limit);
        }
        merge_parent_facts(files, &life);
        if let Some(time) = mtime(path) {
            files.child_mtimes.push(time);
        }
        let after_stamp = terminal_cache
            .as_ref()
            .and_then(|cache| cache.snapshot(path));
        let binding_stamp = stamp
            .as_ref()
            .zip(after_stamp.as_ref())
            .filter(|(before, after)| before.same_file(after))
            .map(|(_, after)| after);
        let carried_binding =
            if binding_stamp.is_none() && (stamp.is_some() || after_stamp.is_some()) {
                None
            } else {
                codex_ticket_binding(
                    id,
                    &life,
                    terminal_cache.as_deref_mut(),
                    binding_stamp,
                    budget,
                )
            };
        let mut worker = observation(id.clone(), &life, adapter, budget, carried_binding);
        worker.descendants_complete = transcript_complete;
        files.workers.push(worker);
    }
}
#[implements("FR-018-AC-20", "FR-034-AC-25")]
fn reconcile(files: &mut SessionFiles, start: u64, source: EvidenceSource) {
    let parents: BTreeMap<_, _> = files
        .workers
        .iter()
        .map(|w| (w.id.clone(), w.parent_id.clone()))
        .collect();
    for expected in &files.parent_lifecycle.expected_children {
        let matches = files
            .workers
            .iter()
            .filter(|w| w.id.0 == *expected || w.agent_path.as_deref() == Some(expected))
            .count();
        if matches == 0 {
            if files.workers.len() >= MAX_WORKERS {
                files.lifecycle_availability.missing("worker_limit");
                break;
            }
            files.workers.push(WorkerObservation {
                id: AgentId(expected.clone()),
                parent_id: files
                    .parent_lifecycle
                    .identity
                    .as_ref()
                    .map(|(id, _)| id.clone())
                    .or_else(|| files.parent_lifecycle.root_session_id.clone()),
                agent_path: Some(expected.clone()),
                declared_depth: None,
                role: WorkerRole::Unknown,
                state: WorkerState::Unknown,
                last_activity_at: None,
                state_changed_at: None,
                timestamp_unavailable_reason: Some("child_unknown".into()),
                observed_at: start,
                source,
                provenance: vec!["parent_child_reference".into()],
                descendants_complete: false,
                issues: vec!["child_unknown".into(), "referenced_child_missing".into()],
            });
        } else if matches > 1 {
            for worker in files
                .workers
                .iter_mut()
                .filter(|w| w.id.0 == *expected || w.agent_path.as_deref() == Some(expected))
            {
                worker.state = WorkerState::Unknown;
                worker
                    .issues
                    .extend(["child_unknown".into(), "referenced_child_ambiguous".into()]);
            }
        }
    }
    for worker in &mut files.workers {
        if worker.issues.iter().any(|issue| issue == "child_unknown") {
            continue;
        }
        let key = if files
            .parent_lifecycle
            .child_states
            .contains_key(&worker.id.0)
        {
            Some(worker.id.0.as_str())
        } else {
            worker.agent_path.as_deref()
        };
        if let Some((key, &(at, state))) = key.and_then(|key| {
            files
                .parent_lifecycle
                .child_states
                .get(key)
                .map(|s| (key, s))
        }) {
            let owner = files.parent_lifecycle.child_owners.get(key);
            let mut parent = worker.parent_id.clone();
            let mut authorized = false;
            for _ in 0..MAX_WORKERS {
                if parent.as_ref() == owner && owner.is_some() {
                    authorized = true;
                    break;
                }
                parent = parent.and_then(|p| parents.get(&p).cloned().flatten());
                if parent.is_none() {
                    break;
                }
            }
            if !authorized {
                worker
                    .issues
                    .push("snapshot_source_ownership_unresolved".into());
                continue;
            }
            if at > start {
                worker
                    .issues
                    .push("snapshot_timestamp_after_collection_start".into());
                continue;
            }
            if worker.state_changed_at.is_none()
                && worker.state == WorkerState::Unknown
                && worker.issues.is_empty()
            {
                worker.state = state;
                worker.state_changed_at = Some(at);
                worker.timestamp_unavailable_reason = None;
                worker.provenance.push(format!(
                    "correlated_parent_snapshot:{}",
                    owner.map_or("unknown", |id| id.0.as_str())
                ));
            }
            // A snapshot can confirm completion. Running snapshots do not reopen terminal work.
            if worker.state_changed_at.is_some_and(|old| old < at)
                && (!matches!(worker.state, WorkerState::Completed | WorkerState::Stopped)
                    || !state.is_active())
            {
                worker.state = state;
                worker.state_changed_at = Some(at);
                worker.timestamp_unavailable_reason = None;
                worker.provenance.push(format!(
                    "correlated_parent_snapshot:{}",
                    owner.map_or("unknown", |id| id.0.as_str())
                ));
            } else if worker.state_changed_at == Some(at) && worker.state != state {
                worker.issues.push("child_snapshot_conflict".into());
            }
        }
        if worker.last_activity_at.is_some_and(|at| at > start) {
            worker.issues.push("activity_after_collection_start".into());
        }
    }
}
#[implements("FR-018-AC-30")]
fn collect_processes(probe: &mut Probe, budget: &mut Budget) {
    if !cfg!(target_os = "linux") {
        probe
            .process_availability
            .missing("process_collection_unsupported_platform");
        return;
    }
    let entries = match fs::read_dir("/proc") {
        Ok(entries) => entries,
        Err(_) => {
            probe
                .process_availability
                .missing("process_directory_unreadable");
            return;
        }
    };
    probe.process_availability = Availability::available();
    for (n, entry) in entries.enumerate() {
        if n >= MAX_FILES {
            probe
                .process_availability
                .missing("process_enumeration_limit");
            break;
        }
        let Ok(entry) = entry else {
            probe
                .process_availability
                .missing("process_entry_unreadable");
            continue;
        };
        if entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
            .is_none()
        {
            continue;
        }
        let bytes = match read_bytes(&entry.path().join("environ"), 65536, budget) {
            Ok(bytes) => bytes,
            Err(reason) => {
                probe.process_availability.missing(reason);
                continue;
            }
        };
        let pane = bytes
            .split(|&b| b == 0)
            .find_map(|f| f.strip_prefix(b"HERDR_PANE_ID="))
            .and_then(|s| std::str::from_utf8(s).ok());
        let Some(pane) = pane.filter(|p| p.len() <= 512) else {
            continue;
        };
        if probe.processes.len() >= 4096 {
            probe.process_availability.missing("process_state_limit");
            break;
        }
        let command = read_bytes(&entry.path().join("comm"), 1024, budget);
        let Ok(command) = command else {
            probe
                .process_availability
                .missing("pane_process_unreadable");
            continue;
        };
        let command = String::from_utf8_lossy(&command).trim().to_owned();
        if !is_work_command_name(&command) {
            continue;
        }
        let args = read_bytes(&entry.path().join("cmdline"), 4096, budget);
        match args {
            Ok(args) => {
                let list = probe.processes.entry(pane.into()).or_default();
                if list.len() < 128 {
                    list.push(PaneProcess {
                        comm: command,
                        args: String::from_utf8_lossy(&args)
                            .split('\0')
                            .next()
                            .unwrap_or_default()
                            .to_owned(),
                    });
                } else {
                    probe.process_availability.missing("pane_process_limit");
                }
            }
            _ => probe
                .process_availability
                .missing("pane_process_unreadable"),
        }
    }
}

#[implements("FR-018-AC-30")]
fn is_work_command_name(command: &str) -> bool {
    super::WORK_COMMANDS.contains(&command)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-12")]
    fn codex_observation_carries_only_exact_active_child_ticket_binding() {
        use std::collections::BTreeSet;

        let root = tempfile::tempdir().unwrap();
        let worktree = root.path().join("swm-1388-supervised-readiness");
        let admin = root
            .path()
            .join(".git/worktrees/swm-1388-supervised-readiness");
        fs::create_dir_all(&admin).unwrap();
        fs::create_dir_all(&worktree).unwrap();
        fs::write(
            worktree.join(".git"),
            format!("gitdir: {}\n", admin.display()),
        )
        .unwrap();
        fs::write(
            admin.join("gitdir"),
            worktree.join(".git").to_str().unwrap(),
        )
        .unwrap();
        fs::write(
            admin.join("HEAD"),
            "ref: refs/heads/peter/swm-1388-supervised-readiness",
        )
        .unwrap();
        let id = AgentId("child-1".into());
        let verified_at = epoch_now().saturating_sub(60);
        let mut life = Lifecycle {
            identity: Some((id.clone(), Some(AgentId("parent-1".into())))),
            state: WorkerState::Running,
            execution_started_at: Some(epoch_now()),
            tool_directory_history: vec![crate::agents::lifecycle::ToolDirectoryGeneration {
                directories: BTreeSet::from([worktree.to_string_lossy().into_owned()]),
                directory_times: BTreeMap::from([(
                    worktree.to_string_lossy().into_owned(),
                    verified_at,
                )]),
            }],
            ..Lifecycle::default()
        };
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let carried = codex_ticket_binding(&id, &life, None, None, &mut budget).unwrap();
        assert_eq!(carried.0, "SWM-1388");
        assert!(carried.1 < life.execution_started_at.unwrap());
        assert_eq!(carried.1, verified_at);
        let worker = observation(
            id.clone(),
            &life,
            adapter_for("codex").unwrap(),
            &mut budget,
            Some(carried),
        );
        assert!(
            worker
                .provenance
                .contains(&"worktree_ticket:SWM-1388".into())
        );
        assert!(
            worker
                .provenance
                .contains(&format!("worktree_binding_carried_at:{verified_at}"))
        );

        life.state = WorkerState::Completed;
        assert_eq!(
            codex_ticket_binding(&id, &life, None, None, &mut budget),
            None
        );
        life.state = WorkerState::Running;
        life.identity = Some((
            AgentId("different-child".into()),
            Some(AgentId("parent-1".into())),
        ));
        assert_eq!(
            codex_ticket_binding(&id, &life, None, None, &mut budget),
            None
        );
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn cached_binding_does_not_cross_a_replaced_rollout_with_reused_child_id() {
        use std::os::unix::fs::PermissionsExt;

        let owner = tempfile::tempdir().unwrap();
        let role_home = owner.path().join("role");
        let sessions = role_home.join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        fs::set_permissions(&role_home, fs::Permissions::from_mode(0o700)).unwrap();
        let old_path = sessions.join("old-rollout.jsonl");
        let replacement_path = sessions.join("replacement-rollout.jsonl");
        fs::write(&old_path, b"old incarnation").unwrap();
        fs::write(&replacement_path, b"replacement incarnation").unwrap();
        let mut cache = codex_cache::CodexTerminalCache::open(
            &role_home,
            "host:dev:lead",
            vec![sessions],
            owner.path(),
            &mut Budget {
                record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
                remaining: MAX_READ_BYTES,
                deadline: Instant::now() + Duration::from_secs(5),
            },
        )
        .unwrap();
        let old_stamp = cache.snapshot(&old_path).unwrap();
        let replacement_stamp = cache.snapshot(&replacement_path).unwrap();
        assert!(!old_stamp.same_file(&replacement_stamp));
        let verified_at = epoch_now().saturating_sub(60);
        cache.remember_ticket_binding("parent-1", "child-1", "SWM-1388", verified_at, &old_stamp);
        let repo = owner.path().join("repo");
        let worktree = repo.join("swm-1388-supervised-readiness");
        let admin = repo.join(".git/worktrees/swm-1388-supervised-readiness");
        fs::create_dir_all(&admin).unwrap();
        fs::create_dir_all(&worktree).unwrap();
        fs::write(
            worktree.join(".git"),
            format!("gitdir: {}\n", admin.display()),
        )
        .unwrap();
        fs::write(
            admin.join("gitdir"),
            worktree.join(".git").to_str().unwrap(),
        )
        .unwrap();
        fs::write(
            admin.join("HEAD"),
            "ref: refs/heads/peter/swm-1388-supervised-readiness",
        )
        .unwrap();
        let id = AgentId("child-1".into());
        let life = Lifecycle {
            identity: Some((id.clone(), Some(AgentId("parent-1".into())))),
            state: WorkerState::Running,
            execution_started_at: Some(epoch_now()),
            tool_directory_history: vec![crate::agents::lifecycle::ToolDirectoryGeneration {
                directories: BTreeSet::from([worktree.to_string_lossy().into_owned()]),
                directory_times: BTreeMap::from([(
                    worktree.to_string_lossy().into_owned(),
                    verified_at,
                )]),
            }],
            ..Lifecycle::default()
        };
        assert_eq!(
            codex_ticket_binding(
                &id,
                &life,
                Some(&mut cache),
                Some(&replacement_stamp),
                &mut Budget {
                    record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
                    remaining: MAX_READ_BYTES,
                    deadline: Instant::now() + Duration::from_secs(5),
                },
            ),
            None
        );
    }

    #[test]
    #[trace("FR-053-AC-6", "FR-034-AC-33")]
    fn claude_meta_message_opens_at_its_time_after_assistant_confirmation() {
        let fixture = include_str!(
            "../../tests/fixtures/contracts/claude_transcript/2.1.332/meta-assistant-turn.head.jsonl"
        );
        let prefix = fixture.lines().take(2).collect::<Vec<_>>().join("\n");
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("fake-session.jsonl");
        fs::write(&path, prefix).unwrap();
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let lifecycle = read_transcript(&path, adapter_for("claude").unwrap(), &mut budget)
            .expect("read redacted Claude transcript prefix");
        assert_eq!(
            lifecycle.execution_started_at,
            Some(crate::fleet::contract::unix_seconds("2026-11-30T15:11:08Z").unwrap())
        );
        let mut probe = Probe {
            finished_at: 1_796_051_469,
            ..Probe::default()
        };
        probe.sessions.insert(
            "fake-session".into(),
            SessionFiles {
                parent_lifecycle: lifecycle,
                transcript_availability: Availability::available(),
                ..SessionFiles::default()
            },
        );

        let facts =
            crate::fleet::evidence::TurnFacts::from_probe(&probe, Some("fake-session"), None);
        assert_eq!(facts.turn_open.value(), Some(&true));
    }

    #[test]
    #[trace("FR-053-AC-6", "FR-034-AC-33")]
    fn claude_orphan_meta_and_local_commands_do_not_open_a_turn() {
        for (fixture, has_pending_meta) in [
            (
                include_str!(
                    "../../tests/fixtures/contracts/claude_transcript/2.1.332/orphan-rename-meta.head.jsonl"
                ),
                true,
            ),
            (
                include_str!(
                    "../../tests/fixtures/contracts/claude_transcript/2.1.332/orphan-local-command.head.jsonl"
                ),
                false,
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("fake-session.jsonl");
            fs::write(&path, fixture).unwrap();
            let mut budget = Budget {
                record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
                remaining: MAX_READ_BYTES,
                deadline: Instant::now() + Duration::from_secs(5),
            };
            let lifecycle = read_transcript(&path, adapter_for("claude").unwrap(), &mut budget)
                .expect("read redacted idle Claude transcript");

            assert!(lifecycle.execution_started_at.is_some());
            assert!(lifecycle.execution_ended_at.is_some());
            assert_eq!(
                lifecycle.pending_execution_started_at.is_some(),
                has_pending_meta
            );
            let mut probe = Probe {
                finished_at: 1_796_051_000,
                ..Probe::default()
            };
            probe.sessions.insert(
                "fake-session".into(),
                SessionFiles {
                    parent_lifecycle: lifecycle,
                    transcript_availability: Availability::available(),
                    ..SessionFiles::default()
                },
            );
            let facts =
                crate::fleet::evidence::TurnFacts::from_probe(&probe, Some("fake-session"), None);
            assert_eq!(facts.turn_open.value(), Some(&false));
        }
    }

    #[test]
    #[trace("FR-053-AC-6", "FR-034-AC-33")]
    fn claude_pending_meta_closed_without_assistant_stays_closed() {
        let fixture = include_str!(
            "../../tests/fixtures/contracts/claude_transcript/2.1.332/pending-meta-close.head.jsonl"
        );
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("fake-session.jsonl");
        fs::write(&path, fixture).unwrap();
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let lifecycle = read_transcript(&path, adapter_for("claude").unwrap(), &mut budget)
            .expect("read redacted pending-meta transcript");

        assert_eq!(lifecycle.execution_started_at, None);
        assert_eq!(
            lifecycle.execution_ended_at,
            crate::fleet::contract::unix_seconds("2026-11-30T15:10:10Z")
        );
        assert_eq!(lifecycle.pending_execution_started_at, None);
        assert_ne!(lifecycle.state, WorkerState::Running);
    }

    #[test]
    #[trace("FR-053-AC-6", "FR-034-AC-33")]
    fn claude_typed_prompt_opens_the_lifecycle_immediately() {
        let fixture = include_str!(
            "../../tests/fixtures/contracts/claude_transcript/2.1.332/typed-prompt-open.head.jsonl"
        );
        let record: Value = serde_json::from_str(fixture.trim()).unwrap();
        let mut lifecycle = Lifecycle::default();
        adapter_for("claude")
            .unwrap()
            .observe_record(&record, &mut lifecycle);

        assert_eq!(
            lifecycle.execution_started_at,
            Some(crate::fleet::contract::unix_seconds("2026-11-30T15:12:08Z").unwrap())
        );
        assert_eq!(lifecycle.state, WorkerState::Running);
    }

    #[test]
    #[trace("FR-053-AC-6", "FR-034-AC-33")]
    fn claude_assistant_record_infers_a_turn_when_none_is_open() {
        let adapter = adapter_for("claude").unwrap();
        let assistant = serde_json::json!({
            "type": "assistant",
            "timestamp": "1970-01-01T00:00:42Z",
            "sessionId": "fake-session",
            "message": { "content": [{ "type": "text" }] }
        });
        let mut lifecycle = Lifecycle::default();
        adapter.observe_record(&assistant, &mut lifecycle);

        assert_eq!(lifecycle.execution_started_at, Some(42));
        let mut probe = Probe {
            finished_at: 43,
            ..Probe::default()
        };
        probe.sessions.insert(
            "fake-session".into(),
            SessionFiles {
                parent_lifecycle: lifecycle,
                transcript_availability: Availability::available(),
                ..SessionFiles::default()
            },
        );
        let facts =
            crate::fleet::evidence::TurnFacts::from_probe(&probe, Some("fake-session"), None);
        assert_eq!(facts.turn_open.value(), Some(&true));
    }
    #[test]
    #[trace("FR-053-AC-1", "FR-053-AC-6")]
    fn rollout_contract_violation_is_attached_to_the_probed_session() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("rollout.jsonl");
        fs::write(
            &path,
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"session\"}}\n{\"type\":\"event_msg\",\"timestamp\":\"1970-01-01T00:00:02Z\",\"payload\":{\"type\":\"turn_complete\",\"turn_id\":\"orphan\"}}\n",
        )
        .unwrap();
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let lifecycle = read_transcript(&path, adapter_for("codex").unwrap(), &mut budget)
            .expect("read rollout");
        assert!(
            lifecycle.issues.contains(
                &crate::fleet::contract::Rule::RolloutTurnCloseWithoutOpen
                    .as_str()
                    .into()
            )
        );

        let mut probe = Probe {
            finished_at: 3,
            ..Probe::default()
        };
        probe.sessions.insert(
            "session".into(),
            SessionFiles {
                parent_lifecycle: lifecycle,
                transcript_availability: Availability::available(),
                ..SessionFiles::default()
            },
        );
        let turn = crate::fleet::evidence::TurnFacts::from_probe(&probe, Some("session"), None);
        assert!(matches!(
            turn.turn_open,
            crate::fleet::contract::Fact::Unknown { .. }
        ));
    }

    #[test]
    #[trace("FR-018-AC-20", "FR-018-AC-28", "FR-053-AC-6")]
    fn rollout_stream_keeps_spawn_history_and_checks_the_current_turn() {
        use serde_json::json;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rollout.jsonl");
        let rows = [
            ("session_meta", json!({"id":"root", "source":"cli"})),
            (
                "event_msg",
                json!({"type":"task_started", "turn_id":"first"}),
            ),
            (
                "response_item",
                json!({"type":"function_call", "name":"spawn_agent", "call_id":"spawn"}),
            ),
            (
                "response_item",
                json!({"type":"function_call_output", "call_id":"spawn", "output":r#"{"task_name":"/root/coder"}"#}),
            ),
            (
                "event_msg",
                json!({"type":"task_complete", "turn_id":"first"}),
            ),
            (
                "event_msg",
                json!({"type":"task_started", "turn_id":"second"}),
            ),
            (
                "event_msg",
                json!({"type":"task_complete", "turn_id":"orphan"}),
            ),
            (
                "event_msg",
                json!({"type":"task_complete", "turn_id":"second"}),
            ),
        ];
        let text: String = rows.into_iter().enumerate().map(|(index, (kind, payload))| {
            format!("{}\n", json!({"type":kind, "timestamp":format!("2026-10-18T10:00:{index:02}Z"), "payload":payload}))
        }).collect();
        fs::write(&path, &text).unwrap();
        let budget = || Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let adapter = adapter_for("codex").unwrap();
        let head = read_transcript(&path, adapter, &mut budget()).unwrap();
        let tail = read_transcript_tail(&path, adapter, &mut budget()).unwrap();
        assert_eq!(
            head.expected_children,
            BTreeSet::from(["/root/coder".into()])
        );
        assert!(tail.expected_children.is_empty());
        for lifecycle in [head, tail] {
            assert_eq!(lifecycle.agent_path.as_deref(), Some("/root"));
            assert_eq!(lifecycle.state, WorkerState::Completed);
            assert!(
                lifecycle
                    .issues
                    .iter()
                    .any(|issue| issue == Rule::RolloutTurnCloseWithoutOpen.as_str())
            );
        }
        fs::write(&path, format!("{text}{{\n")).unwrap();
        assert_eq!(
            read_transcript(&path, adapter, &mut budget()).unwrap_err(),
            "malformed_transcript_record"
        );
        assert_eq!(
            read_transcript_tail(&path, adapter, &mut budget()).unwrap_err(),
            "malformed_transcript_record"
        );
    }

    #[test]
    #[trace("FR-034-AC-33", "FR-034-AC-34")]
    fn parent_lifecycle_tracks_turn_start_and_open_tool_call_timestamps() {
        let codex = adapter_for("codex").unwrap();
        let mut codex_lifecycle = Lifecycle::default();
        codex.observe_record(
            &serde_json::json!({
                "type": "event_msg",
                "timestamp": "1970-01-01T00:00:10Z",
                "payload": { "type": "task_started", "turn_id": "turn-1" }
            }),
            &mut codex_lifecycle,
        );
        codex.observe_record(
            &serde_json::json!({
                "type": "response_item",
                "timestamp": "1970-01-01T00:00:12Z",
                "payload": {
                    "type": "function_call",
                    "call_id": "call-1",
                    "name": "exec_command"
                }
            }),
            &mut codex_lifecycle,
        );
        assert_eq!(codex_lifecycle.execution_started_at, Some(10));
        assert_eq!(codex_lifecycle.calls["call-1"].at, Some(12));

        codex.observe_record(
            &serde_json::json!({
                "type": "response_item",
                "timestamp": "1970-01-01T00:00:14Z",
                "payload": {
                    "type": "function_call_output",
                    "call_id": "call-1",
                    "output": "done"
                }
            }),
            &mut codex_lifecycle,
        );
        assert!(codex_lifecycle.calls.is_empty());

        let claude = adapter_for("claude").unwrap();
        let mut claude_lifecycle = Lifecycle::default();
        claude.observe_record(
            &serde_json::json!({
                "type": "user",
                "timestamp": "1970-01-01T00:00:20Z",
                "sessionId": "session-1",
                "message": { "content": "go" }
            }),
            &mut claude_lifecycle,
        );
        claude.observe_record(
            &serde_json::json!({
                "type": "assistant",
                "timestamp": "1970-01-01T00:00:22Z",
                "sessionId": "session-1",
                "message": { "content": [{ "type": "tool_use", "id": "tool-1", "name": "Bash" }] }
            }),
            &mut claude_lifecycle,
        );
        assert_eq!(claude_lifecycle.execution_started_at, Some(20));
        assert_eq!(claude_lifecycle.calls["tool-1"].at, Some(22));
        claude.observe_record(
            &serde_json::json!({
                "type": "user",
                "timestamp": "1970-01-01T00:00:24Z",
                "sessionId": "session-1",
                "message": { "content": [{ "type": "tool_result", "tool_use_id": "tool-1" }] }
            }),
            &mut claude_lifecycle,
        );
        assert!(claude_lifecycle.calls.is_empty());
    }

    #[test]
    #[trace("FR-018-AC-20", "FR-034-AC-25")]
    fn expired_collection_budget_returns_named_partial_sessions_instead_of_losing_the_response() {
        let home = tempfile::tempdir().unwrap();
        let request = ProbeRequest {
            sessions: (0..4)
                .map(|n| super::super::SessionQuery {
                    kind: HarnessKind::Codex,
                    session_id: format!("session-{n}"),
                })
                .collect(),
            ..Default::default()
        };
        let probe = collect_probe_for(home.path(), &request, Duration::ZERO, None).unwrap();
        assert_eq!(probe.sessions.len(), 4);
        for session in probe.sessions.values() {
            assert!(!session.lifecycle_availability.complete);
            assert_eq!(
                session.lifecycle_availability.reasons,
                ["collection_timeout"]
            );
        }
    }
    #[test]
    #[trace("FR-018-AC-20", "FR-018-AC-14")]
    fn empty_rollouts_do_not_poison_unrelated_sessions_but_missing_parents_remain_unknown() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join(".codex/sessions");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("empty.jsonl"), "").unwrap();
        fs::write(
            dir.join("root.jsonl"),
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"root\"}}\n",
        )
        .unwrap();
        let request = ProbeRequest {
            sessions: ["root", "empty"]
                .into_iter()
                .map(|id| super::super::SessionQuery {
                    kind: HarnessKind::Codex,
                    session_id: id.into(),
                })
                .collect(),
            ..ProbeRequest::default()
        };
        let probe = collect_probe(home.path(), &request).unwrap();
        assert!(
            probe.sessions["root"].lifecycle_availability.complete,
            "{:?}",
            probe.sessions["root"].lifecycle_availability
        );
        assert!(
            probe.sessions["empty"]
                .lifecycle_availability
                .reasons
                .iter()
                .any(|reason| reason == "parent_transcript_missing_or_ambiguous")
        );
        fs::write(dir.join("malformed.jsonl"), "not json\n").unwrap();
        let probe = collect_probe(home.path(), &request).unwrap();
        assert!(
            probe.sessions["root"]
                .lifecycle_availability
                .reasons
                .iter()
                .any(|reason| reason == "header_malformed")
        );
    }

    #[test]
    #[trace("FR-018-AC-20", "FR-018-AC-28")]
    fn configured_record_boundary_agrees_for_headers_full_and_tail_replay() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("root.jsonl");
        let header =
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"root\",\"source\":\"cli\"}}\n";
        let record = format!(
            "{}\n",
            serde_json::json!({"type":"event_msg","timestamp":"2026-10-18T10:00:01Z","payload":{"type":"task_complete","pad":"x".repeat(2 * 1024 * 1024)}})
        );
        fs::write(&path, format!("{header}{record}")).unwrap();
        let adapter = adapter_for("codex").unwrap();
        let budget = |record_limit| Budget {
            record_limit,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(30),
        };
        let boundary = u64::try_from(record.len()).unwrap();
        assert_eq!(
            read_transcript(&path, adapter, &mut budget(boundary))
                .unwrap()
                .state,
            WorkerState::Completed
        );
        assert_eq!(
            read_transcript_tail(&path, adapter, &mut budget(boundary))
                .unwrap()
                .state,
            WorkerState::Completed
        );
        assert_eq!(
            read_transcript(&path, adapter, &mut budget(boundary - 1)).unwrap_err(),
            "record_size_limit"
        );
        assert_eq!(
            read_transcript_tail(&path, adapter, &mut budget(boundary - 1)).unwrap_err(),
            "record_size_limit"
        );
        assert!(first_record(&path, &mut budget(u64::try_from(header.len()).unwrap())).is_ok());
        assert_eq!(
            first_record(&path, &mut budget(u64::try_from(header.len() - 1).unwrap())).unwrap_err(),
            "header_size_limit"
        );
    }
    #[test]
    #[trace("FR-018-AC-30")]
    fn process_collection_accepts_known_work_commands_but_not_wrapper_names() {
        assert!(is_work_command_name("cargo"));
        assert!(is_work_command_name("rustc"));
        assert!(!is_work_command_name("bash"));
        assert!(!is_work_command_name("ix-build.sh"));
    }
    #[trace("FR-018-AC-28")]
    #[test]
    fn the_tail_read_charges_each_scanned_byte_once_and_stays_within_the_transcript_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rollout.jsonl");
        let line = |kind: &str, pad: usize| {
            format!(
                "{}\n",
                serde_json::json!({"type":"response_item","timestamp":"2026-10-18T10:00:00Z","payload":{"type":kind,"pad":"x".repeat(pad)}})
            )
        };
        let event = |kind: &str, at: &str| {
            format!(
                "{}\n",
                serde_json::json!({"type":"event_msg","timestamp":at,"payload":{"type":kind,"turn_id":"t"}})
            )
        };
        let mut text = format!(
            "{}\n",
            serde_json::json!({"type":"session_meta","timestamp":"2026-10-18T10:00:00Z","payload":{"id":"root","source":"cli"}})
        );
        let filler = line("other", 900);
        for _ in 0..(MAX_TRANSCRIPT as usize / filler.len() + 1) {
            text.push_str(&filler);
        }
        text.push_str(&event("task_started", "2026-10-18T10:00:01Z"));
        let in_turn = 10 * 1024 * 1024;
        for _ in 0..(in_turn / filler.len()) {
            text.push_str(&filler);
        }
        text.push_str(&event("task_complete", "2026-10-18T10:00:09Z"));
        fs::write(&path, &text).unwrap();
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(120),
        };
        let life = read_transcript_tail(&path, adapter_for("codex").unwrap(), &mut budget).unwrap();
        assert_eq!(life.state, WorkerState::Completed);
        let charged = MAX_READ_BYTES - budget.remaining;
        assert!(charged <= MAX_TRANSCRIPT, "{charged}");
        // A scan of the 10 MiB turn plus one window and the header read; a second pass over
        // the region would charge about twice that.
        assert!(
            charged <= in_turn as u64 + TAIL_WINDOW + 16 * 1024,
            "{charged}"
        );
    }
    #[trace("FR-018-AC-20")]
    #[test]
    fn changing_sample_retries_once_then_reports_uncertainty() {
        let mut n = 0;
        assert_eq!(
            retry_sample(|| {
                n += 1;
                Ok((n == 2).then_some(7))
            }),
            Ok(7)
        );
        assert_eq!(n, 2);
        n = 0;
        assert_eq!(
            retry_sample::<()>(|| {
                n += 1;
                Ok(None)
            }),
            Err("file_changed_during_collection")
        );
        assert_eq!(n, 2);
    }
    #[test]
    #[trace("FR-018-AC-20")]
    fn file_enumeration_has_a_configured_finite_entry_budget() {
        let root = tempfile::tempdir().unwrap();
        for name in ["a.jsonl", "b.jsonl", "c.jsonl"] {
            fs::write(root.path().join(name), "{}").unwrap();
        }
        let budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: MAX_READ_BYTES,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let mut coverage = Availability::available();
        let paths = walk_limited(root.path(), &mut coverage, &budget, 2);
        assert_eq!(paths.len(), 2);
        assert!(!coverage.complete);
        assert!(coverage.reasons.contains(&"discovery_limit".into()));
    }
    struct ChangingAdapter {
        path: PathBuf,
        changes: std::sync::atomic::AtomicUsize,
        limit: usize,
    }
    impl Harness for ChangingAdapter {
        fn kind(&self) -> HarnessKind {
            HarnessKind::Claude
        }
        fn evidence_source(&self) -> super::super::EvidenceSource {
            super::super::EvidenceSource::Claude
        }
        fn observe_record(&self, value: &Value, life: &mut Lifecycle) {
            adapter_for("claude").unwrap().observe_record(value, life);
            if value["type"] == "user"
                && self
                    .changes
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    < self.limit
            {
                use std::io::Write;
                let mut file = fs::OpenOptions::new()
                    .append(true)
                    .open(&self.path)
                    .unwrap();
                writeln!(file, "{{\"type\":\"system\"}}").unwrap();
            }
        }
    }
    #[test]
    #[trace("FR-018-AC-20")]
    fn actual_transcript_changes_retry_once_then_become_unavailable() {
        for limit in [1, 2] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join("session.jsonl");
            fs::write(
                &path,
                include_str!("../../tests/fixtures/agents/claude_done.jsonl"),
            )
            .unwrap();
            let adapter = ChangingAdapter {
                path: path.clone(),
                changes: std::sync::atomic::AtomicUsize::new(0),
                limit,
            };
            let mut budget = Budget {
                record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
                remaining: MAX_READ_BYTES,
                deadline: Instant::now() + Duration::from_secs(5),
            };
            let result = read_transcript(&path, &adapter, &mut budget);
            assert_eq!(adapter.changes.load(std::sync::atomic::Ordering::SeqCst), 2);
            if limit == 1 {
                assert!(result.unwrap().execution_ended_at.is_some());
            } else {
                assert_eq!(result.unwrap_err(), "file_changed_during_collection");
            }
        }
    }
    #[test]
    #[trace("FR-018-AC-9", "FR-018-AC-14", "FR-018-AC-20")]
    fn metadata_priority_preserves_current_workers_before_old_logs_exhaust_the_byte_budget() {
        let home = tempfile::tempdir().unwrap();
        let parent = home.path().join(".claude/projects/test/root.jsonl");
        let dir = parent.with_extension("").join("subagents");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            &parent,
            include_str!("../../tests/fixtures/agents/claude_done.jsonl"),
        )
        .unwrap();
        for (id, terminal, padding) in [
            ("a-old", true, 70 * 1024),
            ("b-old", true, 70 * 1024),
            ("z-current", false, 40 * 1024),
        ] {
            let assignment = serde_json::json!({"type":"user","agentId":id,"sessionId":"root","isMeta":false,"timestamp":"2026-10-18T10:00:00Z","message":{"content":"Assigned checks."}});
            let injected = serde_json::json!({"type":"user","agentId":id,"sessionId":"root","isMeta":true,"timestamp":"2026-10-18T10:00:01Z","message":{"content":"x".repeat(padding)}});
            fs::write(
                dir.join(format!("agent-{id}.jsonl")),
                format!("{assignment}\n{injected}\n"),
            )
            .unwrap();
            fs::write(dir.join(format!("agent-{id}.meta.json")),serde_json::json!({"agentType":"general-purpose","spawnDepth":1,"finished":terminal}).to_string()).unwrap();
        }
        let limit = 100 * 1024;
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: limit,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let mut files = SessionFiles {
            lifecycle_availability: Availability::available(),
            ..SessionFiles::default()
        };
        collect_claude(
            &parent,
            "root",
            adapter_for("claude").unwrap(),
            &mut files,
            &mut budget,
        );
        let current = files
            .workers
            .iter()
            .find(|w| w.id.0 == "z-current")
            .unwrap();
        assert_eq!(current.state, WorkerState::Running);
        assert!(current.issues.is_empty(), "{current:?}");
        assert!(current.descendants_complete);
        let terminal: Vec<_> = files
            .workers
            .iter()
            .filter(|w| w.id.0 != "z-current")
            .collect();
        assert_eq!(terminal.len(), 2);
        for w in terminal {
            assert_eq!(w.state, WorkerState::Completed);
            assert!(!w.descendants_complete);
            assert!(w.issues.contains(&"collection_byte_limit".into()));
            assert!(
                !w.issues
                    .contains(&"claude_child_identity_missing_or_conflicting".into())
            );
        }
        let count = super::super::count_workers(
            &AgentId("root".into()),
            &files.workers,
            files.lifecycle_availability,
        );
        assert_eq!(count.known_direct_active, 1);
        assert_eq!((count.direct, count.nested), (None, None));
        assert!(
            count
                .availability
                .reasons
                .contains(&"descendant_references_incomplete".into())
        );
        assert!(budget.remaining > 0 && budget.remaining < limit);
    }
    #[test]
    #[trace("FR-018-AC-20")]
    fn header_reads_charge_buffered_bytes_and_stop_at_the_remaining_budget() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("header.jsonl");
        fs::write(
            &path,
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"header-only\"}}\n",
        )
        .unwrap();
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: 8,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        assert_eq!(
            first_record(&path, &mut budget).unwrap_err(),
            "collection_byte_limit"
        );
        assert_eq!(budget.remaining, 0);
        assert_eq!(
            first_record(&path, &mut budget).unwrap_err(),
            "collection_byte_limit"
        );
        assert_eq!(budget.remaining, 0);
    }
    struct ExpandingAdapter {
        path: PathBuf,
        expanded: std::sync::atomic::AtomicBool,
        observed_unpaid_record: std::sync::atomic::AtomicBool,
    }
    impl Harness for ExpandingAdapter {
        fn kind(&self) -> HarnessKind {
            HarnessKind::Claude
        }
        fn evidence_source(&self) -> super::super::EvidenceSource {
            super::super::EvidenceSource::Claude
        }
        fn observe_record(&self, value: &Value, life: &mut Lifecycle) {
            use std::sync::atomic::Ordering::SeqCst;
            adapter_for("claude").unwrap().observe_record(value, life);
            if value.get("padding").is_some() {
                self.observed_unpaid_record.store(true, SeqCst);
            }
            if value["type"] == "user" && !self.expanded.swap(true, SeqCst) {
                use std::io::Write;
                let mut file = fs::OpenOptions::new()
                    .append(true)
                    .open(&self.path)
                    .unwrap();
                writeln!(
                    file,
                    "{}",
                    serde_json::json!({"type":"system","padding":"x".repeat(20*1024)})
                )
                .unwrap();
            }
        }
    }
    #[test]
    #[trace("FR-018-AC-20")]
    fn an_append_cannot_feed_records_beyond_the_prepaid_transcript_extent() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("transcript.jsonl");
        fs::write(
            &path,
            include_str!("../../tests/fixtures/agents/claude_done.jsonl"),
        )
        .unwrap();
        let adapter = ExpandingAdapter {
            path: path.clone(),
            expanded: std::sync::atomic::AtomicBool::new(false),
            observed_unpaid_record: std::sync::atomic::AtomicBool::new(false),
        };
        let mut budget = Budget {
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            remaining: 1024,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        assert_eq!(
            read_transcript(&path, &adapter, &mut budget).unwrap_err(),
            "collection_byte_limit"
        );
        assert!(
            !adapter
                .observed_unpaid_record
                .load(std::sync::atomic::Ordering::SeqCst)
        );
        assert!(budget.remaining < 1024);
    }
}

#[cfg(test)]
mod fleet_size_regression {
    use super::*;
    use crate::agents::SessionQuery;
    use ix_trace_rs::trace;
    use std::io::Write;

    #[test]
    #[trace("FR-018-AC-20")]
    fn sixty_lane_collection_replays_more_than_the_old_shared_byte_limit() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join(".codex/sessions");
        fs::create_dir_all(&dir).unwrap();
        let mut sessions = Vec::new();
        // Hand-written lifecycle records plus blank padding: 300 MiB total,
        // exceeding the previous 256 MiB aggregate without oversized records.
        let padding = vec![b' '; 512 * 1024 - 1];
        for lane in 0..60 {
            let id = format!("lane-{lane}");
            let mut file = File::create(dir.join(format!("{id}.jsonl"))).unwrap();
            writeln!(
                file,
                "{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{id}\"}}}}"
            )
            .unwrap();
            for _ in 0..10 {
                file.write_all(&padding).unwrap();
                file.write_all(b"\n").unwrap();
            }
            sessions.push(SessionQuery {
                kind: HarnessKind::Codex,
                session_id: id,
            });
        }
        let probe = collect_probe(
            home.path(),
            &ProbeRequest {
                worker_record_limit_bytes: crate::agents::ProbeRequest::default()
                    .worker_record_limit_bytes,
                sessions,
                cwds: vec![],
            },
        )
        .unwrap();
        assert_eq!(probe.sessions.len(), 60);
        for (id, files) in probe.sessions {
            assert!(
                files.lifecycle_availability.complete,
                "{id}: {:?}",
                files.lifecycle_availability
            );
            assert!(
                files.transcript_availability.complete,
                "{id}: {:?}",
                files.transcript_availability
            );
        }
    }
}
