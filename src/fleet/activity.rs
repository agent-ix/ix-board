// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evidence verification supplements the hook classifier without treating labels as execution.

mod live;
mod self_test;
mod store;
pub use self_test::{SelfTest, compare};
#[cfg(test)]
mod tests;

use ix_trace_rs::implements;
pub use live::{collect, enrich};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Local, overridable verification policy. Durations are seconds.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    /// Maximum working timer without independently observed progress.
    pub working_without_progress_secs: u64,
    /// Background wait warning threshold (strictly greater).
    pub long_wait_secs: u64,
    /// Short completed-build window (inclusive).
    pub recent_build_secs: u64,
    /// Extended completed-build window (inclusive).
    pub extended_build_secs: u64,
    /// Maximum unreported branch age (strictly greater).
    pub unreported_branch_secs: u64,
    /// Host label to SSH target; `local` executes directly. Herdr profiles fill absent entries.
    pub hosts: BTreeMap<String, String>,
    /// Explicit lane to ix-build owner mapping; absent means full lane address.
    pub owners: BTreeMap<String, String>,
    /// Lane-exclusive native Linear author IDs. Shared accounts cannot establish attribution.
    pub linear_users: BTreeMap<String, String>,
    /// Single configured relay recipient for verification failures.
    pub recipient: Option<String>,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            working_without_progress_secs: 2700,
            long_wait_secs: 3600,
            recent_build_secs: 1800,
            extended_build_secs: 3600,
            unreported_branch_secs: 3600,
            hosts: BTreeMap::new(),
            owners: BTreeMap::new(),
            linear_users: BTreeMap::new(),
            recipient: None,
        }
    }
}
impl Policy {
    pub(super) fn valid(&self) -> bool {
        self.working_without_progress_secs > 0
            && self.long_wait_secs > 0
            && self.recent_build_secs > 0
            && self.extended_build_secs >= self.recent_build_secs
            && self.unreported_branch_secs > 0
            && self.hosts.iter().all(|(label, target)| {
                !label.is_empty() && !target.is_empty() && !target.starts_with('-')
            })
            && self
                .owners
                .keys()
                .all(|lane| crate::relay_address::is_valid(lane))
            && self
                .linear_users
                .iter()
                .all(|(lane, user)| crate::relay_address::is_valid(lane) && !user.trim().is_empty())
            && self
                .linear_users
                .values()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == self.linear_users.len()
            && self
                .recipient
                .as_deref()
                .is_none_or(crate::relay_address::is_valid)
    }
}

/// A source result: absent values are explicit unknowns, never fabricated zeros.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation<T> {
    /// Value, when source collection succeeded.
    pub value: Option<T>,
    /// Unavailability reason, when collection failed.
    pub unknown: Option<String>,
}
impl<T> Observation<T> {
    pub(super) fn known(value: T) -> Self {
        Self {
            value: Some(value),
            unknown: None,
        }
    }
    pub(super) fn unknown(reason: impl Into<String>) -> Self {
        Self {
            value: None,
            unknown: Some(reason.into()),
        }
    }
}
impl<T> Default for Observation<T> {
    fn default() -> Self {
        Self::unknown("not collected")
    }
}

/// Parsed current pane and durable previous-poll progress.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pane {
    /// Explicit ready-for-input prompt.
    pub prompt: bool,
    /// Working timer duration, when present.
    pub working_secs: Option<u64>,
    /// Tail claims builds/shells are running.
    pub build_claim: bool,
    /// Tail explicitly awaits background agents/shells.
    pub waiting: bool,
    /// Time since wait began, from timer or durable observation.
    pub wait_secs: Option<u64>,
    /// Same normalized fingerprint on two distinct polls.
    pub stale: Option<bool>,
    /// Time since last observed output change; first poll is unknown.
    pub unchanged_secs: Option<u64>,
}

/// Build requests attributed by complete owner identity.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Builds {
    /// Currently running requests.
    pub running: u32,
    /// Queued or admitted requests.
    pub queued: u32,
    /// Finished requests in the short window.
    pub finished_recent: u32,
    /// Finished requests in the extended window.
    pub finished_extended: u32,
}

/// Git/PR observations for the pane's actual worktree branch.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    /// Current branch name.
    pub name: String,
    /// Last commit Unix seconds.
    pub last_commit: u64,
    /// Commits ahead of origin/main.
    pub ahead: u64,
    /// Whether GitHub found a PR for this branch.
    pub has_pr: Observation<bool>,
    /// Last merge Unix seconds (null with a reason if unreadable).
    pub last_merge: Observation<Option<u64>>,
}

/// Independent observations for one lane.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// Pane tail evidence.
    pub pane: Observation<Pane>,
    /// Owner-attributed ix-build snapshot.
    pub builds: Observation<Builds>,
    /// Git branch and GitHub evidence.
    pub branch: Observation<Branch>,
    /// Last native creation time of a Linear comment with this lane's report marker.
    pub last_report: Observation<Option<u64>>,
    /// Host/registry warnings that must remain visible.
    pub flags: Vec<String>,
}
impl Input {
    /// Whether every required source is readable, including PR and merge lookups.
    pub fn complete(&self) -> bool {
        self.pane.value.is_some()
            && self.builds.value.is_some()
            && self.last_report.value.is_some()
            && self
                .branch
                .value
                .as_ref()
                .is_some_and(|b| b.has_pr.value.is_some() && b.last_merge.value.is_some())
    }
}

