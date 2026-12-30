// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::implements;
use relay_work_wire::Binding;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

const MAX_ENV_BYTES: u64 = 1024 * 1024;
const MAX_HOOK_ANCESTORS: usize = 32;

/// A held proc directory identifies one process even if its PID is recycled.
pub(super) struct CodexProcess {
    pid: u32,
    path: PathBuf,
    directory: File,
}

impl CodexProcess {
    pub(super) fn open(binding: &Binding) -> Option<Self> {
        let path = PathBuf::from(format!("/proc/{}", binding.process_id));
        let directory = File::open(&path).ok()?;
        Some(Self {
            pid: binding.process_id,
            path,
            directory,
        })
    }

    pub(super) fn start_ticks(&self) -> Option<u64> {
        let stat = fs::read_to_string(format!("/proc/self/fd/{}/stat", self.directory.as_raw_fd()))
            .ok()?;
        relay_core::socket_status::start_time_from_stat(&stat)?
            .parse()
            .ok()
    }

    pub(super) fn working_directory(&self) -> Option<PathBuf> {
        fs::read_link(format!("/proc/self/fd/{}/cwd", self.directory.as_raw_fd())).ok()
    }

    /// Require the current hook to descend from this held process incarnation.
    #[implements("FR-057-AC-24")]
    pub(super) fn owns_callback(&self, start_ticks: u64) -> bool {
        self.still_current()
            && self.start_ticks() == Some(start_ticks)
            && has_ancestor(std::process::id(), self.pid, start_ticks, process_link)
            && self.still_current()
            && self.start_ticks() == Some(start_ticks)
    }

    pub(super) fn role_environment(
        &self,
        pane: &str,
    ) -> Result<Option<RoleEnvironment>, &'static str> {
        role_environment(&self.environment()?, pane)
    }

    fn environment(&self) -> Result<Vec<u8>, &'static str> {
        let mut bytes = Vec::new();
        File::open(format!(
            "/proc/self/fd/{}/environ",
            self.directory.as_raw_fd()
        ))
        .and_then(|file| file.take(MAX_ENV_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|_| "Codex recipient process environment unavailable")?;
        if bytes.len() as u64 > MAX_ENV_BYTES {
            return Err("Codex recipient process environment exceeds limit");
        }
        Ok(bytes)
    }

    /// Read only tracker cache path settings from the verified role process.
    pub(super) fn board_cache(&self, owner_home: &Path) -> Result<PathBuf, &'static str> {
        board_cache_from_environment(&self.environment()?, owner_home)
    }

    pub(super) fn still_current(&self) -> bool {
        self.directory.metadata().ok().is_some_and(|before| {
            fs::metadata(&self.path)
                .is_ok_and(|after| before.dev() == after.dev() && before.ino() == after.ino())
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ProcessLink {
    parent: u32,
    start_ticks: u64,
}

fn process_link(pid: u32) -> Option<ProcessLink> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_, fields) = stat.rsplit_once(')')?;
    Some(ProcessLink {
        parent: fields.split_whitespace().nth(1)?.parse().ok()?,
        start_ticks: relay_core::socket_status::start_time_from_stat(&stat)?
            .parse()
            .ok()?,
    })
}

fn has_ancestor(
    caller: u32,
    ancestor: u32,
    ancestor_start: u64,
    mut read: impl FnMut(u32) -> Option<ProcessLink>,
) -> bool {
    if caller == ancestor || ancestor == 0 || ancestor_start == 0 {
        return false;
    }
    let mut pid = caller;
    let mut chain = Vec::new();
    for _ in 0..MAX_HOOK_ANCESTORS {
        let Some(link) = read(pid) else {
            return false;
        };
        if link.start_ticks < ancestor_start {
            return false;
        }
        chain.push((pid, link));
        if pid == ancestor {
            return link.start_ticks == ancestor_start
                && chain.into_iter().all(|(pid, link)| read(pid) == Some(link));
        }
        if link.parent == 0 || link.parent == pid {
            return false;
        }
        pid = link.parent;
    }
    false
}

fn board_cache_from_environment(bytes: &[u8], owner_home: &Path) -> Result<PathBuf, &'static str> {
    let setting = |key: &[u8]| {
        let mut values = bytes
            .split(|byte| *byte == 0)
            .filter_map(|entry| entry.strip_prefix(key));
        let value = values.next().filter(|value| !value.is_empty());
        if values.next().is_some() {
            return Err("ambiguous tracker cache setting in verified role process");
        }
        Ok(value.map(|value| PathBuf::from(OsStr::from_bytes(value))))
    };
    if let Some(path) = setting(b"IX_BOARD_CACHE_PATH=")? {
        return path
            .is_absolute()
            .then_some(path)
            .ok_or("verified role tracker cache path is not absolute");
    }
    let directory = setting(b"XDG_CACHE_HOME=")?
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| owner_home.join(".cache"));
    Ok(directory.join("ix-board/linear.sqlite3"))
}

