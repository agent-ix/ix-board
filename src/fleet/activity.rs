// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evidence verification supplements the hook classifier without treating labels as execution.

pub(super) mod live;
mod self_test;
mod store;
pub use self_test::{SelfTest, compare};
#[cfg(test)]
mod tests;

use ix_trace_rs::implements;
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
    /// Single configured relay recipient for verification failures.
    pub recipient: Option<String>,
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
            recipient: None,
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
    /// Parent session lifecycle facts; unknowns remain explicit for the state machine.
    #[serde(default)]
    pub turn: Observation<super::evidence::TurnFacts>,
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

/// Reconcile the hook class with current independently attributed lane work.
/// Registry freshness never establishes host reachability.
#[implements(
    "FR-034-AC-5",
    "FR-034-AC-9",
    "FR-034-AC-25",
    "FR-034-AC-27",
    "FR-034-AC-31"
)]
pub(super) fn reconcile(row: &mut super::LaneRow, input: &Input, policy: &Policy, now: u64) {
    use super::ClassKind;
    use crate::agents::WorkerState;
    let builds = input.builds.value.as_ref();
    let active_workers = input.workers.value.as_ref().map(|workers| {
        workers
            .iter()
            .filter(|worker| {
                worker.issues.is_empty()
                    && worker
                        .last_activity_at
                        .and_then(|at| now.checked_sub(at))
                        .is_some_and(|age| age <= policy.recent_build_secs)
                    && matches!(worker.state, WorkerState::Running | WorkerState::Waiting)
            })
            .count()
    });
    let workers = active_workers.is_some_and(|count| count > 0);
    let live_build = builds.is_some_and(|builds| builds.running > 0 || builds.queued > 0);
    let progress = builds.is_some_and(|builds| builds.finished_recent > 0)
        || input.branch.value.as_ref().is_some_and(|branch| {
            branch.ahead > 0
                && now
                    .checked_sub(branch.last_commit)
                    .is_some_and(|age| age <= policy.recent_build_secs)
        });
    let waiting = input.pane.value.as_ref().is_some_and(|pane| pane.waiting);
    let changed_execution = input.pane.value.as_ref().is_some_and(|pane| {
        pane.execution_output && pane.working_secs.is_some() && !pane.prompt && !pane.waiting
    });
    let changed_wait = input
        .pane
        .value
        .as_ref()
        .is_some_and(|pane| pane.stale == Some(false) && pane.execution_output && pane.waiting);
    let newer_hook = input.pane.value.as_ref().is_some_and(|pane| {
        pane.unchanged_secs.is_some_and(|unchanged| {
            row.evidence.iter().any(|evidence| {
                evidence.source == "relay.activity"
                    && matches!(evidence.item.as_str(), "prompt" | "pre_tool" | "post_tool")
                    && evidence
                        .ts_ms
                        .and_then(|at| u64::try_from(at / 1000).ok())
                        .and_then(|at| now.checked_sub(at))
                        .is_some_and(|age| age < unchanged)
            })
        })
    });
    let clears_block =
        live_build || workers || progress || changed_execution || changed_wait || newer_hook;
    let update = if builds.is_some_and(|builds| builds.queued > 0 && builds.running == 0) {
        Some((ClassKind::Waiting, "build_admission_wait"))
    } else if live_build {
        Some((ClassKind::Waiting, "owned_build_running_or_queued"))
    } else if workers {
        Some((ClassKind::Waiting, "live_worker_or_monitor"))
    } else if progress {
        Some((ClassKind::Working, "recent_owned_progress"))
    } else if changed_execution {
        Some((ClassKind::Working, "pane_execution_progress"))
    } else if newer_hook {
        Some((ClassKind::Working, "hook_after_pane_notice"))
    } else if waiting {
        Some((ClassKind::Waiting, "named_dependency_wait"))
    } else if input.host_probe.value == Some(false) {
        Some((
            ClassKind::Unreachable,
            "live_host_probe_failed; source unreadable",
        ))
    } else if input.idle_proven() && row.class != ClassKind::Loop {
        Some((ClassKind::Idle, "prompt_no_owned_work"))
    } else if row.class == ClassKind::Idle {
        Some((ClassKind::Unknown, "lane_work_sources_unreadable"))
    } else {
        None
    };
    if let Some((class, reason)) = update
        && (row.class != ClassKind::Blocked || clears_block)
        && row.class != ClassKind::StaleOrder
    {
        row.class = class;
        row.reason = Some(reason.to_owned());
        row.evidence.push(super::Evidence {
            item: reason.to_owned(),
            ts_ms: None,
            source: "fleet.activity".into(),
        });
    }
    let hooks = row
        .state_age_secs
        .map_or_else(|| "unknown".into(), |age| age.to_string());
    let build_reason = builds.map_or_else(
        || "owner_builds=unreadable".into(),
        |builds| {
            format!(
                "owner_builds running={} queued={} admission_reasons={:?}",
                builds.running, builds.queued, builds.admission_reasons
            )
        },
    );
    let worker_reason = active_workers.map_or_else(
        || "active_workers=unreadable".into(),
        |count| format!("active_workers={count}"),
    );
    let blockers = input.idle_blockers();
    let detail = format!(
        "hook_silence_secs={hooks}; {build_reason}; {worker_reason}; idle_blockers={blockers:?}"
    );
    row.evidence.push(super::Evidence {
        item: detail.clone(),
        ts_ms: None,
        source: "fleet.activity".into(),
    });
    if !matches!(row.class, ClassKind::Blocked | ClassKind::StaleOrder) {
        row.reason = Some(format!(
            "{}; {detail}",
            row.reason.as_deref().unwrap_or("hook_classification")
        ));
    }
}
impl Input {
    /// Names every source or live observation that prevents an idle proof.
    #[implements("FR-034-AC-25", "FR-034-AC-27")]
    fn idle_blockers(&self) -> Vec<String> {
        let mut blockers = Vec::new();
        for (source, missing, unknown) in [
            ("pane", self.pane.value.is_none(), &self.pane.unknown),
            ("builds", self.builds.value.is_none(), &self.builds.unknown),
            (
                "workers",
                self.workers.value.is_none(),
                &self.workers.unknown,
            ),
        ] {
            if missing || unknown.is_some() {
                blockers.push(format!(
                    "{source}: {}",
                    unknown.as_deref().unwrap_or("missing value")
                ));
            }
        }
        if let Some(pane) = &self.pane.value
            && (!pane.prompt || pane.waiting || pane.working_secs.is_some())
        {
            blockers.push("pane: no idle prompt".into());
        }
        if let Some(builds) = &self.builds.value
            && (builds.running > 0 || builds.queued > 0)
        {
            blockers.push("builds: owned work".into());
        }
        for reason in &self.worker_partial {
            blockers.push(format!("worker_partial: {reason}"));
        }
        for worker in self.workers.value.iter().flatten() {
            if !matches!(
                worker.state,
                crate::agents::WorkerState::Idle
                    | crate::agents::WorkerState::Completed
                    | crate::agents::WorkerState::Stopped
            ) || !worker.descendants_complete
                || (worker.state == crate::agents::WorkerState::Idle && !worker.issues.is_empty())
            {
                blockers.push(format!(
                    "workers: {} state={:?} issues={:?}",
                    worker.id.0, worker.state, worker.issues
                ));
            }
        }
        blockers
    }
    /// A current prompt and complete sources prove there is no unfinished owned work.
    #[implements("FR-034-AC-25", "FR-034-AC-27")]
    fn idle_proven(&self) -> bool {
        self.idle_blockers().is_empty()
    }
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

/// Evidence verdict, independent of the legacy hook class.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Verdict {
    /// Current owned builds or descendants explain why the lead is waiting.
    #[serde(rename = "WAITING")]
    Waiting,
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
            Self::Waiting => "WAITING",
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
    /// Nonfatal source notes and collection uncertainty, separate from human reasons.
    #[serde(default)]
    pub diagnostics: BTreeMap<String, Vec<String>>,
    /// Original observations, including explicit source unknowns.
    pub sources: Input,
}

