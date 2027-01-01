// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stop, event and reconciliation consumers of the same scoped decision.

use super::{Report, Target, codex_wake, inspect_with_native_mode};
use crate::fleet::{ClassKind, FleetConfig, FleetReport, LaneRow, WhenRelayUnreachable};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    process::ExitCode,
    time::{Duration, Instant},
};

/// Reconcile a registered program or one exact lane.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// Registered program name.
    #[arg(long)]
    program: String,
    /// Restrict to a full server:workspace:tab address.
    #[arg(long)]
    lane: Option<String>,
    /// Subscribe to work and coordination events, with periodic full reconciliation.
    #[arg(long)]
    watch: bool,
    /// Allow a verified wake. The default observes without sending.
    #[arg(long)]
    enforce: bool,
    /// Register an authenticated wait and wake for an exact running build on this Codex lane.
    #[arg(long, requires_all = ["lane", "watch", "enforce"])]
    codex_wake: bool,
    /// Append eligible fixed approvals as the verified orchestrator, independent of wakes.
    #[arg(long)]
    replenish: bool,
    /// Spend explicit project authorizations as the verified planner.
    #[arg(long, conflicts_with = "lane")]
    activate_projects: bool,
}

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Observe,
    Claim,
    Wake,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    Eligible,
    Claimed,
    Queued,
    Duplicate,
    Refused,
}

#[derive(Deserialize)]
struct Reply {
    version: u8,
    outcome: Outcome,
    #[serde(default)]
    spent: Vec<String>,
}

#[implements("FR-057-AC-4", "FR-058-AC-1", "FR-057-AC-13")]
pub(super) fn fingerprint(report: &Report) -> Result<String, &'static str> {
    let ticket = report.next.as_deref().ok_or("missing duty ticket")?;
    let action = report.action.ok_or("missing duty action")?;
    fingerprint_for(report, ticket, action, report.subject.as_deref())
}

#[implements("FR-058-AC-1", "FR-057-AC-13")]
fn fingerprint_for(
    report: &Report,
    ticket: &str,
    action: &str,
    subject: Option<&str>,
) -> Result<String, &'static str> {
    // Preserve the original v1 claim bytes on ordinary assignments and each
    // retained prefix, including keys spent before the watcher upgrade.
    let since = report.epochs.since(ticket, report.scope_set_at_ms);
    let original: Vec<_> = report
        .assigned
        .iter()
        .filter(|id| report.epochs.since(id, report.scope_set_at_ms) <= since)
        .collect();
    let key = serde_json::to_vec(&(
        &report.program,
        report.lane.to_lowercase(),
        &original,
        since,
        ticket,
        action,
        subject,
    ))
    .map_err(|_| "invalid duty key")?;
    Ok(format!("{:x}", Sha256::digest(key)))
}

/// A wake spends the reminder before the recipient can recheck the duty.
/// Keep current evidence visible independently of the next unused reminder.
#[derive(Debug, Serialize)]
pub(super) struct CandidateDuty {
    ticket: String,
    action: &'static str,
    subject: Option<String>,
    already_prompted: Option<bool>,
}

#[implements("FR-057-AC-8", "FR-058-AC-1")]
pub(crate) fn annotate(report: &mut Report) {
    if report.next.is_some() {
        let spent = crate::program_store::RelayStore::connect(Duration::from_millis(500))
            .ok()
            .and_then(|mut relay| relay.recovery_spent(&report.lane));
        project(report, spent);
    }
}

#[implements("FR-057-AC-8", "FR-058-AC-1")]
pub(super) fn project(report: &mut Report, spent: Option<Vec<String>>) {
    let spent = spent.map(|keys| keys.into_iter().collect::<std::collections::BTreeSet<_>>());
    while let (Some(ticket), Some(action)) = (&report.next, report.action) {
        let already_prompted = spent
            .as_ref()
            .and_then(|keys| fingerprint(report).ok().map(|key| keys.contains(&key)));
        report.candidates.push(CandidateDuty {
            ticket: ticket.clone(),
            action,
            subject: report.subject.clone(),
            already_prompted,
        });
        if !report.advance() {
            break;
        }
    }
    report.next = None;
    report.action = None;
    report.subject = None;
    if report
        .candidates
        .iter()
        .any(|c| c.already_prompted.is_none())
    {
        report.gaps.push("reminder history unavailable".into());
        report.status = "UNKNOWN";
    } else if let Some(next) = report
        .candidates
        .iter()
        .find(|c| c.already_prompted == Some(false))
    {
        report.next = Some(next.ticket.clone());
        report.action = Some(next.action);
        report.subject = next.subject.clone();
    } else {
        report.status = "ALREADY_PROMPTED";
    }
}

#[implements("FR-057-AC-8", "FR-058-AC-2")]
pub(super) fn present_recipient_wake(report: &mut Report) {
    let Some(task) = report.recipient_wake.take() else {
        return;
    };
    report
        .candidates
        .retain(|candidate| candidate.ticket != task.ticket);
    report.gaps.retain(|gap| {
        gap.split_once(": ").is_none_or(|(ticket, reason)| {
            ticket != task.ticket
                || !matches!(
                    reason,
                    "started ticket has no confirmed next duty"
                        | "open PR has no confirmed next duty"
                )
        })
    });
    report.candidates.insert(
        0,
        CandidateDuty {
            ticket: task.ticket,
            action: task.action,
            subject: Some(task.subject),
            already_prompted: Some(true),
        },
    );
    if let Some(next) = report
        .candidates
        .iter()
        .find(|candidate| candidate.already_prompted == Some(false))
    {
        report.next = Some(next.ticket.clone());
        report.action = Some(next.action);
        report.subject = next.subject.clone();
        report.status = "CONTINUE";
    } else {
        report.next = None;
        report.action = None;
        report.subject = None;
        report.status = "ALREADY_PROMPTED";
    }
}

