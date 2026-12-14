// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A read-only pass over this host's session files for a stated window, with the collector's
//! readers and attribution but no collector state and no exported counters (FR-065).

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use ix_trace_rs::implements;

use super::claude::{ClaudeSession, list_sessions};
use super::codex::{CodexFile, list_rollouts};
use super::{Call, Counts, Harness, SeriesKey, TrackerKeys, default_root};

/// Session directories read by [`read_local`]; an absent entry uses the `$HOME` default.
#[derive(Clone, Debug, Default)]
pub struct LocalRoots {
    /// Claude projects directory.
    pub claude_projects: Option<PathBuf>,
    /// Codex sessions directory.
    pub codex_sessions: Option<PathBuf>,
}

impl LocalRoots {
    /// The directory read for a harness.
    pub fn root(&self, harness: Harness) -> Option<PathBuf> {
        let configured = match harness {
            Harness::Claude => &self.claude_projects,
            Harness::Codex => &self.codex_sessions,
        };
        configured.clone().or_else(|| default_root(harness))
    }
}

/// Usage of the calls made inside a window, by label set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocalUsage {
    /// Counts by label set.
    pub series: BTreeMap<SeriesKey, Counts>,
    /// Per harness: the directory read, and `Err` with a reason when it was not read
    /// completely.
    pub sources: BTreeMap<Harness, (Option<PathBuf>, Result<(), String>)>,
}

/// Reads every session file changed at or after `since` from its start, so attribution and
/// de-duplication match the collector's, and keeps the calls whose line time is in
/// `[since, until)`. A call without a readable time makes its harness incomplete.
#[implements("FR-065-AC-11")]
pub fn read_local(roots: &LocalRoots, keys: &TrackerKeys, since: f64, until: f64) -> LocalUsage {
    let mut usage = LocalUsage::default();
    for harness in Harness::ALL {
        let root = roots.root(harness);
        let mut calls = Vec::new();
        let read = match &root {
            None => Err("no directory: HOME is not set".to_owned()),
            Some(root) => match harness {
                Harness::Claude => read_claude(root, keys, since, &mut calls),
                Harness::Codex => read_codex(root, keys, since, &mut calls),
            },
        };
        let mut result = read;
        for call in calls {
            match call.at {
                Some(at) if at >= since && at < until => {
                    usage.series.entry(call.key.clone()).or_default().add(&call);
                }
                Some(_) => {}
                None => {
                    result = Err("a model call has no readable timestamp".to_owned());
                }
            }
        }
        usage.sources.insert(harness, (root, result));
    }
    usage
}

fn changed_since(path: &std::path::Path, since: f64) -> Result<bool, String> {
    let (_, modified) = super::collector::stat(path)
        .ok_or_else(|| format!("{}: cannot read file metadata", path.display()))?;
    Ok(modified as f64 >= since.floor())
}

fn read_claude(
    root: &std::path::Path,
    keys: &TrackerKeys,
    since: f64,
    calls: &mut Vec<Call>,
) -> Result<(), String> {
    let sessions = list_sessions(root).map_err(|e| format!("{}: {e}", root.display()))?;
    for (_, paths) in sessions {
        let mut session = ClaudeSession::default();
        let files = paths
            .main
            .into_iter()
            .map(|p| (p, true))
            .chain(paths.subagents.into_iter().map(|p| (p, false)));
        let mut any = false;
        for (path, main) in files {
            if changed_since(&path, since)? {
                any = true;
            }
            // Every file of a changed session is read, so a subagent keeps the program its main
            // session set even when the main file is older than the window.
            session.track(&path, main, 0);
        }
        if any {
            session
                .read(keys, calls)
                .map_err(|e| format!("{}: {e}", root.display()))?;
        }
    }
    Ok(())
}

fn read_codex(
    root: &std::path::Path,
    keys: &TrackerKeys,
    since: f64,
    calls: &mut Vec<Call>,
) -> Result<(), String> {
    let paths = list_rollouts(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let mut programs = HashMap::new();
    for path in paths {
        if !changed_since(&path, since)? {
            continue;
        }
        // Rollouts are read in path (start time) order, so a parent thread sets its program
        // before the threads it spawns.
        CodexFile::new(0)
            .read(&path, keys, &mut programs, calls)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}
