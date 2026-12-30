// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Extract only unambiguous ticket evidence. Never execute Git or follow a tool
//! command, prompt, inherited session cwd or worker nickname.

use super::{Budget, read_bytes};
use crate::agents::lifecycle::ToolDirectoryGeneration;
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

/// What a verified linked worktree says about its work: the ticket when the directory and branch
/// name the same one, the Block when the branch is `block/<slug>`, and the single ticket id of
/// the directory and of the branch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Attribution {
    pub ticket: Option<String>,
    pub block: Option<String>,
    pub dir_ticket: Option<String>,
    pub branch_ticket: Option<String>,
}

pub(crate) enum TicketBindingEvidence {
    Missing,
    Conflict,
    Verified {
        ticket: String,
        verified_at: u64,
        carried: bool,
    },
}

/// Resolve the latest ticket from current and earlier structured Codex turns.
#[implements("FR-057-AC-12")]
pub(crate) fn ticket_binding(
    history: &[ToolDirectoryGeneration],
    current: &ToolDirectoryGeneration,
    history_complete: bool,
    budget: &mut Budget,
) -> TicketBindingEvidence {
    if let Some(evidence) = ticket_in_generation(current, false, budget) {
        return evidence;
    }
    for generation in history.iter().rev() {
        if let Some(evidence) = ticket_in_generation(generation, true, budget) {
            return evidence;
        }
    }
    if history_complete {
        TicketBindingEvidence::Missing
    } else {
        TicketBindingEvidence::Conflict
    }
}

fn ticket_in_generation(
    generation: &ToolDirectoryGeneration,
    carried: bool,
    budget: &mut Budget,
) -> Option<TicketBindingEvidence> {
    if generation.directories.is_empty() {
        return None;
    }
    if generation.directories.len() > 4 {
        return Some(TicketBindingEvidence::Conflict);
    }
    let mut found: Option<(Attribution, String, u64)> = None;
    for directory in &generation.directories {
        let attribution = match linked_attribution(directory, budget) {
            Ok(Some(attribution)) => attribution,
            Ok(None) => continue,
            Err(()) => return Some(TicketBindingEvidence::Conflict),
        };
        let Some(ticket) = attribution.ticket.clone() else {
            if attribution.block.is_some()
                || attribution.dir_ticket.is_some()
                || attribution.branch_ticket.is_some()
            {
                return Some(TicketBindingEvidence::Conflict);
            }
            continue;
        };
        let Some(verified_at) = generation
            .directory_times
            .get(directory)
            .copied()
            .filter(|at| *at > 0)
        else {
            return Some(TicketBindingEvidence::Conflict);
        };
        if found
            .as_ref()
            .is_some_and(|(old, old_ticket, _)| old != &attribution || old_ticket != &ticket)
        {
            return Some(TicketBindingEvidence::Conflict);
        }
        if found
            .as_ref()
            .is_none_or(|(_, _, old_at)| verified_at > *old_at)
        {
            found = Some((attribution, ticket, verified_at));
        }
    }
    found.map(|(_, ticket, verified_at)| TicketBindingEvidence::Verified {
        ticket,
        verified_at,
        carried,
    })
}

#[implements("FR-057-AC-12")]
fn linked_attribution(dir: &str, budget: &mut Budget) -> Result<Option<Attribution>, ()> {
    budget.check().map_err(|_| ())?;
    let Some(worktree) = root(dir)? else {
        return Ok(None);
    };
    if fs::symlink_metadata(worktree.join(".git")).is_ok_and(|meta| meta.is_dir()) {
        return Ok(None);
    }
    let attribution = verified(worktree, budget).ok_or(())?;
    if attribution
        .dir_ticket
        .as_ref()
        .zip(attribution.branch_ticket.as_ref())
        .is_some_and(|(dir, branch)| dir != branch)
    {
        return Err(());
    }
    Ok(Some(attribution))
}

