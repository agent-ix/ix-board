// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A single-lane, opt-in Stop guard. No tracker refresh or fleet classification.

use crate::program_registry::{connect_within, fetch};
use crate::program_review::ProgramScope;
use crate::{LinearGraphQlSource, NextStep, ReadService, WorkflowStateType, WorkspaceSnapshot};
use ix_trace_rs::implements;
use relay_work_wire::{ScopeRefKind, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
mod assignment;
#[cfg(all(test, feature = "declared-lead-policy", unix))]
mod assignment_epoch_tests;
pub(crate) mod attempt;
#[cfg(target_os = "linux")]
mod awaiting_assignment;
pub(crate) mod blocker_evidence;
mod cleanup;
pub(crate) mod codex_wake;
pub(crate) mod declared_case_cli;
pub(crate) mod declared_child;
pub(crate) mod declared_execution;
pub(crate) mod declared_lane;
pub(crate) mod declared_policy;
#[cfg(target_os = "linux")]
mod due_stop;
mod duty;
pub(crate) mod epochs;
#[doc(hidden)]
pub mod eval_sources;
mod evidence;
pub use evidence::{Freshness, prefetch_program};
mod hosted_stop;
pub mod list;
#[cfg(target_os = "linux")]
mod managed_build;
#[cfg(all(test, target_os = "linux", feature = "declared-lead-policy"))]
pub(crate) use managed_build::private_test_provider;
#[cfg(target_os = "linux")]
mod merge_recovery;
pub(crate) mod native;
pub(crate) mod recovery;
pub(crate) mod resume;
mod review_authority;
mod reviews;
mod role_stop;
pub(crate) mod sources;
pub mod workers;
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Persist exact protected case records after a fleet assignment commits.
pub fn record_declared_case_assignment(
    fleet: &crate::fleet::FleetConfig,
    program: &crate::program_registry::ProgramDefinition,
    report: &crate::fleet::assign::AssignReport,
    recorded: &crate::plan::assign::Recorded,
) -> Result<(), String> {
    declared_execution::record_case_assignment(fleet, program, report, recorded)
}

const STOP_TIMEOUT: Duration = Duration::from_secs(4);
const CODEX_ROLE_STOP_TIMEOUT: Duration = Duration::from_secs(7);
const CHECK_TIMEOUT: Duration = Duration::from_secs(12);
const REPORT_AGE_MS: i64 = 30 * 60 * 1000;

/// Inter-host clocks can differ by a few milliseconds. Never extend the stale end.
#[implements("FR-057-AC-2")]
fn fresh_ms(now: i64, at: i64, limit: i64) -> bool {
    at > 0 && (-250..=limit).contains(&now.saturating_sub(at))
}

/// Lead checks are scoped by explicit program and lane.
#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Show the leads and assigned tickets in one program.
    List(list::Args),
    /// Report cached assignment progress and the next authorized duty as JSON.
    Check {
        #[command(flatten)]
        target: Target,
        /// Read an explicit build wake receipt issued to the current native recipient.
        #[arg(long)]
        build_wake: Option<String>,
    },
    /// Record a verified in-use target deferral after completing all other cleanup.
    DeferCleanup(cleanup::Args),
    /// Reconcile scoped obligations after the turn ends.
    Recover(recovery::Args),
    /// Read bounded mechanical coordination history without probing any host.
    Events(sources::Args),
    /// Record or inspect a self-reported tracker blocker claim.
    #[command(subcommand)]
    BlockerClaim(blocker_evidence::Command),
    /// Consume the native child lifecycle hook for an opted-in declared lane.
    ChildHook(Target),
    /// Bind one exact live native child to a declared delivery envelope.
    DeclareChildBinding(DeclareChildBindingArgs),
    /// Coordinator-authenticated adoption of one exact currently assigned case.
    CaseAdopt(declared_case_cli::AdoptArgs),
    /// Close the exact current merged case and record verified tracker completion.
    #[cfg(target_os = "linux")]
    CaseClose(declared_case_cli::CloseArgs),
    /// Submit one managed build and record its exact Assigned-to-Building move.
    #[cfg(target_os = "linux")]
    CaseStartBuild(managed_build::StartArgs),
    /// Prepare a one-shot native Codex association for the specified pane and thread.
    ResumePrepare(resume::PrepareArgs),
    /// Record native proof from inside the resumed Codex process.
    ResumeAttest(resume::AttestArgs),
    /// Verify the exact native Codex activation without requiring a build lease.
    ResumeVerify(resume::SiteArgs),
    /// Read a main Stop event on stdin. Observe only unless --enforce is present.
    Stop {
        #[command(flatten)]
        target: Target,
        /// Permit one continuation per ordered assignment and actionable transition.
        #[arg(long)]
        enforce: bool,
        /// Verify and record a halt declaration on every scoped Stop.
        #[arg(long, requires = "enforce")]
        require_halt: bool,
        /// Private host configuration for reading this session's current controller authority.
        #[arg(long, requires = "require_halt")]
        halt_authority: Option<std::path::PathBuf>,
        /// Protected operator assignment for a sandbox main Stop.
        #[arg(long, requires = "require_halt", conflicts_with = "halt_authority")]
        assignment_file: Option<std::path::PathBuf>,
        /// Root-controlled launcher and authority for a hosted OpenShell Codex lead Stop.
        #[arg(long, requires = "assignment_file")]
        hosted_openshell_authority: Option<std::path::PathBuf>,
        /// Native transcript format for protected assignment mode (defaults to codex).
        #[arg(long, value_enum, requires = "assignment_file")]
        assignment_harness: Option<AssignmentHarness>,
        /// Require a role-state declaration from this configured factory role.
        #[arg(long, value_enum, requires = "require_halt")]
        role_state: Option<crate::role_state::Role>,
        /// Process entry point for the scoped Stop supervisor.
        #[arg(long, hide = true, requires = "require_halt")]
        halt_worker: bool,
    },
}

#[derive(Debug, clap::Args)]
pub struct DeclareChildBindingArgs {
    #[arg(long)]
    program: String,
    #[arg(long)]
    lane: String,
    #[arg(long)]
    child_id: String,
}

pub(super) struct HaltMode<'a> {
    authority: Option<&'a std::path::Path>,
    deadline: std::time::Instant,
    raw_event: &'a [u8],
    managed_code_lead: bool,
    stop_attempt: Option<&'a attempt::Stop>,
}

/// A native transcript format supported by protected assignment mode.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, clap::ValueEnum)]
pub enum AssignmentHarness {
    #[default]
    Codex,
    Claude,
}

/// Exact target. Only configure Stop on a delivery lane.
#[derive(Debug, clap::Args)]
pub struct Target {
    /// Registered program.
    #[arg(long)]
    pub(crate) program: String,
    /// Full server:workspace:tab address.
    #[arg(long)]
    pub(crate) lane: String,
}

#[derive(Deserialize)]
pub(crate) struct Event {
    hook_event_name: String,
    stop_hook_active: bool,
    session_id: String,
    agent_id: Option<String>,
    #[serde(default)]
    agent_type: Option<String>,
    // Only sandbox assignment mode interprets these native rollout fields.
    #[cfg(unix)]
    turn_id: Option<Value>,
    #[cfg(unix)]
    transcript_path: Option<Value>,
    #[serde(flatten)]
    halt: crate::halt::Input,
    #[serde(skip)]
    allow_continuation: bool,
}

impl Event {
    #[implements("FR-057-AC-3")]
    fn main_stop(&self) -> bool {
        self.hook_event_name == "Stop"
            && (!self.stop_hook_active || self.allow_continuation)
            && self.agent_id.is_none()
            && !self.session_id.trim().is_empty()
    }

    #[implements("FR-057-AC-18")]
    fn named_child_role(&self) -> Option<&'static str> {
        if !self.allow_continuation || self.hook_event_name != "SubagentStop" {
            return None;
        }
        match self.agent_type.as_deref()? {
            "coder" | "coder-hard" | "dev-team:coder" | "dev-team:coder-hard" => Some("coder"),
            "reviewer" | "dev-team:reviewer" => Some("reviewer"),
            _ => None,
        }
    }

    fn child_role(&self) -> Option<&'static str> {
        self.named_child_role().filter(|_| {
            !self.session_id.trim().is_empty()
                && self
                    .agent_id
                    .as_deref()
                    .is_some_and(|id| !id.trim().is_empty())
        })
    }

    #[implements("FR-057-AC-2")]
    fn owns(&self, work: &Snapshot, pane: &str) -> bool {
        (self.main_stop() || self.child_role().is_some())
            && work.binding.session == self.session_id
            && !pane.is_empty()
            && work.binding.pane == pane
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct Report {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) declared_evaluation: Option<serde_json::Value>,
    #[serde(skip)]
    declared_role_result: Option<crate::role_state::TurnResult>,
    #[serde(skip)]
    declared_build_cases: Option<crate::fleet::ledger::declared_cases::Projection>,
    #[serde(skip)]
    resumed_build: Option<codex_wake::ResumedBuild>,
    #[serde(skip)]
    declared_build_route: bool,
    #[serde(skip)]
    declared_build_pending_move: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) declared_fallback_metrics: Option<declared_execution::FallbackMetrics>,
    #[serde(skip)]
    halt: Option<crate::halt::Facts>,
    #[serde(skip)]
    child_journal_fence: Option<declared_child::JournalFence>,
    pub(crate) native_complete: bool,
    #[serde(skip)]
    native_role_policy: Option<NativeRolePolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) builds: Option<Vec<sources::Build>>,
    pub(crate) program: String,
    pub(crate) lane: String,
    pub(crate) assigned: Vec<String>,
    pub(crate) scope_set_at_ms: i64,
    #[serde(skip)]
    epochs: epochs::Epochs,
    #[serde(skip)]
    executing: BTreeSet<String>,
    #[serde(skip)]
    wake_tickets: BTreeSet<String>,
    #[serde(skip)]
    codex_delivery_known: bool,
    #[serde(skip)]
    recipient_wake: Option<duty::Task>,
    pub(crate) completed: usize,
    #[serde(skip)]
    completed_tickets: BTreeSet<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    cleanup_deferrals: Vec<cleanup::Receipt>,
    pub(crate) canceled: usize,
    pub(crate) remaining: usize,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) blockers: BTreeSet<String>,
    #[serde(skip)]
    dependency_held_request: Option<String>,
    pub(crate) occupied: usize,
    pub(crate) slots: u32,
    pub(crate) next: Option<String>,
    pub(crate) status: &'static str,
    pub(crate) role: &'static str,
    pub(crate) action: Option<&'static str>,
    pub(crate) subject: Option<String>,
    pub(crate) gaps: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) worker_reconciliation: Vec<workers::Reconciliation>,
    pub(crate) program_revision: u64,
    #[serde(skip)]
    pub(crate) governed: bool,
    pub(crate) observed_at_ms: i64,
    #[serde(skip)]
    pub(crate) binding: relay_work_wire::Binding,
    /// The time of the oldest PR head record the decision used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) evidence_observed_ms: Option<i64>,
    /// PRs the decision depends on with no accepted head record.
    #[serde(skip_serializing_if = "is_zero")]
    pub(crate) missing_pr_records: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    candidates: Vec<recovery::CandidateDuty>,
    #[serde(skip)]
    pending: std::collections::VecDeque<duty::Task>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum NativeRolePolicy {
    Unsupported,
}

#[derive(Serialize)]
struct NativeRoleObservation<'a> {
    program: &'a str,
    lane: &'a str,
    role: &'static str,
    status: &'static str,
    native_role_policy: NativeRolePolicy,
    native_complete: bool,
    program_revision: u64,
    scope_set_at_ms: Option<i64>,
    observed_at_ms: i64,
    assigned: &'a [String],
    occupied: Option<usize>,
    slots: u32,
    completed: Option<usize>,
    canceled: Option<usize>,
    remaining: Option<usize>,
    next: Option<&'static str>,
    action: Option<&'static str>,
    subject: Option<&'static str>,
    gaps: &'a [String],
    worker_reconciliation: &'a [workers::Reconciliation],
}

impl<'a> NativeRoleObservation<'a> {
    #[implements("FR-057-AC-40")]
    fn from_report(report: &'a Report, native_role_policy: NativeRolePolicy) -> Self {
        Self {
            program: &report.program,
            lane: &report.lane,
            role: report.role,
            status: report.status,
            native_role_policy,
            native_complete: report.native_complete,
            program_revision: report.program_revision,
            scope_set_at_ms: (!report.assigned.is_empty()).then_some(report.scope_set_at_ms),
            observed_at_ms: report.observed_at_ms,
            assigned: &report.assigned,
            occupied: report.native_complete.then_some(report.occupied),
            slots: report.slots,
            completed: None,
            canceled: None,
            remaining: None,
            next: None,
            action: None,
            subject: None,
            gaps: &report.gaps,
            worker_reconciliation: &report.worker_reconciliation,
        }
    }
}

