// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Extract only unambiguous ticket evidence. Never execute Git or follow a tool
//! command, prompt, inherited session cwd or worker nickname.

use super::{Budget, read_bytes};
use ix_trace_rs::implements;
use std::{collections::BTreeSet, fs, path::Path};

#[implements("FR-057-AC-12")]
fn read(path: &Path, budget: &mut Budget) -> Option<String> {
    if !fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    String::from_utf8(read_bytes(path, 4096, budget).ok()?).ok()
}

#[implements("FR-057-AC-12")]
fn identifier(value: &str) -> Option<String> {
    let mut found = None;
    for (at, _) in value.match_indices('-') {
        let team = value[..at]
            .rsplit(|c: char| !c.is_ascii_alphanumeric())
            .next()?;
        let number = value[at + 1..]
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()?;
        let candidate = format!("{team}-{number}").to_ascii_uppercase();
        if crate::work_scope::is_ticket_identifier(&candidate) && found.replace(candidate).is_some()
        {
            return None;
        }
    }
    found
}

#[implements("FR-057-AC-12")]
fn root(cwd: &str) -> Result<Option<&Path>, ()> {
    let directory = Path::new(cwd);
    if !directory.is_absolute()
        || directory
            .components()
            .any(|p| p == std::path::Component::ParentDir)
    {
        return Err(());
    }
    // A neutral workspace outside Git supplies no ticket. A failed read or
    // depth limit must not hide a second, conflicting linked worktree.
    let mut ancestors = directory.ancestors();
    for ancestor in ancestors.by_ref().take(8) {
        if ancestor.join(".git").try_exists().map_err(|_| ())? {
            return Ok(Some(ancestor));
        }
    }
    if ancestors.next().is_some() {
        return Err(());
    }
    Ok(None)
}

#[implements("FR-057-AC-12")]
fn verified(root: &Path, budget: &mut Budget) -> Option<String> {
    // Match both directions of a linked worktree and both names. Reject bare
    // repository directories, detached heads, moves and ambiguous batch names.
    let ticket = identifier(root.file_name()?.to_str()?)?;
    let marker = root.join(".git");
    let forward = read(&marker, budget)?;
    let admin = Path::new(forward.trim_end().strip_prefix("gitdir: ")?);
    if !admin.is_absolute()
        || !admin.parent()?.ends_with(".git/worktrees")
        || admin
            .components()
            .any(|p| p == std::path::Component::ParentDir)
        || Path::new(read(&admin.join("gitdir"), budget)?.trim_end()) != marker
    {
        return None;
    }
    let head = read(&admin.join("HEAD"), budget)?;
    let branch = head.trim_end().strip_prefix("ref: refs/heads/")?;
    (identifier(branch)? == ticket).then_some(ticket)
}

