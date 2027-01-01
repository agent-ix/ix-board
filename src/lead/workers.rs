// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Derive execution from verified native children. Legacy rows are optional
//! migration evidence, never a prerequisite for discovering a worker.

use super::{REPORT_AGE_MS, fresh_ms, native::Evidence};
use crate::WorkspaceSnapshot;
use crate::agents::{WorkerObservation, WorkerRole, WorkerState};
use ix_trace_rs::implements;
use relay_work_wire::{Assignment, AssignmentStatus, Snapshot};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

/// A worker observation or migration diagnostic. Names and transcripts stay private.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Reconciliation {
    /// Ticket reference, empty for unattributed activity.
    pub ticket: String,
    /// Short digest of the exact assignment key.
    pub worker: String,
    /// Native lifecycle state, unknown, or retired historical evidence.
    pub outcome: String,
    /// Evidence supporting this disposition.
    pub reason: String,
    #[serde(flatten)]
    carried_binding: Option<CarriedBinding>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct CarriedBinding {
    binding: BindingSource,
    binding_age_seconds: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum BindingSource {
    Carried,
}

pub(super) struct Projection {
    pub work: Snapshot,
    pub executing: BTreeSet<String>,
    pub diagnostics: Vec<Reconciliation>,
    pub gaps: Vec<String>,
    pub uncertain: bool,
    pub extra_slots: usize,
    pub unbound: bool,
    /// Active workers bound to the lane's Block; each occupies one slot.
    pub block_workers: usize,
    /// Executing tickets marked only by Block-bound workers, which occupy no slot of their own.
    pub block_only: BTreeSet<String>,
    declared_slots: Option<usize>,
}

impl Projection {
    /// Slots in use: one per executing ticket not covered only by a Block worker, one per
    /// Block worker, and the extra workers on a ticket already counted.
    #[implements("FR-057-AC-17")]
    pub(super) fn occupied(&self) -> usize {
        self.declared_slots.unwrap_or_else(|| {
            self.executing.len() - self.block_only.len() + self.block_workers + self.extra_slots
        })
    }
}

/// Whether an active worker is bound to the lane's Block: its branch is the Block's branch
/// (B1), or its directory ticket and branch ticket are both tickets of the lane's scope (B2).
#[implements("FR-057-AC-12")]
fn block_bound(worker: &WorkerObservation, work: &Snapshot, ids: &BTreeSet<String>) -> bool {
    let Some(slug) = work
        .scope
        .as_ref()
        .and_then(|scope| scope.description.as_deref())
        .and_then(crate::block::BlockSlug::from_description)
    else {
        return false;
    };
    let value = |key: &str| {
        let mut found = worker.provenance.iter().filter_map(|p| p.strip_prefix(key));
        found.next().filter(|_| found.next().is_none())
    };
    let b1 = value("worktree_block:") == Some(slug.as_str());
    let in_scope = |key| value(key).is_some_and(|ticket| ids.contains(ticket));
    let b2 = in_scope("worktree_dir_ticket:") && in_scope("worktree_branch_ticket:");
    b1 || b2
}

#[implements("FR-057-AC-12")]
fn digest(id: &str) -> String {
    format!("{:x}", Sha256::digest(id.as_bytes()))[..16].to_owned()
}

#[implements("FR-057-AC-12")]
fn attributed(worker: &WorkerObservation) -> Option<&str> {
    let mut matches = worker
        .provenance
        .iter()
        .filter_map(|p| p.strip_prefix("worktree_ticket:"));
    let ticket = matches.next()?;
    (matches.next().is_none() && crate::work_scope::is_ticket_identifier(ticket)).then_some(ticket)
}

#[implements("FR-057-AC-12")]
fn carried_binding(worker: &WorkerObservation, ticket: &str) -> Option<CarriedBinding> {
    if !attributed(worker).is_some_and(|bound| bound.eq_ignore_ascii_case(ticket)) {
        return None;
    }
    let mut markers = worker
        .provenance
        .iter()
        .filter_map(|part| part.strip_prefix("worktree_binding_carried_at:"));
    let at = markers.next()?;
    if markers.next().is_some() || !at.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let at: u64 = at.parse().ok()?;
    if at == 0 {
        return None;
    }
    Some(CarriedBinding {
        binding: BindingSource::Carried,
        binding_age_seconds: worker.observed_at.checked_sub(at)?,
    })
}

#[implements("FR-057-AC-18", "FR-057-AC-22")]
pub(super) fn halt_ticket<'a>(
    id: &str,
    work: &Snapshot,
    native: &'a Evidence,
    now: i64,
) -> Result<&'a str, &'static str> {
    if !native.matches(work, now) || native.unavailable().is_some() {
        return Err("native child evidence is incomplete");
    }
    let worker = child(id, &work.binding.session, native)?;
    if let Some(declared) = &native.declared_children {
        let binding = declared
            .as_ref()
            .map_err(|_| "protected child inventory is unavailable")?
            .binding_for(id)
            .ok_or("declare_child_binding: current native child has no declared ticket binding")?;
        return match (binding.kind, binding.tickets.as_slice()) {
            (super::declared_child::Kind::Delivery, [ticket]) => Ok(ticket),
            _ => Err("native child has no single-ticket delivery declaration"),
        };
    }
    attributed(worker).ok_or("child has no verified ticket worktree")
}

#[implements("FR-057-AC-12")]
fn transition(worker: &WorkerObservation, work: &Snapshot, now: i64, since: i64) -> Option<i64> {
    let start = worker
        .provenance
        .iter()
        .find_map(|p| p.strip_prefix("assignment_start:"))?
        .parse::<u64>()
        .ok()?;
    let at = worker.state_changed_at?;
    let ms = i64::try_from(at).ok()?.checked_mul(1000)?;
    let start_ms = i64::try_from(start).ok()?.checked_mul(1000)?;
    (start <= at
        && start_ms >= since
        && at <= worker.observed_at
        && worker.last_activity_at.is_none_or(|last| last <= at)
        && worker.timestamp_unavailable_reason.is_none()
        && !worker
            .provenance
            .iter()
            .any(|p| p.starts_with("correlated_parent_snapshot:"))
        && ms <= work.observed_at_ms
        && fresh_ms(now, ms, REPORT_AGE_MS))
    .then_some(ms)
}