#[implements("FR-058-AC-1", "FR-058-AC-2")]
fn request_body(report: &Report, ticket: Option<&str>, mode: Mode, key: &str) -> serde_json::Value {
    serde_json::json!({
        "version":1,"mode":mode,"program":report.program,"program_revision":report.program_revision,
        "lane":report.lane,"session":report.binding.session,"pane":report.binding.pane,"process_id":report.binding.process_id,
        "assigned":report.assigned,"scope_set_at_ms":report.scope_set_at_ms,"ticket":ticket,
        "observed_at_ms":report.observed_at_ms,"claim":key,
    })
}

#[implements("FR-058-AC-1", "FR-058-AC-2")]
pub(super) fn wake_request(
    report: &Report,
    ticket: &str,
    action: &str,
    subject: &str,
) -> Result<relay_core::RecoveryRequest, &'static str> {
    let key = fingerprint_for(report, ticket, action, Some(subject))?;
    serde_json::from_value(request_body(report, Some(ticket), Mode::Wake, &key))
        .map_err(|_| "invalid wake request")
}

#[implements("FR-1574-AC-1", "FR-1571-AC-4", "FR-058-AC-1", "FR-058-AC-2")]
fn request(report: &Report, mode: Mode, key: &str) -> Result<Reply, &'static str> {
    let receipt = if report.governed && mode != Mode::Observe {
        Some(
            crate::plan::authority::coordination::intervention::reminder(
                &report.program,
                &report.lane,
                key,
                &report.binding.session,
                crate::work_scope::now_ms(),
            )
            .map_err(|_| "M14 original recovery claim unavailable")?,
        )
    } else {
        None
    };
    let input = request_body(report, report.next.as_deref(), mode, key).to_string();
    if input.len() > 65_536 {
        return Err("recovery request too large");
    }
    if let Some(receipt) = receipt {
        crate::plan::authority::coordination::intervention::recheck(
            &report.program,
            &receipt,
            key,
            &report.binding.session,
        )
        .map_err(|_| "M14 original changed before dispatch")?;
    }
    let output = crate::agents::run_with_output_limit(
        std::process::Command::new("agent-msg").args(["work", "recover"]),
        Some(&input),
        Duration::from_secs(if mode == Mode::Claim { 1 } else { 8 }),
        96 * 1024,
    )
    .map_err(|_| "relay recovery unavailable")?;
    let reply: Reply = serde_json::from_str(&output).map_err(|_| "invalid recovery reply")?;
    if reply.version != 1
        || !matches!(
            (mode, reply.outcome),
            (Mode::Claim, Outcome::Claimed)
                | (Mode::Wake, Outcome::Queued)
                | (Mode::Observe, Outcome::Eligible)
                | (_, Outcome::Duplicate | Outcome::Refused)
        )
    {
        return Err("unexpected recovery reply");
    }
    Ok(reply)
}

#[implements("FR-057-AC-4", "FR-058-AC-1")]
fn spend(
    report: &mut Report,
    mode: Mode,
    mut send: impl FnMut(&Report, Mode, &str) -> Result<Reply, &'static str>,
) -> Result<Outcome, &'static str> {
    for _ in 0..2 {
        let reply = send(report, mode, &fingerprint(report)?)?;
        if reply.outcome != Outcome::Duplicate {
            return Ok(reply.outcome);
        }
        let spent = reply
            .spent
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        loop {
            if !report.advance() {
                return Ok(Outcome::Duplicate);
            }
            if !spent.contains(&fingerprint(report)?) {
                break;
            }
        }
    }
    Ok(Outcome::Duplicate)
}

#[implements("FR-057-AC-4", "FR-058-AC-1")]
pub(super) fn claim(report: &mut Report) -> bool {
    match spend(report, Mode::Claim, request) {
        Ok(Outcome::Claimed) => true,
        Ok(_) => false,
        Err(reason) => {
            eprintln!(
                "{}",
                serde_json::json!({"status":"UNKNOWN","reason":reason})
            );
            false
        }
    }
}

/// Optional recovery mode for a scheduled fleet tick.
#[derive(Debug, Clone, Copy, clap::ValueEnum, PartialEq, Eq)]
pub enum RecoveryMode {
    /// Report opportunities without spending claims.
    Observe,
    /// Request one fenced reminder per verified idle lane.
    Wake,
}

/// Outcome of one post-turn check. A queued reminder is not delivery evidence.
#[derive(Debug, Clone, Serialize)]
pub struct RecoveryRow {
    /// Canonical lane.
    pub lane: String,
    /// Decision or transport result.
    pub outcome: String,
    /// Selected ticket, if any.
    pub ticket: Option<String>,
    /// Selected duty, if any.
    pub action: Option<&'static str>,
    /// Missing evidence or a refusal.
    pub reason: Option<String>,
    /// Registration and producer evidence for an opt-in Codex build wait.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) codex_wake: Option<codex_wake::WakeRegistration>,
}

impl RecoveryRow {
    pub(super) fn state(lane: &str, outcome: &str, reason: Option<&str>) -> Self {
        Self {
            lane: lane.into(),
            outcome: outcome.into(),
            ticket: None,
            action: None,
            reason: reason.map(String::from),
            codex_wake: None,
        }
    }
}

struct Candidate<'a> {
    lane: &'a str,
    session: &'a str,
    scope: &'a crate::work_scope::Scope,
}

#[implements("FR-058-AC-2")]
fn candidate(row: &LaneRow) -> Result<Candidate<'_>, &'static str> {
    let activity = row.activity.as_ref().ok_or("missing activity")?;
    if row.pause.is_some()
        || row.class != ClassKind::Idle
        || activity.idle.is_none()
        || !activity.signals.ready_for_prompt()
    {
        return Err("turn, pause or input state does not permit a reminder");
    }
    candidate_identity(row)
}

