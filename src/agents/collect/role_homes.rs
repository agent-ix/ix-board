// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{Availability, Budget, read_bytes};
use ix_trace_rs::implements;
use serde::Deserialize;
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};

const MANIFEST: &str = ".codex-role-lane.json";
const MAX_MANIFEST_BYTES: u64 = 4_096;
const MAX_ROLE_HOME_ENTRIES: usize = 128;

pub(crate) struct RoleHomeScope {
    pub(super) role_home: PathBuf,
    pub(super) socket: PathBuf,
    pub(super) lane: String,
}

impl RoleHomeScope {
    #[implements("FR-066-AC-13")]
    pub(super) fn for_request_attribution(
        home: &Path,
        role_home: &Path,
        socket: &Path,
        budget: &mut Budget,
    ) -> Option<Self> {
        if !role_home.is_absolute() || !socket.is_absolute() {
            return None;
        }
        let owner = fs::metadata(home).ok()?;
        let binding = role_binding(role_home, &owner, budget)?;
        (binding.socket == socket).then(|| Self {
            role_home: role_home.to_owned(),
            socket: binding.socket,
            lane: binding.lane,
        })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn verified_environment(role_home: PathBuf, socket: PathBuf, lane: String) -> Self {
        Self {
            role_home,
            socket,
            lane,
        }
    }

    pub(crate) fn from_env(lane_key: &str) -> Option<Self> {
        Some(Self {
            role_home: std::env::var_os("CODEX_HOME")?.into(),
            socket: std::env::var_os("HERDR_SOCKET_PATH")?.into(),
            lane: std::env::var(lane_key).ok()?,
        })
    }

    #[implements("FR-057-AC-9")]
    pub(crate) fn current_matches(lane: &str) -> bool {
        let Some(role_home) = std::env::var_os("CODEX_HOME").map(PathBuf::from) else {
            return false;
        };
        let Some(socket) = std::env::var_os("HERDR_SOCKET_PATH").map(PathBuf::from) else {
            return false;
        };
        let Some(owner_home) = std::env::var_os("HOME").map(PathBuf::from) else {
            return false;
        };
        let scope = Self {
            role_home,
            socket,
            lane: lane.into(),
        };
        Self::matches_home(&owner_home, &scope)
    }

    pub(crate) fn matches_home(owner_home: &Path, scope: &Self) -> bool {
        if !scope.role_home.is_absolute() || !scope.socket.is_absolute() {
            return false;
        }
        let Ok(owner) = fs::metadata(owner_home) else {
            return false;
        };
        let mut budget = Budget {
            record_limit: MAX_MANIFEST_BYTES,
            remaining: MAX_MANIFEST_BYTES,
            deadline: std::time::Instant::now() + std::time::Duration::from_millis(100),
        };
        role_binding(&scope.role_home, &owner, &mut budget)
            .is_some_and(|binding| binding.matches(scope))
    }
}

#[derive(Deserialize)]
struct RoleBinding {
    lane: String,
    socket: PathBuf,
}

impl RoleBinding {
    fn matches(&self, scope: &RoleHomeScope) -> bool {
        self.lane.eq_ignore_ascii_case(&scope.lane) && self.socket == scope.socket
    }
}

#[cfg(unix)]
fn owned_with_permissions(metadata: &Metadata, home: &Metadata, forbidden: u32) -> bool {
    use std::os::unix::fs::MetadataExt;

    metadata.uid() == home.uid() && metadata.mode() & forbidden == 0
}

#[cfg(not(unix))]
fn owned_with_permissions(_: &Metadata, _: &Metadata, _: u32) -> bool {
    false
}

fn role_binding(path: &Path, owner: &Metadata, budget: &mut Budget) -> Option<RoleBinding> {
    let dir = fs::symlink_metadata(path).ok()?;
    if !dir.is_dir() || !owned_with_permissions(&dir, owner, 0o077) {
        return None;
    }
    let path = path.join(MANIFEST);
    let metadata = fs::symlink_metadata(&path).ok()?;
    if !metadata.is_file() || !owned_with_permissions(&metadata, owner, 0o077) {
        return None;
    }
    let bytes = read_bytes(&path, MAX_MANIFEST_BYTES, budget).ok()?;
    let binding: RoleBinding = serde_json::from_slice(&bytes).ok()?;
    (crate::relay_address::is_valid(&binding.lane)
        && !binding.lane.chars().any(char::is_control)
        && binding.socket.is_absolute())
    .then_some(binding)
}

fn session_root(path: &Path, owner: &Metadata, availability: &mut Availability) -> Option<PathBuf> {
    let sessions = path.join("sessions");
    match fs::symlink_metadata(&sessions) {
        Ok(dir) if dir.is_dir() && owned_with_permissions(&dir, owner, 0o077) => Some(sessions),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        _ => {
            availability.missing("role_sessions_directory_unavailable");
            None
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    #[trace("FR-057-AC-9", "FR-058-AC-2")]
    fn budget_selector_requires_the_exact_protected_role_home_lane_and_socket() {
        let owner_home = tempfile::tempdir().unwrap();
        let role_home = owner_home.path().join("role");
        fs::create_dir(&role_home).unwrap();
        fs::set_permissions(&role_home, fs::Permissions::from_mode(0o700)).unwrap();
        let manifest = role_home.join(MANIFEST);
        fs::write(
            &manifest,
            r#"{"lane":"titan:dev:aidlc-process","socket":"/home/peter/.config/herdr/herdr.sock"}"#,
        )
        .unwrap();
        fs::set_permissions(&manifest, fs::Permissions::from_mode(0o600)).unwrap();
        let scope = RoleHomeScope {
            role_home: role_home.clone(),
            socket: "/home/peter/.config/herdr/herdr.sock".into(),
            lane: "titan:dev:aidlc-process".into(),
        };

        assert!(RoleHomeScope::matches_home(owner_home.path(), &scope));
        assert!(!RoleHomeScope::matches_home(
            owner_home.path(),
            &RoleHomeScope {
                lane: "titan:dev:aidlc-core".into(),
                ..scope
            }
        ));
        assert!(!RoleHomeScope::matches_home(
            owner_home.path(),
            &RoleHomeScope {
                role_home,
                socket: "/tmp/other-herdr.sock".into(),
                lane: "titan:dev:aidlc-process".into(),
            }
        ));
    }
}

/// Locate only the session stores bound to this configured local lane and socket.
#[implements("FR-018-AC-20", "FR-057-AC-9")]
pub(super) fn session_roots(
    home: &Path,
    scope: &RoleHomeScope,
    availability: &mut Availability,
    budget: &mut Budget,
) -> Vec<PathBuf> {
    if !scope.role_home.is_absolute() || !scope.socket.is_absolute() {
        return Vec::new();
    }
    let Ok(home) = home.canonicalize() else {
        return Vec::new();
    };
    let Ok(owner) = fs::metadata(&home) else {
        return Vec::new();
    };
    let Ok(active) = scope.role_home.canonicalize() else {
        return Vec::new();
    };
    match role_binding(&scope.role_home, &owner, budget) {
        Some(binding) if binding.matches(scope) => {}
        // A trusted home for another lane is not an evidence source for this probe.
        Some(binding) if !binding.lane.eq_ignore_ascii_case(&scope.lane) => return Vec::new(),
        _ => {
            if fs::symlink_metadata(scope.role_home.join(MANIFEST)).is_ok() {
                availability.missing("role_home_binding_unavailable");
            }
            return Vec::new();
        }
    }
    let mut roots: Vec<_> = session_root(&active, &owner, availability)
        .into_iter()
        .collect();
    let Some(registry) = active.parent() else {
        return roots;
    };
    // A writable shared registry cannot establish the provenance of siblings.
    if !fs::metadata(registry)
        .is_ok_and(|dir| dir.is_dir() && owned_with_permissions(&dir, &owner, 0o022))
    {
        return roots;
    }
    let Ok(entries) = fs::read_dir(registry) else {
        availability.missing("role_home_directory_unreadable");
        return roots;
    };
    for (index, entry) in entries.enumerate() {
        if index >= MAX_ROLE_HOME_ENTRIES || budget.check().is_err() {
            availability.missing("role_home_discovery_limit");
            break;
        }
        let Ok(entry) = entry else {
            availability.missing("role_home_entry_unreadable");
            continue;
        };
        let path = entry.path();
        if path != active && role_binding(&path, &owner, budget).is_some_and(|b| b.matches(scope)) {
            roots.extend(session_root(&path, &owner, availability));
        }
    }
    roots.sort();
    roots
}