/// Read governed occupancy from the protected journal for an exact Fleet pane.
#[implements("FR-057-AC-30")]
pub(crate) fn fleet_child_occupancy(
    program: &str,
    lane: &str,
    pane: &str,
    session: &str,
    deadline: std::time::Instant,
) -> Result<Option<usize>, String> {
    let Some(remaining) = deadline.checked_duration_since(std::time::Instant::now()) else {
        return Err("protected child Fleet observation deadline expired".into());
    };
    let target = Target {
        program: program.to_owned(),
        lane: lane.to_owned(),
    };
    let work = read_work_with_timeout(
        &target,
        None,
        remaining.min(std::time::Duration::from_secs(1)),
    )?;
    if work.binding.pane != pane || work.binding.session != session {
        return Err("protected child Fleet observation differs from current native pane".into());
    }
    if !crate::agents::lead_eval::child_dispatch_enabled(program, &work.binding)
        .map_err(|_| "protected child Fleet role is unavailable")?
    {
        return Ok(None);
    }
    declared_child::occupancy(program, &work.binding)
        .map(Some)
        .map_err(|error| error.to_string())
}

impl Report {
    /// Skip a previously claimed transition without consuming a fresh budget.
    #[implements("FR-057-AC-4", "FR-057-AC-8")]
    fn advance(&mut self) -> bool {
        let local_gap = |ticket: &str| {
            self.gaps.iter().any(|g| {
                g.split_once(':')
                    .is_some_and(|(id, _)| id.eq_ignore_ascii_case(ticket))
            })
        };
        let shared_gap = self.governed
            && (!self.native_complete
                || self.gaps.iter().any(|g| {
                    !self.assigned.iter().any(|t| {
                        g.split_once(':')
                            .is_some_and(|(id, _)| id.eq_ignore_ascii_case(t))
                    })
                }));
        let Some(task) = self
            .pending
            .iter()
            .position(|task| !local_gap(&task.ticket))
            .and_then(|i| self.pending.remove(i))
        else {
            return false;
        };
        let admitted = crate::plan::authority::coordination::obligation::Role {
            due: true,
            shared_gap,
            local_gap: !self.gaps.is_empty(),
            ..Default::default()
        }
        .select();
        if admitted != crate::plan::authority::coordination::obligation::Label::Continue {
            self.status = admitted.as_str();
            self.pending.clear();
            return true;
        }
        self.next = Some(task.ticket);
        self.action = Some(task.action);
        self.subject = (!task.subject.is_empty()).then_some(task.subject);
        self.status = admitted.as_str();
        true
    }
}

#[cfg(test)]
#[implements("FR-057-AC-1", "FR-057-AC-2")]
pub(crate) fn evaluate(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
) -> Result<Report, &'static str> {
    evaluate_with_workers(lane, program, work, snapshot, now, None)
}

#[implements("FR-057-AC-1", "FR-057-AC-2", "FR-057-AC-9", "FR-064-AC-4")]
pub(crate) fn evaluate_with_workers(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    native: Option<&native::Evidence>,
) -> Result<Report, &'static str> {
    evaluate_with_freshness(
        lane,
        program,
        work,
        snapshot,
        now,
        native,
        Freshness::Decision,
    )
}

/// The lead decision over the stored PR head records `freshness` accepts. Never fetches.
#[implements("FR-057-AC-1", "FR-057-AC-9", "FR-059-AC-3", "FR-059-AC-6")]
pub(crate) fn evaluate_with_freshness(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    native: Option<&native::Evidence>,
    freshness: Freshness,
) -> Result<Report, &'static str> {
    let candidates = evidence::candidates(program, work, snapshot, now, native);
    let wanted = candidates.len();
    let pulls = evidence::batch(candidates, now, freshness);
    let records = reviews::read(None, program, work, snapshot, native, &pulls, now);
    let mut report = decide_with_workers(
        lane,
        program,
        work,
        snapshot,
        now,
        (&pulls, &records),
        native,
    )?;
    report.evidence_observed_ms = pulls.values().map(|pull| pull.at).min();
    report.missing_pr_records = wanted.saturating_sub(pulls.len());
    Ok(report)
}

#[cfg(test)]
fn decide(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    pulls: &evidence::Pulls,
) -> Result<Report, &'static str> {
    decide_with_workers(
        lane,
        program,
        work,
        snapshot,
        now,
        (pulls, &reviews::Records::default()),
        None,
    )
}

#[implements(
    "FR-057-AC-1",
    "FR-057-AC-2",
    "FR-057-AC-5",
    "FR-057-AC-7",
    "FR-057-AC-10",
    "FR-057-AC-11",
    "FR-057-AC-12",
    "FR-057-AC-13",
    "FR-057-AC-14",
    "FR-062-AC-1",
    "FR-062-AC-2",
    "FR-064-AC-3"
)]
fn decide_with_workers(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    evidence: (&evidence::Pulls, &reviews::Records),
    native: Option<&native::Evidence>,
) -> Result<Report, &'static str> {
    decide_with_workers_mode(
        lane,
        program,
        work,
        snapshot,
        now,
        evidence,
        native,
        EvaluationMode::Fresh,
    )
}

fn decide_with_workers_mode(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    evidence: (&evidence::Pulls, &reviews::Records),
    native: Option<&native::Evidence>,
    mode: EvaluationMode,
) -> Result<Report, &'static str> {
    decide_with_source(
        lane,
        program,
        work,
        Some(snapshot),
        now,
        evidence,
        native,
        mode,
    )
}

#[implements(
    "FR-1571-AC-1",
    "FR-1571-AC-2",
    "FR-1571-AC-4",
    "FR-057-AC-16",
    "FR-057-AC-40",
    "FR-058-AC-2"
)]
fn decide_with_source(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: Option<&WorkspaceSnapshot>,
    now: i64,
    evidence: (&evidence::Pulls, &reviews::Records),
    native: Option<&native::Evidence>,
    mode: EvaluationMode,
) -> Result<Report, &'static str> {
    let entry = verified_lane_binding(lane, program, work)?;
    let tracker_duties = mode.is_fresh() || mode == EvaluationMode::CachedObserver;
    if !fresh_ms(now, work.observed_at_ms, 10_000)
        || (tracker_duties && snapshot.is_none())
        || snapshot.is_some_and(|snapshot| {
            snapshot.fetched_at > now / 1000
                || (tracker_duties && !tracker_is_fresh(snapshot, now / 1000))
                || (!tracker_duties && snapshot.fetched_at <= 0)
        })
    {
        return Err("stale or future snapshot");
    }
    if matches!(mode, EvaluationMode::BuildWait | EvaluationMode::BuildWake)
        && work.binding.kind != "codex"
    {
        return Err("build-wait evaluation requires a verified Codex session");
    }
    let (assigned, scope_set_at_ms) = match &work.scope {
        Some(scope) => {
            if scope.set_at_ms <= 0 || scope.set_at_ms > work.observed_at_ms {
                return Err("invalid assignment timestamp");
            }
            if scope.refs.is_empty()
                || scope.refs.iter().any(|item| {
                    item.kind != ScopeRefKind::Ticket
                        || !crate::work_scope::is_ticket_identifier(&item.id)
                })
            {
                return Err("explicit delivery tickets required");
            }
            let assigned = scope
                .refs
                .iter()
                .map(|item| item.id.to_ascii_uppercase())
                .collect::<Vec<_>>();
            (assigned, Some(scope.set_at_ms))
        }
        None if mode == EvaluationMode::RoleObservation => (Vec::new(), None),
        None if work.paused.is_some() => return Err("lane paused"),
        None => return Err("missing assignment"),
    };
    let ids: BTreeSet<_> = assigned.iter().cloned().collect();
    let tracker = snapshot.filter(|_| tracker_duties);
    if scope_set_at_ms.is_some() {
        let program_scope = program.scope.as_ref().ok_or("missing program scope")?;
        if ids.len() != assigned.len()
            || tracker.is_some_and(|data| !ids.is_subset(&program_scope.members(data)))
        {
            return Err("duplicate, missing or foreign tickets");
        }
    }
    let mut completed = BTreeSet::new();
    let mut canceled = 0;
    let mut active = BTreeSet::new();
    let mut seen = BTreeSet::new();
    if let Some(snapshot) = tracker {
        for issue in snapshot
            .issues
            .iter()
            .filter(|i| ids.contains(&i.identifier.to_ascii_uppercase()))
        {
            let ticket = issue.identifier.to_ascii_uppercase();
            if !seen.insert(ticket.clone()) {
                return Err("ambiguous tracker ticket");
            }
            match issue.state_type {
                WorkflowStateType::Completed => {
                    completed.insert(ticket);
                }
                WorkflowStateType::Canceled | WorkflowStateType::Duplicate => canceled += 1,
                WorkflowStateType::Started => {
                    active.insert(ticket);
                }
                _ => {}
            }
        }
        if seen != ids {
            return Err("missing tracker ticket");
        }
    }
    let native = native.filter(|_| scope_set_at_ms.is_some());
    let slots = entry.slots.unwrap_or(1);
    let mut report = Report {
        declared_evaluation: None,
        declared_role_result: None,
        declared_build_cases: None,
        resumed_build: None,
        declared_build_route: false,
        declared_build_pending_move: false,
        declared_fallback_metrics: None,
        halt: None,
        child_journal_fence: native
            .and_then(|sample| sample.declared_children.as_ref())
            .and_then(|view| view.as_ref().ok())
            .filter(|view| !view.provisional)
            .and_then(|view| view.fence.clone()),
        builds: None,
        native_complete: native.is_some_and(|n| n.unavailable().is_none() && n.matches(work, now))
            && work.paused.is_none(),
        native_role_policy: None,
        program: program.program.clone(),
        lane: entry.address.clone(),
        remaining: assigned.len() - completed.len() - canceled,
        blockers: BTreeSet::new(),
        dependency_held_request: None,
        scope_set_at_ms: scope_set_at_ms.unwrap_or_default(),
        epochs: native.map(|n| n.epochs.clone()).unwrap_or_default(),
        executing: BTreeSet::new(),
        wake_tickets: BTreeSet::new(),
        codex_delivery_known: false,
        recipient_wake: None,
        assigned,
        completed: completed.len(),
        completed_tickets: completed,
        cleanup_deferrals: Vec::new(),
        canceled,
        occupied: 0,
        slots,
        next: None,
        status: "NO_START",
        binding: work.binding.clone(),
        observed_at_ms: work.observed_at_ms,
        program_revision: 0,
        governed: program.protected(),
        role: entry
            .binding
            .as_ref()
            .map_or("code-lead", |b| b.role.name()),
        action: None,
        subject: None,
        gaps: Vec::new(),
        worker_reconciliation: Vec::new(),
        evidence_observed_ms: None,
        missing_pr_records: 0,
        candidates: Vec::new(),
        pending: Default::default(),
    };
    let Some(scope_set_at_ms) = scope_set_at_ms else {
        report.gaps.push("no lane assignment to observe".into());
        report.with_unverified_role_policy(work.paused.is_some());
        return Ok(report);
    };
    let reconciled = workers::reconcile_with_scope(work, native, now, &ids, tracker);
    let occupied = reconciled.occupied();
    let work = &reconciled.work;
    let mut executing = reconciled.executing;
    active.extend(executing.iter().cloned());
    if let Some(sample) = native {
        active.extend(sample.guarded.iter().cloned());
    }
    // Tracker progress prevents duplicate starts but consumes no worker
    // capacity. Retain unresolved relay rows until a safe disposition.
    report.occupied = if native.is_some() {
        occupied
    } else {
        active.len()
    };
    report.gaps = reconciled.gaps;
    report.worker_reconciliation = reconciled.diagnostics;
    if mode == EvaluationMode::RoleObservation {
        report.with_unverified_role_policy(work.paused.is_some());
        return Ok(report);
    }
    if work.paused.is_some() {
        report.status = crate::plan::authority::coordination::obligation::Label::Paused.as_str();
        return Ok(report);
    }
    // Keep exact ix-build evidence visible even when active native children cannot
    // be attributed to this assignment. The report remains UNKNOWN below, and
    // the worker guard still prevents a duty or wake from being authorized.
    if let Some(builds) = native
        .filter(|_| report.native_complete)
        .and_then(|n| n.builds.as_deref())
    {
        report.builds = Some(sources::scoped(builds, &report, now));
    }
    // A worker outside this assignment cannot be isolated to a known slot.
    // In-scope conflicts still allow a proven duty on a different ticket.
    if reconciled.unbound || !executing.is_subset(&ids) {
        report.status = "UNKNOWN";
        return Ok(report);
    }
    if entry.binding.is_none() && report.native_complete && report.builds.is_some() {
        sources::protect(&report, &mut executing, &mut active);
    }
    report.codex_delivery_known =
        report.native_complete && !reconciled.uncertain && report.binding.kind == "codex";
    if report.codex_delivery_known {
        report.wake_tickets = if let Some(snapshot) = tracker {
            duty::codex_wake_tickets(&report, entry, snapshot, evidence.0, now)
        } else {
            duty::build_wake_tickets(&report, entry)
        };
    }
    if matches!(mode, EvaluationMode::BuildWait | EvaluationMode::BuildWake) {
        report.executing = executing;
        report.status = if report.codex_delivery_known {
            "IN_FLIGHT"
        } else {
            "UNKNOWN"
        };
        return Ok(report);
    }
    let snapshot = tracker.ok_or("tracker evidence is unavailable for ticket duties")?;
    duty::collect(
        &mut report,
        program,
        entry,
        work,
        snapshot,
        &executing,
        evidence,
        now,
    );
    if !reconciled.uncertain && entry.binding.is_none() && report.occupied < slots as usize {
        let ready = crate::ready_queue_for(snapshot, |issue| {
            ids.contains(&issue.identifier.to_ascii_uppercase())
                && !active.contains(&issue.identifier.to_ascii_uppercase())
                && issue.state_type == WorkflowStateType::Unstarted
                && issue.attachments_complete
                && issue.pull_requests.is_empty()
                && issue.attachment_urls.is_empty()
        })
        .map_err(|_| "unavailable readiness evidence")?;
        for id in &report.assigned {
            if ready
                .iter()
                .any(|r| r.next_step == NextStep::Coding && r.identifier.eq_ignore_ascii_case(id))
            {
                if work.assignments.iter().any(|w| {
                    w.ticket.eq_ignore_ascii_case(id)
                        && w.reported_at_ms >= report.epochs.since(id, scope_set_at_ms)
                }) {
                    report
                        .gaps
                        .push(format!("{id}: unstarted ticket has worker evidence"));
                    continue;
                }
                report.pending.push_back(duty::Task {
                    ticket: id.clone(),
                    action: "START",
                    subject: String::new(),
                });
            }
        }
    }
    report.executing = executing;
    // Preserve the case owner's selection and compare only distinct cases.
    report.pending.make_contiguous().sort_by_key(|task| {
        report
            .assigned
            .iter()
            .position(|id| id.eq_ignore_ascii_case(&task.ticket))
            .unwrap_or(usize::MAX)
    });
    if !report.advance() {
        report.without_duty(entry.binding.is_some(), native.is_some(), snapshot);
    }
    Ok(report)
}

