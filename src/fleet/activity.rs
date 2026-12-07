// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evidence verification supplements the hook classifier without treating labels as execution.

pub(super) mod live;
mod store;
use ix_trace_rs::implements;
#[cfg(test)]
pub(crate) use live::refresh_state_defects;
pub use live::{Reader, SystemReader, builds as parse_builds, collect, enrich};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Local, overridable verification policy. Durations are seconds.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    /// Maximum transcript record bytes for worker discovery (16 MiB by default).
    pub worker_record_limit_bytes: u64,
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
    /// Explicit lane to one or more ix-build owner aliases; absent uses the lane address.
    pub owners: BTreeMap<String, Vec<String>>,
    /// Lane-exclusive native Linear author IDs. Shared accounts cannot establish attribution.
    pub linear_users: BTreeMap<String, String>,
}
impl Default for Policy {
    #[implements("FR-034-AC-29")]
    fn default() -> Self {
        Self {
            worker_record_limit_bytes: crate::agents::DEFAULT_WORKER_RECORD_LIMIT_BYTES,
            working_without_progress_secs: 2700,
            long_wait_secs: 3600,
            recent_build_secs: 1800,
            extended_build_secs: 3600,
            unreported_branch_secs: 3600,
            hosts: BTreeMap::new(),
            owners: BTreeMap::new(),
            linear_users: BTreeMap::new(),
        }
    }
}
impl Policy {
    #[implements("FR-034-AC-29", "FR-034-AC-39")]
    pub(super) fn valid(&self) -> bool {
        (1..=crate::agents::MAX_WORKER_RECORD_LIMIT_BYTES).contains(&self.worker_record_limit_bytes)
            && self.working_without_progress_secs > 0
            && self.long_wait_secs > 0
            && self.recent_build_secs > 0
            && self.extended_build_secs >= self.recent_build_secs
            && self.unreported_branch_secs > 0
            && self.hosts.iter().all(|(label, target)| {
                !label.is_empty() && !target.is_empty() && !target.starts_with('-')
            })
            && self.owners.iter().all(|(lane, owners)| {
                crate::relay_address::is_valid(lane)
                    && !owners.is_empty()
                    && owners.iter().all(|owner| {
                        crate::fleet::contract::ixbuild::BuildOwner::parse(owner).is_ok()
                    })
            })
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
    /// Live harness background-job controls, independent of the main prompt.
    #[serde(default)]
    pub background_work: bool,
    /// The live tail, after any limit banner, shows execution or a named wait.
    /// Titles cannot supply this positive evidence.
    #[serde(default)]
    pub execution_output: bool,
    /// Explicit ready-for-input prompt.
    pub prompt: bool,
    /// Working timer duration, when present.
    pub working_secs: Option<u64>,
    /// Tail explicitly awaits background agents/shells.
    pub waiting: bool,
    /// Dialog requiring human input, when present.
    #[serde(default)]
    pub dialog: Option<String>,
    /// Time since wait began, from timer or durable observation.
    pub wait_secs: Option<u64>,
    /// Same normalized fingerprint on two distinct polls.
    pub stale: Option<bool>,
    /// Time since last observed output change; first poll is unknown.
    pub unchanged_secs: Option<u64>,
}

/// Compatibility diagnostics for the producer monitoring projection.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildDiagnostics {
    /// Distinct ignored field shapes counted per record type, without array indices.
    #[serde(default)]
    pub unknown_fields: BTreeMap<String, usize>,
}

/// Build requests attributed by complete owner identity.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Builds {
    /// Compatibility diagnostics, separate from human lane reasons.
    #[serde(default)]
    pub diagnostics: BuildDiagnostics,
    /// Unknown producer codes counted by original spelling for this owner.
    #[serde(default)]
    pub unknown_code: BTreeMap<String, u64>,
    /// Currently running requests.
    pub running: u32,
    /// Queued or admitted requests.
    pub queued: u32,
    /// Admission reasons observed on currently queued requests, sorted and deduplicated.
    #[serde(default)]
    pub admission_reasons: Vec<String>,
    /// Finished requests in the short window.
    pub finished_recent: u32,
    /// Finished requests in the extended window.
    pub finished_extended: u32,
    /// Live `ix-build run`/`wait` client processes (local, or `ssh <host> … ix-build run`) whose
    /// environment carries this lane's Herdr tab id. Attribution by process, independent of the
    /// owner string and of the host the build runs on.
    #[serde(default)]
    pub processes: u32,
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
    /// Named partial worker coverage, retained independently of source failures.
    #[serde(default)]
    pub worker_partial: Vec<String>,
    /// The pane cwd was confirmed to be outside a Git worktree.
    #[serde(default)]
    pub git_not_a_repo: bool,
    /// Current host topology probe: true on success, false on an execution failure.
    #[serde(default)]
    pub host_probe: Observation<bool>,
    /// Structured descendants from the shared harness probe, including internal monitors.
    #[serde(default)]
    pub workers: Observation<Vec<crate::agents::WorkerObservation>>,
    /// Herdr `agent_status` corroboration for this pane.
    #[serde(default)]
    pub herdr_working: Observation<bool>,
    /// Parent session lifecycle facts; unknowns remain explicit for the state machine.
    #[serde(default)]
    pub turn: Observation<super::evidence::TurnFacts>,
    /// Pane tail evidence.
    pub pane: Observation<Pane>,
    /// Owner-attributed ix-build snapshot.
    pub builds: Observation<Builds>,
    /// Active build owners on this host that match none of its known lanes or configured aliases.
    #[serde(default)]
    pub unattributed_builds: Observation<Vec<crate::fleet::contract::ixbuild::BuildOwner>>,
    /// Git branch and GitHub evidence.
    pub branch: Observation<Branch>,
    /// Last native creation time of a Linear comment with this lane's report marker.
    pub last_report: Observation<Option<u64>>,
    /// Host/registry warnings that must remain visible.
    pub flags: Vec<String>,
}