fn candidate_identity(row: &LaneRow) -> Result<Candidate<'_>, &'static str> {
    Ok(Candidate {
        lane: &row.lane,
        session: row.session_id.as_deref().ok_or("missing session")?,
        scope: row.scope.as_ref().ok_or("no explicit assignment")?,
    })
}

fn same_candidate(candidate: &Candidate<'_>, report: &Report) -> bool {
    report.binding.session == candidate.session
        && report.lane.eq_ignore_ascii_case(candidate.lane)
        && report.scope_set_at_ms == candidate.scope.set_at_ms
        && candidate
            .scope
            .refs
            .iter()
            .map(|r| r.id.to_ascii_uppercase())
            .eq(report.assigned.iter().cloned())
}

#[implements("FR-058-AC-2")]
pub(super) fn eligible_row(row: &LaneRow, report: &Report) -> bool {
    candidate(row).is_ok_and(|candidate| same_candidate(&candidate, report))
}

pub(super) fn observed_assignment_matches(row: &LaneRow, report: &Report) -> bool {
    candidate_identity(row).is_ok_and(|candidate| same_candidate(&candidate, report))
}

#[implements("FR-058-AC-1", "FR-058-AC-2")]
fn reconcile(
    candidate: &Candidate<'_>,
    mut report: Report,
    mode: RecoveryMode,
    send: impl FnMut(&Report, Mode, &str) -> Result<Reply, &'static str>,
) -> Result<RecoveryRow, &'static str> {
    let lane = candidate.lane;
    if !same_candidate(candidate, &report) {
        return Err("session or assignment changed");
    }
    let status = if report.status == "CONTINUE" {
        match spend(
            &mut report,
            if mode == RecoveryMode::Wake {
                Mode::Wake
            } else {
                Mode::Observe
            },
            send,
        )? {
            Outcome::Eligible => "ELIGIBLE",
            Outcome::Queued => "QUEUED",
            Outcome::Duplicate => "DUPLICATE",
            Outcome::Refused => "REFUSED",
            Outcome::Claimed => return Err("unexpected Stop claim"),
        }
    } else {
        report.status
    };
    Ok(RecoveryRow {
        lane: lane.into(),
        outcome: status.into(),
        ticket: report.next,
        action: report.action,
        reason: (!report.gaps.is_empty()).then(|| report.gaps.join(", ")),
        codex_wake: None,
    })
}

#[implements("FR-058-AC-2", "FR-057-AC-9", "FR-057-AC-14")]
fn recover_one(
    fleet: &FleetReport,
    row: &LaneRow,
    program: &str,
    mode: RecoveryMode,
    snapshot: Option<&crate::WorkspaceSnapshot>,
) -> RecoveryRow {
    let lane = &row.lane;
    if row.pause.is_some() {
        return RecoveryRow::state(lane, "PAUSED", None);
    }
    if fleet
        .rows
        .iter()
        .filter(|r| r.lane.eq_ignore_ascii_case(lane))
        .count()
        != 1
        || fleet.defects.iter().any(|d| d.is_lane_evidence_for(lane))
    {
        return RecoveryRow::state(
            lane,
            "UNKNOWN",
            Some("ambiguous or incomplete lane evidence"),
        );
    }
    let candidate = match candidate(row) {
        Ok(c) => c,
        Err(reason) => {
            let state = if reason == "no explicit assignment" {
                "UNASSIGNED"
            } else if row.class == ClassKind::Unknown
                || row.activity.as_ref().is_none_or(|a| {
                    a.signals.turn_open.is_none() || a.signals.relay_input.is_none()
                })
            {
                "UNKNOWN"
            } else {
                "SKIPPED"
            };
            return RecoveryRow::state(lane, state, Some(reason));
        }
    };
    let Some(snapshot) = snapshot else {
        return RecoveryRow::state(
            lane,
            "UNKNOWN",
            Some("fresh tracker snapshot unavailable in local cache"),
        );
    };
    let target = Target {
        program: program.into(),
        lane: lane.clone(),
    };
    let result = inspect_with_native_mode(
        &target,
        false,
        Some(row),
        Some(snapshot),
        &mut None,
        None,
        &mut None,
        super::EvaluationMode::CachedObserver,
    )
    .and_then(|r| reconcile(&candidate, r, mode, request));
    result.unwrap_or_else(|why| RecoveryRow::state(lane, "UNKNOWN", Some(why)))
}

/// Read only the last complete cached tracker row for a Codex build wake.
/// Assignment and producer epochs are authenticated separately by the wake path;
/// this cache contributes ancillary ticket facts and must never trigger refresh.
#[implements("FR-058-AC-2", "FR-062-AC-3")]
pub(super) fn codex_cached_tracker_snapshot(
    selected: &[&LaneRow],
) -> Option<crate::WorkspaceSnapshot> {
    if !selected
        .iter()
        .all(|row| row.session_id.is_some() && row.pause.is_none() && row.scope.is_some())
    {
        return None;
    }
    let explicit = std::env::var_os("IX_BOARD_CACHE_PATH").is_some();
    let fallback = crate::temporary_cache_path();
    let service = crate::LinearGraphQlSource::from_env()
        .and_then(crate::ReadService::open_default)
        .ok()?;
    cached_codex_build_snapshot(
        &service.cache,
        explicit,
        &fallback,
        crate::coordinator::now_ms() / 1000,
    )
    .ok()?
}

