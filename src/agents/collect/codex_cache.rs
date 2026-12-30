// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Private cache of unchanged, clean terminal Codex child lifecycle projections.

use super::{Budget, Lifecycle, WorkerRole, WorkerState};
use crate::agents::lifecycle::AgentId;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const CACHE_NAME: &str = ".ix-board-codex-terminal-cache-v4.json";
const CACHE_LIMIT: u64 = 16 * 1024 * 1024;
const CACHE_VERSION: u8 = 4;
const MAX_TICKET_BINDINGS: usize = 4096;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct FileStamp {
    dev: u64,
    ino: u64,
    len: u64,
    mtime: i64,
    mtime_nsec: i64,
    ctime: i64,
    ctime_nsec: i64,
}

impl FileStamp {
    fn read(path: &Path) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        let meta = fs::symlink_metadata(path).ok()?;
        meta.is_file().then_some(Self {
            dev: meta.dev(),
            ino: meta.ino(),
            len: meta.len(),
            mtime: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
        })
    }

    pub(super) fn same_file(&self, other: &Self) -> bool {
        self.dev == other.dev && self.ino == other.ino
    }
}

/// Only fields that can affect the normalized terminal worker graph survive.
/// Assistant text, tool results, pending calls, and transcript contents are omitted.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    state: WorkerState,
    state_changed_at: Option<u64>,
    last_activity_at: Option<u64>,
    identity: Option<(AgentId, Option<AgentId>)>,
    agent_path: Option<String>,
    declared_depth: Option<u64>,
    role: WorkerRole,
    expected_children: BTreeSet<String>,
    child_states: BTreeMap<String, (u64, WorkerState)>,
    child_owners: BTreeMap<String, AgentId>,
    generation: Option<String>,
    execution_ended_at: Option<u64>,
    execution_started_at: Option<u64>,
    tool_directories: BTreeSet<String>,
}

impl Projection {
    fn from_lifecycle(life: &Lifecycle) -> Option<Self> {
        if !matches!(life.state, WorkerState::Completed | WorkerState::Stopped)
            || !life.issues.is_empty()
            || life.identity.is_none()
            || life.expected_children.len() > 1024
            || life.child_states.len() > 1024
            || life.child_owners.len() > 1024
            || life.tool_directories.len() > 4
        {
            return None;
        }
        let projection = Self {
            state: life.state,
            state_changed_at: life.state_changed_at,
            last_activity_at: life.last_activity_at,
            identity: life.identity.clone(),
            agent_path: life.agent_path.clone(),
            declared_depth: life.declared_depth,
            role: life.role,
            expected_children: life.expected_children.clone(),
            child_states: life.child_states.clone(),
            child_owners: life.child_owners.clone(),
            generation: life.generation.clone(),
            execution_ended_at: life.execution_ended_at,
            execution_started_at: life.execution_started_at,
            tool_directories: life.tool_directories.clone(),
        };
        projection.valid().then_some(projection)
    }

    fn valid(&self) -> bool {
        let valid_id = |id: &AgentId| !id.0.is_empty() && id.0.len() <= 512;
        let valid_text = |text: &str, max: usize| {
            !text.is_empty() && text.len() <= max && !text.chars().any(char::is_control)
        };
        matches!(self.state, WorkerState::Completed | WorkerState::Stopped)
            && self.state_changed_at.is_some()
            && self.execution_started_at.is_some()
            && self.execution_ended_at.is_some()
            && self
                .identity
                .as_ref()
                .is_some_and(|(id, parent)| valid_id(id) && parent.as_ref().is_none_or(valid_id))
            && self
                .agent_path
                .as_ref()
                .is_none_or(|path| valid_text(path, 512))
            && self
                .generation
                .as_ref()
                .is_some_and(|id| valid_text(id, 512))
            && self.expected_children.len() <= 1024
            && self.expected_children.iter().all(|id| valid_text(id, 512))
            && self.child_states.len() <= 1024
            && self.child_states.keys().all(|id| valid_text(id, 512))
            && self.child_owners.len() <= 1024
            && self.child_owners.iter().all(|(id, owner)| {
                self.child_states.contains_key(id) && valid_text(id, 512) && valid_id(owner)
            })
            && self.tool_directories.len() <= 4
            && self.tool_directories.iter().all(|path| path.len() <= 4096)
    }

