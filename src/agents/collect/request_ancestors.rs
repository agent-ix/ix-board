// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded metadata ancestry for request accounting, never native-turn authority.

use super::{
    Availability, Budget, MAX_IDENTITY_READ_BYTES, RoleHomeScope, adapter_for, codex_paths,
    read_header,
};
use ix_trace_rs::implements;
use std::{
    collections::BTreeSet,
    path::Path,
    time::{Duration, Instant},
};

/// Native root session and the protected role-home lane, when one supplied the files.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct CodexRequestRoot {
    /// Root native session read from the bounded metadata chain.
    pub(crate) session: String,
    /// Lane bound by the protected generated role manifest.
    pub(crate) lane: Option<String>,
}

#[implements("FR-066-AC-13")]
pub(crate) fn codex_request_root(
    home: &Path,
    session: &str,
    role: Option<(&Path, &Path)>,
) -> Result<CodexRequestRoot, &'static str> {
    if !protected_root(home) {
        return Err("native request session root is not protected");
    }
    let mut availability = Availability::available();
    let mut budget = Budget {
        remaining: MAX_IDENTITY_READ_BYTES,
        record_limit: 4 * 1024 * 1024,
        deadline: Instant::now() + Duration::from_secs(2),
    };
    let scope = role
        .map(|(role_home, socket)| {
            RoleHomeScope::for_request_attribution(home, role_home, socket, &mut budget)
                .ok_or("native request role home does not match its protected socket binding")
        })
        .transpose()?;
    let paths = codex_paths(
        home,
        scope.as_ref(),
        &mut availability,
        &mut budget,
        &mut Vec::new(),
    );
    if !availability.complete {
        return Err("native request ancestry discovery is incomplete");
    }
    let adapter = adapter_for("codex").ok_or("Codex parser unavailable")?;
    let mut seen = BTreeSet::new();
    let mut current = session.to_owned();
    for _ in 0..8 {
        budget.check()?;
        if !seen.insert(current.clone()) || current.parse::<relay_core::SessionId>().is_err() {
            return Err("native request ancestry is cyclic or invalid");
        }
        let suffix = format!("-{current}.jsonl");
        let mut matches = paths.iter().filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().ends_with(&suffix))
        });
        let path = matches
            .next()
            .ok_or("native request ancestor transcript is missing")?;
        if matches.next().is_some() {
            return Err("native request ancestor transcript is ambiguous");
        }
        let header = read_header(path, adapter, &mut budget)?;
        if !header.issues.is_empty() {
            return Err("native request ancestor metadata conflicts");
        }
        let (id, parent) = header
            .identity
            .ok_or("native request ancestor identity missing")?;
        if id.0 != current {
            return Err("native request ancestor identity differs from its filename");
        }
        match parent {
            Some(parent) => current = parent.0,
            None if seen.len() > 1 => {
                return Ok(CodexRequestRoot {
                    session: current,
                    lane: scope.as_ref().map(|scope| scope.lane.clone()),
                });
            }
            None => return Err("native request caller is not a child"),
        }
    }
    Err("native request ancestry exceeds its depth bound")
}

#[cfg(unix)]
fn protected_root(home: &Path) -> bool {
    use std::{fs, os::unix::fs::MetadataExt};
    let Ok(owner) = fs::metadata(home) else {
        return false;
    };
    home.is_absolute()
        && [home.join(".codex"), home.join(".codex/sessions")]
            .iter()
            .all(|path| {
                fs::symlink_metadata(path).is_ok_and(|metadata| {
                    metadata.is_dir()
                        && metadata.uid() == owner.uid()
                        && metadata.mode() & 0o022 == 0
                })
            })
}

