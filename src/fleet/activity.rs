// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evidence verification supplements the hook classifier without treating labels as execution.

pub(super) mod live;
use ix_trace_rs::implements;
pub(crate) use live::parse_wake_builds;
#[cfg(test)]
pub(crate) use live::refresh_state_defects;
pub use live::{Reader, SystemReader, builds as parse_builds, collect, enrich};
pub(super) use live::{collect_cached, collect_exact_lane};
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
    /// Only live per-ticket observations. Never trust historical ledger samples.
    #[serde(skip)]
    pub(crate) tickets: Vec<crate::lead::sources::Build>,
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
    /// Live foreground-client count. An unavailable probe cannot prove absence.
    #[serde(skip)]
    pub(crate) observed_client_count: Option<u32>,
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
    /// Live probe ownership, never restored from a cached or deserialized report.
    #[serde(skip)]
    pub native: Option<crate::lead::native::Stamp>,
    /// Named partial worker coverage, retained independently of source failures.
    #[serde(default)]
    pub worker_partial: Vec<String>,
    /// The pane cwd was confirmed to be outside a Git worktree.
    #[serde(default)]
    pub git_not_a_repo: bool,
    /// A live herdr pane was discovered for this lane on its host.
    #[serde(default)]
    pub pane_live: bool,
    /// Current host topology probe: true on success, false on an execution failure.
    #[serde(default)]
    pub host_probe: Observation<bool>,
    /// Structured descendants from the shared harness probe, including internal monitors.
    #[serde(default)]
    pub workers: Observation<Vec<crate::agents::WorkerObservation>>,
    /// Current governed occupancy, independent of child rollout discovery.
    #[serde(skip)]
    pub(crate) protected_children: Option<Observation<usize>>,
    /// Parent session lifecycle facts; unknowns remain explicit for the state machine.
    #[serde(default)]
    pub turn: Observation<super::evidence::TurnFacts>,
    /// Owner-attributed ix-build snapshot.
    pub builds: Observation<Builds>,
    /// Producer clock of live status evidence. Cached fleet reports cannot authorize a wake.
    #[serde(skip)]
    pub builds_observed_at_ms: Option<i64>,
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
        self.readable() && (self.protected_children.is_some() || self.worker_partial.is_empty())
    }
    /// Whether build and worker sources were readable; optional reads are independent.
    #[implements("FR-034-AC-25")]
    pub(super) fn readable(&self) -> bool {
        self.builds.value.is_some()
            && self.builds.unknown.is_none()
            && self.protected_children.as_ref().map_or_else(
                || self.workers.value.is_some() && self.workers.unknown.is_none(),
                |count| count.value.is_some() && count.unknown.is_none(),
            )
    }
}