#[implements("FR-057-AC-2", "FR-057-AC-40")]
fn verified_lane_binding<'a>(
    lane: &str,
    program: &'a ProgramScope,
    work: &Snapshot,
) -> Result<&'a crate::program_review::LaneRef, &'static str> {
    let mut roster = program
        .lanes
        .iter()
        .filter(|entry| entry.address.eq_ignore_ascii_case(lane));
    let entry = roster.next().ok_or("unregistered lane")?;
    if roster.next().is_some()
        || work.version != relay_work_wire::SNAPSHOT_VERSION
        || !work.binding.address.eq_ignore_ascii_case(lane)
        || work.binding.session.trim().is_empty()
        || work.binding.process_id == 0
    {
        return Err("ambiguous or conflicting session");
    }
    Ok(entry)
}

impl Report {
    #[implements("FR-057-AC-40")]
    fn with_unverified_role_policy(&mut self, paused: bool) {
        self.native_role_policy = Some(NativeRolePolicy::Unsupported);
        self.status = if paused { "PAUSED" } else { "UNKNOWN" };
        self.gaps
            .push("native role policy cannot be verified on this host".into());
        self.gaps
            .push("tracker ticket counts were not read for this observation".into());
    }

    fn without_duty(&mut self, bound: bool, has_native: bool, snapshot: &WorkspaceSnapshot) {
        let mut verified_blocked = false;
        if has_native
            && self.executing.is_empty()
            && self.remaining > 0
            && !bound
            && let Some(blockers) = all_blocked(snapshot, &self.assigned.iter().cloned().collect())
        {
            verified_blocked = !blockers.is_empty();
            self.blockers = blockers;
        }
        let admitted = crate::plan::authority::coordination::obligation::Role {
            local_gap: !self.gaps.is_empty(),
            executing: !self.executing.is_empty() && has_native,
            all_blocked: verified_blocked,
            subscribed_capacity: bound
                && self.governed
                && self.native_complete
                && crate::plan::authority::coordination::obligation::subscribed(
                    &self.program,
                    &self.lane,
                    &self.binding.session,
                ),
            discharged: !self.assigned.is_empty()
                && self.remaining == 0
                && self.native_complete
                && self.occupied == 0
                && self.wake_tickets.is_empty()
                && self.executing.is_empty(),
            ..Default::default()
        };
        self.status = admitted.select().as_str();
    }
}

// A missing prerequisite is an evidence gap, not a confirmed external wait.
#[implements("FR-057-AC-14")]
fn all_blocked(snapshot: &WorkspaceSnapshot, ids: &BTreeSet<String>) -> Option<BTreeSet<String>> {
    let index = snapshot.issues.iter().map(|i| (&i.id, i)).collect();
    let mut blockers = BTreeSet::new();
    for issue in snapshot.issues.iter().filter(|i| {
        ids.contains(&i.identifier.to_ascii_uppercase()) && crate::model::issue_is_open(i)
    }) {
        let pending = crate::unresolved_blockers(issue, &index).ok()?;
        if pending.is_empty()
            || pending.iter().any(|ticket| {
                !crate::work_scope::is_ticket_identifier(ticket)
                    || ids.contains(&ticket.to_ascii_uppercase())
            })
        {
            return None;
        }
        blockers.extend(pending);
    }
    (!blockers.is_empty()).then_some(blockers)
}

#[implements("FR-057-AC-14")]
pub(crate) fn unavailable_status(reason: &str) -> &'static str {
    match reason {
        "lane paused" => "PAUSED",
        _ => "UNKNOWN",
    }
}

#[implements("FR-057-AC-2")]
fn read_work(target: &Target, event: Option<&Event>) -> Result<Snapshot, &'static str> {
    read_work_with_timeout(
        target,
        event,
        Duration::from_secs(if event.is_some() { 2 } else { 10 }),
    )
}

#[implements("FR-057-AC-2")]
pub(crate) fn read_work_with_timeout(
    target: &Target,
    event: Option<&Event>,
    timeout: Duration,
) -> Result<Snapshot, &'static str> {
    // A lane on another machine is read there; a hook event runs on the lane's own host.
    let ssh = if event.is_none() {
        crate::fleet::signals::lane_ssh_target(&target.lane)
    } else {
        None
    };
    read_work_on(target, event, ssh.as_deref(), timeout)
}

/// Runs `agent-msg work --lead <lane> snapshot` at the SSH target `ssh` through `reader`.
fn read_work_over(
    reader: &impl crate::fleet::activity::Reader,
    target: &Target,
    ssh: &str,
    timeout: Duration,
) -> Result<Snapshot, &'static str> {
    let output = reader
        .read(
            Some(ssh),
            &["agent-msg", "work", "--lead", &target.lane, "snapshot"],
            timeout,
        )
        .map_err(|_| "work snapshot unavailable")?;
    serde_json::from_str(&output).map_err(|_| "invalid work snapshot")
}

/// [`read_work_with_timeout`] on the machine of a lane that is not this one: with `ssh` set,
/// `agent-msg work` runs there, over the SSH target the fleet configuration names for that
/// machine, so it needs no saved Herdr machine on this host to find the lane's foreground process.
#[implements("FR-057-AC-2")]
pub(crate) fn read_work_on(
    target: &Target,
    event: Option<&Event>,
    ssh: Option<&str>,
    timeout: Duration,
) -> Result<Snapshot, &'static str> {
    if let Some(ssh) = ssh.filter(|_| event.is_none()) {
        let reader = crate::fleet::activity::SystemReader {
            command_output_limit_bytes: 1024 * 1024,
        };
        return read_work_over(&reader, target, ssh, timeout);
    }
    let mut command = std::process::Command::new("agent-msg");
    command.arg("work");
    if event.is_none() {
        command.args(["--lead", &target.lane]);
    }
    command.arg("snapshot");
    let output = crate::agents::run_with_output_limit(&mut command, None, timeout, 1024 * 1024)
        .map_err(|_| "work snapshot unavailable")?;
    let work: Snapshot = serde_json::from_str(&output).map_err(|_| "invalid work snapshot")?;
    if let Some(event) = event {
        let pane = std::env::var("HERDR_PANE_ID").map_err(|_| "missing local pane")?;
        if !event.owns(&work, &pane) {
            return Err("wrong session or pane");
        }
    }
    Ok(work)
}

/// How long a non-Stop check may spend refreshing a tracker snapshot older than the cache TTL.
const TRACKER_REFRESH: Duration = Duration::from_secs(4);
/// How long an explicit check may spend refreshing PR head records.
const PR_PREFETCH: Duration = Duration::from_secs(4);

fn tracker_is_fresh(snapshot: &WorkspaceSnapshot, now_secs: i64) -> bool {
    (0..=crate::CACHE_TTL_SECONDS).contains(&now_secs.saturating_sub(snapshot.fetched_at))
}

/// The tracker snapshot a check decides on. A non-Stop check outside fleet recovery refreshes
/// an absent snapshot or one older than the cache TTL once within [`TRACKER_REFRESH`]; Stop
/// and recovery make no tracker request. A failed refresh keeps the cached snapshot, which the
/// decision then refuses as stale.
#[implements("FR-057-AC-16")]
fn fresh_snapshot<S: crate::WorkspaceSource, C: crate::Clock>(
    service: &mut ReadService<S, C>,
    cached: Result<WorkspaceSnapshot, &'static str>,
    no_request: bool,
    now: i64,
) -> Result<WorkspaceSnapshot, &'static str> {
    let current = cached
        .as_ref()
        .is_ok_and(|snapshot| tracker_is_fresh(snapshot, now));
    if no_request || current {
        return cached;
    }
    let policy = crate::ReadPolicy {
        max_age: Duration::from_secs(u64::try_from(crate::CACHE_TTL_SECONDS).unwrap_or(300)),
        deadline: TRACKER_REFRESH,
    };
    service.workspace_snapshot_bounded(&policy).or(cached)
}

#[implements("FR-057-AC-3", "FR-057-AC-18")]
fn read_stop_event(
    reader: impl Read,
    require_halt: bool,
) -> Result<(Vec<u8>, Event), &'static str> {
    let mut raw = Vec::new();
    reader
        .take(crate::hook_input::MAX_HOOK_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|_| "stdin unavailable")?;
    if raw.len() as u64 > crate::hook_input::MAX_HOOK_BYTES {
        return Err("input too large");
    }
    let mut event: Event = serde_json::from_slice(&raw).map_err(|_| "invalid hook input")?;
    event.allow_continuation = require_halt;
    Ok((raw, event))
}

#[implements(
    "FR-057-AC-2",
    "FR-057-AC-3",
    "FR-057-AC-9",
    "FR-057-AC-12",
    "FR-057-AC-13",
    "FR-057-AC-16",
    "FR-064-AC-1",
    "FR-064-AC-3",
    "FR-062-AC-2"
)]
pub(super) fn inspect_with_native(
    target: &Target,
    stop: bool,
    row: Option<&crate::fleet::LaneRow>,
    snapshot_override: Option<&WorkspaceSnapshot>,
    snapshot_age_secs: &mut Option<i64>,
    halt_mode: Option<HaltMode<'_>>,
    event: &mut Option<Event>,
) -> Result<Report, &'static str> {
    inspect_with_native_mode(
        target,
        stop,
        row,
        snapshot_override,
        snapshot_age_secs,
        halt_mode,
        event,
        EvaluationMode::Fresh,
    )
}

/// Controls whether evaluation may consume an expired, complete cache snapshot.
/// Build-wait evaluation is restricted to identity, scope and live lease facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EvaluationMode {
    Fresh,
    /// Direct `lead check`, without an explicit build wake or another operation's authority.
    ExplicitCheck,
    /// Scheduled observer sample: cached tracker and PR/review records only.
    /// Missing or stale evidence cannot authorize a decision.
    CachedObserver,
    /// Local explicit check on a host that can observe the lane but not its role policy.
    RoleObservation,
    BuildWait,
    BuildWake,
}

impl EvaluationMode {
    fn is_fresh(self) -> bool {
        matches!(self, Self::Fresh | Self::ExplicitCheck)
    }
}

#[implements("FR-057-AC-40")]
fn can_observe_without_role_policy(
    binding: &relay_work_wire::Binding,
    explicit_check: bool,
) -> bool {
    explicit_check
        && cfg!(target_os = "macos")
        && !cfg!(feature = "declared-lead-policy")
        && binding.kind == "codex"
        && relay_core::machine_name()
            .is_ok_and(|machine| machine.as_str().eq_ignore_ascii_case(&binding.machine))
}

