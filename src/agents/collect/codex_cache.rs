// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Private cache of unchanged, clean terminal Codex child lifecycle projections.

use super::{Budget, Lifecycle, WorkerRole, WorkerState};
use crate::agents::lifecycle::AgentId;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const CACHE_NAME: &str = ".ix-board-codex-terminal-cache.json";
const CACHE_LIMIT: u64 = 16 * 1024 * 1024;
const CACHE_VERSION: u8 = 1;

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
            || life.issues.len() > 0
            || life.identity.is_none()
            || life.expected_children.len() > 1024
            || life.child_states.len() > 1024
            || life.child_owners.len() > 1024
            || life.tool_directories.len() > 4
        {
            return None;
        }
        Some(Self {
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
        })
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
    projection: Projection,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Document {
    version: u8,
    lane: String,
    entries: BTreeMap<String, Entry>,
}

/// An optional cache. Any unavailable or invalid cache is treated as a miss.
pub(super) struct CodexTerminalCache {
    path: PathBuf,
    lane: String,
    roots: Vec<PathBuf>,
    entries: BTreeMap<String, Entry>,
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
            entries = doc.entries;
        }
        Some(Self {
            path,
            lane: lane.to_ascii_lowercase(),
            roots,
            entries,
            dirty: false,
        })
    }

    /// Reuse only an unchanged transcript inside a currently verified role session root.
    pub(super) fn get(&self, path: &Path) -> Option<Lifecycle> {
        if !self.in_scope(path) {
            return None;
        }
        let before = FileStamp::read(path)?;
        let entry = self.entries.get(&path_key(path))?;
        if entry.stamp != before {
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

    /// Remember a clean terminal projection only when the source stayed at one generation.
    pub(super) fn insert(&mut self, path: &Path, before: &FileStamp, life: &Lifecycle) {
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
                projection,
            },
        );
        self.dirty = true;
    }

    /// Persist via a private same-directory replacement. Cache write errors are non-fatal.
    pub(super) fn save(&mut self) {
        if !self.dirty {
            return;
        }
        let Ok(bytes) = serde_json::to_vec(&Document {
            version: CACHE_VERSION,
            lane: self.lane.clone(),
            entries: std::mem::take(&mut self.entries),
        }) else {
            return;
        };
        if bytes.len() as u64 > CACHE_LIMIT {
            return;
        }
        let parent = match self.path.parent() {
            Some(parent) => parent,
            None => return,
        };
        if let Ok(mut temp) = tempfile::NamedTempFile::new_in(parent) {
            if temp.write_all(&bytes).is_ok() && temp.as_file().sync_all().is_ok() {
                let _ = temp.persist(&self.path);
            }
        }
    }

    fn in_scope(&self, path: &Path) -> bool {
        self.roots.iter().any(|root| path.starts_with(root))
    }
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
        lifecycle::WorkerState,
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
            cache.insert(&path, &stamp, &life);
            child_paths.push(path);
        }
        cache.save();
        let cache_meta = fs::metadata(&cache_path).unwrap();
        assert_eq!(cache_meta.mode() & 0o777, 0o600);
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
            let cached = warm_cache.get(path).expect("cached terminal header");
            headers.insert(path.clone(), cached);
        }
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
        assert!(warm_cache.get(&first_path).is_none());
        let mut changed_budget = budget(1024 * 1024);
        let changed_life = read_transcript(&first_path, adapter, &mut changed_budget).unwrap();
        assert_eq!(changed_life.state, WorkerState::Running);
    }
}
