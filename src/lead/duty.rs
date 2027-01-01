// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Select one verification prompt. A recommendation never authorizes a merge,
//! change of ownership, review verdict or deletion.
use super::{REPORT_AGE_MS, Report, evidence::Pulls};
use crate::program_review::{DutyBinding, DutyRole, LaneRef, ProgramScope};
use crate::{Issue, PullRequestStatus, WorkflowStateType, WorkspaceSnapshot};
use ix_trace_rs::implements;
use relay_work_wire::{AssignmentStatus, Snapshot};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone)]
pub(super) struct Task {
    pub(super) ticket: String,
    pub(super) action: &'static str,
    pub(super) subject: String,
}

impl Report {
    #[implements("FR-057-AC-3", "FR-057-AC-5")]
    pub(super) fn reason(&self) -> String {
        let instruction = match self.action {
            Some("START") => "Check overlap and dispatch if still eligible",
            Some("CHECK_REVIEW") => {
                "Verify the returned review and post the result on the ticket if outstanding"
            }
            Some("RESOLVE_FINDINGS") => "Check the current head and resolve outstanding findings",
            Some("CHECK_BUILD") => "Investigate the reported failure and resume when safe",
            Some("RECONCILE_PR") => "Reconcile the tracker state for the exact linked pull request",
            Some("SCOPE_PR") => "Choose and record the exact pull request scope before proceeding",
            Some("CHECK_MERGE") => {
                "Check the independent review, targeted tests and current head before proceeding with the normal merge process"
            }
            Some("CHECK_CLEANUP") => "Verify remaining acceptance and cleanup duties after merge",
            Some("CONTINUE_TICKET") => {
                "Advance the remaining acceptance work on the assigned ticket"
            }
            Some("REVIEW") => "Verify and handle the requested independent review",
            Some("CODE") => "Advance the requested implementation and verify its required checks",
            Some("RESUME_BATCH") => "Recheck the assigned batch and advance its next ready item",
            Some("CHECK_WORK") => "Check the returned work and resume the next unfinished step",
            _ => "Check the requested output",
        };
        format!(
            "Assigned scope has {} remaining. {} {} {}. {}. Verify ownership and current evidence first. Preserve scope.",
            self.remaining,
            self.role,
            self.next.as_deref().unwrap_or_default(),
            self.subject.as_deref().unwrap_or_default(),
            instruction
        )
    }
}

#[implements("FR-057-AC-5", "FR-057-AC-12")]
fn workers(issue: &Issue, work: &Snapshot, now: i64, since: i64) -> Vec<Task> {
    // One finished sibling cannot erase the pending disposition of another.
    // Signatures are digested and deduplicated after alias normalization.
    let mut results: Vec<_> = work
        .assignments
        .iter()
        .filter(|w| {
            w.ticket.eq_ignore_ascii_case(&issue.identifier)
                && w.reported_at_ms >= since
                && super::fresh_ms(now, w.reported_at_ms, REPORT_AGE_MS)
        })
        .collect();
    results.sort_by_key(|w| std::cmp::Reverse((w.reported_at_ms, &w.agent_id)));
    let mut seen = BTreeSet::new();
    results
        .into_iter()
        .filter_map(|w| {
            if !seen.insert(&w.agent_id) {
                return None;
            }
            let action = match (w.role.as_str(), w.status) {
                ("reviewer", AssignmentStatus::Done) => "CHECK_REVIEW",
                ("build" | "builder", AssignmentStatus::Failed) => "CHECK_BUILD",
                (
                    "coder" | "reviewer" | "build" | "builder" | "worker",
                    AssignmentStatus::Done | AssignmentStatus::Failed,
                ) => "CHECK_WORK",
                _ => return None,
            };
            let identity = format!("{:x}", Sha256::digest(w.agent_id.as_bytes()));
            Some(Task {
                ticket: issue.identifier.to_ascii_uppercase(),
                action,
                subject: format!("worker-{}-{}-{:?}", &identity[..16], w.role, w.status),
            })
        })
        .collect()
}