impl Input {
    /// Whether execution sources are readable with complete worker collection.
    #[implements("FR-034-AC-25")]
    pub fn complete(&self) -> bool {
        self.readable() && self.worker_partial.is_empty()
    }
    /// Whether pane, build and worker sources were readable; optional reads are independent.
    #[implements("FR-034-AC-25")]
    pub(super) fn readable(&self) -> bool {
        self.pane.value.is_some()
            && self.pane.unknown.is_none()
            && self.builds.value.is_some()
            && self.builds.unknown.is_none()
            && self.workers.value.is_some()
            && self.workers.unknown.is_none()
    }
}

/// Complete evidence payload retained in the versioned fleet report.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    /// Background wait exceeds configured limit.
    pub long_wait: bool,
    /// The idle proof of an IDLE lane; none for every other class.
    pub idle: Option<IdleProof>,
    /// Human-readable evidence phrases; no pane text is retained.
    pub phrases: Vec<String>,
    /// Nonfatal source notes and collection uncertainty, separate from human reasons.
    #[serde(default)]
    pub diagnostics: BTreeMap<String, Vec<String>>,
    /// Original observations, including explicit source unknowns.
    pub sources: Input,
}

impl Activity {
    /// Failed sources that prevent establishing a lane class.
    #[implements("FR-034-AC-25", "FR-034-AC-29")]
    pub(super) fn required_failures(&self, class: super::ClassKind) -> Vec<(&'static str, &str)> {
        if !matches!(
            class,
            super::ClassKind::Unknown | super::ClassKind::Unreachable
        ) {
            return Vec::new();
        }
        [
            ("turn", self.sources.turn.unknown.as_deref()),
            ("host probe", self.sources.host_probe.unknown.as_deref()),
            ("pane", self.sources.pane.unknown.as_deref()),
            ("ix-build", self.sources.builds.unknown.as_deref()),
            ("workers", self.sources.workers.unknown.as_deref()),
        ]
        .into_iter()
        .filter_map(|(source, reason)| reason.map(|reason| (source, reason)))
        .collect()
    }
    /// Preserve supporting observations without making a second class decision.
    #[implements("FR-034-AC-29")]
    pub(super) fn from_sources(input: Input, policy: &Policy) -> Self {
        let long_wait = input
            .pane
            .value
            .as_ref()
            .and_then(|pane| pane.wait_secs)
            .is_some_and(|seconds| seconds > policy.long_wait_secs);
        let mut phrases = input.flags.clone();
        let mut diagnostics = BTreeMap::<String, Vec<String>>::new();
        if input.git_not_a_repo {
            diagnostics
                .entry("git".into())
                .or_default()
                .push("not_a_repo".into());
        }
        if !input.worker_partial.is_empty() {
            diagnostics
                .entry("workers".into())
                .or_default()
                .extend(input.worker_partial.clone());
        }
        if let Some(workers) = &input.workers.value {
            diagnostics.entry("workers".into()).or_default().extend(
                workers
                    .iter()
                    .flat_map(|worker| worker.issues.iter())
                    .map(|issue| format!("child_unknown:{issue}")),
            );
        }
        for (name, reason) in [
            ("host probe", input.host_probe.unknown.as_deref()),
            ("workers", input.workers.unknown.as_deref()),
            ("pane", input.pane.unknown.as_deref()),
            ("ix-build", input.builds.unknown.as_deref()),
            ("git", input.branch.unknown.as_deref()),
            ("Linear", input.last_report.unknown.as_deref()),
            ("turn", input.turn.unknown.as_deref()),
        ] {
            if let Some(reason) = reason {
                diagnostics
                    .entry(name.into())
                    .or_default()
                    .push(reason.into());
            }
        }
        if let Some(builds) = &input.builds.value {
            phrases.push(format!(
                "owned requests: {} running, {} queued",
                builds.running, builds.queued
            ));
            if !builds.unknown_code.is_empty() {
                diagnostics
                    .entry("ix-build".into())
                    .or_default()
                    .push(format!("unknown_code={:?}", builds.unknown_code));
            }
        }
        if let Some(branch) = &input.branch.value {
            phrases.push(format!(
                "branch={} ahead={} last commit={}",
                branch.name, branch.ahead, branch.last_commit
            ));
        }
        if long_wait {
            phrases.push("background task exceeds long-wait policy".into());
        }
        for reasons in diagnostics.values_mut() {
            reasons.sort();
            reasons.dedup();
        }
        Self {
            long_wait,
            idle: None,
            phrases,
            diagnostics,
            sources: input,
        }
    }
}