impl Activity {
    /// Failed sources that prevent establishing this lane's activity verdict.
    #[implements("FR-034-AC-25", "FR-034-AC-29")]
    pub(super) fn required_failures(&self) -> Vec<(&'static str, &str)> {
        if self.verdict != Verdict::Unknown {
            return Vec::new();
        }
        [
            ("host probe", self.sources.host_probe.unknown.as_deref()),
            ("pane", self.sources.pane.unknown.as_deref()),
            ("ix-build", self.sources.builds.unknown.as_deref()),
            ("workers", self.sources.workers.unknown.as_deref()),
        ]
        .into_iter()
        .filter_map(|(source, reason)| reason.map(|reason| (source, reason)))
        .collect()
    }
}

/// Reduce independent observations with fixed, auditable precedence.
#[implements("FR-034-AC-25", "FR-034-AC-26", "FR-034-AC-28", "FR-034-AC-29")]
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
    let mut diagnostics: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if input.last_report.value.is_none() && input.last_report.unknown.is_none() {
        diagnostics
            .entry("Linear".into())
            .or_default()
            .push("unconfigured_optional_source".into());
    }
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
        for worker in workers.iter().filter(|worker| !worker.issues.is_empty()) {
            let prefix = if worker.issues.iter().any(|issue| issue == "child_unknown") {
                "child_unknown: "
            } else {
                ""
            };
            diagnostics
                .entry("workers".into())
                .or_default()
                .push(format!(
                    "{prefix}{}: state={:?} issues={:?}",
                    worker.id.0, worker.state, worker.issues
                ));
        }
    }
    for (name, reason) in [
        ("host probe", &input.host_probe.unknown),
        ("workers", &input.workers.unknown),
        ("pane", &input.pane.unknown),
        ("ix-build", &input.builds.unknown),
        ("git", &input.branch.unknown),
        ("Linear", &input.last_report.unknown),
    ] {
        if let Some(reason) = reason {
            diagnostics
                .entry(name.into())
                .or_default()
                .push(reason.clone());
        }
    }
    if let Some(b) = builds {
        if !b.unknown_code.is_empty() {
            diagnostics
                .entry("ix-build".into())
                .or_default()
                .push(format!("unknown_code={:?}", b.unknown_code));
        }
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
                diagnostics
                    .entry(name.into())
                    .or_default()
                    .push(reason.clone());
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
                let reference = report.unwrap_or(b.last_commit);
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
    let waiting = pane.is_some_and(|pane| pane.background_work)
        || builds.is_some_and(|builds| builds.queued > 0 || builds.running > 0)
        || input.workers.value.as_ref().is_some_and(|workers| {
            workers.iter().any(|worker| {
                worker.issues.is_empty()
                    && matches!(
                        worker.state,
                        crate::agents::WorkerState::Running | crate::agents::WorkerState::Waiting
                    )
                    && worker
                        .last_activity_at
                        .and_then(|at| now.checked_sub(at))
                        .is_some_and(|age| age <= policy.recent_build_secs)
            })
        });
    let verdict = if waiting {
        phrases.push("owned live build, queued request, worker or monitor".into());
        Verdict::Waiting
    } else if unreported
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
    } else if input.idle_proven() {
        phrases.push("current prompt; no owned running or queued request".into());
        Verdict::Idle
    } else {
        Verdict::Unknown
    };
    for reasons in diagnostics.values_mut() {
        reasons.sort();
        reasons.dedup();
    }
    Activity {
        verdict,
        long_wait,
        phrases,
        diagnostics,
        sources: input,
    }
}