/// Complete evidence payload retained in the versioned fleet report.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    /// Independent execution, transport, artifact and obligation evidence.
    #[serde(default)]
    pub signals: super::signals::Signals,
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
    #[implements("FR-034-AC-25", "FR-034-AC-29", "FR-057-AC-30")]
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
            ("ix-build", self.sources.builds.unknown.as_deref()),
            ("workers", self.sources.workers.unknown.as_deref()),
            (
                "protected child journal",
                self.sources
                    .protected_children
                    .as_ref()
                    .and_then(|count| count.unknown.as_deref()),
            ),
        ]
        .into_iter()
        .filter_map(|(source, reason)| reason.map(|reason| (source, reason)))
        .collect()
    }
    /// Preserve supporting observations without making a second class decision.
    #[implements("FR-034-AC-29", "FR-057-AC-30")]
    pub(super) fn from_sources(input: Input) -> Self {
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
            ("ix-build", input.builds.unknown.as_deref()),
            ("git", input.branch.unknown.as_deref()),
            ("Linear", input.last_report.unknown.as_deref()),
            ("turn", input.turn.unknown.as_deref()),
            (
                "protected child journal",
                input
                    .protected_children
                    .as_ref()
                    .and_then(|count| count.unknown.as_deref()),
            ),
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
        for reasons in diagnostics.values_mut() {
            reasons.sort();
            reasons.dedup();
        }
        Self {
            signals: Default::default(),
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
    if input.builds.unknown.is_some() {
        return None;
    }
    let builds = input.builds.value.as_ref()?;
    if builds.running > 0 || builds.queued > 0 || builds.processes > 0 {
        return None;
    }
    let (native, watermark) = native_quiescence(input, observed_ms).ok()?;
    // A recent finish without an exact timestamp cannot justify carrying an older idle boundary.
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

/// Source that could not prove native quiescence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NativeQuiescenceGap {
    Turn,
    ToolInventory,
    OpenTool,
    WorkerInventory,
    ActiveWorker,
    Timing,
}

/// Proof of a closed native turn and complete, inactive native worker history.
pub(crate) fn native_quiescence(
    input: &Input,
    observed_ms: i64,
) -> Result<(String, i64), NativeQuiescenceGap> {
    quiescence(input, observed_ms, false)
}

/// Recheck Fleet turn, tools and protected occupancy for a caller committing with a journal fence.
#[implements("FR-058-AC-2", "FR-058-AC-5")]
pub(crate) fn guarded_native_quiescence(
    input: &Input,
    observed_ms: i64,
) -> Result<(), NativeQuiescenceGap> {
    quiescence(input, observed_ms, true).map(|_| ())
}

fn quiescence(
    input: &Input,
    observed_ms: i64,
    use_protected_children: bool,
) -> Result<(String, i64), NativeQuiescenceGap> {
    use NativeQuiescenceGap::{
        ActiveWorker, OpenTool, Timing, ToolInventory, Turn, WorkerInventory,
    };
    if input.turn.unknown.is_some() {
        return Err(Turn);
    }
    let turn = input.turn.value.as_ref().ok_or(Turn)?;
    let native = closed_epoch(turn).ok_or(Turn)?;
    let ended = turn
        .turn_ended_at
        .value()
        .and_then(|ended| *ended)
        .ok_or(Timing)?;
    let last_record = turn
        .last_record_at
        .value()
        .and_then(|last| *last)
        .ok_or(Timing)?;
    if !turn
        .open_tool_calls
        .value()
        .ok_or(ToolInventory)?
        .is_empty()
    {
        return Err(OpenTool);
    }
    let watermark = if let Some(count) = &input.protected_children {
        if count.unknown.is_some() {
            return Err(WorkerInventory);
        }
        if *count.value.as_ref().ok_or(WorkerInventory)? != 0 {
            return Err(ActiveWorker);
        }
        // Protected occupancy cannot authorize a Relay effect without the same
        // journal cut in the Relay commit.
        if !use_protected_children {
            return Err(WorkerInventory);
        }
        ended.max(last_record)
    } else if use_protected_children {
        return Err(WorkerInventory);
    } else {
        native_worker_watermark(input, turn, ended.max(last_record))?
    };
    let watermark = i64::try_from(watermark)
        .ok()
        .and_then(|time| time.checked_mul(1000))
        .filter(|time| *time <= observed_ms)
        .ok_or(Timing)?;
    Ok((native, watermark))
}

fn native_worker_watermark(
    input: &Input,
    turn: &super::evidence::TurnFacts,
    mut watermark: u64,
) -> Result<u64, NativeQuiescenceGap> {
    use NativeQuiescenceGap::{ActiveWorker, Timing, WorkerInventory};
    if input.workers.unknown.is_some() || !input.worker_partial.is_empty() {
        return Err(WorkerInventory);
    }
    if turn
        .live_children
        .value()
        .ok_or(WorkerInventory)?
        .iter()
        .any(|worker| worker.role != crate::agents::WorkerRole::Internal)
    {
        return Err(ActiveWorker);
    }
    for worker in input.workers.value.as_ref().ok_or(WorkerInventory)? {
        if worker.role == crate::agents::WorkerRole::Internal {
            continue;
        }
        if !worker.descendants_complete || worker.state == crate::agents::WorkerState::Unknown {
            return Err(WorkerInventory);
        }
        if matches!(
            worker.state,
            crate::agents::WorkerState::Running | crate::agents::WorkerState::Waiting
        ) {
            return Err(ActiveWorker);
        }
        // A finished Claude subagent records that it finished and never when; its last
        // activity is then all the proof can use. Any other missing time gives no proof.
        let changed = match worker.state_changed_at {
            Some(changed) => changed,
            None if matches!(
                worker.state,
                crate::agents::WorkerState::Completed | crate::agents::WorkerState::Stopped
            ) && worker.timestamp_unavailable_reason.as_deref()
                == Some(crate::agents::CLAUDE_METADATA_NO_TIMESTAMP) =>
            {
                0
            }
            None => return Err(Timing),
        };
        watermark = watermark
            .max(worker.last_activity_at.ok_or(Timing)?)
            .max(changed);
    }
    Ok(watermark)
}