fn cached_codex_build_snapshot(
    cache: &crate::cache::SnapshotCache,
    explicit: bool,
    fallback: &std::path::Path,
    now_secs: i64,
) -> Result<Option<crate::WorkspaceSnapshot>, &'static str> {
    Ok(cache
        .lead_snapshot(explicit, fallback)?
        .filter(|snapshot| snapshot.fetched_at <= now_secs))
}

/// Scheduled and event callers use one selected lane set and one bounded tracker refresh.
/// A watch sample never refreshes Linear. It accepts a cached copy only when its source
/// read proves that the scoped assignment was already current at observation time.
#[implements("FR-058-AC-2", "FR-062-AC-3")]
pub(super) fn cached_tracker(selected: &[&LaneRow]) -> Option<crate::WorkspaceSnapshot> {
    let newest = selected
        .iter()
        .filter(|r| r.session_id.is_some() && r.pause.is_none())
        .filter_map(|r| r.scope.as_ref().map(|s| s.set_at_ms))
        .max();
    newest.and_then(|stamp| {
        let now = crate::coordinator::now_ms();
        crate::LinearGraphQlSource::from_env()
            .and_then(crate::ReadService::open_default)
            .ok()
            .and_then(|service| cached_snapshot_for_scope(&service, stamp, now))
    })
}

fn cached_snapshot_for_scope<S: crate::WorkspaceSource, C: crate::Clock>(
    service: &crate::ReadService<S, C>,
    stamp_ms: i64,
    now_ms: i64,
) -> Option<crate::WorkspaceSnapshot> {
    let snapshot = service.cached_workspace_snapshot().ok()??;
    let age = now_ms.saturating_sub(stamp_ms).clamp(0, 60_000) as u64;
    let max_age = i64::try_from((age / 1000).saturating_sub(1)).unwrap_or(i64::MAX);
    let now = now_ms.div_euclid(1000);
    let snapshot_age = now.checked_sub(snapshot.fetched_at)?;
    (snapshot.fetched_at >= stamp_ms.div_euclid(1000)
        && snapshot_age >= 0
        && snapshot_age <= max_age)
        .then_some(snapshot)
}

#[implements("FR-058-AC-2", "FR-058-AC-3", "FR-062-AC-3")]
pub(crate) fn recover_rows(
    fleet: &FleetReport,
    program: &str,
    only: Option<&str>,
    mode: RecoveryMode,
) -> Vec<RecoveryRow> {
    let selected: Vec<_> = fleet
        .rows
        .iter()
        .filter(|row| only.is_none_or(|lane| lane.eq_ignore_ascii_case(&row.lane)))
        .collect();
    if selected.is_empty() {
        return vec![RecoveryRow::state(
            only.unwrap_or_default(),
            "UNKNOWN",
            Some("no matching registered lane"),
        )];
    }
    let snapshot = cached_tracker(&selected);
    let snapshot_ref = snapshot.as_ref();
    let mut rows = vec![RecoveryRow::state("", "UNKNOWN", None); selected.len()];
    let size = selected.len().div_ceil(4);
    std::thread::scope(|threads| {
        for (out, chunk) in rows.chunks_mut(size).zip(selected.chunks(size)) {
            threads.spawn(move || {
                for (result, row) in out.iter_mut().zip(chunk) {
                    *result = recover_one(fleet, row, program, mode, snapshot_ref);
                }
            });
        }
    });
    if let Some(snapshot) = snapshot {
        super::sources::record(program, &selected, &snapshot, &rows, fleet.run_ms);
    }
    rows
}

struct Subscription {
    lanes: Vec<String>,
    interval: Duration,
}

/// Both the host inventory and explicit SSH profiles feed the activity
/// collector independently of report rows. Narrow all three on a lane event.
#[implements("FR-058-AC-4")]
fn narrow(config: &mut FleetConfig, affected: &BTreeSet<String>) -> Result<bool, &'static str> {
    let lanes = config.scope_lanes.as_mut().ok_or("missing program lanes")?;
    lanes.retain(|lane| affected.contains(&lane.to_ascii_lowercase()));
    let hosts: BTreeSet<_> = lanes
        .iter()
        .filter_map(|l| l.split_once(':').map(|(h, _)| h.to_lowercase()))
        .collect();
    config
        .hosts
        .retain(|host| hosts.contains(&host.to_lowercase()));
    config
        .activity
        .hosts
        .retain(|host, _| hosts.contains(&host.to_lowercase()));
    config
        .activity
        .linear_users
        .retain(|lane, _| lanes.iter().any(|l| l.eq_ignore_ascii_case(lane)));
    Ok(!lanes.is_empty())
}