#[cfg(not(unix))]
fn protected_root(_: &Path) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    fn request_root(
        home: &Path,
        session: &str,
        role: Option<(&Path, &Path)>,
    ) -> Result<String, &'static str> {
        super::codex_request_root(home, session, role).map(|root| root.session)
    }

    fn write(home: &Path, filename: &str, id: &str, parent: Option<&str>, nested: Option<&str>) {
        let root = home.join(".codex/sessions");
        std::fs::create_dir_all(&root).unwrap();
        let mut payload = json!({"id":id,"source":"cli"});
        if let Some(parent) = parent {
            payload["parent_thread_id"] = parent.into();
        }
        if let Some(parent) = nested {
            payload["source"] = json!({"subagent":{"thread_spawn":{"parent_thread_id":parent,"depth":1,"agent_path":"/root/review"}}});
        }
        std::fs::write(
            root.join(format!("rollout-{filename}.jsonl")),
            format!("{}\n", json!({"type":"session_meta","payload":payload})),
        )
        .unwrap();
    }

    #[test]
    #[trace("FR-066-AC-13")]
    fn native_request_ancestry_uses_exact_unique_metadata_and_rejects_conflicts() {
        let home = tempfile::tempdir().unwrap();
        write(
            home.path(),
            "child",
            "child",
            Some("parent"),
            Some("parent"),
        );
        write(home.path(), "parent", "parent", Some("root"), Some("root"));
        write(home.path(), "root", "root", None, None);
        assert_eq!(request_root(home.path(), "child", None), Ok("root".into()));
        assert!(request_root(home.path(), "root", None).is_err());
        write(
            home.path(),
            "child",
            "other-child",
            Some("parent"),
            Some("parent"),
        );
        assert!(request_root(home.path(), "child", None).is_err());
        write(
            home.path(),
            "child",
            "child",
            Some("parent"),
            Some("wrong-parent"),
        );
        assert!(request_root(home.path(), "child", None).is_err());
        write(
            home.path(),
            "child",
            "child",
            Some("missing"),
            Some("missing"),
        );
        assert!(request_root(home.path(), "child", None).is_err());
        write(
            home.path(),
            "child",
            "child",
            Some("parent"),
            Some("parent"),
        );
        write(
            home.path(),
            "duplicate-parent",
            "parent",
            Some("root"),
            Some("root"),
        );
        assert!(request_root(home.path(), "child", None).is_err());
    }

    #[test]
    #[trace("FR-066-AC-13")]
    fn native_request_ancestry_rejects_cycles_and_excessive_depth() {
        let home = tempfile::tempdir().unwrap();
        write(
            home.path(),
            "child",
            "child",
            Some("parent"),
            Some("parent"),
        );
        write(
            home.path(),
            "parent",
            "parent",
            Some("child"),
            Some("child"),
        );
        assert!(request_root(home.path(), "child", None).is_err());
        for index in 0..9 {
            let id = format!("thread-{index}");
            let parent = (index < 8).then(|| format!("thread-{}", index + 1));
            write(home.path(), &id, &id, parent.as_deref(), parent.as_deref());
        }
        assert!(request_root(home.path(), "thread-0", None).is_err());
    }

    #[test]
    #[trace("FR-066-AC-13")]
    fn native_fork_first_header_owns_identity_before_copied_parent_metadata() {
        let home = tempfile::tempdir().unwrap();
        let child = "00000000-0000-7000-8000-000000000002";
        let root = "00000000-0000-7000-8000-000000000001";
        write(home.path(), root, root, None, None);
        let copied_parent = std::fs::read_to_string(
            home.path()
                .join(format!(".codex/sessions/rollout-{root}.jsonl")),
        )
        .unwrap();
        let fork = json!({"timestamp":"2026-12-30T09:37:00Z","type":"session_meta","payload":{
            "id":child,"parent_thread_id":root,"cwd":"/workspace/review",
            "originator":"codex_cli_rs","cli_version":"fixture","model_provider":"openai",
            "source":{"subagent":{"thread_spawn":{"parent_thread_id":root,
                "depth":1,"agent_path":"/root/review_7045_api"}}}
        }});
        std::fs::write(
            home.path()
                .join(format!(".codex/sessions/rollout-{child}.jsonl")),
            format!("{fork}\n{copied_parent}"),
        )
        .unwrap();
        assert_eq!(request_root(home.path(), child, None), Ok(root.into()));
        assert!(request_root(home.path(), "unknown-session", None).is_err());
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-066-AC-13")]
    fn generated_role_reviewer_uses_protected_role_sessions_and_exact_manifest_socket() {
        use std::{fs, os::unix::fs::PermissionsExt};
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join(".codex/sessions")).unwrap();
        let registry = home.path().join("role-homes");
        let role = registry.join("aidlc-core");
        let sessions = role.join("sessions");
        fs::create_dir_all(&sessions).unwrap();
        for path in [&registry, &role, &sessions] {
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let socket = home.path().join("herdr.sock");
        let manifest = role.join(".codex-role-lane.json");
        fs::write(
            &manifest,
            json!({"lane":"titan:dev:aidlc-core","socket":socket}).to_string(),
        )
        .unwrap();
        fs::set_permissions(&manifest, fs::Permissions::from_mode(0o600)).unwrap();
        let records =
            include_str!("../../../tests/fixtures/review-post/generated-reviewer-metadata.jsonl");
        let child = "01a2c651-39ae-7833-8076-7307a4e1acfe";
        let parent = "01a2c58e-3e5d-7871-b1ef-e398fd78b3da";
        fs::write(sessions.join(format!("rollout-{child}.jsonl")), records).unwrap();
        fs::write(
            sessions.join(format!("rollout-{parent}.jsonl")),
            records.lines().nth(1).unwrap(),
        )
        .unwrap();
        assert!(request_root(home.path(), child, None).is_err());
        let found = super::codex_request_root(home.path(), child, Some((&role, &socket))).unwrap();
        assert_eq!(found.session, parent);
        assert_eq!(found.lane.as_deref(), Some("titan:dev:aidlc-core"));
        assert!(
            request_root(
                home.path(),
                child,
                Some((&role, &home.path().join("other.sock")))
            )
            .is_err()
        );
        fs::set_permissions(&manifest, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(request_root(home.path(), child, Some((&role, &socket))).is_err());
    }
}
