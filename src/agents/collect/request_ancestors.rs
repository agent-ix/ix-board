// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded metadata ancestry for request accounting, never native-turn authority.

use super::{Availability, Budget, MAX_IDENTITY_READ_BYTES, adapter_for, codex_paths, read_header};
use ix_trace_rs::implements;
use std::{
    collections::BTreeSet,
    path::Path,
    time::{Duration, Instant},
};

#[implements("FR-066-AC-13")]
pub(crate) fn codex_request_root(home: &Path, session: &str) -> Result<String, &'static str> {
    if !protected_root(home) {
        return Err("native request session root is not protected");
    }
    let mut availability = Availability::available();
    let mut budget = Budget {
        remaining: MAX_IDENTITY_READ_BYTES,
        record_limit: 4 * 1024 * 1024,
        deadline: Instant::now() + Duration::from_secs(2),
    };
    let paths = codex_paths(home, None, &mut availability, &mut budget, &mut Vec::new());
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
            None if seen.len() > 1 => return Ok(current),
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
        assert_eq!(codex_request_root(home.path(), "child"), Ok("root".into()));
        assert!(codex_request_root(home.path(), "root").is_err());
        write(
            home.path(),
            "child",
            "other-child",
            Some("parent"),
            Some("parent"),
        );
        assert!(codex_request_root(home.path(), "child").is_err());
        write(
            home.path(),
            "child",
            "child",
            Some("parent"),
            Some("wrong-parent"),
        );
        assert!(codex_request_root(home.path(), "child").is_err());
        write(
            home.path(),
            "child",
            "child",
            Some("missing"),
            Some("missing"),
        );
        assert!(codex_request_root(home.path(), "child").is_err());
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
        assert!(codex_request_root(home.path(), "child").is_err());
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
        assert!(codex_request_root(home.path(), "child").is_err());
        for index in 0..9 {
            let id = format!("thread-{index}");
            let parent = (index < 8).then(|| format!("thread-{}", index + 1));
            write(home.path(), &id, &id, parent.as_deref(), parent.as_deref());
        }
        assert!(codex_request_root(home.path(), "thread-0").is_err());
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
        assert_eq!(codex_request_root(home.path(), child), Ok(root.into()));
        assert!(codex_request_root(home.path(), "unknown-session").is_err());
    }
}