#[implements("FR-058-AC-2", "FR-058-AC-3", "FR-058-AC-4", "FR-061-AC-5")]
fn replay(
    args: &Args,
    affected: Option<&BTreeSet<String>>,
    codex: Option<&mut codex_wake::Watch>,
) -> Result<Subscription, &'static str> {
    let file = crate::settings_value().map_err(|_| "invalid configuration")?;
    let (mut config, definition) = FleetConfig::for_program(
        file.as_ref(),
        std::env::var("IX_PROMETHEUS_URL").ok(),
        Some(&args.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "program unavailable")?;
    let program = definition.ok_or("no program")?;
    if let Some(lane) = &args.lane {
        let registered = program
            .scope()
            .lanes
            .iter()
            .find(|l| l.address.eq_ignore_ascii_case(lane))
            .ok_or("unregistered lane")?;
        config.scope_lanes = Some(vec![registered.address.clone()]);
    }
    if codex.is_some() {
        let lane = args
            .lane
            .as_deref()
            .ok_or("Codex wake requires one exact lane")?;
        narrow(&mut config, &BTreeSet::from([lane.to_ascii_lowercase()]))?;
        omit_tracker_comments_for_codex_build_watch(&mut config);
    }
    let interval = config.tick_interval.max(Duration::from_secs(1));
    let subscription = Subscription {
        lanes: config.scope_lanes.clone().unwrap_or_default(),
        interval: if codex.is_some() {
            interval.min(codex_wake::RECHECK_INTERVAL)
        } else {
            interval
        },
    };
    if let Some(affected) = affected
        && !narrow(&mut config, affected)?
    {
        return Ok(subscription);
    }
    let fleet = if codex.is_some() {
        let lane = args
            .lane
            .as_deref()
            .ok_or("Codex wake requires one exact lane")?;
        crate::fleet::exact_lane_status_report(&config, lane)
    } else if affected.is_some() {
        crate::fleet::event_status_report(&config)
    } else {
        crate::fleet::observer_status_report(&config)
    };
    let selected = if affected.is_some() || args.lane.is_some() {
        Some(
            config
                .scope_lanes
                .as_deref()
                .ok_or("missing program lanes")?,
        )
    } else {
        None
    };
    let automation = crate::automation::tick_observer(
        &program,
        &config,
        &fleet,
        args.replenish,
        args.activate_projects,
        selected,
    );
    let rows = if let Some(watcher) = codex {
        let lane = args
            .lane
            .as_deref()
            .ok_or("Codex wake requires one exact lane")?;
        vec![watcher.reconcile(&program, &fleet, lane)]
    } else {
        recover_rows(
            &fleet,
            &args.program,
            args.lane.as_deref(),
            if args.enforce {
                RecoveryMode::Wake
            } else {
                RecoveryMode::Observe
            },
        )
    };
    let complete = rows.iter().all(|r| r.outcome != "UNKNOWN")
        && automation
            .as_ref()
            .is_ok_and(|v| v.is_null() || v["complete"] == true);
    println!(
        "{}",
        serde_json::json!({"program":args.program,"complete":complete,"recovery":rows,
        "automation":automation.unwrap_or_else(|reason|serde_json::json!({"error":reason}))})
    );
    Ok(subscription)
}

fn omit_tracker_comments_for_codex_build_watch(config: &mut FleetConfig) {
    config.activity.linear_users.clear();
}

/// Only addresses from the verified roster can enter the bounded pending set.
#[derive(Default)]
struct Changes {
    lanes: BTreeSet<String>,
    full: bool,
}

impl Changes {
    #[implements("FR-058-AC-3", "FR-058-AC-4")]
    fn consume(
        &mut self,
        page: redis::streams::StreamReadReply,
        program: &str,
        lanes: &[String],
        streams: &[String; 2],
        cursors: &mut [String; 2],
    ) {
        for entry in page.keys {
            let Some(index) = streams.iter().position(|key| key == &entry.key) else {
                continue;
            };
            for item in entry.ids {
                cursors[index].clone_from(&item.id);
                let lane = if index == 0 {
                    let Some(address) = item
                        .get::<String>("binding")
                        .and_then(|b| serde_json::from_str::<relay_work_wire::Binding>(&b).ok())
                        .map(|b| b.address)
                    else {
                        continue;
                    };
                    Some(address)
                } else {
                    if item.get::<u8>("v") != Some(1)
                        || item
                            .get::<String>("program")
                            .is_some_and(|p| !p.is_empty() && p != program)
                    {
                        continue;
                    }
                    let kind = item.get::<String>("kind");
                    match kind.as_deref() {
                        Some("activity")
                            if !matches!(
                                item.get::<String>("subject").as_deref(),
                                Some(
                                    "session_start"
                                        | "session_end"
                                        | "idle"
                                        | "stop"
                                        | "prompt"
                                        | "blocked"
                                        | "worker_dispatch"
                                        | "worker_update"
                                )
                            ) =>
                        {
                            continue;
                        }
                        Some(
                            "scope" | "program" | "activity" | "pause" | "build" | "tracker"
                            | "github",
                        ) => {}
                        _ => continue,
                    }
                    let lane = item.get::<String>("lane").filter(|s| !s.is_empty());
                    if lane.is_none()
                        && matches!(kind.as_deref(), Some("activity" | "pause" | "scope"))
                    {
                        continue;
                    }
                    lane
                };
                match lane {
                    None => self.full = true,
                    Some(address) if lanes.iter().any(|l| l.eq_ignore_ascii_case(&address)) => {
                        self.lanes.insert(address.to_ascii_lowercase());
                    }
                    _ => {}
                }
            }
        }
    }
}