#[implements("FR-057-AC-40")]
fn inspect_role_observation(
    target: &Target,
    program: &crate::program_registry::ProgramDefinition,
    work: &Snapshot,
) -> Result<Report, &'static str> {
    verified_lane_binding(&target.lane, program.scope(), work)?;
    let native = if native::needs_observation(work) {
        native::observe(work, false, false, None).map(|sample| sample.with_epochs(work))
    } else {
        None
    };
    let current = read_work_with_timeout(target, None, Duration::from_secs(2))?;
    let mut report = project_role_observation(
        &target.lane,
        program.scope(),
        work,
        &current,
        native.as_ref(),
        crate::work_scope::now_ms(),
    )?;
    report.program_revision = program.revision();
    Ok(report)
}

#[implements("FR-057-AC-2", "FR-057-AC-40")]
fn project_role_observation(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    current: &Snapshot,
    native: Option<&native::Evidence>,
    now: i64,
) -> Result<Report, &'static str> {
    if current.version != work.version
        || current.observed_at_ms < work.observed_at_ms
        || current.binding != work.binding
        || current.scope != work.scope
        || current.paused != work.paused
        || current.assignments != work.assignments
    {
        return Err("assignment or native binding changed during lead observation");
    }
    decide_with_source(
        lane,
        program,
        current,
        None,
        now,
        (&evidence::Pulls::new(), &reviews::Records::default()),
        native,
        EvaluationMode::RoleObservation,
    )
}

pub(super) fn inspect_with_native_mode(
    target: &Target,
    stop: bool,
    row: Option<&crate::fleet::LaneRow>,
    snapshot_override: Option<&WorkspaceSnapshot>,
    snapshot_age_secs: &mut Option<i64>,
    halt_mode: Option<HaltMode<'_>>,
    event: &mut Option<Event>,
    evaluation_mode: EvaluationMode,
) -> Result<Report, &'static str> {
    let require_halt = halt_mode.is_some();
    if stop {
        if !require_halt {
            *event = Some(read_stop_event(std::io::stdin(), false)?.1);
        }
        let parsed = event.as_ref().ok_or("invalid hook input")?;
        if require_halt
            && (parsed.hook_event_name == "Stop" && parsed.agent_id.is_none()
                || parsed.named_child_role().is_some())
        {
            if let Err(error) = parsed.halt.observe(&crate::halt::Context {
                program: &target.program,
                lane: &target.lane,
                session: &parsed.session_id,
                child: parsed.agent_id.as_deref(),
            }) {
                *event = None;
                return Err(error);
            }
            if parsed.session_id.trim().is_empty()
                || (parsed.named_child_role().is_some() && parsed.child_role().is_none())
            {
                return Err("native Stop session unavailable");
            }
        }
        if !parsed.main_stop() && parsed.child_role().is_none() {
            return Err("ineligible event");
        }
    }
    let mut relay = connect_within(Duration::from_secs(1)).map_err(|_| "relay unavailable")?;
    let program = fetch(&mut relay, &target.program).map_err(|_| "program unavailable")?;
    let build_only = matches!(
        evaluation_mode,
        EvaluationMode::BuildWait | EvaluationMode::BuildWake
    );
    let attempt_intake = halt_mode
        .as_ref()
        .filter(|mode| {
            mode.stop_attempt.is_some()
                && event.as_ref().is_some_and(Event::main_stop)
                && program.scope().lanes.iter().any(|lane| {
                    lane.address.eq_ignore_ascii_case(&target.lane)
                        && lane.binding.as_ref().is_none_or(|binding| {
                            binding.role == crate::program_review::DutyRole::CodeLead
                        })
                })
        })
        .and_then(|mode| mode.stop_attempt);
    let check_receipt = evaluation_mode.is_fresh() && !stop && row.is_none();
    let explicit_check = check_receipt && evaluation_mode == EvaluationMode::ExplicitCheck;
    let initial_work = (build_only || check_receipt)
        .then(|| read_work(target, event.as_ref()))
        .transpose()?;
    let verify_attempt = |work: &Snapshot, event: Option<&Event>| {
        if let Some(stop) = attempt_intake
            && let Some(event) = event
            && work.binding.address.eq_ignore_ascii_case(&target.lane)
            && work.version == relay_work_wire::SNAPSHOT_VERSION
            && fresh_ms(crate::work_scope::now_ms(), work.observed_at_ms, 10_000)
        {
            stop.verify(&event.session_id);
        }
    };
    if let Some(work) = initial_work.as_ref() {
        verify_attempt(work, event.as_ref());
    }
    if let Some(work) = initial_work.as_ref()
        && can_observe_without_role_policy(&work.binding, explicit_check)
    {
        return inspect_role_observation(target, &program, work);
    }
    let declared = if let Some(work) = &initial_work {
        crate::agents::lead_eval::child_dispatch_enabled(&target.program, &work.binding)
            .map_err(|_| "verified native role configuration is unavailable or inconsistent")?
    } else {
        false
    };
    let legacy_receipt_check = check_receipt
        && !declared
        && initial_work.as_ref().is_some_and(|work| {
            work.binding.kind == "codex"
                && work.scope.as_ref().is_some_and(|scope| {
                    codex_wake::recipient_has_saved_wait(
                        target,
                        &work.binding.session,
                        scope.set_at_ms,
                    )
                })
        });
    if build_only
        && declared
        && let Some(work) = initial_work.as_ref()
    {
        let mut native = sample_native_source(
            target,
            work,
            row,
            stop,
            halt_mode.as_ref(),
            event.as_ref(),
            true,
        );
        attach_explicit_wake_source(
            evaluation_mode,
            row,
            work,
            event.as_ref(),
            native.as_mut(),
            crate::work_scope::now_ms(),
            sources::local_wake_builds,
        )?;
        return declared_build_inspection(
            target,
            &program,
            work,
            native.as_ref(),
            event,
            evaluation_mode,
        );
    }
    if evaluation_mode == EvaluationMode::BuildWake && row.is_some() && snapshot_override.is_none()
    {
        return Err("declared build authority changed before the watch evaluation");
    }
    let mut service = LinearGraphQlSource::from_env()
        .and_then(ReadService::open_default)
        .map_err(|_| "tracker cache unavailable")?;
    let clock = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        });
    let mut refreshed_before_probe = false;
    let mut snapshot = if let Some(snapshot) = snapshot_override {
        std::borrow::Cow::Borrowed(snapshot)
    } else {
        let snapshot = if row.is_some() {
            // Fleet recovery refreshes and journals its selected database separately.
            service
                .cached_workspace_snapshot()
                .map_err(|_| "tracker cache unavailable")?
        } else {
            service.cache.lead_snapshot(
                std::env::var_os("IX_BOARD_CACHE_PATH").is_some(),
                &crate::temporary_cache_path(),
            )?
        }
        .ok_or("empty tracker cache");
        let no_request =
            stop || row.is_some() || legacy_receipt_check || !evaluation_mode.is_fresh();
        refreshed_before_probe = !no_request
            && !snapshot
                .as_ref()
                .is_ok_and(|snapshot| tracker_is_fresh(snapshot, clock));
        std::borrow::Cow::Owned(fresh_snapshot(&mut service, snapshot, no_request, clock)?)
    };
    *snapshot_age_secs = Some(clock.saturating_sub(snapshot.fetched_at));
    let mut work = match initial_work {
        Some(work) if !refreshed_before_probe => work,
        _ => read_work(target, event.as_ref())?,
    };
    verify_attempt(&work, event.as_ref());
    let declared = crate::agents::lead_eval::child_dispatch_enabled(&target.program, &work.binding)
        .map_err(|_| "verified native role configuration is unavailable or inconsistent")?;
    if build_only && declared {
        return Err("declared build authority changed while selecting the evaluation path");
    }
    let local = sample_native_source(
        target,
        &work,
        row,
        stop,
        halt_mode.as_ref(),
        event.as_ref(),
        declared,
    );
    let native = local.as_ref();
    if work.paused.is_none() && work.scope.is_some() && native.is_none() {
        return Err("verified native lifecycle unavailable");
    }
    let mut now = crate::work_scope::now_ms();
    #[cfg(target_os = "linux")]
    if declared
        && check_receipt
        && let (Some(native), Ok(policy)) = (native, declared_policy::embedded())
        && let Some(closure) = merge_recovery::stale_after_verified_close(
            &program, policy, &work, native, &snapshot, now,
        )
    {
        let refreshed = service
            .force_refresh_workspace_bounded(&crate::ReadPolicy {
                max_age: Duration::from_secs(
                    u64::try_from(crate::CACHE_TTL_SECONDS).unwrap_or(300),
                ),
                deadline: TRACKER_REFRESH,
            })
            .map_err(|_| "tracker refresh could not verify the current protected case closure")?;
        if !closure.snapshot_confirms_closure(&refreshed) {
            return Err(
                "the refreshed tracker snapshot does not confirm the exact protected case closure",
            );
        }
        let current = read_work(target, event.as_ref())?;
        now = crate::work_scope::now_ms();
        if current.binding != work.binding
            || current.scope != work.scope
            || epochs::read_assignment_revision(&current).as_ref() != Some(&closure.assignment)
            || !native.matches(&current, now)
            || fetch(&mut relay, &target.program)
                .ok()
                .is_none_or(|latest| latest.revision() != program.revision())
        {
            return Err("protected case authority changed during the closure tracker refresh");
        }
        work = current;
        *snapshot_age_secs = Some((now / 1000).saturating_sub(refreshed.fetched_at));
        snapshot = std::borrow::Cow::Owned(refreshed);
    }
    if legacy_receipt_check && !declared {
        if let Ok(mut report) = decide_with_workers_mode(
            &target.lane,
            program.scope(),
            &work,
            &snapshot,
            now,
            (&evidence::Pulls::new(), &reviews::Records::default()),
            native,
            EvaluationMode::BuildWake,
        ) {
            report.program_revision = program.revision();
            if let Some(entry) = program
                .scope()
                .lanes
                .iter()
                .find(|entry| entry.address.eq_ignore_ascii_case(&report.lane))
                && let Some(task) = codex_wake::read_recipient(&report, |ticket| {
                    duty::build_wake_ticket_current(&report, entry, ticket)
                })
            {
                let mut report = with_recipient_wake(
                    report,
                    task,
                    program.scope(),
                    &work,
                    &snapshot,
                    now,
                    native,
                );
                attach_declared_evaluation(
                    &mut report,
                    &target.program,
                    &target.lane,
                    &program,
                    &work,
                    native,
                    event.as_mut(),
                    now,
                    declared,
                    false,
                );
                return Ok(report);
            }
        }
    }
    if legacy_receipt_check {
        // An ordinary ticket decision still requires fresh tracker evidence.
        if !tracker_is_fresh(&snapshot, now / 1000) {
            snapshot = std::borrow::Cow::Owned(fresh_snapshot(
                &mut service,
                Ok(snapshot.into_owned()),
                false,
                now / 1000,
            )?);
            let current = read_work(target, event.as_ref())?;
            if current.binding != work.binding || current.scope != work.scope {
                return Err("assignment changed during lead check");
            }
            work = current;
            now = crate::work_scope::now_ms();
            *snapshot_age_secs = Some((now / 1000).saturating_sub(snapshot.fetched_at));
        }
    }
    let mut report = if matches!(
        evaluation_mode,
        EvaluationMode::BuildWait | EvaluationMode::BuildWake
    ) {
        decide_with_workers_mode(
            &target.lane,
            program.scope(),
            &work,
            &snapshot,
            now,
            (&evidence::Pulls::new(), &reviews::Records::default()),
            native,
            evaluation_mode,
        )?
    } else if stop {
        evaluate_with_workers(&target.lane, program.scope(), &work, &snapshot, now, native)?
    } else if evaluation_mode == EvaluationMode::CachedObserver {
        let candidates = evidence::candidates(program.scope(), &work, &snapshot, now, native);
        let wanted = candidates.len();
        let pulls = evidence::batch(candidates, now, Freshness::Decision);
        if pulls.len() != wanted {
            return Err("cached observer PR evidence is incomplete");
        }
        let records = reviews::read(None, program.scope(), &work, &snapshot, native, &pulls, now);
        let mut report = decide_with_workers(
            &target.lane,
            program.scope(),
            &work,
            &snapshot,
            now,
            (&pulls, &records),
            native,
        )?;
        report.evidence_observed_ms = pulls.values().map(|pull| pull.at).min();
        report.program_revision = program.revision();
        report
    } else {
        // An explicit check refreshes what it decides on, then reads it under the decision rule.
        let candidates = evidence::candidates(program.scope(), &work, &snapshot, now, native);
        evidence::prefetch(
            &candidates,
            now,
            evidence::record_bound(),
            std::time::Instant::now() + PR_PREFETCH,
        );
        let pulls = evidence::batch(candidates, now, Freshness::Decision);
        let records = reviews::read(
            Some(&service.source),
            program.scope(),
            &work,
            &snapshot,
            native,
            &pulls,
            now,
        );
        let mut report = decide_with_workers(
            &target.lane,
            program.scope(),
            &work,
            &snapshot,
            now,
            (&pulls, &records),
            native,
        )?;
        report.evidence_observed_ms = pulls.values().map(|pull| pull.at).min();
        report.program_revision = program.revision();
        if !declared
            && row.is_none()
            && let Some(entry) = program
                .scope()
                .lanes
                .iter()
                .find(|entry| entry.address.eq_ignore_ascii_case(&report.lane))
        {
            report.recipient_wake = codex_wake::read_recipient(&report, |ticket| {
                duty::codex_ticket_current(&report, entry, &snapshot, &pulls, now, ticket)
            });
        }
        report
    };
    report.program_revision = program.revision();
    if evaluation_mode.is_fresh() {
        cleanup::apply(
            &mut report,
            program.scope(),
            &snapshot,
            native.is_some(),
            now,
        );
    }
    if evaluation_mode == EvaluationMode::BuildWait {
        let waiting = event
            .as_ref()
            .and_then(|event| event.halt.codex_waiting_ticket())
            .ok_or("a single Codex build wait declaration is required")?;
        if report.codex_delivery_known
            && let Some(entry) = program
                .scope()
                .lanes
                .iter()
                .find(|entry| entry.address.eq_ignore_ascii_case(&report.lane))
            && duty::build_wake_ticket_current(&report, entry, &waiting)
        {
            let mut facts = build_wait_facts(&report, program.scope(), &work, &waiting, now);
            if tracker_is_fresh(&snapshot, now / 1000)
                && let Ok(mut current) = evaluate_with_workers(
                    &target.lane,
                    program.scope(),
                    &work,
                    &snapshot,
                    now,
                    native,
                )
            {
                current.program_revision = report.program_revision;
                cleanup::apply(
                    &mut current,
                    program.scope(),
                    &snapshot,
                    native.is_some(),
                    now,
                );
                let (review, decided_at) = read_stop_reviews(
                    program.scope(),
                    &work,
                    &current,
                    (halt_mode.as_ref(), event.as_ref()),
                    declared,
                );
                let mut other = halt_facts(
                    program.scope(),
                    &work,
                    &snapshot,
                    &current,
                    &review,
                    decided_at,
                );
                other.tickets.remove(&waiting);
                facts.tickets.append(&mut other.tickets);
                facts.dependency_held_request = current.dependency_held_request;
                // Only the Stop gate sees these freshly verified obligations.
                report.next = current.next;
                report.action = current.action;
                report.pending = current.pending;
                report.cleanup_deferrals = current.cleanup_deferrals;
            }
            report.halt = Some(facts);
        }
        attach_declared_evaluation(
            &mut report,
            &target.program,
            &target.lane,
            &program,
            &work,
            native,
            event.as_mut(),
            now,
            declared,
            false,
        );
        return Ok(report);
    }
    let child = event.as_ref().filter(|event| event.child_role().is_some());
    if require_halt && (report.status != "UNKNOWN" || (declared && child.is_some())) {
        if let Some(child) = child {
            let Some(native) = native else {
                return Err("native child evidence is unavailable");
            };
            let ticket = workers::halt_ticket(
                child
                    .agent_id
                    .as_deref()
                    .ok_or("native child ID unavailable")?,
                &work,
                native,
                now,
            )?;
            report
                .assigned
                .retain(|assigned| assigned.eq_ignore_ascii_case(ticket));
            if report.assigned.len() != 1 {
                return Err("child ticket is outside the verified parent assignment");
            }
            report.role = child.child_role().ok_or("child role unavailable")?;
        }
        let (review, decided_at) = read_stop_reviews(
            program.scope(),
            &work,
            &report,
            (halt_mode.as_ref(), event.as_ref()),
            declared,
        );
        report.halt = Some(halt_facts(
            program.scope(),
            &work,
            &snapshot,
            &report,
            &review,
            decided_at,
        ));
    }
    attach_declared_evaluation(
        &mut report,
        &target.program,
        &target.lane,
        &program,
        &work,
        native,
        event.as_mut(),
        now,
        declared,
        check_receipt,
    );
    Ok(report)
}

