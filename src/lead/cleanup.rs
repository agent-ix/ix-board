// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A verified deferral of one in-use ix-build target after merged-ticket cleanup.

use std::{
    path::Path,
    process::{Command, ExitCode},
    time::Duration,
};

use ix_trace_rs::implements;
use relay_work_wire::{ScopeRefKind, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::{Report, Target, fresh_ms, inspect_with_native, sources::journal};
use crate::{WorkspaceSnapshot, program_review::ProgramScope, work_scope::now_ms};

const PREVIEW_AGE_MS: i64 = 20_000;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(flatten)]
    target: Target,
    #[arg(long)]
    ticket: String,
    /// Exact merged GitHub pull request URL.
    #[arg(long)]
    pr: String,
    /// Full merged pull request head.
    #[arg(long)]
    head: String,
    /// Exact canonical ix-build target to retain.
    #[arg(long)]
    target_path: String,
    /// Attest that the worktree, branch and other cleanup obligations are already resolved.
    #[arg(long)]
    other_cleanup_done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Duty {
    program: String,
    program_revision: u64,
    lane: String,
    assigned: Vec<String>,
    scope_set_at_ms: i64,
    ticket_epoch_ms: i64,
    ticket: String,
    subject: String,
}

impl Duty {
    fn current(report: &Report, ticket: &str, action: &str, subject: &str) -> Option<Self> {
        (action == "CHECK_CLEANUP"
            && report.role == "code-lead"
            && report.native_complete
            && report.program_revision > 0
            && report.completed_tickets.contains(ticket))
        .then(|| Self {
            program: report.program.clone(),
            program_revision: report.program_revision,
            lane: report.lane.to_ascii_lowercase(),
            assigned: report.assigned.clone(),
            scope_set_at_ms: report.scope_set_at_ms,
            ticket_epoch_ms: report.epochs.since(ticket, report.scope_set_at_ms),
            ticket: ticket.into(),
            subject: subject.into(),
        })
    }

    fn id(&self) -> Result<String, &'static str> {
        let key = serde_json::to_vec(&("cleanup-deferral-v1", self))
            .map_err(|_| "cleanup deferral identity unavailable")?;
        Ok(format!("{:x}", Sha256::digest(key)))
    }

    fn matches(&self, ticket: &str, action: &str, subject: Option<&str>) -> bool {
        action == "CHECK_CLEANUP" && self.ticket == ticket && subject == Some(self.subject.as_str())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Disposition {
    DoneWithDeferral,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Reason {
    TargetInUse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    duty: Duty,
    disposition: Disposition,
    reason: Reason,
    target: String,
    other_cleanup_done: bool,
    observed_at_ms: i64,
    actor_session: String,
}

impl Receipt {
    fn permits(&self, duty: &Duty, now: i64) -> bool {
        &self.duty == duty
            && self.other_cleanup_done
            && !self.actor_session.is_empty()
            && valid_path(&self.target)
            && self.observed_at_ms >= duty.scope_set_at_ms
            && fresh_ms(now, self.observed_at_ms, super::REPORT_AGE_MS)
    }
}

fn duties(report: &Report) -> impl Iterator<Item = Duty> + '_ {
    report
        .next
        .as_deref()
        .zip(report.action)
        .zip(report.subject.as_deref())
        .map(|((ticket, action), subject)| (ticket, action, subject))
        .into_iter()
        .chain(
            report
                .pending
                .iter()
                .map(|task| (task.ticket.as_str(), task.action, task.subject.as_str())),
        )
        .filter_map(|(ticket, action, subject)| Duty::current(report, ticket, action, subject))
}

fn receipt_key(prefix: &str, id: &str) -> String {
    format!("{prefix}board:lead:cleanup-deferral:v1:{id}")
}

#[implements("FR-057-AC-6")]
pub(super) fn apply(
    report: &mut Report,
    program: &ProgramScope,
    snapshot: &WorkspaceSnapshot,
    has_native: bool,
    now: i64,
) {
    let keyed: Vec<_> = duties(report)
        .filter_map(|duty| duty.id().ok().map(|id| (duty, id)))
        .collect();
    if keyed.is_empty() {
        return;
    }
    let Some((prefix, mut connection)) = journal::connect() else {
        return;
    };
    let keys: Vec<_> = keyed
        .iter()
        .map(|(_, id)| receipt_key(&prefix, id))
        .collect();
    let values: Vec<Option<String>> = match redis::cmd("MGET").arg(keys).query(&mut connection) {
        Ok(values) => values,
        Err(_) => return,
    };
    let receipts = keyed
        .into_iter()
        .zip(values)
        .filter_map(|((duty, _), value)| {
            let receipt: Receipt = serde_json::from_str(&value?).ok()?;
            receipt.permits(&duty, now).then_some(receipt)
        })
        .collect();
    if apply_receipts(report, receipts) && !report.advance() {
        let bound = program
            .lanes
            .iter()
            .any(|lane| lane.address.eq_ignore_ascii_case(&report.lane) && lane.binding.is_some());
        report.without_duty(bound, has_native, snapshot);
    }
}

fn apply_receipts(report: &mut Report, receipts: Vec<Receipt>) -> bool {
    let matches = |ticket: &str, action: &str, subject: Option<&str>| {
        receipts
            .iter()
            .any(|receipt| receipt.duty.matches(ticket, action, subject))
    };
    report
        .pending
        .retain(|task| !matches(&task.ticket, task.action, Some(&task.subject)));
    let current = report
        .next
        .as_deref()
        .zip(report.action)
        .is_some_and(|(ticket, action)| matches(ticket, action, report.subject.as_deref()));
    if current {
        report.next = None;
        report.action = None;
        report.subject = None;
    }
    report.cleanup_deferrals = receipts;
    current
}

fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 4096
        && Path::new(path).is_absolute()
        && !path.chars().any(char::is_control)
}