#[implements("FR-058-AC-3", "FR-058-AC-4")]
fn watch_connection(
    args: &Args,
    codex: &mut Option<codex_wake::Watch>,
) -> Result<(), &'static str> {
    use redis::streams::{StreamRangeReply, StreamReadReply};
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|_| "relay configuration unavailable")?;
    let streams =
        ["work-events", "coord-events"].map(|name| format!("{}{name}", settings.prefix.value));
    let mut conn = redis::Client::open(settings.url.value.as_str())
        .and_then(|client| client.get_connection_with_timeout(Duration::from_secs(5)))
        .map_err(|_| "relay connection failed")?;
    conn.set_read_timeout(Some(Duration::from_secs(40)))
        .map_err(|_| "relay deadline unavailable")?;
    conn.set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|_| "relay deadline unavailable")?;
    // Both anchors precede the initial full scan, including on reconnect.
    let mut cursors = [String::new(), String::new()];
    for (stream, cursor) in streams.iter().zip(&mut cursors) {
        let latest: StreamRangeReply = redis::cmd("XREVRANGE")
            .arg(stream)
            .arg("+")
            .arg("-")
            .arg("COUNT")
            .arg(1)
            .query(&mut conn)
            .map_err(|_| "relay event cursor unavailable")?;
        *cursor = latest
            .ids
            .into_iter()
            .next()
            .map_or_else(|| "0-0".to_owned(), |id| id.id);
    }
    let mut subscription = replay(args, None, codex.as_mut())?;
    let mut reconciled = Instant::now();
    let mut pending = Changes::default();
    let mut last_event = Instant::now();
    loop {
        // A fixed cooldown bounds work under sustained traffic without pushing
        // the periodic full reconciliation further into the future.
        let mut delay = subscription.interval.saturating_sub(reconciled.elapsed());
        if pending.full || !pending.lanes.is_empty() {
            delay = delay.min(Duration::from_secs(5).saturating_sub(last_event.elapsed()));
        }
        let page: Option<StreamReadReply> = redis::cmd("XREAD")
            .arg("COUNT")
            .arg(256)
            .arg("BLOCK")
            .arg(delay.as_millis().clamp(1, 30000) as u64)
            .arg("STREAMS")
            .arg(&streams[..])
            .arg(&cursors[..])
            .query(&mut conn)
            .map_err(|_| "relay event subscription lost")?;
        if let Some(page) = page {
            pending.consume(
                page,
                &args.program,
                &subscription.lanes,
                &streams,
                &mut cursors,
            );
        }
        let due = reconciled.elapsed() >= subscription.interval;
        if due
            || ((pending.full || !pending.lanes.is_empty())
                && last_event.elapsed() >= Duration::from_secs(5))
        {
            let full = due || pending.full;
            subscription = replay(args, (!full).then_some(&pending.lanes), codex.as_mut())?;
            last_event = Instant::now();
            if full {
                reconciled = last_event;
            }
            pending = Changes::default();
        }
    }
}

#[implements("FR-058-AC-4")]
fn watch(args: &Args) -> Result<(), &'static str> {
    let mut codex = args.codex_wake.then(codex_wake::Watch::default);
    loop {
        match watch_connection(args, &mut codex) {
            Err(
                reason @ ("relay connection failed"
                | "relay event cursor unavailable"
                | "relay event subscription lost"
                | "program unavailable"),
            ) => {
                eprintln!(
                    "{}",
                    serde_json::json!({"status":"UNKNOWN","reason":reason,"retry_seconds":5})
                );
                std::thread::sleep(Duration::from_secs(5));
            }
            result => return result,
        }
    }
}