#[implements("FR-057-AC-5", "FR-057-AC-6")]
fn pull_task(
    issue: &Issue,
    pr: &crate::PullRequestFact,
    pulls: &Pulls,
    now: i64,
) -> Result<Option<Task>, &'static str> {
    let fact = pulls
        .get(&pr.url)
        .filter(|p| p.fresh(now))
        .ok_or("missing or stale GitHub head")?;
    let subject = format!("{}@{}", pr.url, fact.head);
    if !tracker_github_agrees(pr, fact) {
        if issue.state_type != WorkflowStateType::Started {
            return Err("conflicting tracker and GitHub states");
        }
        return Ok(Some(Task {
            ticket: issue.identifier.to_ascii_uppercase(),
            action: "RECONCILE_PR",
            subject,
        }));
    }
    let action = match (pr.status, fact.state.as_str()) {
        (PullRequestStatus::Merged, "MERGED") => "CHECK_CLEANUP",
        (PullRequestStatus::Closed, "CLOSED") => return Ok(None),
        (PullRequestStatus::Open | PullRequestStatus::Draft, "OPEN")
            if issue.state_type == WorkflowStateType::Started =>
        {
            if fact.review.as_deref() == Some("CHANGES_REQUESTED") {
                "RESOLVE_FINDINGS"
            } else if matches!(fact.checks.as_deref(), Some("FAILURE" | "ERROR")) {
                "CHECK_BUILD"
            } else if !fact.draft
                && !pr.draft
                && fact.mergeable == "MERGEABLE"
                && fact.review.as_deref() == Some("APPROVED")
                && fact.checks.as_deref() == Some("SUCCESS")
            {
                "CHECK_MERGE"
            } else {
                return Ok(None);
            }
        }
        _ => return Err("conflicting tracker and GitHub states"),
    };
    Ok(Some(Task {
        ticket: issue.identifier.to_ascii_uppercase(),
        action,
        subject: format!("{}@{}", pr.url, fact.head),
    }))
}

fn tracker_github_agrees(pr: &crate::PullRequestFact, fact: &super::evidence::Pull) -> bool {
    match (pr.status, fact.state.as_str()) {
        (PullRequestStatus::Merged, "MERGED") | (PullRequestStatus::Closed, "CLOSED") => {
            pr.draft == fact.draft
        }
        (PullRequestStatus::Open, "OPEN") => pr.draft == fact.draft,
        (PullRequestStatus::Draft, "OPEN") => pr.draft && fact.draft,
        _ => false,
    }
}

enum LinkedPrResult {
    NoDuty,
    Duty(Task),
    OpenWithoutDuty,
    TicketContinuation,
}

#[implements("FR-057-AC-7")]
fn service(
    issue: &Issue,
    binding: &DutyBinding,
    pulls: &Pulls,
    now: i64,
) -> Result<Option<Task>, &'static str> {
    let Some(request) = &binding.request else {
        return Ok(None);
    };
    let mut subject = format!("{}#{}", binding.domain, request.id);
    if request.pr.is_none() && !issue.pull_requests.is_empty() {
        return Err("request must identify a linked PR");
    }
    if let Some(number) = request.pr {
        let url = format!("https://github.com/{}/pull/{number}", binding.domain);
        let mut matches = issue
            .pull_requests
            .iter()
            .filter(|p| p.url == url && p.number == number);
        let Some(pr) = matches.next() else {
            return Err("request PR missing");
        };
        if matches.next().is_some() {
            return Err("ambiguous request PR");
        }
        if binding.role == DutyRole::CodeLead {
            let mut duty = pull_task(issue, pr, pulls, now)?;
            if let Some(task) = &mut duty {
                task.subject.push_str(&format!(":{}", request.id))
            }
            return Ok(duty);
        }
        let fact = pulls
            .get(&url)
            .filter(|p| p.fresh(now))
            .ok_or("missing request head")?;
        let ready = pr.status == PullRequestStatus::Open && !pr.draft && !fact.draft;
        let coding_draft = binding.role == DutyRole::Coder
            && matches!(
                pr.status,
                PullRequestStatus::Open | PullRequestStatus::Draft
            )
            && pr.draft
            && fact.draft;
        if fact.state != "OPEN" || !(ready || coding_draft) {
            return Err("request PR is not open and ready");
        }
        subject = format!("{url}@{}:{}", fact.head, request.id);
    }
    if issue.state_type != WorkflowStateType::Started {
        return Err("request needs a started ticket");
    }
    let action = match binding.role {
        DutyRole::Integrator => "RESUME_BATCH",
        DutyRole::Reviewer => "REVIEW",
        DutyRole::Coder => "CODE",
        DutyRole::Specialist => "SERVICE",
        DutyRole::CodeLead => "CHECK_WORK",
    };
    Ok(Some(Task {
        ticket: request.ticket.to_ascii_uppercase(),
        action,
        subject,
    }))
}