#[implements("FR-057-AC-18")]
fn sample_native_source(
    target: &Target,
    work: &Snapshot,
    row: Option<&crate::fleet::LaneRow>,
    stop: bool,
    halt_mode: Option<&HaltMode<'_>>,
    event: Option<&Event>,
    declared: bool,
) -> Option<native::Evidence> {
    if !native::needs_observation(work) {
        return None;
    }
    let mut sample = match (declared, row) {
        (true, _) => Some(native::observe_governed(
            work,
            halt_mode.map(|mode| mode.deadline),
        )),
        (false, Some(row)) => native::from_row(row, work),
        (false, None) => native::observe(
            work,
            stop,
            halt_mode.is_some_and(|mode| stop && mode.managed_code_lead),
            halt_mode.map(|mode| mode.deadline),
        ),
    }?;
    if row.is_none()
        && let Some(ids) = sources::guarded(&target.program, work)
    {
        sample.guarded = ids;
    }
    if let Some(mode) = halt_mode
        && event.is_some_and(|event| {
            work.binding.kind == "codex" && event.halt.requests_codex_wake()
                || work.binding.kind == "claude"
                    && !declared
                    && mode.authority.is_none()
                    && event.main_stop()
                    && event.halt.requests_wait()
        })
    {
        sample.builds = sources::local_builds(&work.binding.address, mode.deadline);
    }
    let stop_child = event.and_then(|event| event.agent_id.as_deref());
    Some(sample.with_epochs(work).with_declared_children(
        &target.program,
        work,
        declared,
        stop_child,
    ))
}

#[implements("FR-058-AC-5")]
fn attach_explicit_wake_source(
    mode: EvaluationMode,
    row: Option<&crate::fleet::LaneRow>,
    work: &Snapshot,
    event: Option<&Event>,
    native: Option<&mut native::Evidence>,
    now: i64,
    read: impl FnOnce(&relay_work_wire::Binding) -> Option<Vec<sources::Build>>,
) -> Result<(), &'static str> {
    if mode == EvaluationMode::BuildWake && row.is_none() && event.is_none() {
        let native = native
            .filter(|native| native.matches(work, now) && native.unavailable().is_none())
            .ok_or("verified native lifecycle unavailable for explicit wake readback")?;
        let builds = read(&work.binding)
            .ok_or("fresh local build status unavailable for explicit wake readback")?;
        native.builds = Some(builds);
    }
    Ok(())
}

#[implements("FR-057-AC-16", "FR-058-AC-2")]
fn declared_build_inspection(
    target: &Target,
    program: &crate::program_registry::ProgramDefinition,
    work: &Snapshot,
    native: Option<&native::Evidence>,
    event: &mut Option<Event>,
    mode: EvaluationMode,
) -> Result<Report, &'static str> {
    let now = crate::work_scope::now_ms();
    let scope = program.scope();
    let mut report = decide_with_source(
        &target.lane,
        scope,
        work,
        None,
        now,
        (&evidence::Pulls::new(), &reviews::Records::default()),
        native,
        if mode == EvaluationMode::BuildWait {
            EvaluationMode::BuildWait
        } else {
            EvaluationMode::BuildWake
        },
    )?;
    report.program_revision = program.revision();
    report.declared_build_route = true;
    if mode == EvaluationMode::BuildWait {
        let waiting = event
            .as_ref()
            .and_then(|event| event.halt.codex_waiting_ticket())
            .ok_or("a single Codex build wait declaration is required")?;
        if report.codex_delivery_known && report.wake_tickets.contains(&waiting) {
            let mut facts = build_wait_facts(&report, scope, work, &waiting, now);
            for ticket in &report.assigned {
                facts.tickets.entry(ticket.clone()).or_default();
            }
            report.halt = Some(facts);
        }
    }
    attach_declared_evaluation(
        &mut report,
        &target.program,
        &target.lane,
        program,
        work,
        native,
        event.as_mut(),
        now,
        true,
        false,
    );
    Ok(report)
}

#[implements("FR-058-AC-5")]
fn inspect_build_wake(target: &Target, wake: &str) -> Result<Report, &'static str> {
    let id = codex_wake::lease_id(wake).ok_or("invalid Codex build wake receipt")?;
    let mut report = inspect_with_native_mode(
        target,
        false,
        None,
        None,
        &mut None,
        None,
        &mut None,
        EvaluationMode::BuildWake,
    )?;
    report.recipient_wake = Some(codex_wake::read_exact_recipient(&report, id)?);
    Ok(report)
}

enum StopReviews {
    Protected(Option<Box<review_authority::Projection>>),
    Ordinary(Option<reviews::Observation>),
}