#[implements("FR-058-AC-3")]
pub(super) fn run(args: Args) -> ExitCode {
    let result = if args.watch {
        watch(&args)
    } else {
        replay(&args, None, None).map(|_| ())
    };
    if let Err(reason) = result {
        println!(
            "{}",
            serde_json::json!({"status":"UNKNOWN","reason":reason})
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::SnapshotCache;
    use crate::lead::{
        evaluate,
        tests::{LANE, NOW, fixture},
    };
    use ix_trace_rs::trace;
    use std::{
        collections::BTreeSet,
        sync::{
            Mutex,
            atomic::{AtomicUsize, Ordering},
        },
        time::{SystemTime, UNIX_EPOCH},
    };

    struct RecoverySource(std::sync::Arc<AtomicUsize>);

    impl crate::WorkspaceSource for RecoverySource {
        fn fetch_workspace(&self) -> Result<crate::WorkspaceSnapshot, crate::Error> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(crate::WorkspaceSnapshot::default())
        }
    }

    struct RecoveryClock(i64);

    impl crate::Clock for RecoveryClock {
        fn now_epoch_seconds(&self) -> i64 {
            self.0
        }
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-3")]
    fn observer_reads_fresh_cache_only_and_stale_cache_stays_unknown() {
        let directory = tempfile::tempdir().unwrap();
        let now = 10_000;
        let reads = std::sync::Arc::new(AtomicUsize::new(0));
        let mut service = crate::ReadService::with_clock(
            RecoverySource(reads.clone()),
            &directory.path().join("linear.sqlite3"),
            RecoveryClock(now),
        )
        .unwrap();
        service.workspace_snapshot().unwrap();
        assert_eq!(reads.load(Ordering::SeqCst), 1);

        assert!(cached_snapshot_for_scope(&service, (now - 2) * 1000, now * 1000).is_some());
        assert!(
            cached_snapshot_for_scope(&service, (now - 10) * 1000, (now + 60) * 1000).is_none()
        );
        assert_eq!(reads.load(Ordering::SeqCst), 1);
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-3")]
    fn codex_build_wake_uses_stale_complete_cache_without_refresh_and_rejects_future() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("linear.sqlite3");
        let mut cache = SnapshotCache::open(&path, "fixture-default").unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let mut snapshot = fixture().2;
        snapshot.fetched_at = now - crate::CACHE_TTL_SECONDS - 60;
        cache.replace(snapshot.fetched_at, &snapshot).unwrap();

        let selected = cached_codex_build_snapshot(&cache, true, directory.path(), now)
            .unwrap()
            .expect("stale complete tracker row is ancillary to the build wait");
        assert_eq!(selected, snapshot);

        snapshot.fetched_at = now + 1;
        cache.replace(snapshot.fetched_at, &snapshot).unwrap();
        assert!(
            cached_codex_build_snapshot(&cache, true, directory.path(), now)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-3")]
    fn equal_time_shared_and_private_tracker_conflict_stays_unknown() {
        let directory = tempfile::tempdir().unwrap();
        let shared_path = directory.path().join("shared.sqlite3");
        let fallback_directory = tempfile::tempdir_in(directory.path()).unwrap();
        #[cfg(unix)]
        std::fs::set_permissions(
            fallback_directory.path(),
            std::os::unix::fs::PermissionsExt::from_mode(0o700),
        )
        .unwrap();
        let fallback_path = fallback_directory.path().join("linear.sqlite3");
        let mut shared = SnapshotCache::open(&shared_path, "fixture-default").unwrap();
        let mut fallback = SnapshotCache::open(&fallback_path, "fixture-default").unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let mut refreshed = fixture().2;
        refreshed.fetched_at = now - 1;
        shared.replace(refreshed.fetched_at, &refreshed).unwrap();
        let mut divergent = refreshed.clone();
        divergent.issues.clear();
        fallback.replace(divergent.fetched_at, &divergent).unwrap();

        assert_eq!(
            cached_codex_build_snapshot(&shared, false, &fallback_path, now),
            Err("conflicting tracker snapshots")
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn codex_watch_is_opt_in_and_requires_one_enforced_lane() {
        use clap::Parser;

        #[derive(Parser)]
        struct TestCommand {
            #[command(flatten)]
            args: Args,
        }

        let ordinary =
            TestCommand::try_parse_from(["test", "--program", "QSL", "--watch"]).unwrap();
        assert!(!ordinary.args.codex_wake);
        let complete = [
            "test",
            "--program",
            "QSL",
            "--lane",
            LANE,
            "--watch",
            "--enforce",
            "--codex-wake",
        ];
        assert!(
            TestCommand::try_parse_from(complete)
                .unwrap()
                .args
                .codex_wake
        );
        for missing in [&[3, 4][..], &[5], &[6]] {
            assert!(
                TestCommand::try_parse_from(
                    complete
                        .into_iter()
                        .enumerate()
                        .filter_map(|(index, arg)| (!missing.contains(&index)).then_some(arg))
                )
                .is_err()
            );
        }
    }

    fn reply(outcome: Outcome) -> Result<Reply, &'static str> {
        Ok(Reply {
            version: 1,
            outcome,
            spent: vec![],
        })
    }

    #[test]
    #[trace("FR-057-AC-4", "FR-058-AC-1")]
    fn claim_tracks_pr_and_slice_but_not_session_or_observation_time() {
        let (p, w, d) = fixture();
        let mut r = evaluate(LANE, &p, &w, &d, NOW).unwrap();
        let key = fingerprint(&r).unwrap();
        r.observed_at_ms += 100;
        r.binding.session = "new".into();
        r.lane = r.lane.to_uppercase();
        assert_eq!(key, fingerprint(&r).unwrap());
        r.subject = Some("review-5697".into());
        let first = fingerprint(&r).unwrap();
        assert_ne!(first, key);
        r.subject = Some("review-5655".into());
        assert_ne!(first, fingerprint(&r).unwrap());
        r.subject = None;
        r.scope_set_at_ms += 1;
        assert_ne!(key, fingerprint(&r).unwrap());
    }

    #[test]
    #[trace("FR-058-AC-1")]
    fn duplicate_checks_unspent_duty_and_unknown_transport_does_not_skip() {
        let (p, w, d) = fixture();
        let mut r = evaluate(LANE, &p, &w, &d, NOW).unwrap();
        assert!(spend(&mut r, Mode::Claim, |_, _, _| Err("offline")).is_err());
        assert_eq!(r.next.as_deref(), Some("QSL-3"));
        assert_eq!(
            spend(&mut r, Mode::Claim, |r, _, _| reply(
                if r.next.as_deref() == Some("QSL-3") {
                    Outcome::Duplicate
                } else {
                    Outcome::Claimed
                }
            ))
            .unwrap(),
            Outcome::Claimed
        );
        assert_eq!(r.next.as_deref(), Some("QSL-2"));
    }

    #[test]
    #[trace("FR-058-AC-1", "FR-058-AC-2", "FR-058-AC-3")]
    fn six_lane_unblock_reconciles_existing_work_and_coalesces_event_replay() {
        let claims = Mutex::new(BTreeSet::new());
        let mut wakes = 0;
        for pass in 0..3 {
            for index in 0..6 {
                let (mut p, mut w, mut d) = fixture();
                let lane = format!("host:QSL:lane-{index}");
                p.lanes[0].address = lane.clone();
                w.binding.address = lane.clone();
                let id = format!("QSL-{}", 4400 + index);
                w.scope.as_mut().unwrap().refs.truncate(1);
                w.scope.as_mut().unwrap().refs[0].id = id.clone();
                d.issues[2].identifier = id;
                if pass == 0 {
                    d.issues[2]
                        .blocked_by
                        .push(crate::IssueId("missing".into()));
                }
                if index == 5 {
                    d.projects[0].status = "Paused".into();
                }
                let scope = w.scope.clone().unwrap().into();
                let candidate = Candidate {
                    lane: &lane,
                    session: "session",
                    scope: &scope,
                };
                let r = evaluate(&lane, &p, &w, &d, NOW).unwrap();
                let result = reconcile(&candidate, r, RecoveryMode::Wake, |_, mode, key| {
                    assert!(mode == Mode::Wake);
                    if claims.lock().unwrap().insert(key.to_owned()) {
                        wakes += 1;
                        reply(Outcome::Queued)
                    } else {
                        reply(Outcome::Duplicate)
                    }
                })
                .unwrap();
                if index == 5 || pass == 0 {
                    assert_eq!(result.outcome, "UNKNOWN");
                } else {
                    assert_eq!(
                        result.outcome,
                        if pass == 1 { "QUEUED" } else { "DUPLICATE" }
                    );
                }
            }
        }
        assert_eq!(wakes, 5);
    }

    #[test]
    #[trace("FR-058-AC-2")]
    fn stale_ownership_and_pauses_do_not_consume_a_claim() {
        let (p, mut w, d) = fixture();
        let mut scope: crate::work_scope::Scope = w.scope.clone().unwrap().into();
        for reason in ["session", "scope", "pause", "observe"] {
            if reason == "scope" {
                scope.set_at_ms += 1;
            } else {
                scope.set_at_ms = 42;
            }
            w.paused = (reason == "pause").then(|| {
                serde_json::from_value(serde_json::json!({"by":"operator","at_ms":NOW})).unwrap()
            });
            let candidate = Candidate {
                lane: LANE,
                session: if reason == "session" {
                    "replaced"
                } else {
                    "session"
                },
                scope: &scope,
            };
            let r = evaluate(LANE, &p, &w, &d, NOW).unwrap();
            let result = reconcile(&candidate, r, RecoveryMode::Observe, |_, m, _| {
                assert!(m == Mode::Observe && reason == "observe");
                reply(Outcome::Eligible)
            });
            match reason {
                "pause" => assert_eq!(result.unwrap().outcome, "PAUSED"),
                "observe" => assert_eq!(result.unwrap().outcome, "ELIGIBLE"),
                _ => assert!(result.is_err()),
            }
        }
    }

    #[test]
    #[trace("FR-058-AC-3")]
    fn listener_advances_cursor_past_unrelated_entries_and_coalesces_the_page() {
        use redis::streams::{StreamId, StreamKey, StreamReadReply};
        let (_, work, _) = fixture();
        let page = StreamReadReply {
            keys: vec![StreamKey {
                key: "work-events".into(),
                ids: (1..=2)
                    .map(|i| StreamId {
                        id: format!("100-{i}"),
                        map: [(
                            "binding".into(),
                            redis::Value::BulkString(serde_json::to_vec(&work.binding).unwrap()),
                        )]
                        .into(),
                        ..Default::default()
                    })
                    .collect(),
            }],
        };
        let streams = ["work-events".into(), "coord-events".into()];
        let mut cursors = ["0-0".into(), "0-0".into()];
        let mut pending = Changes::default();
        pending.consume(
            page.clone(),
            "QSL",
            &["other:qsl:lane".into()],
            &streams,
            &mut cursors,
        );
        assert!(pending.lanes.is_empty());
        assert_eq!(cursors[0], "100-2");
        pending.consume(page, "QSL", &[LANE.into()], &streams, &mut cursors);
        assert_eq!(pending.lanes, BTreeSet::from([LANE.to_ascii_lowercase()]));
    }

    #[test]
    #[trace("FR-058-AC-4")]
    fn lane_event_restricts_roster_host_profiles_and_comment_reads() {
        let mut config = FleetConfig {
            scope_lanes: Some(vec![
                LANE.into(),
                "terra:QSL:other".into(),
                "draco:QSL:sibling".into(),
            ]),
            hosts: vec!["draco".into(), "terra".into()],
            ..Default::default()
        };
        config.activity.hosts.insert("draco".into(), "local".into());
        config
            .activity
            .hosts
            .insert("titan".into(), "ssh-host".into());
        config
            .activity
            .linear_users
            .insert("draco:QSL:sibling".into(), "other".into());
        assert!(
            narrow(
                &mut config,
                &BTreeSet::from([LANE.to_ascii_lowercase(), "titan:other:missing".into()])
            )
            .unwrap()
        );
        assert_eq!(config.scope_lanes.as_ref().unwrap(), &[LANE]);
        assert_eq!(config.hosts, ["draco"]);
        assert_eq!(config.activity.hosts.len(), 1);
        assert!(config.activity.hosts.contains_key("draco"));
        assert!(config.activity.linear_users.is_empty());
        assert!(!narrow(&mut config, &BTreeSet::new()).unwrap());
    }

    #[test]
    #[trace("FR-058-AC-3", "FR-062-AC-3")]
    fn codex_build_watch_disables_incidental_linear_comment_reads() {
        let mut config = FleetConfig::default();
        config
            .activity
            .linear_users
            .insert(LANE.into(), "author-id".into());
        omit_tracker_comments_for_codex_build_watch(&mut config);
        assert!(config.activity.linear_users.is_empty());
    }

    #[test]
    #[trace("FR-058-AC-4")]
    fn mechanical_events_coalesce_without_tool_chatter_or_cross_program_replay() {
        use redis::streams::{StreamId, StreamKey, StreamReadReply};
        let streams = ["work-events".into(), "coord-events".into()];
        let mut cursors = ["0-0".into(), "0-0".into()];
        let mut pending = Changes::default();
        let event = |kind: &str, subject: &str, program: &str, lane: &str, id: &str| StreamId {
            id: id.into(),
            map: [
                ("v", "1"),
                ("kind", kind),
                ("subject", subject),
                ("program", program),
                ("lane", lane),
            ]
            .into_iter()
            .map(|(k, v)| (k.into(), redis::Value::BulkString(v.as_bytes().to_vec())))
            .collect(),
            ..Default::default()
        };
        let page = |ids| StreamReadReply {
            keys: vec![StreamKey {
                key: "coord-events".into(),
                ids,
            }],
        };
        let lanes = [LANE.into(), "terra:QSL:other".into()];
        pending.consume(
            page(vec![
                event("activity", "post_tool", "", "terra:QSL:other", "2-0"),
                event("activity", "worker_update", "", "", "2-0"),
                event("program", "", "SWM", "", "2-1"),
                event("activity", "worker_update", "", LANE, "2-2"),
                event("scope", "", "QSL", LANE, "2-3"),
            ]),
            "QSL",
            &lanes,
            &streams,
            &mut cursors,
        );
        assert_eq!(pending.lanes, BTreeSet::from([LANE.to_ascii_lowercase()]));
        assert!(!pending.full);
        assert_eq!(cursors, ["0-0", "2-3"]);
        pending.consume(
            page(vec![event("program", "", "QSL", "", "3-0")]),
            "QSL",
            &lanes,
            &streams,
            &mut cursors,
        );
        assert!(pending.full);
    }
}