/// Evidence verdict, independent of the legacy hook class.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Verdict {
    /// Independently verified current execution.
    #[serde(rename = "VERIFIED-WORKING")]
    Working,
    /// Stale, contradictory or unfinished work requires attention.
    #[serde(rename = "SUSPECT")]
    Suspect,
    /// A current prompt and complete build source confirm no executing or queued build.
    #[serde(rename = "IDLE-CONFIRMED")]
    Idle,
    /// Evidence cannot establish any other verdict.
    #[serde(rename = "UNKNOWN")]
    Unknown,
}
impl Verdict {
    /// Stable display spelling shared by the terminal and JSON.
    pub fn label(self) -> &'static str {
        match self {
            Self::Working => "VERIFIED-WORKING",
            Self::Suspect => "SUSPECT",
            Self::Idle => "IDLE-CONFIRMED",
            Self::Unknown => "UNKNOWN",
        }
    }
}

/// Complete evidence payload retained in the versioned fleet report.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    /// Evidence verdict.
    pub verdict: Verdict,
    /// Background wait exceeds configured limit.
    pub long_wait: bool,
    /// Human-readable evidence phrases; no pane text is retained.
    pub phrases: Vec<String>,
    /// Original observations, including explicit source unknowns.
    pub sources: Input,
}

/// Reduce independent observations with fixed, auditable precedence.
#[implements("FR-034-AC-25", "FR-034-AC-26", "FR-034-AC-28")]
pub fn decide(input: Input, policy: &Policy, now: u64) -> Activity {
    let pane = input.pane.value.as_ref();
    let builds = input.builds.value.as_ref();
    let branch = input.branch.value.as_ref();
    let recent_commit = branch.is_some_and(|b| {
        b.ahead > 0 && b.last_commit <= now && now - b.last_commit <= policy.recent_build_secs
    });
    let running = builds.is_some_and(|b| b.running > 0);
    let complete = input.complete();
    let long_wait = pane
        .and_then(|p| p.wait_secs)
        .is_some_and(|s| s > policy.long_wait_secs);
    let mut phrases = input.flags.clone();
    for (name, reason) in [
        ("pane", &input.pane.unknown),
        ("ix-build", &input.builds.unknown),
        ("git", &input.branch.unknown),
        ("Linear", &input.last_report.unknown),
    ] {
        if let Some(reason) = reason {
            phrases.push(format!("{name} unknown: {reason}"));
        }
    }
    if let Some(b) = builds {
        phrases.push(format!(
            "owned requests: {} running, {} queued; finished: {} in {}s, {} in {}s",
            b.running,
            b.queued,
            b.finished_recent,
            policy.recent_build_secs,
            b.finished_extended,
            policy.extended_build_secs
        ));
    }
    if let Some(branch) = branch {
        phrases.push(format!(
            "branch={} ahead={} last commit={}",
            branch.name, branch.ahead, branch.last_commit
        ));
        if let Some(has_pr) = branch.has_pr.value {
            phrases.push(format!("PR present={has_pr}"));
        }
        if let Some(merge) = branch.last_merge.value {
            phrases.push(format!("last merge={merge:?}"));
        }
        for (name, reason) in [
            ("GitHub PR", &branch.has_pr.unknown),
            ("merge", &branch.last_merge.unknown),
        ] {
            if let Some(reason) = reason {
                phrases.push(format!("{name} unknown: {reason}"));
            }
        }
    }
    if let Some(report) = input.last_report.value {
        phrases.push(format!("last Linear comment={report:?}"));
    }
    if long_wait {
        phrases.push("background agent waited beyond long-wait policy".into());
    }
    let unreported = branch.is_some_and(|b| {
        b.ahead > 0
            && b.has_pr.value == Some(false)
            && input.last_report.value.as_ref().is_some_and(|report| {
                let reference = report.unwrap_or(b.last_commit).max(b.last_commit);
                now.saturating_sub(reference) > policy.unreported_branch_secs
            })
    });
    let stale = pane.is_some_and(|p| {
        p.stale == Some(true) && (p.working_secs.is_some() || p.waiting || p.build_claim)
    });
    let old_working = pane
        .and_then(|p| p.working_secs)
        .is_some_and(|s| s > policy.working_without_progress_secs)
        && !running
        && !recent_commit;
    let dead_claim = pane.is_some_and(|p| p.build_claim)
        && builds.is_some_and(|b| b.running == 0 && b.queued == 0);
    if stale {
        phrases.push("stale tail: same fingerprint on previous poll".into());
    }
    if old_working {
        phrases.push("Working beyond policy with no build or commit".into());
    }
    if dead_claim {
        phrases.push("running label with no owned live request (dead run)".into());
    }
    if unreported {
        phrases.push("branch ahead of main with no PR and no lane report".into());
    }
    let verdict = if unreported
        || old_working
        || dead_claim
        || long_wait
        || stale
        || builds.is_some_and(|b| b.queued > 0 && b.running == 0)
    {
        Verdict::Suspect
    } else if running && complete {
        phrases.push("live build request matched by full owner".into());
        Verdict::Working
    } else if pane.is_some_and(|p| {
        p.working_secs.is_some() && p.stale == Some(false) && !p.waiting && !p.prompt
    }) && complete
    {
        phrases.push("Working timer with changed pane output".into());
        Verdict::Working
    } else if pane.is_some_and(|p| p.prompt && !p.waiting && p.working_secs.is_none())
        && builds.is_some_and(|b| b.running == 0 && b.queued == 0)
    {
        phrases.push("current prompt; no owned running or queued request".into());
        Verdict::Idle
    } else {
        Verdict::Unknown
    };
    Activity {
        verdict,
        long_wait,
        phrases,
        sources: input,
    }
}