    fn into_lifecycle(self) -> Lifecycle {
        Lifecycle {
            state: self.state,
            state_changed_at: self.state_changed_at,
            last_activity_at: self.last_activity_at,
            identity: self.identity,
            agent_path: self.agent_path,
            declared_depth: self.declared_depth,
            role: self.role,
            expected_children: self.expected_children,
            child_states: self.child_states,
            child_owners: self.child_owners,
            generation: self.generation,
            execution_ended_at: self.execution_ended_at,
            execution_started_at: self.execution_started_at,
            tool_directories: self.tool_directories,
            ..Lifecycle::default()
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    stamp: FileStamp,
    record_limit: u64,
    projection: Projection,
}

#[derive(Serialize)]
struct WriteDocument<'a> {
    version: u8,
    lane: &'a str,
    entries: &'a BTreeMap<String, Entry>,
    ticket_bindings: &'a BTreeMap<String, TicketBinding>,
}

struct BoundedWriter<'a, W> {
    inner: W,
    budget: &'a mut Budget,
    written: u64,
}

impl<W: Write> Write for BoundedWriter<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.budget
            .check()
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "cache write deadline"))?;
        if self.written.saturating_add(bytes.len() as u64) > CACHE_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "cache size limit",
            ));
        }
        if bytes.len() as u64 > self.budget.remaining {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "cache write budget",
            ));
        }
        let written = self.inner.write(bytes)?;
        self.budget
            .take(written as u64)
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "cache write budget"))?;
        self.written = self.written.saturating_add(written as u64);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.budget
            .check()
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "cache write deadline"))?;
        self.inner.flush()
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u8,
    lane: String,
    entries: BTreeMap<String, Entry>,
    #[serde(default)]
    ticket_bindings: BTreeMap<String, TicketBinding>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TicketBinding {
    parent: String,
    child: String,
    ticket: String,
    verified_at: u64,
    rollout_dev: u64,
    rollout_ino: u64,
}

impl TicketBinding {
    fn valid(&self) -> bool {
        !self.parent.is_empty()
            && self.parent.len() <= 512
            && !self.parent.chars().any(char::is_control)
            && !self.child.is_empty()
            && self.child.len() <= 512
            && !self.child.chars().any(char::is_control)
            && self.ticket.len() <= 64
            && crate::work_scope::is_ticket_identifier(&self.ticket)
            && self.verified_at > 0
            && self.rollout_ino > 0
    }
}

/// An optional cache. Any unavailable or invalid cache is treated as a miss.
pub(super) struct CodexTerminalCache {
    path: PathBuf,
    lane: String,
    roots: Vec<PathBuf>,
    entries: BTreeMap<String, Entry>,
    ticket_bindings: BTreeMap<String, TicketBinding>,
    dirty: bool,
}