#[implements("FR-057-AC-18")]
fn read_stop_reviews(
    program: &ProgramScope,
    work: &Snapshot,
    report: &Report,
    native: (Option<&HaltMode<'_>>, Option<&Event>),
    declared: bool,
) -> (StopReviews, i64) {
    read_stop_reviews_with(
        program,
        work,
        report,
        native,
        declared,
        reviews::load_cached,
        |mode, event, work| {
            review_authority::read(mode.authority?, event, work, mode.raw_event, mode.deadline)
        },
        crate::work_scope::now_ms,
    )
}

#[implements("FR-057-AC-18")]
fn read_stop_reviews_with(
    program: &ProgramScope,
    work: &Snapshot,
    report: &Report,
    (mode, event): (Option<&HaltMode<'_>>, Option<&Event>),
    declared: bool,
    load_cached: impl FnOnce(&str) -> Option<String>,
    load_protected: impl FnOnce(
        &HaltMode<'_>,
        &Event,
        &Snapshot,
    ) -> Option<review_authority::Projection>,
    clock: impl Fn() -> i64,
) -> (StopReviews, i64) {
    let review_role = matches!(report.role, "code-lead" | "reviewer");
    let review = if declared
        || mode.is_some_and(|mode| mode.authority.is_some())
        || event.is_some_and(|event| event.agent_id.is_some())
    {
        let projection = mode
            .filter(|mode| review_role && mode.authority.is_some())
            .and_then(|mode| load_protected(mode, event?, work));
        StopReviews::Protected(projection.map(Box::new))
    } else {
        StopReviews::Ordinary(
            review_role
                .then(|| reviews::cached_for_stop(program, work, clock(), load_cached))
                .flatten(),
        )
    };
    // A protected read produces its placement observation during the read.
    (review, clock())
}

#[implements("FR-057-AC-18", "FR-057-AC-22")]
fn attach_declared_evaluation(
    report: &mut Report,
    program_name: &str,
    lane: &str,
    definition: &crate::program_registry::ProgramDefinition,
    work: &Snapshot,
    native: Option<&native::Evidence>,
    mut event: Option<&mut Event>,
    now_ms: i64,
    declared: bool,
    #[cfg_attr(not(target_os = "linux"), allow(unused_variables))] recover_merge: bool,
) {
    if !declared || event.as_ref().is_some_and(|event| !event.main_stop()) {
        return;
    }
    let policy = match declared_policy::embedded() {
        Ok(policy) => policy,
        Err(_) => {
            report.declared_evaluation = Some(
                json!({"unavailable":true,"instruction":"The pinned declared lead policy is unavailable; do not stop."}),
            );
            return;
        }
    };
    let mut authority_gap = None;
    let assignment = epochs::read_assignment_revision(work);
    if assignment.is_none() {
        authority_gap = Some("assignment_epoch");
    }
    let scope = work
        .scope
        .as_ref()
        .map(|scope| {
            scope
                .refs
                .iter()
                .filter(|reference| reference.kind == ScopeRefKind::Ticket)
                .map(|reference| reference.id.to_ascii_uppercase())
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|| {
            authority_gap = Some("current_assignment");
            Vec::new()
        });
    let fleet_result = crate::settings_value()
        .map_err(|_| ())
        .and_then(|settings| {
            crate::fleet::FleetConfig::for_program(
                settings.as_ref(),
                std::env::var("IX_PROMETHEUS_URL").ok(),
                Some(program_name),
                crate::fleet::WhenRelayUnreachable::Refuse,
            )
            .map_err(|_| ())
        });
    let mut projection = None;
    let mut resumed_projection = None;
    match fleet_result {
        Ok((fleet, selected))
            if selected
                .as_ref()
                .is_some_and(|selected| selected.name() == definition.name()) =>
        {
            use crate::fleet::ledger::declared_cases::CaseStore;
            let store = match assignment.as_ref() {
                Some(assignment)
                    if native.is_some_and(|sample| {
                        sample.case_journal_fence().ok().flatten().is_some()
                    }) =>
                {
                    CaseStore::recovering_reader_for_fleet(&fleet, program_name, assignment)
                }
                _ => CaseStore::reader_for_fleet(&fleet),
            };
            match store {
                Ok(Some(store)) => match (native, assignment.as_ref()) {
                    (Some(sample), Some(assignment)) => {
                        match store.project(
                            policy,
                            program_name,
                            lane,
                            work,
                            sample,
                            assignment,
                            now_ms,
                        ) {
                            Ok(projected) => {
                                #[cfg(target_os = "linux")]
                                let mut projected = projected;
                                #[cfg(target_os = "linux")]
                                if recover_merge && policy.verified_merge_trigger_facts().is_some()
                                {
                                    match merge_recovery::recover(
                                        &fleet,
                                        definition,
                                        policy,
                                        &crate::fleet::ledger::declared_cases::adopt::VerifiedTarget {
                                            work, native: sample, assignment, now_ms,
                                        },
                                        &projected,
                                    ) {
                                        Ok(Some(recovered)) => projected = recovered,
                                        Ok(None) => {}
                                        Err(source) => authority_gap = Some(source),
                                    }
                                }
                                projection = Some(projected);
                            }
                            Err(_) => {
                                authority_gap = Some("declared_case_projection");
                                if report.declared_build_route
                                    && event.is_none()
                                    && let Ok(former) =
                                        codex_wake::resume_projection_binding(report)
                                    && let Ok(cases) = store.project_accepted_build(
                                        policy,
                                        program_name,
                                        work,
                                        assignment,
                                        &former,
                                    )
                                {
                                    resumed_projection = Some((former, cases));
                                }
                            }
                        }
                    }
                    _ => authority_gap = Some("native_assignment_binding"),
                },
                Ok(None) if scope.is_empty() => {
                    projection = Some(crate::fleet::ledger::declared_cases::Projection::default())
                }
                Ok(None) => {}
                Err(_) => authority_gap = Some("declared_case_ledger"),
            }
        }
        Ok(_) => authority_gap = Some("program_authority"),
        Err(_) => authority_gap = Some("declared_case_storage_config"),
    }
    let children = native
        .and_then(|sample| sample.declared_children.as_ref())
        .and_then(|view| view.as_ref().ok())
        .filter(|view| !view.provisional);
    if let Some((former, cases)) = resumed_projection
        && let Some(children) = children
        && let Ok(pending_move) =
            declared_lane::resumed_build_pending_move(policy, &scope, &cases, children)
    {
        report.resumed_build = Some(codex_wake::ResumedBuild {
            former,
            cases,
            pending_move,
        });
    }
    if children.is_none() && authority_gap.is_none() {
        authority_gap = Some("live_child_inventory");
    }
    let halt_context = crate::halt::Context {
        program: program_name,
        lane,
        session: &work.binding.session,
        child: None,
    };
    let halt_facts = report.halt.as_ref();
    let request_wait = (|| {
        if policy.format() != declared_policy::PolicyFormat::V2 {
            return None;
        }
        let (ticket, job, wake) = event.as_deref()?.halt.codex_wait_credentials()?;
        let case = projection
            .as_ref()?
            .cases
            .iter()
            .find(|case| case.ticket == ticket)?;
        let source = codex_wake::request::exact_request(report.builds.as_deref()?, &ticket, &job)?;
        let expected = codex_wake::request::StopRequest {
            program_revision: report.program_revision,
            watcher: definition.scope().coordinator.as_deref()?,
            recipient: &work.binding,
            case,
            source,
            assignment: assignment.as_ref()?,
            now: now_ms,
        };
        codex_wake::request::read_stop(&wake, expected).ok()?
    })();
    let declared_wait = (|| {
        if request_wait.is_some() {
            return None;
        }
        let event = event.as_deref()?;
        let (ticket, job, wake) = event.halt.codex_wait_credentials()?;
        let record = projection
            .as_ref()?
            .cases
            .iter()
            .find(|case| case.ticket == ticket)?;
        let assignment = assignment.as_ref()?;
        let ticket_epoch_ms = *assignment.tickets.get(&ticket)?;
        let attempt = halt_facts?.tickets.get(&ticket)?.running_attempts.first()?;
        if halt_facts?.tickets.get(&ticket)?.running_attempts.len() != 1 {
            return None;
        }
        let watcher = definition.scope().coordinator.as_deref()?;
        let scope_set_at_ms = work.scope.as_ref()?.set_at_ms;
        let expected = codex_wake::StopExpected {
            program: program_name,
            program_revision: report.program_revision,
            watcher,
            recipient: &work.binding,
            scope_set_at_ms,
            ticket: &ticket,
            ticket_epoch_ms,
            attempt,
        };
        let (lease, wait) =
            codex_wake::read_declared_stop_lease(&wake, &job, &expected, record).ok()??;
        Some((wake, lease, wait))
    })();
    if let Some((wake, lease, _)) = &declared_wait
        && let Some(event) = event.as_deref_mut()
        && !event.halt.install_declared_wait_lease(wake, lease.clone())
    {
        authority_gap = Some("declared_wait_lease");
    }
    if let Some((proof, _)) = &request_wait
        && let Some(event) = event.as_deref_mut()
    {
        event.halt.install_declared_request_wait(proof.clone());
    }
    let wait = request_wait
        .as_ref()
        .map(|(_, wait)| wait)
        .or_else(|| declared_wait.as_ref().map(|(_, _, wait)| wait));
    let halt_input = event.as_deref().map(|event| &event.halt);
    let evaluation = declared_lane::evaluate(
        policy,
        declared_lane::LaneEvidence {
            scope: &scope,
            projection: projection.as_ref(),
            children,
            authority_gap,
            halt_source_verified: scope.is_empty()
                || (halt_facts.is_some() && halt_input.is_some()),
            wait,
        },
        |record, decision| match (halt_input, halt_facts) {
            (Some(input), Some(facts)) => match input.verify_ticket_without_journal(
                &halt_context,
                &record.ticket,
                facts,
                &decision.effect,
                &record.transition.evidence,
            ) {
                Ok(()) => declared_lane::HaltEvidence::Verified,
                Err(reason)
                    if reason == "exactly one HALT declaration for the case is required" =>
                {
                    declared_lane::HaltEvidence::Missing
                }
                Err(_) => declared_lane::HaltEvidence::Unavailable,
            },
            _ => declared_lane::HaltEvidence::Missing,
        },
    );
    let Ok(evaluation) = evaluation else {
        report.declared_evaluation = Some(
            json!({"unavailable":true,"instruction":"The declared lane evaluator is unavailable; do not stop."}),
        );
        return;
    };
    let telemetry_error =
        declared_execution::record_resolution_counts(program_name, lane, &evaluation.counts).err();
    let mut metrics = declared_execution::read_fallback_metrics(program_name, lane);
    if telemetry_error.is_some() {
        metrics.telemetry_error = telemetry_error;
    }
    report.declared_fallback_metrics = Some(metrics);
    report.declared_role_result = evaluation.stop_result();
    #[cfg(target_os = "linux")]
    let close = recover_merge
        .then(|| {
            declared_close_command(
                policy,
                program_name,
                lane,
                &evaluation,
                projection.as_ref()?,
            )
        })
        .flatten();
    #[cfg(target_os = "linux")]
    let build_start = (recover_merge && authority_gap.is_none() && policy.has_managed_build_start())
        .then(|| {
            let ticket = report.next.as_deref()?;
            let case = projection.as_ref()?.cases.iter().find(|case| {
                case.ticket == ticket && case.state == "Assigned" && case.build_start.is_none()
            })?;
            Some(json!({"ticket":case.ticket,"case_id":case.case_id,"case_revision":case.revision,
                "owner":"coder", "argv":["ix-board","lead","case-start-build","--program",program_name,
                    "--lane",lane,"--ticket",case.ticket,"--case-id",case.case_id]}))
        }).flatten();
    if report.declared_build_route
        && authority_gap.is_none()
        && children.is_some_and(|children| children.unbound_child_ids.is_empty())
    {
        report.declared_build_pending_move = evaluation.independent_case_move;
        report.declared_build_cases = projection;
    }
    let readback = json!({
        "cases": evaluation.cases,
        "lane": evaluation.lane,
        "build_wait": evaluation.build_wait,
        "counts": evaluation.counts,
    });
    #[cfg(target_os = "linux")]
    let readback = if let Some(close) = close {
        let mut readback = readback;
        readback["close"] = close;
        readback
    } else {
        readback
    };
    #[cfg(target_os = "linux")]
    let readback = if let Some(build_start) = build_start {
        let mut readback = readback;
        readback["build_start"] = build_start;
        readback
    } else {
        readback
    };
    report.declared_evaluation = Some(readback);
}

#[implements("FR-057-AC-27")]
#[cfg(target_os = "linux")]
pub(crate) fn declared_close_command(
    policy: &declared_policy::Policy,
    program: &str,
    lane: &str,
    evaluation: &declared_lane::Evaluation,
    cases: &crate::fleet::ledger::declared_cases::Projection,
) -> Option<Value> {
    policy.verified_merge_trigger_facts()?;
    let decision = &evaluation.lane;
    if decision.effect.result != declared_policy::EffectResult::Move
        || decision.effect.operation.as_deref() != Some("close")
    {
        return None;
    }
    let ticket = decision.ticket.as_deref()?;
    if !evaluation.cases.iter().any(|case| {
        case.ticket.as_deref() == Some(ticket)
            && case.rule_id.as_deref() == Some("CL-STOP-07")
            && case.resolution == declared_policy::Resolution::Matched
            && case.effect.result == declared_policy::EffectResult::Move
            && case.effect.operation.as_deref() == Some("close")
            && case.effect.owner == Some(declared_policy::Owner::CodeLead)
    }) {
        return None;
    }
    let case = cases.cases.iter().find(|case| case.ticket == ticket)?;
    Some(json!({
        "ticket":ticket, "case_id":case.case_id, "case_revision":case.revision,
        "argv":["ix-board","lead","case-close","--program",program,"--lane",lane,
            "--ticket",ticket,"--case-id",case.case_id],
    }))
}

#[implements("FR-057-AC-8", "FR-058-AC-2")]
fn with_recipient_wake(
    mut report: Report,
    task: duty::Task,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
    native: Option<&native::Evidence>,
) -> Report {
    // The receipt is already authenticated. A fresh local snapshot may also
    // establish independent duties, without refreshing tracker or PR data.
    if tracker_is_fresh(snapshot, now / 1000)
        && let Ok(mut current) =
            evaluate_with_workers(&report.lane, program, work, snapshot, now, native)
    {
        current.program_revision = report.program_revision;
        cleanup::apply(&mut current, program, snapshot, native.is_some(), now);
        report = current;
    }
    report.recipient_wake = Some(task);
    report
}

#[implements("FR-057-AC-18", "FR-058-AC-2")]
fn build_wait_facts(
    report: &Report,
    program: &ProgramScope,
    work: &Snapshot,
    ticket: &str,
    now: i64,
) -> crate::halt::Facts {
    let mut item = crate::halt::TicketFacts::default();
    record_build_facts(&mut item, report, ticket, true, false, now);
    crate::halt::Facts {
        since_ms: report.scope_set_at_ms,
        tickets: [(ticket.to_owned(), item)].into(),
        codex: Some(crate::halt::CodexStop {
            recipient: work.binding.clone(),
            program_revision: report.program_revision,
            coordinator: program.coordinator.clone(),
        }),
        ..Default::default()
    }
}

#[implements("FR-057-AC-18")]
fn record_build_facts(
    facts: &mut crate::halt::TicketFacts,
    report: &Report,
    ticket: &str,
    codex: bool,
    ordinary_wait: bool,
    now: i64,
) {
    let builds = report
        .builds
        .iter()
        .flatten()
        .filter(|build| build.ticket == ticket);
    let epoch = report.epochs.since(ticket, report.scope_set_at_ms);
    for build in builds.clone() {
        if ordinary_wait {
            if build.request_evidence.as_ref().is_none_or(|observation| {
                observation.observed_at_ms < epoch
                    || !fresh_ms(now, observation.observed_at_ms, 10_000)
            }) || !(epoch..=now).contains(&build.queued)
            {
                continue;
            }
            if build.finished.is_some() {
                facts.finished_builds.insert(build.attempt().to_owned());
            } else if build.running_attempt(epoch, now).is_some() {
                facts.builds.insert(build.attempt().to_owned());
            }
        } else if build.finished.is_none() {
            facts.builds.insert(build.attempt().to_owned());
        }
    }
    facts.builds_available = report.builds.is_some();
    if codex {
        facts.codex_epoch_ms = Some(epoch);
        facts.running_attempts = builds
            .filter_map(|build| build.running_attempt(epoch, now))
            .collect();
    }
}

#[implements("FR-057-AC-18", "FR-057-AC-34", "FR-057-AC-35")]
fn halt_facts(
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    report: &Report,
    review: &StopReviews,
    now: i64,
) -> crate::halt::Facts {
    let candidates = evidence::candidates(program, work, snapshot, now, None);
    let pulls = evidence::batch(candidates, now, Freshness::Decision);
    project_halt_facts(program, work, snapshot, report, review, &pulls, now)
}

#[implements("FR-057-AC-18")]
fn project_halt_facts(
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    report: &Report,
    review: &StopReviews,
    pulls: &evidence::Pulls,
    now: i64,
) -> crate::halt::Facts {
    let issues = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    let mut facts = crate::halt::Facts {
        since_ms: report.scope_set_at_ms,
        ordinary_wait: matches!(review, StopReviews::Ordinary(_)) && work.binding.kind == "claude",
        dependency_held_request: report.dependency_held_request.clone(),
        codex: (work.binding.kind == "codex").then(|| crate::halt::CodexStop {
            recipient: work.binding.clone(),
            program_revision: report.program_revision,
            coordinator: program.coordinator.clone(),
        }),
        ..Default::default()
    };
    for ticket in &report.assigned {
        let item = facts.tickets.entry(ticket.clone()).or_default();
        item.tracker_requires_creator = report.role == "code-lead";
        let Some(issue) = snapshot
            .issues
            .iter()
            .find(|issue| issue.identifier.eq_ignore_ascii_case(ticket))
        else {
            item.completion_unavailable = matches!(report.role, "code-lead" | "reviewer");
            continue;
        };
        if !item.tracker_requires_creator {
            item.record_dependencies(issue, &issues);
        }
        if let Some(pause) = &work.paused
            && pause.at_ms <= now
            && pause.until_ms.is_none_or(|end| end > now)
            && !pause.by.eq_ignore_ascii_case(&report.lane)
            && pause
                .reason
                .as_deref()
                .is_some_and(|reason| !reason.trim().is_empty())
        {
            item.blockers
                .insert("OPERATOR-PAUSE".into(), format!("pause:{}", pause.at_ms));
        }
        record_build_facts(
            item,
            report,
            ticket,
            facts.codex.is_some(),
            facts.ordinary_wait,
            now,
        );
        if !issue.attachments_complete {
            item.completion_unavailable = matches!(report.role, "code-lead" | "reviewer");
            continue;
        }
        let terminal = issue.state_type == WorkflowStateType::Completed;
        match (report.role, issue.pull_requests.as_slice()) {
            ("code-lead", []) if terminal && issue.attachment_urls.is_empty() => {
                item.done.insert(format!("linear:{ticket}"));
            }
            (role @ ("code-lead" | "coder" | "reviewer"), [pr]) => {
                let valid = pulls
                    .get(&pr.url)
                    .filter(|pull| pull.fresh(now) && pull.draft == pr.draft);
                let epoch = report.epochs.since(ticket, report.scope_set_at_ms);
                let ordinary_review = |pull: &evidence::Pull, require_clean| {
                    matches!(review, StopReviews::Ordinary(Some(records))
                        if records.verifies_stop(ticket, pr, pull, epoch, now, require_clean))
                };
                let completed = match (role, valid) {
                    ("coder", Some(pull)) => {
                        pull.state == "OPEN"
                            && pull.checks.as_deref() == Some("SUCCESS")
                            && matches!(
                                pr.status,
                                crate::PullRequestStatus::Open | crate::PullRequestStatus::Draft
                            )
                    }
                    ("reviewer", Some(pull)) => {
                        let reviewed = match review {
                            StopReviews::Protected(authority) => {
                                item.reviewer_turns = authority.as_ref().and_then(|authority| {
                                    authority.reviewer_turns(
                                        ticket,
                                        pr,
                                        pull,
                                        report.scope_set_at_ms,
                                        now,
                                    )
                                });
                                item.completion_unavailable = item.reviewer_turns.is_none();
                                item.reviewer_turns.is_some()
                            }
                            StopReviews::Ordinary(_) => ordinary_review(pull, false),
                        };
                        reviewed
                            && pull.state == "OPEN"
                            && matches!(
                                pr.status,
                                crate::PullRequestStatus::Open | crate::PullRequestStatus::Draft
                            )
                    }
                    ("code-lead", Some(pull)) => {
                        let reviewed = match review {
                            StopReviews::Protected(authority) => {
                                item.review = authority.as_ref().and_then(|authority| {
                                    authority.completion(
                                        role,
                                        ticket,
                                        pr,
                                        pull,
                                        report.scope_set_at_ms,
                                        now,
                                    )
                                });
                                item.completion_unavailable = item.review.is_none();
                                item.review.is_some()
                            }
                            StopReviews::Ordinary(_) => ordinary_review(pull, true),
                        };
                        reviewed
                            && terminal
                            && pull.state == "MERGED"
                            && pr.status == crate::PullRequestStatus::Merged
                    }
                    ("reviewer" | "code-lead", None) => {
                        item.completion_unavailable = true;
                        false
                    }
                    _ => false,
                };
                if completed && let Some(pull) = valid {
                    item.done.insert(format!("{}@{}", pr.url, pull.head));
                }
            }
            ("code-lead" | "reviewer", [_, _, ..]) => item.completion_unavailable = true,
            _ => {}
        }
    }
    facts
}

#[implements("FR-057-AC-3", "FR-057-AC-4")]
fn response(report: &mut Report, enforce: bool) -> Value {
    if enforce && report.next.is_some() && recovery::claim(report) {
        return json!({"decision":"block","reason":report.reason()});
    }
    json!({})
}

#[implements("FR-057-AC-18")]
fn halt_assignment<'a>(
    result: &'a Result<Report, &'static str>,
) -> Result<&'a crate::halt::Facts, String> {
    let report = result.as_ref().map_err(|reason| (*reason).to_owned())?;
    report.halt.as_ref().ok_or_else(|| {
        report
            .gaps
            .first()
            .map_or("assignment evidence is unavailable", String::as_str)
            .chars()
            .take(256)
            .collect()
    })
}

#[implements("FR-057-AC-18")]
fn independent_wait_obligation(report: &Report, input: &crate::halt::Input) -> Option<String> {
    let waiting: BTreeSet<_> = input
        .waiting_tickets()
        .filter(|ticket| report.assigned.contains(ticket))
        .collect();
    if waiting.is_empty() {
        return None;
    }
    report
        .next
        .as_deref()
        .zip(report.action)
        .into_iter()
        .chain(
            report
                .pending
                .iter()
                .map(|task| (task.ticket.as_str(), task.action)),
        )
        .find(|(ticket, _)| {
            report
                .assigned
                .iter()
                .any(|assigned| assigned.as_str() == *ticket)
                && waiting.iter().any(|wait| wait.as_str() != *ticket)
        })
        .map(|(ticket, action)| {
            format!("Waiting is refused while {ticket} has a pending {action} move.")
        })
}

#[implements("FR-057-AC-20", "FR-057-AC-22")]
fn declared_stop_refusal(
    report: &Report,
    declared: bool,
    role_result: Option<crate::role_state::TurnResult>,
) -> Option<String> {
    if declared != report.declared_evaluation.is_some() {
        return Some(
            "The declared role configuration changed or was unavailable during Stop.".into(),
        );
    }
    let evaluation = report.declared_evaluation.as_ref()?;
    if evaluation["unavailable"].as_bool() == Some(true) {
        return Some(
            evaluation["instruction"]
                .as_str()
                .unwrap_or("Declared lead evidence is unavailable; do not stop.")
                .to_owned(),
        );
    }
    if let Some(expected) = report.declared_role_result {
        return (role_result != Some(expected)).then(|| {
            let result = serde_json::to_value(expected).unwrap_or(Value::Null);
            let result = result.as_str().unwrap_or("unavailable");
            format!("ROLE_STATE does not match the verified lane result {result}.")
        });
    }
    let lane = &evaluation["lane"];
    let instruction = lane["effect"]["instruction"]
        .as_str()
        .unwrap_or("Read the declared case authority and its missing evidence.");
    let rule = lane["rule_id"].as_str().unwrap_or("declared_lane");
    Some(format!("Declared lead policy {rule}: {instruction}"))
}

struct ScopedStop<'a> {
    target: &'a Target,
    authority: Option<&'a std::path::Path>,
    assignment_file: Option<&'a std::path::Path>,
    hosted_openshell_authority: Option<&'a std::path::Path>,
    assignment_harness: Option<AssignmentHarness>,
    role: Option<crate::role_state::Role>,
}

