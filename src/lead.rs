// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A single-lane, opt-in Stop guard. No tracker refresh or fleet classification.

use crate::program_registry::{connect_within, fetch};
use crate::program_review::ProgramScope;
use crate::{LinearGraphQlSource, NextStep, ReadService, WorkflowStateType, WorkspaceSnapshot};
use ix_trace_rs::implements;
use relay_work_wire::{AssignmentStatus, ScopeRefKind, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const STOP_TIMEOUT: Duration = Duration::from_secs(4);
const CHECK_TIMEOUT: Duration = Duration::from_secs(12);
const REPORT_AGE_MS: i64 = 30 * 60 * 1000;

/// Lead checks are scoped by explicit program and lane.
#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Report cached assignment progress and the next coding start as JSON.
    Check(Target),
    /// Read a main Stop event on stdin. Observe only unless --enforce is present.
    Stop {
        #[command(flatten)]
        target: Target,
        /// Permit one continuation per ordered assignment and eligible ticket.
        #[arg(long)]
        enforce: bool,
    },
}

/// Exact target. Only configure Stop on a delivery lane.
#[derive(Debug, clap::Args)]
pub struct Target {
    /// Registered program.
    #[arg(long)]
    program: String,
    /// Full server:workspace:tab address.
    #[arg(long)]
    lane: String,
}

#[derive(Deserialize)]
struct Event {
    hook_event_name: String,
    stop_hook_active: bool,
    session_id: String,
    agent_id: Option<String>,
}

impl Event {
    #[implements("FR-057-AC-3")]
    fn main_stop(&self) -> bool {
        self.hook_event_name == "Stop"
            && !self.stop_hook_active
            && self.agent_id.is_none()
            && !self.session_id.trim().is_empty()
    }

    #[implements("FR-057-AC-2")]
    fn owns(&self, work: &Snapshot, pane: &str) -> bool {
        self.main_stop()
            && work.binding.session == self.session_id
            && !pane.is_empty()
            && work.binding.pane == pane
    }
}

#[derive(Debug, Serialize)]
struct Report {
    program: String,
    lane: String,
    assigned: Vec<String>,
    scope_set_at_ms: i64,
    completed: usize,
    canceled: usize,
    remaining: usize,
    occupied: usize,
    slots: u32,
    next: Option<String>,
    status: &'static str,
}

#[implements("FR-057-AC-1", "FR-057-AC-2")]
fn evaluate(
    lane: &str,
    program: &ProgramScope,
    work: &Snapshot,
    snapshot: &WorkspaceSnapshot,
    now: i64,
) -> Result<Report, &'static str> {
    let mut roster = program
        .lanes
        .iter()
        .filter(|entry| entry.address.eq_ignore_ascii_case(lane));
    let entry = roster.next().ok_or("unregistered lane")?;
    if roster.next().is_some()
        || work.version != 3
        || !work.binding.address.eq_ignore_ascii_case(lane)
        || work.binding.session.trim().is_empty()
        || work.binding.process_id == 0
    {
        return Err("ambiguous or conflicting session");
    }
    if !(0..=10_000).contains(&now.saturating_sub(work.observed_at_ms))
        || !(0..=crate::CACHE_TTL_SECONDS)
            .contains(&(now / 1000).saturating_sub(snapshot.fetched_at))
    {
        return Err("stale or future snapshot");
    }
    let scope = work.scope.as_ref().ok_or("missing assignment")?;
    if scope.set_at_ms <= 0 || scope.set_at_ms > work.observed_at_ms {
        return Err("invalid assignment timestamp");
    }
    if scope.refs.is_empty()
        || scope.refs.iter().any(|item| {
            item.kind != ScopeRefKind::Ticket || !crate::work_scope::is_ticket_identifier(&item.id)
        })
    {
        return Err("explicit delivery tickets required");
    }
    let assigned: Vec<_> = scope
        .refs
        .iter()
        .map(|item| item.id.to_ascii_uppercase())
        .collect();
    let ids: BTreeSet<_> = assigned.iter().cloned().collect();
    let members = program
        .scope
        .as_ref()
        .ok_or("missing program scope")?
        .members(snapshot);
    if ids.len() != assigned.len() || !ids.is_subset(&members) {
        return Err("duplicate, missing or foreign tickets");
    }
    let mut completed = 0;
    let mut canceled = 0;
    let mut active = BTreeSet::new();
    let mut seen = BTreeSet::new();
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
            WorkflowStateType::Completed => completed += 1,
            WorkflowStateType::Canceled | WorkflowStateType::Duplicate => canceled += 1,
            WorkflowStateType::Started => {
                active.insert(ticket);
            }
            _ => {}
        }
    }
    for worker in &work.assignments {
        if matches!(
            worker.status,
            AssignmentStatus::Running | AssignmentStatus::Waiting
        ) {
            let ticket = worker.ticket.to_ascii_uppercase();
            if !ids.contains(&ticket)
                || !(0..=REPORT_AGE_MS).contains(&now.saturating_sub(worker.reported_at_ms))
                || !snapshot.issues.iter().any(|i| {
                    i.identifier.eq_ignore_ascii_case(&ticket) && crate::model::issue_is_open(i)
                })
            {
                return Err("stale or conflicting worker report");
            }
            active.insert(ticket);
        }
    }
    let slots = entry.slots.unwrap_or(1);
    let mut report = Report {
        program: program.program.clone(),
        lane: entry.address.clone(),
        remaining: assigned.len() - completed - canceled,
        scope_set_at_ms: scope.set_at_ms,
        assigned,
        completed,
        canceled,
        occupied: active.len(),
        slots,
        next: None,
        status: "NO_START",
    };
    if work.paused.is_some() {
        report.status = "PAUSED";
    } else if report.occupied >= slots as usize {
        report.status = "FULL";
    } else {
        let ready = crate::ready_queue_for(snapshot, |issue| {
            ids.contains(&issue.identifier.to_ascii_uppercase())
                && !active.contains(&issue.identifier.to_ascii_uppercase())
                && issue.state_type == WorkflowStateType::Unstarted
                && issue.attachments_complete
                && issue.pull_requests.is_empty()
                && issue.attachment_urls.is_empty()
        })
        .map_err(|_| "unavailable readiness evidence")?;
        report.next = report
            .assigned
            .iter()
            .find(|id| {
                ready.iter().any(|row| {
                    row.next_step == NextStep::Coding && row.identifier.eq_ignore_ascii_case(id)
                })
            })
            .cloned();
        if report.next.is_some() {
            report.status = "CONTINUE";
        }
    }
    Ok(report)
}