impl Attribution {
    /// The provenance entries a worker carries for this attribution.
    #[implements("FR-057-AC-12")]
    pub(crate) fn provenance(&self) -> Vec<String> {
        [
            ("worktree_ticket", &self.ticket),
            ("worktree_block", &self.block),
            ("worktree_dir_ticket", &self.dir_ticket),
            ("worktree_branch_ticket", &self.branch_ticket),
        ]
        .into_iter()
        .filter_map(|(key, value)| value.as_ref().map(|value| format!("{key}:{value}")))
        .collect()
    }

    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// Attribution of a verified worktree: the ticket rule, the Block rule and the single ids.
#[implements("FR-057-AC-12")]
fn attribute(dir: &str, branch: &str) -> Attribution {
    let dir_ticket = identifier(dir);
    let branch_ticket = identifier(branch);
    Attribution {
        ticket: dir_ticket
            .clone()
            .filter(|ticket| branch_ticket.as_ref() == Some(ticket)),
        block: crate::block::BlockSlug::from_branch(branch).map(|slug| slug.as_str().to_owned()),
        dir_ticket,
        branch_ticket,
    }
}

#[implements("FR-057-AC-12")]
fn verified(root: &Path, budget: &mut Budget) -> Option<Attribution> {
    let dir = root.file_name()?.to_str()?;
    let branch = linked_branch(root, budget)?;
    Some(attribute(dir, &branch))
}

/// The branch of a linked worktree whose link holds in both directions. Rejects bare
/// repository directories, detached heads, moves and `..` components; the names are not read.
#[implements("FR-057-AC-12")]
fn linked_branch(root: &Path, budget: &mut Budget) -> Option<String> {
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
    Some(head.trim_end().strip_prefix("ref: refs/heads/")?.to_owned())
}

/// The attribution every Git directory of the current generation agrees on; none when a
/// directory fails the link check, attributes nothing, or disagrees with another.
#[implements("FR-057-AC-12")]
pub(super) fn attribution(
    dirs: &BTreeSet<String>,
    budget: &mut Budget,
    skip_main_checkout: bool,
) -> Option<Attribution> {
    if dirs.len() > 4 {
        return None;
    }
    let mut found = None;
    for dir in dirs {
        budget.check().ok()?;
        let Some(worktree) = root(dir).ok()? else {
            continue;
        };
        if skip_main_checkout
            && fs::symlink_metadata(worktree.join(".git")).is_ok_and(|meta| meta.is_dir())
        {
            continue;
        }
        let attribution = verified(worktree, budget).filter(|a| !a.is_empty())?;
        if found.as_ref().is_some_and(|old| old != &attribution) {
            return None;
        }
        found = Some(attribution);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::adapter_for;
    use ix_trace_rs::trace;
    use std::time::{Duration, Instant};

    fn ticket_of(dirs: &BTreeSet<String>, budget: &mut Budget) -> Option<String> {
        attribution(dirs, budget, false).and_then(|a| a.ticket)
    }

    fn budget() -> Budget {
        Budget {
            remaining: 16384,
            record_limit: 4096,
            deadline: Instant::now() + Duration::from_secs(5),
        }
    }

    /// A linked worktree named `dir` on `branch`, under a fresh repository.
    fn linked(root: &Path, dir: &str, branch: &str) -> String {
        let admin = root.join(".git/worktrees").join(dir);
        let worktree = root.join(dir);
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
        fs::write(admin.join("HEAD"), format!("ref: refs/heads/{branch}")).unwrap();
        worktree.to_str().unwrap().to_owned()
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn a_block_branch_attributes_its_block_whatever_the_directory_name() {
        let root = tempfile::tempdir().unwrap();
        let plain = linked(root.path(), "limits-work", "block/limits/tidy");
        let found = attribution(&BTreeSet::from([plain]), &mut budget(), false).unwrap();
        assert_eq!(found.block.as_deref(), Some("limits"));
        assert_eq!(found.ticket, None);
        assert_eq!(found.provenance(), ["worktree_block:limits"]);

        let both = linked(root.path(), "ix-qsl-11", "dev/qsl-12-next");
        let found = attribution(&BTreeSet::from([both]), &mut budget(), false).unwrap();
        assert_eq!(found.ticket, None);
        assert_eq!(found.dir_ticket.as_deref(), Some("QSL-11"));
        assert_eq!(found.branch_ticket.as_deref(), Some("QSL-12"));

        let neutral = linked(root.path(), "scratch", "main");
        assert_eq!(
            attribution(&BTreeSet::from([neutral]), &mut budget(), false),
            None
        );
    }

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
            ticket_of(&life.tool_directories, &mut budget).as_deref(),
            Some("QSL-4419")
        );
        assert_eq!(
            attribution(
                &BTreeSet::from([
                    root.path().to_string_lossy().into_owned(),
                    dir.to_string_lossy().into_owned(),
                ]),
                &mut budget,
                true,
            )
            .and_then(|value| value.ticket)
            .as_deref(),
            Some("QSL-4419"),
            "the linked ticket worktree remains attributable beside the neutral repository root"
        );
        assert!(!serde_json::to_string(&life).unwrap().contains("qsl-4419"));
        fs::write(admin.join("HEAD"), "ref: refs/heads/qsl-4420").unwrap();
        assert_eq!(ticket_of(&life.tool_directories, &mut budget), None);
        fs::write(admin.join("HEAD"), "ref: refs/heads/qsl-4419-qsl-4420").unwrap();
        assert_eq!(ticket_of(&life.tool_directories, &mut budget), None);
        adapter.observe_record(&start("b"), &mut life);
        adapter.observe_record(&tool, &mut life);
        assert!(life.tool_directories.is_empty());
        fs::write(admin.join("HEAD"), "ref: refs/heads/qsl-4419").unwrap();
        let receipt = serde_json::json!({"type":"event_msg","payload":{"type":"item_completed","item":{"type":"CommandExecution","cwd":reqwest::Url::from_directory_path(&dir).unwrap().to_string(),"status":"completed"}}});
        adapter.observe_record(&receipt, &mut life);
        assert_eq!(
            ticket_of(&life.tool_directories, &mut budget).as_deref(),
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
            ticket_of(&claude.tool_directories, &mut budget).as_deref(),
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
        assert_eq!(ticket_of(&life.tool_directories, &mut budget), None);
        adapter.observe_record(&command(&dir), &mut life);
        assert_eq!(
            ticket_of(&life.tool_directories, &mut budget).as_deref(),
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
        assert_eq!(ticket_of(&life.tool_directories, &mut budget), None);
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn verified_ticket_binding_carries_across_root_only_turns_and_replaces_on_new_ticket() {
        let root = tempfile::tempdir().unwrap();
        let old = linked(
            root.path(),
            "swm-1388-supervised-readiness",
            "peter/swm-1388-supervised-readiness",
        );
        let history = [ToolDirectoryGeneration {
            directories: BTreeSet::from([old]),
            directory_times: std::collections::BTreeMap::from([(
                root.path()
                    .join("swm-1388-supervised-readiness")
                    .to_string_lossy()
                    .into_owned(),
                1_800_000_000,
            )]),
        }];
        let root_only = ToolDirectoryGeneration::default();
        assert!(matches!(
            ticket_binding(&history, &root_only, true, &mut budget()),
            TicketBindingEvidence::Verified {
                ticket,
                verified_at: 1_800_000_000,
                carried: true,
            } if ticket == "SWM-1388"
        ));

        let new = linked(
            root.path(),
            "swm-1387-production-recovery",
            "peter/swm-1387-production-recovery",
        );
        let current = ToolDirectoryGeneration {
            directories: BTreeSet::from([new]),
            directory_times: std::collections::BTreeMap::from([(
                root.path()
                    .join("swm-1387-production-recovery")
                    .to_string_lossy()
                    .into_owned(),
                1_800_000_100,
            )]),
        };
        assert!(matches!(
            ticket_binding(&history, &current, true, &mut budget()),
            TicketBindingEvidence::Verified {
                ticket,
                verified_at: 1_800_000_100,
                carried: false,
            } if ticket == "SWM-1387"
        ));
        let mut over_limit = current.clone();
        for number in 0..4 {
            let directory = root.path().join(format!("lab-{number}"));
            fs::create_dir(&directory).unwrap();
            over_limit
                .directories
                .insert(directory.to_string_lossy().into_owned());
        }
        assert!(matches!(
            ticket_binding(&[over_limit], &root_only, true, &mut budget()),
            TicketBindingEvidence::Conflict
        ));

        let block = linked(root.path(), "limits-work", "block/limits/tidy");
        let block_generation = ToolDirectoryGeneration {
            directories: BTreeSet::from([block.clone()]),
            directory_times: std::collections::BTreeMap::from([(block, 1_800_000_200)]),
        };
        assert!(matches!(
            ticket_binding(&history, &block_generation, true, &mut budget()),
            TicketBindingEvidence::Conflict
        ));

        let malformed = ToolDirectoryGeneration {
            directories: BTreeSet::from([String::new()]),
            directory_times: std::collections::BTreeMap::from([(String::new(), 1_800_000_200)]),
        };
        assert!(matches!(
            ticket_binding(&history, &malformed, true, &mut budget()),
            TicketBindingEvidence::Conflict
        ));
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn later_neutral_root_command_does_not_renew_ticket_binding_age() {
        let root = tempfile::tempdir().unwrap();
        let ticket_cwd = linked(
            root.path(),
            "swm-1388-supervised-readiness",
            "peter/swm-1388-supervised-readiness",
        );
        let neutral_cwd = root.path().join("workspace").to_string_lossy().into_owned();
        let generation = ToolDirectoryGeneration {
            directories: BTreeSet::from([ticket_cwd.clone(), neutral_cwd.clone()]),
            directory_times: std::collections::BTreeMap::from([
                (ticket_cwd, 1_800_000_000),
                (neutral_cwd, 1_800_000_100),
            ]),
        };
        assert!(matches!(
            ticket_binding(&[], &generation, true, &mut budget()),
            TicketBindingEvidence::Verified {
                ticket,
                verified_at: 1_800_000_000,
                carried: false,
            } if ticket == "SWM-1388"
        ));
    }
}