impl Projection {
    #[implements("FR-057-AC-12", "FR-057-AC-11", "FR-057-AC-17")]
    fn observe(
        &mut self,
        sample: &Evidence,
        now: i64,
        ids: &BTreeSet<String>,
        open: &BTreeSet<String>,
        reported: &BTreeSet<&str>,
    ) {
        let session = self.work.binding.session.clone();
        for worker in sample
            .workers
            .iter()
            .filter(|w| w.role == WorkerRole::Worker)
        {
            let direct = child(&worker.id.0, &session, sample).is_ok();
            let ticket = attributed(worker).unwrap_or_default().to_ascii_uppercase();
            let (outcome, reason) =
                if worker.state.is_active() && direct && block_bound(worker, &self.work, ids) {
                    // One slot for the Block, whichever of its open tickets the worker is on.
                    self.block_workers += 1;
                    for ticket in open {
                        if self.executing.insert(ticket.clone()) {
                            self.block_only.insert(ticket.clone());
                        }
                    }
                    (
                        if worker.state == WorkerState::Waiting {
                            "waiting"
                        } else {
                            "running"
                        },
                        "native Block worktree",
                    )
                } else if worker.state.is_active() {
                    // A nested worker may outlive a completed direct child. Do not infer
                    // its ownership from the parent's current generation.
                    if !direct || ticket.is_empty() || !ids.contains(&ticket) {
                        self.unbound = true;
                        self.extra_slots += 1;
                        self.gaps.push(format!(
                            "{}: active worker lacks a unique in-scope binding",
                            digest(&worker.id.0)
                        ));
                    } else if self.block_only.remove(&ticket) {
                        // The ticket has its own worker now; the Block worker keeps its slot.
                    } else if !self.executing.insert(ticket.clone()) {
                        self.extra_slots += 1;
                    }
                    (
                        if worker.state == WorkerState::Waiting {
                            "waiting"
                        } else {
                            "running"
                        },
                        if ticket.is_empty() {
                            "unattributed native activity"
                        } else {
                            "native worktree"
                        },
                    )
                } else if direct
                    && !reported.contains(worker.id.0.as_str())
                    && ids.contains(&ticket)
                    && matches!(worker.state, WorkerState::Completed | WorkerState::Stopped)
                    && let Some(scope) = self.work.scope.as_ref()
                    && let Some(at) = transition(
                        worker,
                        &self.work,
                        now,
                        sample.epochs.since(&ticket, scope.set_at_ms),
                    )
                {
                    let done = worker.state == WorkerState::Completed;
                    let reviewer = worker
                        .provenance
                        .iter()
                        .any(|p| p == "native_role:reviewer");
                    // Generation-specific identity distinguishes a later result from a
                    // previous one on the same resumed child. Raw IDs never leave this view.
                    self.work.assignments.push(Assignment {
                        agent_id: format!("{}-{at}", digest(&worker.id.0)),
                        name: String::new(),
                        ticket: ticket.clone(),
                        role: if reviewer { "reviewer" } else { "worker" }.into(),
                        status: if done {
                            AssignmentStatus::Done
                        } else {
                            AssignmentStatus::Canceled
                        },
                        pane: None,
                        session: None,
                        reported_at_ms: at,
                    });
                    (
                        if done { "completed" } else { "stopped" },
                        "native worktree",
                    )
                } else {
                    continue;
                };
            self.diagnostics.push(Reconciliation {
                carried_binding: if direct && ids.contains(&ticket) {
                    carried_binding(worker, &ticket)
                } else {
                    None
                },
                ticket,
                worker: digest(&worker.id.0),
                outcome: outcome.into(),
                reason: reason.into(),
            });
        }
    }
}

#[implements("FR-057-AC-9")]
fn identity(report: &Assignment) -> Result<&str, &'static str> {
    if report.pane.is_some() || report.session.is_some() {
        return Err("separate pane worker");
    }
    let id = match report.agent_id.rsplit_once(':') {
        Some((id, suffix)) if suffix.eq_ignore_ascii_case(&report.ticket) => id,
        Some(_) => return Err("mismatched worker ticket suffix"),
        None => &report.agent_id,
    };
    if report.role.eq_ignore_ascii_case("lead")
        || id.is_empty()
        || crate::work_scope::is_ticket_identifier(id.strip_prefix("/root/").unwrap_or(id))
    {
        return Err("no native worker identity");
    }
    Ok(id)
}

// A bare task key can denote exactly one direct /root child. Never use a display
// name, case folding, substring or a nested path's final segment as an alias.
#[implements("FR-057-AC-9")]
fn child<'a>(
    id: &str,
    session: &str,
    native: &'a Evidence,
) -> Result<&'a WorkerObservation, &'static str> {
    let mut matches = native.workers.iter().filter(|w| {
        w.id.0 == id
            || w.agent_path.as_deref().is_some_and(|path| {
                path == id || (!id.contains('/') && path.strip_prefix("/root/") == Some(id))
            })
    });
    let worker = matches.next().ok_or("no exact child")?;
    if matches.next().is_some() {
        return Err("ambiguous child identity");
    }
    if worker.role != WorkerRole::Worker
        || worker.id.0.is_empty()
        || worker.id.0 == session
        || worker.parent_id.as_ref().is_none_or(|p| p.0 != session)
        || worker.declared_depth.is_some_and(|d| d != 1)
        || !worker.descendants_complete
        || !worker.issues.is_empty()
    {
        return Err("incomplete or conflicting child identity");
    }
    Ok(worker)
}

// A task and /root/task have the same reminder key even if a subsequent read
// cannot obtain the probe. Never rewrite an opaque ID from a transient lookup.
// This mapping is for reminder deduplication, never for deciding whether an
// assignment is running or for identifying a relay record to edit.
#[implements("FR-057-AC-4", "FR-057-AC-10")]
fn result_key(row: &Assignment) -> Option<String> {
    let id = identity(row).ok()?;
    Some(
        id.strip_prefix("/root/")
            .filter(|task| !task.contains('/'))
            .unwrap_or(id)
            .to_owned(),
    )
}