#[implements("FR-057-AC-2")]
fn read_work(target: &Target, event: Option<&Event>) -> Result<Snapshot, &'static str> {
    let mut command = std::process::Command::new("agent-msg");
    command.arg("work");
    if event.is_none() {
        command.args(["--lead", &target.lane]);
    }
    command.arg("snapshot");
    let output = crate::agents::run_with_output_limit(
        &mut command,
        None,
        if event.is_some() {
            Duration::from_secs(2)
        } else {
            Duration::from_secs(10)
        },
        1024 * 1024,
    )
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

#[implements("FR-057-AC-2", "FR-057-AC-3")]
fn inspect(target: &Target, stop: bool) -> Result<Report, &'static str> {
    let event = if stop {
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(1_048_577)
            .read_to_end(&mut bytes)
            .map_err(|_| "stdin unavailable")?;
        if bytes.len() > 1_048_576 {
            return Err("input too large");
        }
        let event: Event = serde_json::from_slice(&bytes).map_err(|_| "invalid hook input")?;
        if !event.main_stop() {
            return Err("ineligible event");
        }
        Some(event)
    } else {
        None
    };
    let mut relay = connect_within(Duration::from_secs(1)).map_err(|_| "relay unavailable")?;
    let program = fetch(&mut relay, &target.program).map_err(|_| "program unavailable")?;
    let snapshot = LinearGraphQlSource::from_env()
        .and_then(ReadService::open_default)
        .and_then(|service| service.cached_workspace_snapshot())
        .map_err(|_| "tracker cache unavailable")?
        .ok_or("empty tracker cache")?;
    let work = read_work(target, event.as_ref())?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "invalid clock")?;
    evaluate(
        &target.lane,
        program.scope(),
        &work,
        &snapshot,
        i64::try_from(now.as_millis()).map_err(|_| "invalid clock")?,
    )
}

#[implements("FR-057-AC-4")]
fn claim(directory: &Path, report: &Report, ticket: &str) -> std::io::Result<bool> {
    let key = serde_json::to_vec(&(
        &report.program,
        report.lane.to_lowercase(),
        &report.assigned,
        report.scope_set_at_ms,
        ticket,
    ))?;
    let name = format!("{:x}", Sha256::digest(key));
    std::fs::create_dir_all(directory)?;
    match std::fs::File::create_new(directory.join(name)) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    }
}

#[implements("FR-057-AC-3", "FR-057-AC-4")]
fn response(report: &Report, enforce: bool, directory: &Path) -> Value {
    if enforce
        && let Some(ticket) = &report.next
        && claim(directory, report, ticket).unwrap_or(false)
    {
        return json!({"decision":"block", "reason":format!(
            "Assigned scope has {} remaining. Check ownership and overlap for {ticket} and dispatch it if still eligible. Preserve the existing assignment.", report.remaining
        )});
    }
    json!({})
}

/// Keep Stop bounded even if a cache, credential helper or stdin stalls.
#[implements("FR-057-AC-1", "FR-057-AC-3")]
pub fn run(command: Command) -> ExitCode {
    let (target, stop, enforce) = match command {
        Command::Check(target) => (target, false, false),
        Command::Stop { target, enforce } => (target, true, enforce),
    };
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = sender.send(inspect(&target, stop));
    });
    let result = receiver
        .recv_timeout(if stop { STOP_TIMEOUT } else { CHECK_TIMEOUT })
        .unwrap_or(Err("guard deadline"));
    if stop {
        let mut output = json!({});
        if let Err(reason) = &result {
            eprintln!("{}", json!({"status":"UNKNOWN","reason":reason}));
        }
        if let Ok(report) = result {
            if !enforce {
                eprintln!("{}", json!(report));
            } else if let Ok(path) = crate::fleet::ledger::default_path() {
                let directory = path.with_file_name("lead-claims");
                if directory.is_absolute()
                    && crate::state_path::resolve_links(&directory)
                        .and_then(|resolved| crate::state_path::forbidden_git(&resolved))
                        .is_ok_and(|repo| repo.is_none())
                {
                    output = response(&report, enforce, &directory);
                }
            }
        }
        println!("{output}");
        ExitCode::SUCCESS
    } else {
        match result {
            Ok(report) => {
                println!("{}", json!(report));
                ExitCode::SUCCESS
            }
            Err(reason) => {
                println!("{}", json!({"status":"UNKNOWN","reason":reason}));
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(test)]
mod tests;