impl CodexTerminalCache {
    /// Open the active protected role home and load only entries for this exact lane.
    pub(super) fn open(
        role_home: &Path,
        lane: &str,
        roots: Vec<PathBuf>,
        owner_home: &Path,
        budget: &mut Budget,
    ) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        let home = fs::symlink_metadata(role_home).ok()?;
        let owner = fs::metadata(owner_home).ok()?;
        if !home.is_dir()
            || home.uid() != owner.uid()
            || home.mode() & 0o077 != 0
            || role_home.canonicalize().ok().as_deref() != Some(role_home)
        {
            return None;
        }
        let path = role_home.join(CACHE_NAME);
        let mut entries = BTreeMap::new();
        let mut ticket_bindings = BTreeMap::new();
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if !private_file(&meta, home.uid()) || meta.len() > CACHE_LIMIT {
                return None;
            }
            let cap = usize::try_from(meta.len()).ok()?;
            budget.take(meta.len()).ok()?;
            let file = private_open(&path).ok()?;
            if !same_object(&meta, &file.metadata().ok()?) {
                return None;
            }
            let mut bytes = Vec::with_capacity(cap);
            file.take(CACHE_LIMIT + 1).read_to_end(&mut bytes).ok()?;
            if bytes.len() != cap || !same_object(&meta, &fs::symlink_metadata(&path).ok()?) {
                return None;
            }
            let doc: Document = serde_json::from_slice(&bytes).ok()?;
            if doc.version != CACHE_VERSION || !doc.lane.eq_ignore_ascii_case(lane) {
                return None;
            }
            if doc.ticket_bindings.len() > MAX_TICKET_BINDINGS {
                return None;
            }
            entries = doc.entries;
            ticket_bindings = doc
                .ticket_bindings
                .into_iter()
                .filter(|(key, binding)| {
                    binding.valid() && *key == ticket_binding_key(&binding.parent, &binding.child)
                })
                .collect();
        }
        Some(Self {
            path,
            lane: lane.to_ascii_lowercase(),
            roots,
            entries,
            ticket_bindings,
            dirty: false,
        })
    }

    /// Reuse only an unchanged transcript inside a currently verified role session root.
    pub(super) fn get(&self, path: &Path, record_limit: u64) -> Option<Lifecycle> {
        if !self.in_scope(path) {
            return None;
        }
        let before = FileStamp::read(path)?;
        let entry = self.entries.get(&path_key(path))?;
        if entry.stamp != before
            || entry.record_limit > record_limit
            || !(1..=crate::agents::MAX_WORKER_RECORD_LIMIT_BYTES).contains(&entry.record_limit)
            || !entry.projection.valid()
        {
            return None;
        }
        let life = entry.projection.clone().into_lifecycle();
        (FileStamp::read(path).as_ref() == Some(&before)).then_some(life)
    }

    pub(super) fn snapshot(&self, path: &Path) -> Option<FileStamp> {
        self.in_scope(path).then(|| FileStamp::read(path)).flatten()
    }

    pub(super) fn retain_current(&mut self, paths: &[PathBuf]) {
        let current: BTreeSet<_> = paths
            .iter()
            .filter(|path| self.in_scope(path))
            .map(|path| path_key(path))
            .collect();
        let before = self.entries.len();
        self.entries.retain(|key, _| current.contains(key));
        self.dirty |= self.entries.len() != before;
    }

    pub(super) fn ticket_binding(
        &self,
        parent: &str,
        child: &str,
        stamp: &FileStamp,
    ) -> Option<(String, u64)> {
        let binding = self
            .ticket_bindings
            .get(&ticket_binding_key(parent, child))?;
        (binding.parent == parent
            && binding.child == child
            && binding.valid()
            && binding.rollout_dev == stamp.dev
            && binding.rollout_ino == stamp.ino)
            .then(|| (binding.ticket.clone(), binding.verified_at))
    }

    #[implements("FR-057-AC-12")]
    pub(super) fn ticket_binding_matches_file(
        &self,
        parent: &str,
        child: &str,
        stamp: &FileStamp,
    ) -> Option<bool> {
        let binding = self
            .ticket_bindings
            .get(&ticket_binding_key(parent, child))?;
        (binding.parent == parent && binding.child == child && binding.valid())
            .then_some(binding.rollout_dev == stamp.dev && binding.rollout_ino == stamp.ino)
    }

    #[implements("FR-057-AC-12")]
    pub(super) fn remember_ticket_binding(
        &mut self,
        parent: &str,
        child: &str,
        ticket: &str,
        verified_at: u64,
        stamp: &FileStamp,
    ) {
        let binding = TicketBinding {
            parent: parent.to_owned(),
            child: child.to_owned(),
            ticket: ticket.to_ascii_uppercase(),
            verified_at,
            rollout_dev: stamp.dev,
            rollout_ino: stamp.ino,
        };
        if !binding.valid() {
            return;
        }
        let key = ticket_binding_key(parent, child);
        if let Some(previous) = self.ticket_bindings.get(&key)
            && previous.rollout_dev == binding.rollout_dev
            && previous.rollout_ino == binding.rollout_ino
            && (previous.verified_at > binding.verified_at
                || (previous.verified_at == binding.verified_at
                    && previous.ticket == binding.ticket))
        {
            return;
        }
        if !self.ticket_bindings.contains_key(&key)
            && self.ticket_bindings.len() >= MAX_TICKET_BINDINGS
        {
            return;
        }
        self.ticket_bindings.insert(key, binding);
        self.dirty = true;
    }

    pub(super) fn forget_ticket_binding(&mut self, parent: &str, child: &str) {
        if self
            .ticket_bindings
            .remove(&ticket_binding_key(parent, child))
            .is_some()
        {
            self.dirty = true;
        }
    }

    /// Remember a clean terminal projection only when the source stayed at one generation.
    pub(super) fn insert(
        &mut self,
        path: &Path,
        before: &FileStamp,
        life: &Lifecycle,
        record_limit: u64,
    ) {
        if !self.in_scope(path) || FileStamp::read(path).as_ref() != Some(before) {
            return;
        }
        let Some(projection) = Projection::from_lifecycle(life) else {
            return;
        };
        self.entries.insert(
            path_key(path),
            Entry {
                stamp: before.clone(),
                record_limit,
                projection,
            },
        );
        self.dirty = true;
    }

    /// Persist via a private same-directory replacement. Cache write errors are non-fatal.
    pub(super) fn save(&mut self, budget: &mut Budget) {
        if !self.dirty || budget.check().is_err() {
            return;
        }
        let document = WriteDocument {
            version: CACHE_VERSION,
            lane: &self.lane,
            entries: &self.entries,
            ticket_bindings: &self.ticket_bindings,
        };
        let parent = match self.path.parent() {
            Some(parent) => parent,
            None => return,
        };
        if let Ok(mut temp) = tempfile::NamedTempFile::new_in(parent) {
            let serialized = {
                let mut writer = BoundedWriter {
                    inner: temp.as_file_mut(),
                    budget,
                    written: 0,
                };
                serde_json::to_writer(&mut writer, &document).is_ok() && writer.flush().is_ok()
            };
            if serialized && budget.check().is_ok() && temp.persist(&self.path).is_ok() {
                self.dirty = false;
            }
        }
    }

    fn in_scope(&self, path: &Path) -> bool {
        self.roots.iter().any(|root| path.starts_with(root))
    }
}