pub(super) struct RoleEnvironment {
    pub(super) home: OsString,
    pub(super) socket: OsString,
}

fn role_environment(bytes: &[u8], pane: &str) -> Result<Option<RoleEnvironment>, &'static str> {
    let mut home = None;
    let mut socket = None;
    let mut process_pane = None;
    for entry in bytes.split(|byte| *byte == 0) {
        let Some((slot, value)) = [
            (b"CODEX_HOME=".as_slice(), &mut home),
            (b"HERDR_SOCKET_PATH=".as_slice(), &mut socket),
            (b"HERDR_PANE_ID=".as_slice(), &mut process_pane),
        ]
        .into_iter()
        .find_map(|(key, slot)| entry.strip_prefix(key).map(|value| (slot, value))) else {
            continue;
        };
        if slot.replace(value).is_some() {
            return Err("ambiguous Codex recipient process environment");
        }
    }
    let Some(home) = home.filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let socket = socket.ok_or("Codex recipient Herdr socket unavailable")?;
    if process_pane != Some(pane.as_bytes()) {
        return Err("Codex recipient process pane changed");
    }
    if ![home, socket]
        .iter()
        .all(|path| Path::new(OsStr::from_bytes(path)).is_absolute())
    {
        return Err("Codex recipient role home or Herdr socket is not absolute");
    }
    Ok(Some(RoleEnvironment {
        home: OsString::from_vec(home.to_vec()),
        socket: OsString::from_vec(socket.to_vec()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-24")]
    fn native_callback_ancestry_requires_exact_current_kernel_generation() {
        let link = |pid| match pid {
            100 => Some(ProcessLink {
                parent: 1,
                start_ticks: 20,
            }),
            200 => Some(ProcessLink {
                parent: 100,
                start_ticks: 25,
            }),
            300 => Some(ProcessLink {
                parent: 200,
                start_ticks: 30,
            }),
            400 => Some(ProcessLink {
                parent: 1,
                start_ticks: 30,
            }),
            _ => None,
        };
        assert!(has_ancestor(200, 100, 20, link));
        assert!(has_ancestor(300, 100, 20, link));
        assert!(!has_ancestor(400, 100, 20, link));
        assert!(!has_ancestor(500, 100, 20, link));
        assert!(!has_ancestor(300, 100, 19, link));
        assert!(!has_ancestor(100, 100, 20, link));
        let mut child_reads = 0;
        assert!(!has_ancestor(300, 100, 20, |pid| {
            if pid == 300 {
                child_reads += 1;
                if child_reads == 2 {
                    return Some(ProcessLink {
                        parent: 1,
                        start_ticks: 30,
                    });
                }
            }
            link(pid)
        }));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-4")]
    fn role_environment_requires_the_bound_native_pane_and_unique_paths() {
        let bytes = b"UNRELATED=redacted\0CODEX_HOME=/roles/current\0HERDR_SOCKET_PATH=/hm/socket\0HERDR_PANE_ID=w1:p2\0";
        let source = role_environment(bytes, "w1:p2").unwrap().unwrap();
        assert_eq!(source.home, "/roles/current");
        assert_eq!(source.socket, "/hm/socket");
        assert!(role_environment(bytes, "w1:p3").is_err());
        assert!(
            role_environment(
                &[bytes.as_slice(), b"CODEX_HOME=/roles/other\0"].concat(),
                "w1:p2"
            )
            .is_err()
        );
        assert!(role_environment(b"CODEX_HOME=/roles/current\0", "w1:p2").is_err());
        assert!(
            role_environment(b"HERDR_PANE_ID=w1:p2\0", "w1:p2")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-4")]
    fn role_cache_is_bound_to_native_environment_and_has_a_host_default() {
        let owner = Path::new("/home/role");
        assert_eq!(
            board_cache_from_environment(
                b"IX_BOARD_CACHE_PATH=/private/tracker.sqlite3\0XDG_CACHE_HOME=/different\0",
                owner
            )
            .unwrap(),
            Path::new("/private/tracker.sqlite3")
        );
        assert_eq!(
            board_cache_from_environment(b"XDG_CACHE_HOME=/private/cache\0", owner).unwrap(),
            Path::new("/private/cache/ix-board/linear.sqlite3")
        );
        assert_eq!(
            board_cache_from_environment(b"", owner).unwrap(),
            Path::new("/home/role/.cache/ix-board/linear.sqlite3")
        );
        assert!(board_cache_from_environment(b"IX_BOARD_CACHE_PATH=relative\0", owner).is_err());
        assert!(
            board_cache_from_environment(
                b"IX_BOARD_CACHE_PATH=/one\0IX_BOARD_CACHE_PATH=/two\0",
                owner
            )
            .is_err()
        );
    }
}