#[implements("FR-057-AC-9", "FR-057-AC-10", "FR-057-AC-12")]
fn terminal(
    report: &Assignment,
    work: &Snapshot,
    native: Option<&Evidence>,
    now: i64,
) -> Result<(AssignmentStatus, i64, Option<CarriedBinding>), &'static str> {
    let id = identity(report)?;
    let native = native.ok_or("verified lifecycle unavailable")?;
    if let Some(reason) = native.unavailable() {
        return Err(reason);
    }
    let worker = child(id, &work.binding.session, native)?;
    if attributed(worker).is_some_and(|ticket| !ticket.eq_ignore_ascii_case(&report.ticket)) {
        return Err("conflicting native worktree ticket");
    }
    // Distinct ticket claims on one thread are only unambiguous when both
    // explicitly identify a per-ticket slice of that thread.
    if work.assignments.iter().any(|other| {
        !other.ticket.eq_ignore_ascii_case(&report.ticket)
            && (!report.agent_id.contains(':') || !other.agent_id.contains(':'))
            && identity(other)
                .and_then(|key| child(key, &work.binding.session, native))
                .is_ok_and(|matched| matched.id == worker.id)
    }) {
        return Err("conflicting worker tickets");
    }
    let state = match worker.state {
        WorkerState::Completed => AssignmentStatus::Done,
        WorkerState::Stopped => AssignmentStatus::Canceled,
        _ => return Err("no terminal transition"),
    };
    let at = worker.state_changed_at.ok_or("missing transition time")?;
    if worker.last_activity_at.is_some_and(|t| t > at)
        || at > worker.observed_at
        || worker.timestamp_unavailable_reason.is_some()
        || worker
            .provenance
            .iter()
            .any(|p| p.starts_with("correlated_parent_snapshot:"))
    {
        return Err("inconsistent or superseded transition");
    }
    // Host transitions have whole-second resolution. Even the beginning of
    // the terminal second must follow the report, including clock tolerance.
    let ms = i64::try_from(at)
        .ok()
        .and_then(|s| s.checked_mul(1000))
        .ok_or("invalid transition time")?;
    if report.reported_at_ms <= 0
        || ms <= report.reported_at_ms.saturating_add(250)
        || ms > now
        || ms > work.observed_at_ms
    {
        return Err("transition does not follow report");
    }
    Ok((state, ms, carried_binding(worker, &report.ticket)))
}

#[implements("FR-057-AC-11")]
fn conflict(
    ticket: &str,
    report: &Assignment,
    ids: &BTreeSet<String>,
    tracker: Option<&WorkspaceSnapshot>,
    now: i64,
) -> Option<&'static str> {
    if !ids.contains(ticket) {
        Some("worker ticket outside assignment")
    } else if !fresh_ms(now, report.reported_at_ms, REPORT_AGE_MS) {
        Some("stale or future worker report")
    } else if tracker.is_some_and(|snapshot| {
        !snapshot.issues.iter().any(|issue| {
            issue.identifier.eq_ignore_ascii_case(ticket) && crate::model::issue_is_open(issue)
        })
    }) {
        Some("worker ticket closed")
    } else if report.role.eq_ignore_ascii_case("lead")
        || report.agent_id.eq_ignore_ascii_case(&report.ticket)
    {
        Some("lead or ticket placeholder")
    } else {
        None
    }
}

#[implements(
    "FR-057-AC-4",
    "FR-057-AC-9",
    "FR-057-AC-10",
    "FR-057-AC-11",
    "FR-057-AC-12"
)]
pub(super) fn reconcile(
    work: &Snapshot,
    native: Option<&Evidence>,
    now: i64,
    ids: &BTreeSet<String>,
    snapshot: &WorkspaceSnapshot,
) -> Projection {
    reconcile_with_scope(work, native, now, ids, Some(snapshot))
}

/// Build checks reconcile live workers against the registered lane scope.
/// Ticket state is consulted only when projecting tracker-derived duties.
pub(super) fn reconcile_with_scope(
    work: &Snapshot,
    native: Option<&Evidence>,
    now: i64,
    ids: &BTreeSet<String>,
    tracker: Option<&WorkspaceSnapshot>,
) -> Projection {
    if let Some(sample) = native
        && let Some(declared) = &sample.declared_children
    {
        let mut projection = reconcile_declared(
            work,
            sample,
            declared.as_ref().map_err(|reason| *reason),
            now,
        );
        if let Some(snapshot) = tracker {
            for ticket in projection.executing.intersection(ids) {
                if !snapshot.issues.iter().any(|issue| {
                    issue.identifier.eq_ignore_ascii_case(ticket)
                        && crate::model::issue_is_open(issue)
                }) {
                    projection.uncertain = true;
                    projection
                        .gaps
                        .push(format!("{ticket}: active worker on closed ticket"));
                }
            }
        }
        return projection;
    }
    let requested = native.is_some();
    let native = native.filter(|evidence| evidence.matches(work, now));
    let mut projected = work.clone();
    let mut executing = BTreeSet::new();
    let mut gaps = BTreeSet::new();
    let mut diagnostics = Vec::new();
    let unavailable = requested && native.is_none_or(|n| n.unavailable().is_some());
    if unavailable {
        gaps.insert(
            native
                .and_then(Evidence::unavailable)
                .unwrap_or("stale or unbound native lifecycle")
                .into(),
        );
    }
    // A terminal child with a live relay report must pass terminal() exactly
    // once. Do not generate a second native-only result for the same child,
    // even when the reported assignment is newer than the sampled graph.
    let mut reported = BTreeSet::new();
    if let Some(sample) = native.filter(|_| !unavailable) {
        projected.assignments.retain(|row| {
            if row.pane.is_some() || row.session.is_some() {
                return true;
            }
            let matched = identity(row).and_then(|key| child(key, &work.binding.session, sample));
            let ongoing = matches!(
                row.status,
                AssignmentStatus::Running | AssignmentStatus::Waiting
            );
            if ongoing
                && let Ok(worker) = matched
                && !worker.state.is_active()
            {
                reported.insert(worker.id.0.as_str());
                return true;
            }
            if ongoing && row.reported_at_ms.saturating_add(250) >= sample.started_ms {
                // A fleet probe can precede a just-launched child. Do not discard
                // a report on the strength of a graph collected before that report.
                return true;
            }
            match matched {
                // Only active children or historical annotations remain here.
                Ok(w) if w.state.is_active() || attributed(w).is_some() => false,
                Err(
                    "no exact child"
                    | "no native worker identity"
                    | "mismatched worker ticket suffix",
                ) => {
                    if diagnostics.len() < 32 {
                        diagnostics.push(Reconciliation {
                            ticket: row.ticket.to_ascii_uppercase(),
                            worker: digest(&row.agent_id),
                            outcome: "retired".into(),
                            reason: "no current native child".into(),
                            carried_binding: None,
                        });
                    }
                    false
                }
                _ => true,
            }
        });
    }
    for row in &mut projected.assignments {
        if !matches!(
            row.status,
            AssignmentStatus::Running | AssignmentStatus::Waiting
        ) {
            continue;
        }
        let ticket = row.ticket.to_ascii_uppercase();
        let (outcome, reason, carried_binding) = match terminal(row, work, native, now) {
            Ok((status, at, carried_binding)) => {
                // A scope rewrite cannot turn an earlier assignment into new
                // work. Preserve its old timestamp so the duty filter excludes it.
                if work.scope.as_ref().is_some_and(|s| {
                    row.reported_at_ms
                        >= native.map_or(s.set_at_ms, |sample| {
                            sample.epochs.since(&ticket, s.set_at_ms)
                        })
                }) {
                    row.reported_at_ms = at;
                }
                row.status = status;
                let state = if status == AssignmentStatus::Done {
                    "completed"
                } else {
                    "stopped"
                };
                (state, "newer native transition", carried_binding)
            }
            Err(reason) => {
                executing.insert(ticket.clone());
                let Some(gap) = conflict(&ticket, row, ids, tracker, now).or_else(|| {
                    (reason == "conflicting native worktree ticket")
                        .then_some("worker attribution conflict")
                }) else {
                    continue;
                };
                gaps.insert(format!("{ticket}: {gap} ({reason})"));
                ("unknown", reason, None)
            }
        };
        diagnostics.push(Reconciliation {
            ticket,
            worker: format!("{:x}", Sha256::digest(row.agent_id.as_bytes()))[..16].to_owned(),
            outcome: outcome.into(),
            reason: reason.into(),
            carried_binding,
        });
    }
    // Keep original keys during the entire identity and conflict pass above.
    // Only the private view used to select a returned duty gets a stable key.
    for row in &mut projected.assignments {
        if row.status == AssignmentStatus::Done
            && let Some(key) = result_key(row)
        {
            row.agent_id = key;
        }
    }
    let mut projection = Projection {
        work: projected,
        executing,
        diagnostics,
        uncertain: !gaps.is_empty(),
        gaps: gaps.into_iter().collect(),
        unbound: unavailable,
        extra_slots: 0,
        block_workers: 0,
        block_only: BTreeSet::new(),
        declared_slots: None,
    };
    if let Some(sample) = native.filter(|_| !unavailable) {
        let open = tracker.map(|snapshot| {
            ids.iter()
                .filter(|id| {
                    snapshot.issues.iter().any(|i| {
                        i.identifier.eq_ignore_ascii_case(id) && crate::model::issue_is_open(i)
                    })
                })
                .cloned()
                .collect()
        });
        projection.observe(sample, now, ids, open.as_ref().unwrap_or(ids), &reported);
        if let Some(open) = open {
            for ticket in projection
                .executing
                .intersection(ids)
                .filter(|ticket| !open.contains(*ticket))
            {
                projection.uncertain = true;
                projection
                    .gaps
                    .push(format!("{ticket}: active worker on closed ticket"));
            }
        }
    }
    projection
}

