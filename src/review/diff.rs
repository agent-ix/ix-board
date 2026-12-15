// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Repository access for review records, behind a seam tests replace.

use ix_trace_rs::implements;

use super::record::is_full_hash;

/// Line counts between two commits of the local repository.
pub trait Diff {
    /// Lines added and deleted from `from` to `to`.
    fn numstat(&self, from: &str, to: &str) -> Result<(u64, u64), String>;
}

/// `git diff --numstat` in one directory.
pub struct GitDiff(pub std::path::PathBuf);

impl Diff for GitDiff {
    #[implements("FR-067-AC-4")]
    fn numstat(&self, from: &str, to: &str) -> Result<(u64, u64), String> {
        if !is_full_hash(from) || !is_full_hash(to) {
            return Err("final-fix commits must be full commit hashes".into());
        }
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(["diff", "--numstat", "--end-of-options", from, to, "--"])
            .output()
            .map_err(|e| format!("git diff: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "git diff {from} {to} failed; are both commits in {}?",
                self.0.display()
            ));
        }
        let mut added = 0u64;
        let mut deleted = 0u64;
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            let mut parts = line.split('\t');
            let (Some(a), Some(d)) = (parts.next(), parts.next()) else {
                continue;
            };
            let (Ok(a), Ok(d)) = (a.parse::<u64>(), d.parse::<u64>()) else {
                return Err("git diff has a binary change".into());
            };
            added = added.saturating_add(a);
            deleted = deleted.saturating_add(d);
        }
        Ok((added, deleted))
    }
}