fn all_merged(issue: &Issue) -> bool {
    !issue.pull_requests.is_empty()
        && issue
            .pull_requests
            .iter()
            .all(|pr| pr.status == PullRequestStatus::Merged)
}

/// Classify linked PRs without acting on an unresolved tracker/GitHub disagreement.
#[implements("FR-057-AC-6", "FR-057-AC-15")]
fn sole_open_pr(issue: &Issue, pulls: &Pulls, now: i64) -> Result<LinkedPrResult, &'static str> {
    if issue.state_type != WorkflowStateType::Started {
        return Err("multiple PRs require a scoped request");
    }
    let mut seen = BTreeSet::new();
    let mut current = Vec::new();
    for pr in &issue.pull_requests {
        let suffix = format!("/{}/pull/{}", pr.repo, pr.number);
        if pr.number == 0
            || !pr.url.ends_with(&suffix)
            || crate::fleet::github::parse_pull_request_url(&pr.url).is_err()
            || !seen.insert(pr.url.to_ascii_lowercase())
        {
            return Err("duplicate or conflicting PR links");
        }
        let fact = pulls.get(&pr.url).filter(|p| p.fresh(now));
        if matches!(
            pr.status,
            PullRequestStatus::Closed | PullRequestStatus::Merged
        ) {
            if let Some(fact) = fact.filter(|fact| !tracker_github_agrees(pr, fact)) {
                current.push((pr, fact));
            }
            continue;
        }
        let fact = fact.ok_or("missing or stale GitHub head")?;
        current.push((pr, fact));
    }
    // Linear normalizes PR facts to one per URL. The original attachment
    // list still exposes duplicates and links without a matching PR fact.
    for url in &issue.attachment_urls {
        let key = url.to_ascii_lowercase();
        if key.starts_with("https://github.com/") && key.contains("/pull/") && !seen.remove(&key) {
            return Err("duplicate or unverified PR attachment");
        }
    }
    let mut open: Vec<_> = current
        .iter()
        .filter(|(_, fact)| fact.state == "OPEN")
        .map(|(pr, fact)| (*pr, *fact))
        .collect();
    let disagreement = current
        .iter()
        .find(|(pr, fact)| !tracker_github_agrees(pr, fact));
    if let Some((pr, fact)) = disagreement {
        return Ok(LinkedPrResult::Duty(Task {
            ticket: issue.identifier.to_ascii_uppercase(),
            action: "RECONCILE_PR",
            subject: format!("{}@{}", pr.url, fact.head),
        }));
    }
    if all_merged(issue) {
        return if !seen.is_empty() || issue.pull_requests.iter().any(|pr| pr.draft) {
            Err("missing or conflicting merged PR attachments")
        } else {
            Ok(LinkedPrResult::TicketContinuation)
        };
    }
    if open.len() > 1 {
        open.sort_by_key(|(pr, fact)| format!("{}@{}", pr.url, fact.head));
        let subject = open
            .iter()
            .map(|(pr, fact)| format!("{}@{}", pr.url, fact.head))
            .collect::<Vec<_>>()
            .join(", ");
        return Ok(LinkedPrResult::Duty(Task {
            ticket: issue.identifier.to_ascii_uppercase(),
            action: "SCOPE_PR",
            subject,
        }));
    }
    let Some((pr, _)) = open.first().copied() else {
        return Ok(LinkedPrResult::NoDuty);
    };
    if pr.draft {
        return Ok(LinkedPrResult::NoDuty);
    }
    Ok(match pull_task(issue, pr, pulls, now)? {
        Some(task) => LinkedPrResult::Duty(task),
        None => LinkedPrResult::OpenWithoutDuty,
    })
}

#[implements("FR-057-AC-6", "FR-057-AC-15")]
fn open_among_history(
    program: &ProgramScope,
    issue: &Issue,
    pulls: &Pulls,
    now: i64,
) -> Result<Option<Task>, &'static str> {
    match sole_open_pr(issue, pulls, now)? {
        LinkedPrResult::NoDuty => Ok(None),
        LinkedPrResult::Duty(task) => Ok(Some(task)),
        LinkedPrResult::OpenWithoutDuty => Err("open PR has no confirmed next duty"),
        LinkedPrResult::TicketContinuation => {
            if !issue.pull_requests.iter().all(|pr| {
                program.repos.iter().any(|repo| {
                    pr.url == format!("https://github.com/{}/pull/{}", repo.name, pr.number)
                })
            }) {
                return Err("merged PR attachment outside the registered repositories");
            }
            let ticket = issue.identifier.to_ascii_uppercase();
            Ok(Some(Task {
                subject: format!("linear:{ticket}"),
                ticket,
                action: "CONTINUE_TICKET",
            }))
        }
    }
}