#[implements("FR-057-AC-22", "FR-057-AC-30")]
fn reconcile_declared(
    work: &Snapshot,
    sample: &Evidence,
    declared: Result<&super::declared_child::Projection, super::declared_child::ObservationError>,
    now: i64,
) -> Projection {
    let mut projection = Projection {
        work: work.clone(),
        executing: BTreeSet::new(),
        diagnostics: Vec::new(),
        gaps: Vec::new(),
        uncertain: false,
        extra_slots: 0,
        unbound: false,
        block_workers: 0,
        block_only: BTreeSet::new(),
        declared_slots: Some(0),
    };
    // Ticket declarations and verified native state replace child relay reports.
    projection
        .work
        .assignments
        .retain(|row| row.pane.is_some() || row.session.is_some());
    let declared = declared.and_then(|view| {
        if sample.matches(work, now) && sample.unavailable().is_none() {
            Ok(view)
        } else {
            Err("declared native child inventory is unavailable".into())
        }
    });
    let declared = match declared {
        Ok(declared) => declared,
        Err(reason) => {
            projection.uncertain = true;
            projection.unbound = true;
            projection.gaps.push(reason.to_string());
            return projection;
        }
    };
    if let Some(occupied) = declared.occupied_slots {
        projection.declared_slots = Some(occupied);
        projection.unbound = !declared.unbound_child_ids.is_empty();
        projection.uncertain = declared.provisional;
        if declared.provisional {
            projection
                .gaps
                .push("protected child ticket binding awaits exact native output".into());
        }
        for binding in &declared.bindings {
            projection.executing.extend(binding.tickets.iter().cloned());
        }
        return projection;
    }
    let mut slots = 0;
    for worker in sample
        .workers
        .iter()
        .filter(|worker| worker.role == WorkerRole::Worker)
    {
        let active = worker.state.is_active();
        if active {
            slots += 1;
        }
        let Some(binding) = declared.binding_for(&worker.id.0) else {
            if active {
                projection.unbound = true;
                projection.gaps.push(format!(
                    "{}: declare_child_binding for active worker",
                    digest(&worker.id.0)
                ));
            }
            continue;
        };
        if active {
            for ticket in &binding.tickets {
                projection.executing.insert(ticket.clone());
                projection.diagnostics.push(Reconciliation {
                    ticket: ticket.clone(),
                    worker: digest(&worker.id.0),
                    outcome: if worker.state == WorkerState::Waiting {
                        "waiting"
                    } else {
                        "running"
                    }
                    .into(),
                    reason: "declared native child binding".into(),
                    carried_binding: None,
                });
            }
        } else if let (super::declared_child::Kind::Delivery, [ticket], Some(scope)) =
            (binding.kind, binding.tickets.as_slice(), &work.scope)
            && matches!(worker.state, WorkerState::Completed | WorkerState::Stopped)
            && let Some(at) = transition(
                worker,
                work,
                now,
                sample.epochs.since(ticket, scope.set_at_ms),
            )
        {
            projection.work.assignments.push(Assignment {
                agent_id: format!("{}-{at}", digest(&worker.id.0)),
                name: String::new(),
                ticket: ticket.clone(),
                role: if worker
                    .provenance
                    .iter()
                    .any(|p| p == "native_role:reviewer")
                {
                    "reviewer"
                } else {
                    "worker"
                }
                .into(),
                status: if worker.state == WorkerState::Completed {
                    AssignmentStatus::Done
                } else {
                    AssignmentStatus::Canceled
                },
                reported_at_ms: at,
                pane: None,
                session: None,
            });
        }
    }
    projection.declared_slots = Some(slots);
    projection
}