/// Least recent-build window that can carry an older native idle boundary: the coordinator's
/// idle threshold (FR-054).
pub const IDLE_AFTER_MS: i64 = 600_000;

/// The continuity identity of an IDLE lane and the earliest time its inactivity is proven.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IdleProof {
    /// Digest of the closed native turn and the newest owned-work activity; a change restarts
    /// continuous idle sampling.
    pub epoch: String,
    /// Fresh lower bound covering native and owned-work inactivity, when the build history
    /// window is long enough to prove it.
    pub proven_since_ms: Option<i64>,
}

fn digest(value: &impl Serialize) -> Option<String> {
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(value).ok()?;
    Some(format!("{:x}", Sha256::digest(bytes)))
}

#[implements("FR-054-AC-2", "FR-054-AC-3")]
pub(crate) fn closed_epoch(turn: &super::evidence::TurnFacts) -> Option<String> {
    if turn.turn_open.value() != Some(&false) {
        return None;
    }
    let session = turn.session_id.value()?;
    if session.is_empty() {
        return None;
    }
    let ended = turn.turn_ended_at.value()?.as_ref()?;
    digest(&(session, ended))
}

/// The idle proof of a lane the state machine classed IDLE, from the same evidence: a closed
/// native turn, no live child, open tool call or owned build, and complete worker history.
/// Any unknown fact gives none.
#[implements("FR-054-AC-3", "FR-054-AC-10", "FR-034-AC-48")]
pub fn idle_proof(input: &Input, observed_ms: i64, recent_build_secs: u64) -> Option<IdleProof> {
    if input.turn.unknown.is_some()
        || input.workers.unknown.is_some()
        || input.builds.unknown.is_some()
    {
        return None;
    }
    let turn = input.turn.value.as_ref()?;
    let native = closed_epoch(turn)?;
    let ended = *turn.turn_ended_at.value()?.as_ref()?;
    let last_record = *turn.last_record_at.value()?.as_ref()?;
    if !input.worker_partial.is_empty()
        || turn
            .live_children
            .value()?
            .iter()
            .any(|worker| worker.role != crate::agents::WorkerRole::Internal)
        || !turn.open_tool_calls.value()?.is_empty()
    {
        return None;
    }
    let mut watermark = ended.max(last_record);
    for worker in input.workers.value.as_ref()? {
        if worker.role == crate::agents::WorkerRole::Internal {
            continue;
        }
        if !worker.descendants_complete
            || matches!(
                worker.state,
                crate::agents::WorkerState::Running
                    | crate::agents::WorkerState::Waiting
                    | crate::agents::WorkerState::Unknown
            )
        {
            return None;
        }
        watermark = watermark
            .max(worker.last_activity_at?)
            .max(worker.state_changed_at?);
    }
    let builds = input.builds.value.as_ref()?;
    if builds.running > 0 || builds.queued > 0 || builds.processes > 0 {
        return None;
    }
    let watermark = i64::try_from(watermark).ok()?.checked_mul(1000)?;
    if watermark > observed_ms {
        return None;
    }
    // The shared policy supplies the recent-build window. Its producer classifies finished
    // requests over that complete window; a recent finish with no exact timestamp cannot
    // justify carrying an older native idle boundary.
    let window_ms = i64::try_from(recent_build_secs).ok()?.checked_mul(1000)?;
    let proven_since_ms = (builds.finished_recent == 0 && window_ms >= IDLE_AFTER_MS)
        .then_some(watermark.max(observed_ms.saturating_sub(window_ms)));
    let epoch = digest(&(
        native,
        watermark,
        proven_since_ms.is_none().then_some(observed_ms),
    ))?;
    Some(IdleProof {
        epoch,
        proven_since_ms,
    })
}