fn ticket_binding_key(parent: &str, child: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(parent.as_bytes());
    hasher.update([0]);
    hasher.update(child.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn path_key(path: &Path) -> String {
    format!("{:x}", Sha256::digest(path.as_os_str().as_encoded_bytes()))
}

fn private_open(path: &Path) -> std::io::Result<File> {
    use rustix::fs::OFlags;
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .custom_flags(
            (OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK)
                .bits()
                .cast_signed(),
        )
        .open(path)
}

#[cfg(unix)]
fn private_file(meta: &fs::Metadata, uid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.is_file() && meta.uid() == uid && meta.mode() & 0o077 == 0 && meta.nlink() == 1
}

#[cfg(unix)]
fn same_object(left: &fs::Metadata, right: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    left.dev() == right.dev()
        && left.ino() == right.ino()
        && left.len() == right.len()
        && left.mtime() == right.mtime()
        && left.mtime_nsec() == right.mtime_nsec()
        && left.ctime() == right.ctime()
        && left.ctime_nsec() == right.ctime_nsec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{
        collect::{Budget, collect_codex, read_header, read_transcript},
        harness::adapter_for,
        lifecycle::{AgentId, WorkerState},
        probe::SessionFiles,
    };
    use ix_trace_rs::trace;
    use std::time::{Duration, Instant};
    use tempfile::tempdir;

    fn budget(bytes: u64) -> Budget {
        Budget {
            remaining: bytes,
            record_limit: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            deadline: Instant::now() + Duration::from_secs(10),
        }
    }

    fn rollout(id: &str, parent: &str, state: &str, payload: &str) -> String {
        let header = serde_json::json!({
            "type":"session_meta",
            "payload":{
                "id":id,
                "parent_thread_id":parent,
                "agent_path":format!("/root/{id}"),
                "source":{"subagent":{"thread_spawn":{"parent_thread_id":parent,"depth":if parent == "root" {1} else {2},"agent_path":format!("/root/{id}")}}}
            }
        });
        let started = serde_json::json!({
            "type":"event_msg",
            "timestamp":"1970-01-01T00:00:01Z",
            "payload":{"type":"task_started","turn_id":"turn-1"}
        });
        let message = serde_json::json!({
            "type":"response_item",
            "timestamp":"1970-01-01T00:00:02Z",
            "payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":payload}]}
        });
        let mut rows = vec![header.to_string(), started.to_string(), message.to_string()];
        if state == "completed" {
            rows.push(
                serde_json::json!({
                    "type":"event_msg",
                    "timestamp":"1970-01-01T00:00:03Z",
                    "payload":{"type":"task_complete","turn_id":"turn-1"}
                })
                .to_string(),
            );
        }
        rows.join("\n") + "\n"
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn advisory_cache_writer_obeys_collection_deadline_and_size_cap() {
        let mut expired = budget(64);
        expired.deadline = Instant::now() - Duration::from_millis(1);
        let mut output = Vec::new();
        let mut writer = BoundedWriter {
            inner: &mut output,
            budget: &mut expired,
            written: 0,
        };
        assert_eq!(
            writer.write(b"cache").unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );

        let mut short = budget(1);
        let mut output = Vec::new();
        let mut writer = BoundedWriter {
            inner: &mut output,
            budget: &mut short,
            written: 0,
        };
        assert_eq!(
            writer.write(b"two").unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
        assert!(output.is_empty());
        assert_eq!(short.remaining, 1);

        let mut active = budget(64);
        let mut output = Vec::new();
        let mut writer = BoundedWriter {
            inner: &mut output,
            budget: &mut active,
            written: CACHE_LIMIT,
        };
        assert_eq!(
            writer.write(b"x").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(output.is_empty());
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn ticket_binding_cache_is_parent_child_scoped_and_terminal_clearable() {
        use std::os::unix::fs::PermissionsExt;

        let owner = tempdir().unwrap();
        let role_home = owner.path().join("role");
        let sessions = role_home.join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        fs::set_permissions(&role_home, fs::Permissions::from_mode(0o700)).unwrap();
        let lane = "host:dev:lead";
        let mut cache = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions.clone()],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap();
        let stamp = FileStamp {
            dev: 10,
            ino: 20,
            len: 100,
            mtime: 1,
            mtime_nsec: 0,
            ctime: 1,
            ctime_nsec: 0,
        };
        cache.remember_ticket_binding("parent-1", "child-1", "SWM-1388", 1_800_000_000, &stamp);
        cache.save(&mut budget(1024 * 1024));
        cache.remember_ticket_binding("parent-1", "child-1", "SWM-1300", 1_799_999_000, &stamp);
        cache.remember_ticket_binding("parent-1", "child-1", "SWM-1388", 1_800_000_000, &stamp);
        assert!(
            !cache.dirty,
            "same or older evidence does not rewrite the cache"
        );
        let cache_path = role_home.join(CACHE_NAME);
        let bytes = fs::read(&cache_path).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains(owner.path().to_str().unwrap()));

        let mut reloaded = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions.clone()],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap();
        assert_eq!(
            reloaded.ticket_binding("parent-1", "child-1", &stamp),
            Some(("SWM-1388".into(), 1_800_000_000))
        );
        let appended = FileStamp {
            len: 200,
            mtime: 2,
            ..stamp.clone()
        };
        assert_eq!(
            reloaded.ticket_binding("parent-1", "child-1", &appended),
            Some(("SWM-1388".into(), 1_800_000_000)),
            "append on the same rollout keeps its identity"
        );
        assert_eq!(
            reloaded.ticket_binding_matches_file("parent-1", "child-1", &appended),
            Some(true)
        );
        let replacement = FileStamp {
            ino: 21,
            ..stamp.clone()
        };
        assert_eq!(
            reloaded.ticket_binding("parent-1", "child-1", &replacement),
            None,
            "replacement rollout cannot inherit the old child's binding"
        );
        assert_eq!(
            reloaded.ticket_binding_matches_file("parent-1", "child-1", &replacement),
            Some(false)
        );
        reloaded.remember_ticket_binding(
            "parent-1",
            "child-1",
            "SWM-1388",
            1_800_000_000,
            &replacement,
        );
        assert_eq!(
            reloaded.ticket_binding_matches_file("parent-1", "child-1", &replacement),
            Some(true),
            "fresh evidence can establish the replacement in the same second"
        );
        assert_eq!(reloaded.ticket_binding("parent-2", "child-1", &stamp), None);
        reloaded.forget_ticket_binding("parent-1", "child-1");
        reloaded.save(&mut budget(1024 * 1024));
        let cleared = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap();
        assert_eq!(cleared.ticket_binding("parent-1", "child-1", &stamp), None);
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn legacy_cache_schema_is_ignored_without_modifying_it() {
        use std::os::unix::fs::PermissionsExt;

        let owner = tempdir().unwrap();
        let role_home = owner.path().join("role");
        let sessions = role_home.join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        fs::set_permissions(&role_home, fs::Permissions::from_mode(0o700)).unwrap();
        let lane = "host:dev:lead";
        let legacy_path = role_home.join(".ix-board-codex-terminal-cache.json");
        let transcript_path = sessions.join("child.jsonl");
        fs::write(
            &transcript_path,
            rollout("child", "root", "completed", "old lifecycle"),
        )
        .unwrap();
        let adapter = adapter_for("codex").unwrap();
        let mut transcript_budget = budget(1024 * 1024);
        let life = read_transcript(&transcript_path, adapter, &mut transcript_budget).unwrap();
        let snapshot = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions.clone()],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap()
        .snapshot(&transcript_path)
        .unwrap();
        let legacy = serde_json::to_vec(&serde_json::json!({
            "version": 1,
            "lane": lane,
            "entries": {
                path_key(&transcript_path): {
                    "stamp": snapshot,
                    "projection": Projection::from_lifecycle(&life).unwrap(),
                }
            },
        }))
        .unwrap();
        fs::write(&legacy_path, &legacy).unwrap();
        fs::set_permissions(&legacy_path, fs::Permissions::from_mode(0o600)).unwrap();
        let previous_path = role_home.join(".ix-board-codex-terminal-cache-v2.json");
        let previous = br#"{"version":2,"lane":"host:dev:lead","entries":{}}"#;
        fs::write(&previous_path, previous).unwrap();
        fs::set_permissions(&previous_path, fs::Permissions::from_mode(0o600)).unwrap();

        let cache = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .expect("new schema cache opens independently of the legacy file");

        assert!(cache.entries.is_empty());
        assert_eq!(cache.path, role_home.join(CACHE_NAME));
        assert_eq!(fs::read(&legacy_path).unwrap(), legacy);
        assert_eq!(fs::read(&previous_path).unwrap(), previous);
    }

    #[test]
    #[trace("FR-018-AC-20", "FR-057-AC-9", "FR-057-AC-12")]
    fn warm_role_cache_skips_old_terminal_bytes_and_keeps_a_new_branch_live() {
        use std::os::unix::fs::PermissionsExt;

        let owner = tempdir().unwrap();
        let role_home = owner.path().join("role");
        let sessions = role_home.join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        fs::set_permissions(&role_home, fs::Permissions::from_mode(0o700)).unwrap();
        fs::set_permissions(&sessions, fs::Permissions::from_mode(0o700)).unwrap();
        let lane = "host:dev:lead";
        let cache_path = role_home.join(CACHE_NAME);
        let adapter = adapter_for("codex").unwrap();
        let mut cache = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions.clone()],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap();
        let private_text = "PRIVATE-DUMMY-PROMPT-".repeat(240);
        let mut child_paths = Vec::new();
        let mut first_path = None;
        for index in 0..101 {
            let id = format!("child-{index:03}");
            let path = sessions.join(format!("rollout-{id}.jsonl"));
            fs::write(&path, rollout(&id, "root", "completed", &private_text)).unwrap();
            let mut source_budget = budget(1024 * 1024);
            let life = read_transcript(&path, adapter, &mut source_budget).unwrap();
            assert_eq!(life.state, WorkerState::Completed);
            let mut life = life;
            if index == 0 {
                life.expected_children.insert("/root/grandchild".into());
                first_path = Some(path.clone());
            }
            let stamp = cache.snapshot(&path).unwrap();
            cache.insert(
                &path,
                &stamp,
                &life,
                crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            );
            child_paths.push(path);
        }
        cache.save(&mut budget(1024 * 1024));
        let cache_meta = fs::metadata(&cache_path).unwrap();
        assert_eq!(cache_meta.permissions().mode() & 0o777, 0o600);
        let cache_bytes = fs::read(&cache_path).unwrap();
        assert!(!String::from_utf8_lossy(&cache_bytes).contains("PRIVATE-DUMMY-PROMPT"));

        let grandchild = sessions.join("rollout-grandchild.jsonl");
        fs::write(
            &grandchild,
            rollout("grandchild", "child-000", "running", "fresh child"),
        )
        .unwrap();
        let mut warm_cache = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![sessions],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap();
        let mut headers = BTreeMap::new();
        for path in &child_paths {
            let cached = warm_cache
                .get(path, crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES)
                .expect("cached terminal header");
            headers.insert(path.clone(), cached);
        }
        assert!(
            warm_cache.get(&child_paths[0], 4096).is_none(),
            "a lower record limit cannot reuse a looser parse"
        );
        assert!(
            warm_cache
                .get(
                    &child_paths[0],
                    crate::agents::MAX_WORKER_RECORD_LIMIT_BYTES
                )
                .is_some(),
            "a stricter cached parse remains valid under a larger limit"
        );
        let mut header_budget = budget(4096);
        headers.insert(
            grandchild.clone(),
            read_header(&grandchild, adapter, &mut header_budget).unwrap(),
        );
        let mut files = SessionFiles::default();
        let mut warm_budget = budget(64 * 1024);
        collect_codex(
            &headers,
            "root",
            adapter,
            &mut files,
            &mut warm_budget,
            Some(&mut warm_cache),
        );
        assert_eq!(files.workers.len(), 102);
        assert!(files.workers.iter().filter(|worker| worker.id.0.starts_with("child-")).all(
            |worker| worker.state == WorkerState::Completed && worker.descendants_complete
        ));
        assert!(
            files.workers.iter().any(|worker| {
                worker.id.0 == "grandchild" && worker.state == WorkerState::Running
            })
        );
        assert!(warm_budget.remaining > 60 * 1024);

        let first_path = first_path.unwrap();
        let mut changed = fs::OpenOptions::new()
            .append(true)
            .open(&first_path)
            .unwrap();
        writeln!(
            changed,
            "{}",
            serde_json::json!({
                "type":"event_msg",
                "timestamp":"1970-01-01T00:00:04Z",
                "payload":{"type":"task_started","turn_id":"turn-2"}
            })
        )
        .unwrap();
        assert!(
            warm_cache
                .get(
                    &first_path,
                    crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES
                )
                .is_none()
        );
        let mut changed_budget = budget(1024 * 1024);
        let changed_life = read_transcript(&first_path, adapter, &mut changed_budget).unwrap();
        assert_eq!(changed_life.state, WorkerState::Running);
        let mut strict_budget = budget(1024 * 1024);
        strict_budget.record_limit = 4096;
        assert_eq!(
            read_transcript(&first_path, adapter, &mut strict_budget).unwrap_err(),
            "record_size_limit"
        );

        let mut corrupt: Document =
            serde_json::from_slice(&fs::read(&cache_path).unwrap()).unwrap();
        let second_key = path_key(&child_paths[1]);
        corrupt
            .entries
            .get_mut(&second_key)
            .unwrap()
            .projection
            .identity = Some((AgentId(String::new()), None));
        fs::write(&cache_path, serde_json::to_vec(&corrupt).unwrap()).unwrap();
        let mut invalid_cache = CodexTerminalCache::open(
            &role_home,
            lane,
            vec![child_paths[1].parent().unwrap().to_owned()],
            owner.path(),
            &mut budget(1024 * 1024),
        )
        .unwrap();
        assert!(
            invalid_cache
                .get(
                    &child_paths[1],
                    crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES
                )
                .is_none()
        );
        let mut fallback_budget = budget(1024 * 1024);
        assert_eq!(
            read_transcript(&child_paths[1], adapter, &mut fallback_budget)
                .unwrap()
                .state,
            WorkerState::Completed
        );
    }
}