/// Expose lifecycle evidence even when a separate program-scope check vetoes action.
#[implements("FR-057-AC-11")]
pub(crate) fn diagnostics(
    work: &Snapshot,
    native: Option<&Evidence>,
    now: i64,
    snapshot: &WorkspaceSnapshot,
) -> Vec<Reconciliation> {
    let ids = work
        .scope
        .iter()
        .flat_map(|s| &s.refs)
        .map(|r| r.id.to_ascii_uppercase())
        .collect();
    reconcile(work, native, now, &ids, snapshot).diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{AgentId, EvidenceSource};
    use crate::lead::{
        evaluate_with_workers, native,
        tests::{LANE, NOW, fixture},
    };
    use ix_trace_rs::trace;
    use serde_json::{from_value, json};

    fn assignment(id: &str, ticket: &str) -> Assignment {
        from_value(json!({
            "agent_id":id,"name":"display","ticket":ticket,"role":"reviewer",
            "status":"running","reported_at_ms":NOW-2_000_000
        }))
        .unwrap()
    }

    fn observation() -> WorkerObservation {
        WorkerObservation {
            id: AgentId("child-id".into()),
            parent_id: Some(AgentId("session".into())),
            agent_path: Some("/root/review".into()),
            declared_depth: Some(1),
            role: WorkerRole::Worker,
            state: WorkerState::Completed,
            last_activity_at: Some(4_995),
            state_changed_at: Some(4_995),
            timestamp_unavailable_reason: None,
            observed_at: 5_000,
            source: EvidenceSource::Codex,
            provenance: vec![],
            descendants_complete: true,
            issues: vec![],
        }
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn declared_worker_and_child_halt_use_the_pair_instead_of_worktree_attribution() {
        let (_, work, data) = fixture();
        let ids = BTreeSet::from(["QSL-1".to_owned(), "QSL-2".to_owned(), "QSL-3".to_owned()]);
        let mut worker = observation();
        worker.state = WorkerState::Running;
        worker.provenance.push("worktree_ticket:QSL-3".into());
        let binding = |kind, tickets: &[&str]| {
            from_value(json!({
            "schema":1,"child_id":"child-id","kind":kind,"tickets":tickets,
            "parent":{"program":"QSL","binding":work.binding,
                "assignment":{"revision":"generation","set_at_ms":42,"tickets":{"QSL-1":42,"QSL-2":42}}},
            "source":"declared_repair","call":null,"envelope_sha256":"fixture","committed_at_ms":42
        })).unwrap()
        };
        let mut sample = native::fixture(&work, vec![worker]);
        sample.declared_children = Some(Ok(super::super::declared_child::Projection {
            bindings: vec![binding("delivery", &["QSL-2"])],
            ..Default::default()
        }));
        let projection = reconcile(&work, Some(&sample), NOW, &ids, &data);
        assert_eq!(projection.executing, ["QSL-2".into()].into());
        assert_eq!(projection.occupied(), 1);
        assert_eq!(halt_ticket("child-id", &work, &sample, NOW), Ok("QSL-2"));

        sample.declared_children = Some(Ok(super::super::declared_child::Projection {
            bindings: vec![binding("audit", &["QSL-1", "QSL-2"])],
            ..Default::default()
        }));
        let projection = reconcile(&work, Some(&sample), NOW, &ids, &data);
        assert_eq!(
            projection.executing,
            ["QSL-1".into(), "QSL-2".into()].into()
        );
        assert_eq!(projection.occupied(), 1);
        assert!(halt_ticket("child-id", &work, &sample, NOW).is_err());

        sample.declared_children = Some(Ok(Default::default()));
        let projection = reconcile(&work, Some(&sample), NOW, &ids, &data);
        assert!(projection.unbound);
        assert!(projection.executing.is_empty());
        assert!(
            halt_ticket("child-id", &work, &sample, NOW)
                .unwrap_err()
                .contains("declare_child_binding")
        );
    }

    #[test]
    #[trace("FR-057-AC-12")]
    fn reconciliation_reports_only_a_verified_carried_binding_and_its_age() {
        let (_, work, data) = fixture();
        let ids = BTreeSet::from(["QSL-2".to_owned()]);
        let mut worker = observation();
        worker.state = WorkerState::Running;
        let cases: &[(&[&str], Option<u64>)] = &[
            (&[], None),
            (&["worktree_binding_carried_at:4990"], Some(10)),
            (&["worktree_binding_carried_at:5000"], Some(0)),
            (&["worktree_binding_carried_at:5001"], None),
            (&["worktree_binding_carried_at:invalid"], None),
            (
                &[
                    "worktree_binding_carried_at:4990",
                    "worktree_binding_carried_at:4990",
                ],
                None,
            ),
        ];
        for (markers, age) in cases {
            worker.provenance = std::iter::once("worktree_ticket:QSL-2".to_owned())
                .chain(markers.iter().map(|marker| (*marker).to_owned()))
                .collect();
            let native = native::fixture(&work, vec![worker.clone()]);
            let projection = reconcile(&work, Some(&native), NOW, &ids, &data);
            assert_eq!(projection.executing, ids);
            assert!(!projection.unbound);
            let diagnostic = &projection.diagnostics[0];
            let row = json!(diagnostic);
            assert_eq!(row["outcome"], "running");
            assert!(!row.to_string().contains("child-id"));
            assert!(!row.to_string().contains("/root/review"));
            assert_eq!(
                &from_value::<Reconciliation>(row.clone()).unwrap(),
                diagnostic
            );
            if let Some(age) = age {
                assert_eq!(row["binding"], "carried");
                assert_eq!(row["binding_age_seconds"], *age);
            } else {
                assert!(row.get("binding").is_none() && row.get("binding_age_seconds").is_none());
            }
        }
        worker.provenance = vec!["worktree_binding_carried_at:4990".into()];
        let native = native::fixture(&work, vec![worker]);
        let projection = reconcile(&work, Some(&native), NOW, &ids, &data);
        assert!(projection.unbound);
        assert!(projection.executing.is_empty());
        assert!(json!(projection.diagnostics[0]).get("binding").is_none());
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn halt_child_uses_the_exact_parent_bound_ticket() {
        let (_, work, _) = fixture();
        let mut worker = observation();
        worker.provenance.push("worktree_ticket:QSL-2".into());
        let native = native::fixture(&work, vec![worker.clone()]);
        assert_eq!(halt_ticket("child-id", &work, &native, NOW), Ok("QSL-2"));
        assert!(halt_ticket("another-child", &work, &native, NOW).is_err());
        worker.parent_id = Some(AgentId("another-session".into()));
        let mismatched = native::fixture(&work, vec![worker]);
        assert!(halt_ticket("child-id", &work, &mismatched, NOW).is_err());
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-10", "FR-057-AC-11", "FR-057-AC-12")]
    fn attributed_terminal_requires_a_later_matching_transition_and_never_duplicates_results() {
        let (program, mut work, mut data) = fixture();
        let ids = BTreeSet::from(["QSL-2".to_owned(), "QSL-3".to_owned()]);
        let mut worker = observation();
        worker.provenance = vec![
            "worktree_ticket:QSL-2".into(),
            "assignment_start:4990".into(),
            "native_role:reviewer".into(),
        ];
        let mut untimed = worker.clone();
        untimed.state_changed_at = None;
        untimed.timestamp_unavailable_reason =
            Some(crate::agents::CLAUDE_METADATA_NO_TIMESTAMP.into());
        for (sample, ticket, at) in [
            (worker.clone(), "QSL-2", NOW - 1_000),
            (worker.clone(), "QSL-2", NOW - 100),
            (untimed, "QSL-2", NOW - 20_000),
            (worker.clone(), "QSL-3", NOW - 20_000),
        ] {
            for status in [AssignmentStatus::Running, AssignmentStatus::Waiting] {
                let mut row = assignment("review", ticket);
                row.reported_at_ms = at;
                row.status = status;
                work.assignments = vec![row];
                let native = native::fixture(&work, vec![sample.clone()]);
                let projected = reconcile(&work, Some(&native), NOW, &ids, &data);
                assert_eq!(projected.executing, BTreeSet::from([ticket.to_owned()]));
                assert_eq!(projected.work.assignments, work.assignments);
                assert!(projected.diagnostics.iter().all(|d| d.outcome == "unknown"));
                let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native))
                    .unwrap();
                assert_eq!(r.occupied, 1);
                assert!(r.next.is_none());
            }
        }
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        work.assignments = vec![assignment("review", "QSL-2")];
        worker
            .provenance
            .push("worktree_binding_carried_at:4990".into());
        let native = native::fixture(&work, vec![worker]);
        let projected = reconcile(&work, Some(&native), NOW, &ids, &data);
        assert!(projected.executing.is_empty());
        assert_eq!(projected.work.assignments.len(), 1);
        assert_eq!(projected.diagnostics.len(), 1);
        assert_eq!(json!(projected.diagnostics[0])["binding_age_seconds"], 10);
        let mut report =
            evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
        assert_eq!(report.action, Some("CHECK_REVIEW"));
        assert!(report.advance());
        assert_eq!(report.action, Some("START"));
        assert!(!report.advance());
    }

    #[test]
    #[trace("FR-057-AC-12", "FR-057-AC-1")]
    fn tracker_progress_does_not_duplicate_native_occupancy_or_reopen_started_tickets() {
        let (program, work, mut data) = fixture();
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        data.issues[2].state_type = crate::WorkflowStateType::Started;
        let mut worker = observation();
        worker.state = WorkerState::Running;
        let active = native::fixture(&work, vec![worker]);
        let report =
            evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&active)).unwrap();
        assert_eq!(report.occupied, 1);
        assert_eq!(report.status, "UNKNOWN");
        let empty = native::fixture(&work, vec![]);
        let report =
            evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&empty)).unwrap();
        assert_eq!(report.occupied, 0);
        assert!(report.next.is_none());
        data.issues[2].state_type = crate::WorkflowStateType::Unstarted;
        let report =
            evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&empty)).unwrap();
        assert_eq!(report.occupied, 0);
        assert_eq!(report.next.as_deref(), Some("QSL-3"));
    }

    #[test]
    #[trace("FR-057-AC-12", "FR-057-AC-5", "FR-057-AC-8")]
    fn native_only_siblings_and_resumption_never_require_manual_lifecycle_updates() {
        let (mut program, work, mut data) = fixture();
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        program.lanes[0].slots = Some(2);
        let mut worker = observation();
        worker.provenance = vec![
            "worktree_ticket:QSL-2".into(),
            "assignment_start:4990".into(),
            "native_role:reviewer".into(),
        ];
        let mut sibling = worker.clone();
        sibling.id = AgentId("child-b".into());
        sibling.agent_path = Some("/root/b".into());
        let read = |workers| {
            evaluate_with_workers(
                LANE,
                &program,
                &work,
                &data,
                NOW,
                Some(&native::fixture(&work, workers)),
            )
            .unwrap()
        };
        assert!(native::needs_observation(&work));
        assert!(work.assignments.is_empty());
        let mut completed = read(vec![worker.clone(), sibling.clone()]);
        assert_eq!(completed.action, Some("CHECK_REVIEW"));
        let first = completed.subject.clone();
        assert!(completed.advance());
        assert_eq!(completed.action, Some("CHECK_REVIEW"));
        assert_ne!(completed.subject, first);
        assert!(completed.advance());
        assert_eq!(completed.action, Some("START"));
        worker.state = WorkerState::Running;
        let resumed = read(vec![worker.clone(), sibling.clone()]);
        assert_eq!(resumed.action, Some("START"));
        assert_eq!(resumed.next.as_deref(), Some("QSL-3"));
        sibling.state = WorkerState::Waiting;
        let full = read(vec![worker, sibling]);
        assert_eq!(full.occupied, 2);
        assert_eq!(full.status, "IN_FLIGHT");
        assert!(full.next.is_none());
        assert!(work.assignments.is_empty());
    }

    #[test]
    #[trace("FR-057-AC-12", "FR-057-AC-17")]
    fn a_block_worktree_worker_binds_by_branch_or_scope_tickets_and_takes_one_slot() {
        let (mut program, mut work, data) = fixture();
        program.lanes[0].slots = Some(2);
        work.scope.as_mut().unwrap().description = Some("block/limits: finish".into());
        let ids = BTreeSet::from(["QSL-1".to_owned(), "QSL-2".to_owned(), "QSL-3".to_owned()]);
        let mut worker = observation();
        worker.state = WorkerState::Running;
        for provenance in [
            vec!["worktree_block:limits".to_owned()],
            vec![
                "worktree_dir_ticket:QSL-2".to_owned(),
                "worktree_branch_ticket:QSL-3".to_owned(),
            ],
        ] {
            worker.provenance = provenance;
            let native = native::fixture(&work, vec![worker.clone()]);
            let projected = reconcile(&work, Some(&native), NOW, &ids, &data);
            // QSL-1 is closed: only the open Block tickets execute.
            assert_eq!(
                projected.executing,
                BTreeSet::from(["QSL-2".to_owned(), "QSL-3".to_owned()])
            );
            assert!(!projected.unbound);
            assert_eq!(projected.occupied(), 1);
            let report =
                evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
            assert_eq!(report.occupied, 1);
            assert!(
                report.next.is_none(),
                "every open Block ticket is executing"
            );
        }
        for provenance in [
            vec!["worktree_block:other".to_owned()],
            vec![
                "worktree_dir_ticket:QSL-2".to_owned(),
                "worktree_branch_ticket:QSL-9".to_owned(),
            ],
        ] {
            worker.provenance = provenance;
            let native = native::fixture(&work, vec![worker.clone()]);
            let projected = reconcile(&work, Some(&native), NOW, &ids, &data);
            assert!(projected.unbound, "no binding without B1 or B2");
        }
        work.scope.as_mut().unwrap().description = Some("no block".into());
        worker.provenance = vec!["worktree_block:limits".to_owned()];
        let native = native::fixture(&work, vec![worker]);
        assert!(reconcile(&work, Some(&native), NOW, &ids, &data).unbound);
    }

    #[test]
    #[trace("FR-057-AC-12", "FR-057-AC-11")]
    fn empty_graph_retires_old_reports_but_foreign_active_and_missing_samples_are_unsafe() {
        let (program, mut work, data) = fixture();
        work.assignments.push(assignment("historic", "QSL-999"));
        let read = |workers| {
            evaluate_with_workers(
                LANE,
                &program,
                &work,
                &data,
                NOW,
                Some(&native::fixture(&work, workers)),
            )
            .unwrap()
        };
        let retired = read(vec![]);
        assert_eq!(retired.occupied, 0);
        assert_eq!(retired.action, Some("START"));
        assert_eq!(retired.worker_reconciliation[0].outcome, "retired");
        let mut worker = observation();
        worker.state = WorkerState::Running;
        for source in [vec![], vec!["worktree_ticket:QSL-999".into()]] {
            worker.provenance = source;
            let r = read(vec![worker.clone()]);
            assert_eq!(r.status, "UNKNOWN");
            assert_eq!(r.occupied, 1);
            assert_eq!(r.worker_reconciliation.last().unwrap().outcome, "running");
            assert!(!serde_json::to_string(&r).unwrap().contains("child-id"));
        }
        assert_eq!(
            evaluate_with_workers(LANE, &program, &work, &data, NOW, None)
                .unwrap()
                .status,
            "UNKNOWN"
        );
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-10", "FR-057-AC-5")]
    fn unique_child_terminal_restores_recent_review_without_writing_to_relay() {
        let (program, mut work, mut data) = fixture();
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        for id in [
            "child-id",
            "/root/review",
            "review",
            "/root/review:QSL-2",
            "child-id:QSL-2",
        ] {
            work.assignments = vec![assignment(id, "QSL-2")];
            let native = native::fixture(&work, vec![observation()]);
            let r =
                evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
            assert_eq!(r.action, Some("CHECK_REVIEW"), "{id}");
            assert_eq!(r.occupied, 0);
            assert_eq!(r.worker_reconciliation[0].outcome, "completed");
            assert_eq!(work.assignments[0].status, AssignmentStatus::Running);
            assert_eq!(work.assignments[0].reported_at_ms, NOW - 2_000_000);
        }
    }

    #[test]
    #[trace("FR-057-AC-4", "FR-057-AC-9", "FR-057-AC-10")]
    fn native_completion_and_relay_aliases_share_one_claim() {
        use crate::lead::recovery::{fingerprint, project};
        let (program, mut work, mut data) = fixture();
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        data.issues[2].state_type = crate::WorkflowStateType::Completed;
        work.assignments.push(assignment("/root/review", "QSL-2"));
        let native = native::fixture(&work, vec![observation()]);
        let read = |work: &Snapshot, evidence: Option<&Evidence>| {
            evaluate_with_workers(LANE, &program, work, &data, NOW, evidence).unwrap()
        };
        let first = read(&work, Some(&native));
        let claim = fingerprint(&first).unwrap();
        let assert_spent = |mut r: crate::lead::Report| {
            assert_eq!(r.action, Some("CHECK_REVIEW"));
            assert_eq!(r.subject, first.subject);
            assert_eq!(fingerprint(&r).unwrap(), claim);
            project(&mut r, Some(vec![claim.clone()]));
            assert_eq!(r.status, "ALREADY_PROMPTED");
        };
        let mut done = assignment("review", "QSL-2");
        done.status = AssignmentStatus::Done;
        done.reported_at_ms = NOW - 500;
        work.assignments.push(done.clone());
        assert_spent(read(&work, Some(&native)));
        assert_eq!(read(&work, None).status, "UNKNOWN");
        work.assignments.pop();
        assert_spent(read(&work, Some(&native)));
        // The owner may also retire the old key first. The short spelling is
        // stable when an intervening read cannot obtain a fresh native probe.
        work.assignments = vec![done];
        assert!(native::needs_observation(&work));
        assert_spent(read(&work, None));
        for id in ["review:QSL-2", "/root/review"] {
            work.assignments[0].agent_id = id.into();
            assert_spent(read(&work, Some(&native)));
            assert_spent(read(&work, None));
        }
        // Thread IDs are persistent keys even when a probe can also resolve a path.
        for id in ["child-id", "child-id:QSL-2"] {
            work.assignments[0].agent_id = id.into();
            let observed = read(&work, Some(&native));
            let mut offline = read(&work, None);
            let observed_claim = fingerprint(&observed).unwrap();
            assert_eq!(offline.subject, observed.subject);
            assert_eq!(fingerprint(&offline).unwrap(), observed_claim);
            project(&mut offline, Some(vec![observed_claim]));
            assert_eq!(offline.status, "ALREADY_PROMPTED");
        }
        work.assignments[0].agent_id = "review".into();
        work.assignments[0].role = "coder".into();
        assert_ne!(fingerprint(&read(&work, Some(&native))).unwrap(), claim);
        work.assignments[0].reported_at_ms = NOW - super::REPORT_AGE_MS - 1;
        assert!(native::needs_observation(&work));
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-10", "FR-057-AC-11")]
    fn second_relay_key_only_releases_on_later_native_completion() {
        // QSL-4517 was marked done under the short key only.
        let (program, mut work, data) = fixture();
        let mut done = assignment("review", "QSL-4517");
        done.status = AssignmentStatus::Done;
        done.reported_at_ms = NOW - 10;
        work.assignments = vec![assignment("/root/review", "QSL-4517"), done];
        let unresolved = evaluate_with_workers(LANE, &program, &work, &data, NOW, None).unwrap();
        assert_eq!(unresolved.status, "UNKNOWN");
        let native = native::fixture(&work, vec![observation()]);
        let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
        assert_eq!(r.action, Some("START"));
        assert_eq!(r.worker_reconciliation.len(), 1);
        let mut late = work.clone();
        late.assignments[0].reported_at_ms = NOW - 100;
        late.assignments[0].status = AssignmentStatus::Waiting;
        let newer =
            evaluate_with_workers(LANE, &program, &late, &data, NOW, Some(&native)).unwrap();
        assert_eq!(newer.status, "UNKNOWN");
        assert!(newer.next.is_none());
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-11")]
    fn stale_foreign_report_needs_unique_verified_parent_and_later_terminal() {
        let (program, mut work, data) = fixture();
        work.assignments = vec![assignment("/root/review", "QSL-999")];
        let refused = |children| {
            let native = native::fixture(&work, children);
            let r =
                evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
            assert_eq!(r.status, "UNKNOWN");
            assert!(r.next.is_none());
            assert!(matches!(
                r.worker_reconciliation[0].outcome.as_str(),
                "unknown" | "running" | "waiting"
            ));
        };
        let changed = |edit: fn(&mut WorkerObservation)| {
            let mut w = observation();
            edit(&mut w);
            refused(vec![w]);
        };
        changed(|w| w.parent_id = Some(AgentId("other".into())));
        changed(|w| w.role = WorkerRole::Internal);
        changed(|w| w.descendants_complete = false);
        changed(|w| w.issues.push("conflict".into()));
        changed(|w| w.last_activity_at = Some(4_996));
        changed(|w| {
            w.provenance
                .push("correlated_parent_snapshot:session".into())
        });
        changed(|w| w.state = WorkerState::Running);
        changed(|w| w.state = WorkerState::Waiting);
        changed(|w| w.state_changed_at = None);
        changed(|w| w.state_changed_at = Some(5_001));
        changed(|w| {
            w.state_changed_at = Some(3_000);
            w.last_activity_at = None;
        });
        let mut duplicate = observation();
        duplicate.id = AgentId("another thread".into());
        refused(vec![observation(), duplicate]);
        let native = native::fixture(&work, vec![observation()]);
        work.binding.process_id += 1;
        assert_eq!(
            evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native))
                .unwrap()
                .status,
            "UNKNOWN"
        );
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-11", "FR-057-AC-12")]
    fn historical_placeholders_retire_but_pane_workers_and_alias_conflicts_remain_unresolved() {
        let (program, mut work, data) = fixture();
        let mut pane = assignment("review", "QSL-999");
        pane.pane = Some("pane".into());
        pane.session = Some("session".into());
        let mut lead = assignment("review", "QSL-999");
        lead.role = "lead".into();
        let mut placeholder = observation();
        placeholder.agent_path = Some("/root/QSL-999".into());
        placeholder.id = AgentId("placeholder".into());
        for (index, rows) in [
            vec![pane],
            vec![lead],
            vec![assignment("QSL-999", "QSL-999")],
            vec![assignment("display", "QSL-999")],
            vec![assignment("/root/review:QSL-3", "QSL-999")],
            vec![
                assignment("review", "QSL-999"),
                assignment("/root/review", "QSL-3"),
            ],
        ]
        .into_iter()
        .enumerate()
        {
            work.assignments = rows;
            let native = native::fixture(&work, vec![observation(), placeholder.clone()]);
            let r =
                evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
            if (1..=4).contains(&index) {
                assert_eq!(r.action, Some("START"));
                assert_eq!(r.worker_reconciliation[0].outcome, "retired");
                continue;
            }
            assert_eq!(r.status, "UNKNOWN");
            assert!(
                r.worker_reconciliation
                    .iter()
                    .all(|d| d.outcome == "unknown")
            );
        }
    }

    #[test]
    #[trace("FR-057-AC-10", "FR-057-AC-11")]
    fn historical_or_stopped_results_release_conflict_but_never_resurrect_a_duty() {
        let (program, mut work, mut data) = fixture();
        work.assignments = vec![assignment("review", "QSL-999")];
        let mut old = observation();
        old.state_changed_at = Some(3_100);
        old.last_activity_at = old.state_changed_at;
        let evidence = native::fixture(&work, vec![old.clone()]);
        let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&evidence)).unwrap();
        assert_eq!(r.action, Some("START"));
        assert_eq!(r.occupied, 0);
        work.assignments[0].ticket = "QSL-2".into();
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        data.issues[2].state = "Backlog".into();
        let mut canceled = observation();
        canceled.state = WorkerState::Stopped;
        for w in [old, canceled, observation()] {
            if w.state == WorkerState::Completed && w.state_changed_at == Some(4995) {
                work.scope.as_mut().unwrap().set_at_ms = NOW - 10_000;
            }
            let native = native::fixture(&work, vec![w]);
            let r =
                evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
            assert_eq!(r.status, "UNKNOWN");
            assert!(r.action.is_none());
            assert_eq!(r.completed, 1);
        }
    }

    #[test]
    #[trace("FR-057-AC-11", "FR-057-AC-8")]
    fn unresolved_worker_suppresses_its_ticket_and_starts_but_not_independent_review() {
        let (mut program, mut work, mut data) = fixture();
        program.lanes[0].slots = Some(4);
        let mut pane = assignment("missing", "QSL-3");
        pane.pane = Some("separate".into());
        pane.session = Some("other".into());
        work.assignments = vec![assignment("review", "QSL-2"), pane];
        data.issues[1].state_type = crate::WorkflowStateType::Started;
        let native = native::fixture(&work, vec![observation()]);
        let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
        assert_eq!(r.action, Some("CHECK_REVIEW"));
        assert_eq!(r.next.as_deref(), Some("QSL-2"));
        assert_eq!(r.worker_reconciliation.len(), 2);
        assert!(r.gaps[0].contains("QSL-3"));
        work.assignments[1].ticket = "QSL-2".into();
        let r = evaluate_with_workers(LANE, &program, &work, &data, NOW, Some(&native)).unwrap();
        assert_eq!(r.status, "UNKNOWN");
        assert!(r.next.is_none());
    }
}