#[implements("FR-057-AC-12")]
pub(super) fn ticket(dirs: &BTreeSet<String>, budget: &mut Budget) -> Option<String> {
    if dirs.len() > 4 {
        return None;
    }
    let mut found = None;
    for dir in dirs {
        budget.check().ok()?;
        let Some(worktree) = root(dir).ok()? else {
            continue;
        };
        let ticket = verified(worktree, budget)?;
        if found.as_ref().is_some_and(|old| old != &ticket) {
            return None;
        }
        found = Some(ticket);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::adapter_for;
    use ix_trace_rs::trace;
    use std::time::{Duration, Instant};

    #[test]
    #[trace("FR-057-AC-12", "FR-018-AC-31")]
    fn current_generation_requires_matching_worktree_and_branch_and_keeps_paths_private() {
        let mut budget = Budget {
            remaining: 16384,
            record_limit: 4096,
            deadline: Instant::now() + Duration::from_secs(5),
        };
        let root = tempfile::tempdir().unwrap();
        let admin = root.path().join(".git/worktrees/root");
        let dir = root.path().join("ix-qsl-4419");
        fs::create_dir_all(&admin).unwrap();
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
        fs::write(admin.join("gitdir"), dir.join(".git").to_str().unwrap()).unwrap();
        fs::write(admin.join("HEAD"), "ref: refs/heads/peter/qsl-4419-change").unwrap();
        let adapter = adapter_for("codex").unwrap();
        let mut life = crate::agents::Lifecycle::default();
        let start = |turn: &str| serde_json::json!({"timestamp":"2026-12-12T10:00:00Z","type":"event_msg","payload":{"type":"task_started","turn_id":turn}});
        let tool = serde_json::json!({"type":"event_msg","payload":{"type":"exec_command_begin","turn_id":"a","cwd":dir}});
        adapter.observe_record(&start("a"), &mut life);
        adapter.observe_record(&tool, &mut life);
        assert_eq!(
            ticket(&life.tool_directories, &mut budget).as_deref(),
            Some("QSL-4419")
        );
        assert!(!serde_json::to_string(&life).unwrap().contains("qsl-4419"));
        fs::write(admin.join("HEAD"), "ref: refs/heads/qsl-4420").unwrap();
        assert_eq!(ticket(&life.tool_directories, &mut budget), None);
        fs::write(admin.join("HEAD"), "ref: refs/heads/qsl-4419-qsl-4420").unwrap();
        assert_eq!(ticket(&life.tool_directories, &mut budget), None);
        adapter.observe_record(&start("b"), &mut life);
        adapter.observe_record(&tool, &mut life);
        assert!(life.tool_directories.is_empty());
        fs::write(admin.join("HEAD"), "ref: refs/heads/qsl-4419").unwrap();
        let receipt = serde_json::json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"CommandExecution","cwd":reqwest::Url::from_directory_path(&dir).unwrap().to_string(),"status":"completed"}}});
        adapter.observe_record(&receipt, &mut life);
        assert_eq!(
            ticket(&life.tool_directories, &mut budget).as_deref(),
            Some("QSL-4419")
        );
        let mut claude = crate::agents::Lifecycle::default();
        adapter_for("claude").unwrap().observe_record(
            &serde_json::json!({
                "timestamp":"2026-12-12T10:00:00Z","type":"assistant","cwd":dir,
                "message":{"content":[{"type":"tool_use","name":"Read","id":"read"}]}
            }),
            &mut claude,
        );
        assert_eq!(
            ticket(&claude.tool_directories, &mut budget).as_deref(),
            Some("QSL-4419")
        );
        let command = |workdir: &Path| {
            serde_json::json!({
                "timestamp":"2026-12-12T10:00:00Z","type":"response_item",
                "payload":{"type":"function_call","name":"exec_command","call_id":"tool",
                "arguments":serde_json::json!({"workdir":workdir,"cmd":"echo QSL-4444"}).to_string()}
            })
        };
        adapter.observe_record(&start("c"), &mut life);
        adapter.observe_record(&command(Path::new("/")), &mut life);
        assert_eq!(ticket(&life.tool_directories, &mut budget), None);
        adapter.observe_record(&command(&dir), &mut life);
        assert_eq!(
            ticket(&life.tool_directories, &mut budget).as_deref(),
            Some("QSL-4419")
        );
        let other = root.path().join("ix-qsl-4420");
        let other_admin = root.path().join(".git/worktrees/other");
        fs::create_dir_all(&other).unwrap();
        fs::create_dir_all(&other_admin).unwrap();
        fs::write(
            other.join(".git"),
            format!("gitdir: {}\n", other_admin.display()),
        )
        .unwrap();
        fs::write(
            other_admin.join("gitdir"),
            other.join(".git").to_str().unwrap(),
        )
        .unwrap();
        fs::write(other_admin.join("HEAD"), "ref: refs/heads/qsl-4420").unwrap();
        adapter.observe_record(&command(&other), &mut life);
        assert_eq!(ticket(&life.tool_directories, &mut budget), None);
    }
}