fn preview_rows(output: &str) -> Result<Vec<(&str, &str)>, &'static str> {
    if output.trim() == "no attributable target directories" {
        return Ok(Vec::new());
    }
    output
        .lines()
        .map(|line| {
            let (path_and_size, status) = line
                .rsplit_once(' ')
                .ok_or("invalid ix-build preview row")?;
            let (path, bytes) = path_and_size
                .rsplit_once(' ')
                .ok_or("invalid ix-build preview row")?;
            if !valid_path(path)
                || bytes.parse::<u64>().is_err()
                || !matches!(
                    status,
                    "eligible" | "skipped-in-use" | "skipped-ambiguous" | "skipped-unsafe"
                )
            {
                return Err("invalid ix-build preview row");
            }
            Ok((path, status))
        })
        .collect()
}

#[implements("FR-057-AC-6")]
fn verify_target(ticket: &str, owner: &str, selected: &str) -> Result<(), &'static str> {
    let ticket_rows = preview_rows(ticket)?;
    if !matches!(ticket_rows.as_slice(), [(path, "skipped-ambiguous" | "skipped-in-use")] if *path == selected)
    {
        return Err("the ticket preview does not identify just this remaining managed target");
    }
    let owner_rows = preview_rows(owner)?;
    let mut matching = owner_rows.iter().filter(|(path, _)| *path == selected);
    if !matches!(matching.next(), Some((_, "skipped-in-use"))) || matching.next().is_some() {
        return Err("the exact owner preview does not verify this target is in use");
    }
    Ok(())
}

fn preview(selector: &str, value: &str) -> Result<String, &'static str> {
    crate::agents::run_with_output_limit(
        Command::new("ix-build").args(["prune-targets", "--dry-run", selector, value]),
        None,
        Duration::from_secs(10),
        96 * 1024,
    )
    .map_err(|_| "ix-build target preview unavailable")
}