fn project_active(issue: &Issue, snapshot: &WorkspaceSnapshot) -> bool {
    snapshot.projects.iter().any(|project| {
        Some(&project.id) == issue.project_id.as_ref() && project.status == "Started"
    })
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
pub(super) fn codex_wake_tickets(
    report: &Report,
    entry: &LaneRef,
    snapshot: &WorkspaceSnapshot,
    pulls: &Pulls,
    now: i64,
) -> BTreeSet<String> {
    report
        .builds
        .iter()
        .flatten()
        .map(|build| build.ticket.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|ticket| codex_ticket_current(report, entry, snapshot, pulls, now, ticket))
        .map(str::to_owned)
        .collect()
}

/// Build wakes use only authenticated current lane scope and native binding;
/// tracker/PR duties remain exclusive to the ordinary fresh evaluation.
#[implements("FR-058-AC-2", "FR-062-AC-2")]
pub(super) fn build_wake_tickets(report: &Report, entry: &LaneRef) -> BTreeSet<String> {
    report
        .builds
        .iter()
        .flatten()
        .filter(|build| build_wake_ticket_current(report, entry, &build.ticket))
        .map(|build| build.ticket.to_ascii_uppercase())
        .collect()
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
pub(super) fn build_wake_ticket_current(report: &Report, entry: &LaneRef, ticket: &str) -> bool {
    if !report.native_complete
        || report.binding.kind != "codex"
        || !entry.address.eq_ignore_ascii_case(&report.lane)
        || !report.binding.address.eq_ignore_ascii_case(&report.lane)
        || !report
            .assigned
            .iter()
            .any(|assigned| assigned.eq_ignore_ascii_case(ticket))
    {
        return false;
    }
    match &entry.binding {
        Some(binding) => binding.request.as_ref().is_some_and(|request| {
            request.ticket.eq_ignore_ascii_case(ticket)
                && request.scope_set_at_ms == report.scope_set_at_ms
        }),
        None => true,
    }
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
pub(super) fn codex_ticket_current(
    report: &Report,
    entry: &LaneRef,
    snapshot: &WorkspaceSnapshot,
    pulls: &Pulls,
    now: i64,
    ticket: &str,
) -> bool {
    let Some(issue) = snapshot
        .issues
        .iter()
        .find(|issue| issue.identifier.eq_ignore_ascii_case(ticket))
    else {
        return false;
    };
    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    if !report.assigned.iter().any(|id| id == ticket)
        || issue.state_type != WorkflowStateType::Started
        || !issue.attachments_complete
        || !project_active(issue, snapshot)
        || !crate::unresolved_blockers(issue, &issues).is_ok_and(|blockers| blockers.is_empty())
    {
        return false;
    }
    if let Some(binding) = &entry.binding {
        return binding.request.as_ref().is_some_and(|request| {
            request.ticket.eq_ignore_ascii_case(ticket)
                && request.scope_set_at_ms == report.scope_set_at_ms
                && service(issue, binding, pulls, now).is_ok_and(|task| {
                    task.is_none_or(|task| !matches!(task.action, "RECONCILE_PR" | "SCOPE_PR"))
                })
        });
    }
    match issue.pull_requests.as_slice() {
        [] => true,
        [pr] => pull_task(issue, pr, pulls, now).is_ok_and(|task| {
            task.is_none_or(|task| !matches!(task.action, "RECONCILE_PR" | "SCOPE_PR"))
        }),
        _ => sole_open_pr(issue, pulls, now).is_ok_and(|result| match result {
            LinkedPrResult::NoDuty | LinkedPrResult::TicketContinuation => false,
            LinkedPrResult::OpenWithoutDuty => true,
            LinkedPrResult::Duty(task) => !matches!(task.action, "RECONCILE_PR" | "SCOPE_PR"),
        }),
    }
}

#[implements(
    "FR-057-AC-5",
    "FR-057-AC-6",
    "FR-057-AC-12",
    "FR-057-AC-15",
    "FR-064-AC-1"
)]
fn delivery(
    program: &ProgramScope,
    issue: &Issue,
    work: &Snapshot,
    pulls: &Pulls,
    now: i64,
    since: i64,
    mut tasks: Vec<Task>,
) -> Result<Vec<Task>, &'static str> {
    if issue.pull_requests.len() > 1
        || (issue.state_type == WorkflowStateType::Started && all_merged(issue))
    {
        return open_among_history(program, issue, pulls, now)
            .map(|task| task.into_iter().collect());
    }
    if let Some(pr) = issue.pull_requests.first()
        && let Some(task) = pull_task(issue, pr, pulls, now)?
    {
        if tasks.is_empty() {
            return Ok(vec![task]);
        }
        if !tasks
            .iter()
            .any(|t| t.action == task.action && t.subject == task.subject)
        {
            tasks.push(task);
        }
    }
    if issue.state_type == WorkflowStateType::Started {
        let mut finished = workers(issue, work, now, since);
        if let Some(pr) = issue.pull_requests.first() {
            for task in &mut finished {
                task.subject = format!("{}@{}:{}", pr.url, pulls[&pr.url].head, task.subject);
            }
        }
        tasks.extend(finished);
        if !tasks.is_empty() {
            return Ok(tasks);
        }
        return Err("started ticket has no confirmed next duty");
    }
    Ok(Vec::new())
}