impl ScopedStop<'_> {
    fn halt_context<'a>(&'a self, event: Option<&'a Event>) -> crate::halt::Context<'a> {
        crate::halt::Context {
            program: &self.target.program,
            lane: &self.target.lane,
            session: event.map_or("", |event| &event.session_id),
            child: event.and_then(|event| event.agent_id.as_deref()),
        }
    }

    #[implements(
        "FR-057-AC-18",
        "FR-057-AC-20",
        "FR-057-AC-21",
        "FR-057-AC-32",
        "FR-057-AC-33"
    )]
    fn worker(&self, deadline: std::time::Instant, stop: Option<&attempt::Stop>) -> Value {
        let (raw_event, mut event) = read_stop_event(std::io::stdin(), true)
            .map_or_else(|_| (Vec::new(), None), |(raw, event)| (raw, Some(event)));
        #[cfg(target_os = "linux")]
        if self.managed_code_lead()
            && let Some(event) = event.as_ref().filter(|event| event.main_stop())
            && let Some(answer) = awaiting_assignment::response(self.target, event, deadline, stop)
        {
            return answer;
        }
        let (declared_code_lead, role_work) = self.declared_role_mode(event.as_ref());
        let check = self.role.and_then(|role| match declared_code_lead {
            Ok(true) => role_stop::Check::read_declared(
                role,
                event.as_ref(),
                self.assignment_file.is_some(),
            ),
            Ok(false) => {
                role_stop::Check::read(role, event.as_ref(), self.assignment_file.is_some())
            }
            Err(reason) => Some(role_stop::Check::unavailable(role, reason)),
        });
        if self.role.is_some() && check.is_none() {
            return json!({});
        }
        #[cfg(target_os = "linux")]
        if self.managed_code_lead()
            && let Some(event) = event.as_ref().filter(|event| event.main_stop())
            && let Some(check) = &check
            && let Some(answer) = due_stop::response(
                self.target,
                event,
                &self.halt_context(Some(event)),
                check.scoped_refusal().as_deref(),
                declared_code_lead.ok().zip(role_work.as_ref()),
                deadline,
                stop,
            )
        {
            return check.with_status(answer);
        }
        if let Some(check) = check.as_ref()
            && let Some(refusal) = check.refusal()
        {
            if let Some(event) = &event {
                let context = self.halt_context(Some(event));
                let _ = event.halt.observe(&context);
                let _ = event.halt.check(&context, None, Some(refusal));
                if let Some(stop) = stop
                    && (stop.id_for(&context).is_some()
                        || self.verify_role_refusal(event, role_work.as_ref(), deadline))
                {
                    stop.verify(&event.session_id);
                    let answer = if declared_code_lead.is_err() {
                        "cannot_decide"
                    } else {
                        "refuse"
                    };
                    stop.candidate(&context, json!({"answer":answer,"reason":refusal}));
                }
            }
            return check.apply(json!({}));
        }

        let answer = if let Some(path) = self.assignment_file {
            assignment::response(
                self.target,
                path,
                event.as_ref(),
                self.assignment_harness.unwrap_or_default(),
                check.as_ref().and_then(|check| check.result),
                stop,
                self.hosted_openshell_authority
                    .map(|config| hosted_stop::Stop {
                        config,
                        raw_event: &raw_event,
                        deadline,
                    }),
            )
        } else {
            self.registered_worker(
                deadline,
                &raw_event,
                &mut event,
                declared_code_lead == Ok(true),
                check.as_ref().and_then(|check| check.result),
                stop,
            )
        };
        match check {
            Some(check) => check.apply(answer),
            None => answer,
        }
    }

    fn declared_role_mode(
        &self,
        event: Option<&Event>,
    ) -> (Result<bool, &'static str>, Option<Snapshot>) {
        if self.assignment_file.is_some() || self.role != Some(crate::role_state::Role::CodeLead) {
            return (Ok(false), None);
        }
        let Some(event) = event.filter(|event| event.main_stop()) else {
            return (Ok(false), None);
        };
        let work = match read_work(self.target, Some(event)) {
            Ok(work) => work,
            Err(reason) => return (Err(reason), None),
        };
        let enabled =
            crate::agents::lead_eval::child_dispatch_enabled(&self.target.program, &work.binding)
                .map_err(|_| "verified native role configuration is unavailable or inconsistent");
        (enabled, Some(work))
    }

    #[implements("FR-057-AC-37", "FR-057-AC-33")]
    fn verify_role_refusal(
        &self,
        event: &Event,
        work: Option<&Snapshot>,
        deadline: std::time::Instant,
    ) -> bool {
        if self.role != Some(crate::role_state::Role::CodeLead) || !event.main_stop() {
            return false;
        }
        if let Some(path) = self.assignment_file {
            return self.hosted_openshell_authority.is_none()
                && deadline > std::time::Instant::now()
                && assignment::verified_stop(
                    self.target,
                    path,
                    event,
                    self.assignment_harness.unwrap_or_default(),
                );
        }
        let Some(work) = work else {
            return false;
        };
        if work.version != relay_work_wire::SNAPSHOT_VERSION
            || !work.binding.address.eq_ignore_ascii_case(&self.target.lane)
            || !fresh_ms(crate::work_scope::now_ms(), work.observed_at_ms, 10_000)
        {
            return false;
        }
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining < Duration::from_millis(10) {
            return false;
        }
        connect_within((remaining / 4).min(Duration::from_millis(100)))
            .ok()
            .and_then(|mut relay| fetch(&mut relay, &self.target.program).ok())
            .is_some_and(|program| {
                program.scope().lanes.iter().any(|lane| {
                    lane.address.eq_ignore_ascii_case(&self.target.lane)
                        && lane.binding.as_ref().is_none_or(|binding| {
                            binding.role == crate::program_review::DutyRole::CodeLead
                        })
                })
            })
    }

    #[implements("FR-057-AC-18", "FR-057-AC-20")]
    fn registered_worker(
        &self,
        deadline: std::time::Instant,
        raw_event: &[u8],
        event: &mut Option<Event>,
        declared: bool,
        role_result: Option<crate::role_state::TurnResult>,
        stop: Option<&attempt::Stop>,
    ) -> Value {
        let mode = HaltMode {
            authority: self.authority,
            deadline,
            raw_event,
            managed_code_lead: self.managed_code_lead(),
            stop_attempt: stop,
        };
        let evaluation_mode = if event
            .as_ref()
            .is_some_and(|event| event.main_stop() && event.halt.codex_waiting_ticket().is_some())
        {
            EvaluationMode::BuildWait
        } else {
            EvaluationMode::Fresh
        };
        let result = inspect_with_native_mode(
            self.target,
            true,
            None,
            None,
            &mut None,
            Some(mode),
            event,
            evaluation_mode,
        );
        if matches!(result, Err("ineligible event")) {
            return json!({});
        }
        let fallback = crate::halt::Input::default();
        let input = event.as_ref().map_or(&fallback, |event| &event.halt);
        let context = self.halt_context(event.as_ref());
        let report = result.as_ref().ok();
        let role_mismatch = self.role.zip(report).is_some_and(|(configured, report)| {
            let actual = match report.role {
                "code-lead" => "code_lead",
                role => role,
            };
            configured.as_str() != actual
        });
        let declared_refusal =
            report.and_then(|report| declared_stop_refusal(report, declared, role_result));
        let refusal = if role_mismatch {
            Some("The configured role does not match the verified native assignment.")
        } else {
            declared_refusal.as_deref()
        };
        let assignment = halt_assignment(&result);
        let assignment = match refusal {
            Some(reason) => Err(reason),
            None => assignment.as_deref().map_err(String::as_str),
        };
        let pending = report
            .filter(|_| assignment.is_ok())
            .and_then(|report| independent_wait_obligation(report, input));
        input
            .check_protected_journal(
                &context,
                assignment,
                refusal.or(pending.as_deref()),
                report.map(|report| report.program_revision),
                |events, membership| {
                    let candidate = stop
                        .and_then(|stop| stop.id_for(&context))
                        .and_then(|_| events.last().cloned());
                    let fence = report.and_then(|report| {
                        report
                            .child_journal_fence
                            .as_ref()
                            .map(|fence| (fence, report.program_revision))
                    });
                    let original = crate::halt::append_declared_stop(
                        &context, events, declared, fence, membership,
                    );
                    if let (Some(stop), Some(candidate)) = (stop, candidate) {
                        let policy = report
                            .and_then(|report| report.declared_evaluation.as_ref())
                            .and_then(|evaluation| evaluation.get("lane"));
                        return stop.after_halt(&context, original, candidate, policy);
                    }
                    original
                },
            )
            .map_or_else(
                || json!({}),
                |reason| json!({"decision":"block","reason":reason}),
            )
    }

    #[implements(
        "FR-057-AC-18",
        "FR-057-AC-20",
        "FR-057-AC-21",
        "FR-057-AC-37",
        "FR-057-AC-33"
    )]
    fn run(&self, worker: bool) -> ExitCode {
        if worker {
            let Some(deadline) = review_authority::worker_deadline() else {
                return ExitCode::FAILURE;
            };
            let stop = attempt::Stop::from_supervisor(deadline);
            let response = self.worker(deadline, stop.as_ref());
            println!("{response}");
            return ExitCode::SUCCESS;
        }
        let id = attempt::Id::stop();
        let deadline = std::time::Instant::now() + self.timeout();
        let result = self.supervise(id.as_ref(), deadline);
        let (answer, failure) = match result {
            Ok(answer) => (answer, None),
            Err(failure) => {
                use review_authority::WorkerFailure;
                let (reason, audit_reason) = match failure {
                    WorkerFailure::Deadline => ("guard deadline", "verification_deadline"),
                    WorkerFailure::Unavailable => {
                        ("guard worker unavailable", "worker_unavailable")
                    }
                };
                eprintln!("{}", json!({"status":"UNKNOWN","reason":reason}));
                let refusal = "Halt verification did not finish. Retry the scoped declaration.";
                let response = self.role.map_or_else(
                    || json!({"decision":"block","reason":refusal}),
                    |role| role_stop::Check::unavailable(role, refusal).apply(json!({})),
                );
                (response, Some(audit_reason))
            }
        };
        {
            let mut output = std::io::stdout().lock();
            if writeln!(output, "{answer}").is_err() || output.flush().is_err() {
                return ExitCode::FAILURE;
            }
        }
        if let Some(id) = id
            && let Err(reason) = attempt::delivered(
                &self.target.program,
                &self.target.lane,
                &id,
                &answer,
                failure,
                deadline,
            )
        {
            eprintln!("{}", json!({"status":"UNKNOWN","reason":reason}));
        }
        if let Some(reason) = failure {
            crate::halt::supervisor_refusal(&self.halt_context(None), reason, deadline);
        }
        ExitCode::SUCCESS
    }

    fn supervise(
        &self,
        id: Option<&attempt::Id>,
        deadline: std::time::Instant,
    ) -> Result<Value, review_authority::WorkerFailure> {
        use review_authority::WorkerFailure;
        let binary = std::env::current_exe().map_err(|_| WorkerFailure::Unavailable)?;
        let mut command = std::process::Command::new(binary);
        if let Some(id) = id {
            command.env(attempt::STOP_ID_ENV, id.as_str());
        } else {
            command.env_remove(attempt::STOP_ID_ENV);
        }
        command.args([
            "lead",
            "stop",
            "--program",
            &self.target.program,
            "--lane",
            &self.target.lane,
            "--enforce",
            "--require-halt",
            "--halt-worker",
        ]);
        if let Some(path) = self.authority {
            command.arg("--halt-authority").arg(path);
        }
        if let Some(path) = self.assignment_file {
            command.arg("--assignment-file").arg(path);
        }
        if let Some(path) = self.hosted_openshell_authority {
            command.arg("--hosted-openshell-authority").arg(path);
        }
        if let Some(harness) = self.assignment_harness {
            let name = match harness {
                AssignmentHarness::Codex => "codex",
                AssignmentHarness::Claude => "claude",
            };
            command.args(["--assignment-harness", name]);
        }
        if let Some(role) = self.role {
            command.args(["--role-state", role.as_str()]);
        }
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        let worker_budget = if id.is_some() {
            remaining.saturating_sub(attempt::SUPERVISOR_AUDIT_WINDOW)
        } else {
            remaining
        };
        review_authority::supervise_worker(&mut command, worker_budget)
    }

    fn timeout(&self) -> Duration {
        if self.managed_code_lead() {
            CODEX_ROLE_STOP_TIMEOUT
        } else {
            STOP_TIMEOUT
        }
    }

    fn managed_code_lead(&self) -> bool {
        managed_code_lead_stop(
            self.role,
            self.assignment_file.is_some(),
            crate::agents::RoleHomeScope::current_matches(&self.target.lane),
        )
    }
}