fn record(args: Args) -> Result<Receipt, &'static str> {
    if !args.other_cleanup_done
        || !crate::work_scope::is_ticket_identifier(&args.ticket)
        || crate::fleet::github::parse_pull_request_url(&args.pr).is_err()
        || args.head.len() != 40
        || !args.head.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !valid_path(&args.target_path)
    {
        return Err(
            "exact ticket, merged PR head, canonical target and cleanup attestation required",
        );
    }
    let path = Path::new(&args.target_path);
    if !path.is_dir() || path.canonicalize().ok().as_deref() != Some(path) {
        return Err("target must be a current canonical directory");
    }
    let ticket = args.ticket.to_ascii_uppercase();
    let observed_at_ms = now_ms();
    verify_target(
        &preview("--ticket", &ticket)?,
        &preview("--owner", &args.target.lane)?,
        &args.target_path,
    )?;
    let report = inspect_with_native(&args.target, false, None, None, &mut None, None, &mut None)?;
    if observed_at_ms < report.scope_set_at_ms
        || !fresh_ms(now_ms(), observed_at_ms, PREVIEW_AGE_MS)
    {
        return Err("ix-build target preview expired while checking the assignment");
    }
    if !path.is_dir() || path.canonicalize().ok().as_deref() != Some(path) {
        return Err("the retained target changed during verification");
    }
    let subject = format!("{}@{}", args.pr, args.head.to_ascii_lowercase());
    let matches = |duty: &Duty| {
        duty.ticket == ticket
            && (duty.subject == subject
                || duty
                    .subject
                    .strip_prefix(&subject)
                    .is_some_and(|suffix| suffix.starts_with(':')))
    };
    let mut matching = duties(&report).filter(matches);
    let existing = report
        .cleanup_deferrals
        .iter()
        .find(|receipt| matches(&receipt.duty) && receipt.target == args.target_path);
    let duty = matching
        .next()
        .or_else(|| existing.map(|receipt| receipt.duty.clone()))
        .ok_or("no current cleanup duty for that exact completed ticket and merged head")?;
    if matching.next().is_some() {
        return Err("ambiguous cleanup duty for that completed ticket and merged head");
    }
    let actor = read_actor(&report, &duty)?;
    if !fresh_ms(now_ms(), observed_at_ms, PREVIEW_AGE_MS) {
        return Err("ix-build target preview expired while checking the assignment");
    }
    if let Some(existing) = existing {
        return Ok(existing.clone());
    }
    let id = duty.id()?;
    let receipt = Receipt {
        duty,
        disposition: Disposition::DoneWithDeferral,
        reason: Reason::TargetInUse,
        target: args.target_path,
        other_cleanup_done: true,
        observed_at_ms,
        actor_session: actor.binding.session,
    };
    save(&id, receipt)
}

fn caller_snapshot(
    read: impl FnOnce(&mut Command) -> Result<String, &'static str>,
) -> Result<Snapshot, &'static str> {
    let payload = read(Command::new("agent-msg").args(["work", "snapshot"]))?;
    serde_json::from_str(&payload).map_err(|_| "invalid current caller snapshot")
}

#[implements("FR-057-AC-6")]
fn read_actor(report: &Report, duty: &Duty) -> Result<Snapshot, &'static str> {
    let mut relay = crate::program_registry::connect_within(Duration::from_millis(500))
        .map_err(|_| "cleanup program unavailable")?;
    let program = crate::program_registry::fetch(&mut relay, &duty.program)
        .map_err(|_| "cleanup program unavailable")?;
    if program.revision() != duty.program_revision {
        return Err("cleanup program changed during verification");
    }
    let work = caller_snapshot(|command| {
        crate::agents::run_with_output_limit(command, None, Duration::from_secs(2), 1024 * 1024)
            .map_err(|_| "current caller snapshot unavailable")
    })?;
    let epoch = super::epochs::Epochs::read(&work)
        .zip(work.scope.as_ref())
        .map(|(epochs, scope)| epochs.since(&duty.ticket, scope.set_at_ms));
    verify_actor(report, duty, &work, epoch, now_ms())?;
    Ok(work)
}