#[implements(
    "FR-057-AC-5",
    "FR-057-AC-6",
    "FR-057-AC-7",
    "FR-057-AC-13",
    "FR-057-AC-14",
    "FR-062-AC-2",
    "FR-064-AC-3"
)]
pub(super) fn collect(
    report: &mut Report,
    program: &ProgramScope,
    entry: &LaneRef,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    executing: &BTreeSet<String>,
    (pulls, records): (&Pulls, &super::reviews::Records),
    now: i64,
) {
    let issues: HashMap<_, _> = snapshot.issues.iter().map(|i| (&i.id, i)).collect();
    let mut order = &report.assigned[..];
    if let Some(binding) = &entry.binding {
        let Some(request) = binding.request.as_ref() else {
            return;
        };
        let Some(ticket) = report.assigned.iter().find(|id| {
            id.eq_ignore_ascii_case(&request.ticket)
                && request.scope_set_at_ms == report.scope_set_at_ms
        }) else {
            report.gaps.push("foreign or superseded request".into());
            return;
        };
        order = std::slice::from_ref(ticket);
    }
    for id in order {
        if executing.contains(id) {
            continue;
        }
        let Some(issue) = snapshot
            .issues
            .iter()
            .find(|i| i.identifier.eq_ignore_ascii_case(id))
        else {
            continue;
        };
        if matches!(
            issue.state_type,
            WorkflowStateType::Canceled | WorkflowStateType::Duplicate
        ) {
            continue;
        }
        let since = report.epochs.since(id, report.scope_set_at_ms);
        if entry.binding.is_none() && !super::evidence::relevant(issue, since, now) {
            continue;
        }
        let active = project_active(issue, snapshot);
        let blockers = crate::unresolved_blockers(issue, &issues);
        if !active || !blockers.as_ref().is_ok_and(|ids| ids.is_empty()) {
            if entry.binding.is_some() {
                if active
                    && crate::model::issue_is_open(issue)
                    && let Ok(ids) = blockers
                    && ids.iter().all(|ticket| {
                        crate::work_scope::is_ticket_identifier(ticket)
                            && !report
                                .assigned
                                .iter()
                                .any(|id| id.eq_ignore_ascii_case(ticket))
                    })
                {
                    report.blockers.extend(ids);
                    report.dependency_held_request = Some(id.clone());
                } else {
                    report
                        .gaps
                        .push(format!("{id}: paused project or unresolved dependencies"));
                }
            }
            continue;
        }
        let candidate = if !issue.attachments_complete {
            Err("incomplete PR links")
        } else if let Some(binding) = &entry.binding {
            if program.lifecycle.is_some() && binding.role == DutyRole::Integrator {
                Err("M43/M44 original delivery disposition required")
            } else {
                records.task(issue, entry).unwrap_or_else(|| {
                    service(issue, binding, pulls, now).map(|task| task.into_iter().collect())
                })
            }
        } else if issue.state_type == WorkflowStateType::Started
            && issue.pull_requests.is_empty()
            && let Some(task) = super::sources::disposition(report, id)
        {
            let mut tasks = workers(issue, work, now, since);
            tasks.push(task);
            Ok(tasks)
        } else {
            records
                .task(issue, entry)
                .unwrap_or_else(|| Ok(Vec::new()))
                .and_then(|tasks| delivery(program, issue, work, pulls, now, since, tasks))
        };
        match candidate {
            Ok(tasks) => report.pending.extend(tasks),
            Err(reason) => report.gaps.push(format!("{id}: {reason}")),
        }
    }
}