#[implements("FR-057-AC-18")]
fn managed_code_lead_stop(
    role: Option<crate::role_state::Role>,
    protected_assignment: bool,
    configured_role_home: bool,
) -> bool {
    role == Some(crate::role_state::Role::CodeLead) && !protected_assignment && configured_role_home
}

/// Keep Stop bounded even if a cache, credential helper or stdin stalls.
#[implements(
    "FR-057-AC-1",
    "FR-057-AC-3",
    "FR-057-AC-8",
    "FR-057-AC-14",
    "FR-062-AC-4"
)]
pub fn run(command: Command) -> ExitCode {
    let (target, stop, enforce, build_wake) = match command {
        Command::List(args) => return list::run(args),
        Command::DeferCleanup(args) => return cleanup::run(args),
        Command::Recover(args) => return recovery::run(args),
        Command::Events(args) => return sources::events(&args),
        Command::BlockerClaim(command) => return blocker_evidence::run(command),
        Command::ChildHook(target) => return declared_execution::child_hook(target),
        Command::DeclareChildBinding(args) => {
            return declared_execution::declare_child_binding(args);
        }
        Command::CaseAdopt(args) => return declared_case_cli::run(args),
        #[cfg(target_os = "linux")]
        Command::CaseClose(args) => return declared_case_cli::run_close(args),
        #[cfg(target_os = "linux")]
        Command::CaseStartBuild(args) => return managed_build::run(args),
        Command::ResumePrepare(args) => return resume::prepare(args),
        Command::ResumeAttest(args) => return resume::attest(args),
        Command::ResumeVerify(args) => return resume::verify(args),
        Command::Check { target, build_wake } => (target, false, false, build_wake),
        Command::Stop {
            target,
            enforce: _,
            require_halt: true,
            halt_authority,
            assignment_file,
            hosted_openshell_authority,
            assignment_harness,
            role_state,
            halt_worker,
        } => {
            return ScopedStop {
                target: &target,
                authority: halt_authority.as_deref(),
                assignment_file: assignment_file.as_deref(),
                hosted_openshell_authority: hosted_openshell_authority.as_deref(),
                assignment_harness,
                role: role_state,
            }
            .run(halt_worker);
        }
        Command::Stop {
            target, enforce, ..
        } => (target, true, enforce, None),
    };
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    let (age_sender, age_receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut age = None;
        let mut event = None;
        let result = if let Some(wake) = build_wake {
            inspect_build_wake(&target, &wake)
        } else {
            let mode = if stop {
                EvaluationMode::Fresh
            } else {
                EvaluationMode::ExplicitCheck
            };
            inspect_with_native_mode(&target, stop, None, None, &mut age, None, &mut event, mode)
        };
        let _ = age_sender.send(age);
        let result = result.map(|mut report| {
            if report.native_role_policy.is_some() {
                return (Some(report), json!({}));
            }
            if !enforce {
                recovery::annotate(&mut report);
                if !stop {
                    recovery::present_recipient_wake(&mut report);
                }
            }
            let answer = response(&mut report, stop && enforce);
            (Some(report), answer)
        });
        let _ = sender.send(result);
    });
    let result = match receiver.recv_timeout(if stop { STOP_TIMEOUT } else { CHECK_TIMEOUT }) {
        Ok(result) => result,
        Err(_) => Err("guard deadline"),
    };
    if stop {
        let mut output = json!({});
        if let Err(reason) = &result {
            // A stale tracker snapshot is named with its age; Stop never refreshes it.
            let age = age_receiver.try_recv().ok().flatten();
            eprintln!(
                "{}",
                json!({"status":unavailable_status(reason),"reason":reason,
                    "snapshot_age_secs":age})
            );
        }
        if let Ok((report, answer)) = result {
            if !enforce {
                eprintln!("{}", json!(report));
            }
            output = answer;
        }
        println!("{output}");
        ExitCode::SUCCESS
    } else {
        match result {
            Ok((report, _)) => {
                if let Some(report) = report.as_ref()
                    && let Some(policy) = report.native_role_policy
                {
                    println!(
                        "{}",
                        json!(NativeRoleObservation::from_report(report, policy))
                    );
                } else {
                    println!("{}", json!(report));
                }
                ExitCode::SUCCESS
            }
            Err(reason) => {
                let status = unavailable_status(reason);
                println!("{}", json!({"status":status,"reason":reason}));
                if status == "UNKNOWN" {
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                }
            }
        }
    }
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &usize) -> bool {
    *value == 0
}

#[cfg(test)]
mod tests;