fn verify_actor(
    report: &Report,
    duty: &Duty,
    work: &Snapshot,
    epoch: Option<i64>,
    now: i64,
) -> Result<(), &'static str> {
    let scope = work
        .scope
        .as_ref()
        .ok_or("missing current cleanup assignment")?;
    if work.version != 3
        || !fresh_ms(now, work.observed_at_ms, 10_000)
        || work.binding != report.binding
        || !work.binding.address.eq_ignore_ascii_case(&duty.lane)
        || work.paused.is_some()
        || scope.set_at_ms != duty.scope_set_at_ms
        || scope
            .refs
            .iter()
            .any(|reference| reference.kind != ScopeRefKind::Ticket)
        || !scope
            .refs
            .iter()
            .map(|reference| reference.id.to_ascii_uppercase())
            .eq(duty.assigned.iter().cloned())
        || epoch != Some(duty.ticket_epoch_ms)
    {
        return Err("cleanup assignment changed during verification");
    }
    Ok(())
}

fn save(id: &str, receipt: Receipt) -> Result<Receipt, &'static str> {
    let (prefix, mut connection) =
        journal::connect().ok_or("cleanup deferral journal unavailable")?;
    let key = receipt_key(&prefix, id);
    let payload = serde_json::to_string(&receipt).map_err(|_| "invalid cleanup deferral")?;
    let stored: Option<String> = redis::cmd("SET")
        .arg(&key)
        .arg(payload)
        .arg("NX")
        .arg("PX")
        .arg(super::REPORT_AGE_MS)
        .query(&mut connection)
        .map_err(|_| "cleanup deferral could not be recorded")?;
    if stored.is_some() {
        return Ok(receipt);
    }
    let existing: String = redis::cmd("GET")
        .arg(key)
        .query(&mut connection)
        .map_err(|_| "cleanup deferral readback unavailable")?;
    let existing: Receipt =
        serde_json::from_str(&existing).map_err(|_| "invalid recorded cleanup deferral")?;
    if existing.target != receipt.target || !existing.permits(&receipt.duty, now_ms()) {
        return Err("conflicting cleanup deferral is already recorded");
    }
    Ok(existing)
}

#[implements("FR-057-AC-6")]
pub(super) fn run(args: Args) -> ExitCode {
    match record(args) {
        Ok(receipt) => {
            println!("{}", json!(receipt));
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{}", json!({"status":"REFUSED", "reason":reason}));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::{
        WorkflowStateType,
        lead::{
            decide_with_workers,
            duty::Task,
            independent_wait_obligation, native, reviews,
            tests::{LANE, NOW, pr_fixture},
        },
    };

    const PATH: &str = "/var/tmp/targets/aidlc-process-1234567890abcdef";

    #[test]
    #[trace("FR-057-AC-6")]
    fn ticket_association_and_exact_owner_busy_preview_allow_deferral_only() {
        let ticket = format!("{PATH} 16384 skipped-ambiguous\n");
        let owner =
            format!("{PATH} 16384 skipped-in-use\n/var/tmp/targets/another-target 4096 eligible\n");
        assert_eq!(verify_target(&ticket, &owner, PATH), Ok(()));
        assert!(verify_target(&ticket, &owner, "/var/tmp/targets/another-target").is_err());
        for status in ["eligible", "skipped-ambiguous", "skipped-unsafe"] {
            assert!(verify_target(&ticket, &format!("{PATH} 16384 {status}\n"), PATH).is_err());
        }
        assert!(verify_target(&ticket, &format!("{owner}{owner}"), PATH).is_err());
        assert!(
            verify_target(
                &format!("{ticket}/var/tmp/other 42 eligible\n"),
                &owner,
                PATH
            )
            .is_err()
        );
        assert!(verify_target("no attributable target directories\n", &owner, PATH).is_err());
        assert!(verify_target("unexpected preview format\n", &owner, PATH).is_err());
    }

    #[test]
    #[trace("FR-057-AC-6", "FR-057-AC-18")]
    fn deferred_head_advances_the_current_lane_and_keeps_independent_duties() {
        let (program, work, mut tracker, mut pulls) = pr_fixture(5701);
        tracker.issues[1].state_type = WorkflowStateType::Completed;
        let pr = &mut tracker.issues[1].pull_requests[0];
        pr.status = crate::PullRequestStatus::Merged;
        pr.merged_at = Some("1970-01-01T01:23:19Z".into());
        pulls.values_mut().next().unwrap().state = "MERGED".into();
        let sample = native::fixture(&work, vec![]);
        let decision = || {
            let mut report = decide_with_workers(
                LANE,
                &program,
                &work,
                &tracker,
                NOW,
                (&pulls, &reviews::Records::default()),
                Some(&sample),
            )
            .unwrap();
            report.program_revision = 17;
            report
        };
        let mut report = decision();
        let duty = duties(&report).next().unwrap();
        assert_eq!(duty.ticket, "QSL-2");
        let actor = caller_snapshot(|command| {
            assert_eq!(command.get_program(), "agent-msg");
            assert!(command.get_args().eq(["work", "snapshot"]));
            Ok(serde_json::to_string(&work).unwrap())
        })
        .unwrap();
        assert_eq!(
            verify_actor(&report, &duty, &actor, Some(duty.ticket_epoch_ms), NOW),
            Ok(())
        );
        assert!(verify_actor(&report, &duty, &actor, Some(duty.ticket_epoch_ms + 1), NOW).is_err());
        let mut foreign = actor;
        foreign.binding.session.push_str("-other");
        assert!(verify_actor(&report, &duty, &foreign, Some(duty.ticket_epoch_ms), NOW).is_err());
        let receipt = Receipt {
            duty: duty.clone(),
            disposition: Disposition::DoneWithDeferral,
            reason: Reason::TargetInUse,
            target: PATH.into(),
            other_cleanup_done: true,
            observed_at_ms: NOW,
            actor_session: work.binding.session.clone(),
        };
        assert!(receipt.permits(&duty, NOW));
        assert!(!receipt.permits(&duty, NOW + super::super::REPORT_AGE_MS + 1));
        for different in [
            Duty {
                scope_set_at_ms: duty.scope_set_at_ms + 1,
                ..duty.clone()
            },
            Duty {
                ticket_epoch_ms: duty.ticket_epoch_ms + 1,
                ..duty.clone()
            },
            Duty {
                subject: format!("{}-new-head", duty.subject),
                ..duty.clone()
            },
            Duty {
                lane: "draco:QSL:another".into(),
                ..duty.clone()
            },
        ] {
            assert!(!receipt.permits(&different, NOW));
        }
        let waiting = serde_json::from_value(json!({
            "last_assistant_message":r#"HALT {"ticket":"QSL-3","state":"waiting","job":"build-3","wake":"wake-3"}"#,
        })).unwrap();
        assert_eq!(
            independent_wait_obligation(&report, &waiting).as_deref(),
            Some("Waiting is refused while QSL-2 has a pending CHECK_CLEANUP move.")
        );
        assert!(apply_receipts(&mut report, vec![receipt.clone()]));
        assert!(report.advance());
        assert_eq!(report.next.as_deref(), Some("QSL-3"));
        assert_eq!(report.action, Some("START"));
        assert_eq!(independent_wait_obligation(&report, &waiting), None);
        crate::lead::recovery::project(&mut report, Some(Vec::new()));
        assert_eq!(report.next.as_deref(), Some("QSL-3"));
        assert_eq!(json!(report)["candidates"][0]["already_prompted"], false);
        assert_eq!(
            json!(report)["cleanup_deferrals"][0]["disposition"],
            "done_with_deferral"
        );

        let mut simultaneous = decision();
        simultaneous.pending.push_front(Task {
            ticket: "QSL-1".into(),
            action: "CHECK_CLEANUP",
            subject: "another exact head".into(),
        });
        assert!(apply_receipts(&mut simultaneous, vec![receipt]));
        assert!(simultaneous.advance());
        assert_eq!(simultaneous.next.as_deref(), Some("QSL-1"));
        assert!(independent_wait_obligation(&simultaneous, &waiting).is_some());
        assert!(simultaneous.advance());
        assert_eq!(simultaneous.next.as_deref(), Some("QSL-3"));
    }
}
