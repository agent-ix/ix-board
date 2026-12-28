// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The opted-in enforced watch for one exact Codex lane's attributed build.

use super::{Report, Target, fresh_ms, inspect_with_native, recovery, sources::RunningAttempt};
use crate::{
    fleet::{FleetReport, LaneRow, live::caller_lane},
    program_registry::ProgramDefinition,
};
use ix_trace_rs::implements;
use relay_core::{
    CodexWakeCompletion, CodexWakeLease, CodexWakeRequest, RecoveryOutcome, config::load_core,
    work::WorkBinding,
};
use relay_work_wire::{Binding, Snapshot};
use serde::Serialize;
use std::{process::Command, time::Duration};

const ID_PREFIX: &str = "codex-wake:";
pub(super) const RECHECK_INTERVAL: Duration = Duration::from_secs(20);
const SOURCE_AGE_MS: i64 = 10_000;

pub(crate) fn lease_id(declared: &str) -> Option<&str> {
    let id = declared.strip_prefix(ID_PREFIX)?;
    (id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    .then_some(id)
}

fn work_binding(binding: &Binding) -> Option<WorkBinding> {
    Some(WorkBinding {
        address: binding.address.clone(),
        machine: binding.machine.parse().ok()?,
        pane: binding.pane.parse().ok()?,
        session: binding.session.parse().ok()?,
        process_id: binding.process_id,
        kind: binding.kind.clone(),
    })
}

pub(crate) struct StopExpected<'a> {
    pub(crate) program: &'a str,
    pub(crate) program_revision: u64,
    pub(crate) watcher: &'a str,
    pub(crate) recipient: &'a Binding,
    pub(crate) scope_set_at_ms: i64,
    pub(crate) ticket: &'a str,
    pub(crate) ticket_epoch_ms: i64,
    pub(crate) attempt: &'a RunningAttempt,
}

#[derive(Clone, Serialize)]
pub(crate) struct LeaseEvidence {
    watcher: String,
    scope_revision: u64,
    ticket_epoch_ms: i64,
    attempt_sha256: String,
    expires_at_ms: i64,
    pub(crate) matches: bool,
}

#[implements("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
fn stop_match(lease: &CodexWakeLease, expected: &StopExpected<'_>, now: i64) -> bool {
    let request = &lease.request;
    request.version == 1
        && request.program == expected.program
        && request.program_revision == expected.program_revision
        && request
            .lane
            .eq_ignore_ascii_case(&expected.recipient.address)
        && request.scope_set_at_ms == expected.scope_set_at_ms
        && request.ticket == expected.ticket
        && request.ticket_epoch_ms == expected.ticket_epoch_ms
        && request.attempt_sha256 == expected.attempt.attempt_sha256
        && request.queued_at_ms == expected.attempt.queued_at_ms
        && request.running_at_ms == expected.attempt.running_at_ms
        && lease.watcher.address.eq_ignore_ascii_case(expected.watcher)
        && work_binding(expected.recipient).as_ref() == Some(&lease.recipient)
        && lease.recipient.kind == "codex"
        && lease.expires_at_ms > now
}

#[implements("FR-057-AC-18")]
pub(crate) fn read_stop_lease(
    id: &str,
    expected: &StopExpected<'_>,
) -> Result<Option<LeaseEvidence>, &'static str> {
    let settings = load_core(Default::default()).map_err(|_| "Codex wake registry unavailable")?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_millis(300))
        .map_err(|_| "Codex wake registry unavailable")?
        .with_prefix(settings.prefix.value);
    let lease = relay
        .read_codex_wake(&expected.recipient.address, id)
        .map_err(|_| "Codex wake registry unavailable")?;
    Ok(lease.map(|lease| LeaseEvidence {
        matches: stop_match(&lease, expected, crate::work_scope::now_ms()),
        watcher: lease.watcher.address.chars().take(256).collect(),
        scope_revision: lease.scope_revision,
        ticket_epoch_ms: lease.request.ticket_epoch_ms,
        attempt_sha256: lease.request.attempt_sha256.chars().take(64).collect(),
        expires_at_ms: lease.expires_at_ms,
    }))
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RegisteredWake {
    pub(super) wake: String,
    job: String,
    attempt_sha256: String,
    expires_at_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    completion: Option<CodexWakeCompletion>,
}

impl RegisteredWake {
    fn new(lease: &CodexWakeLease, completion: Option<CodexWakeCompletion>) -> Self {
        Self {
            wake: format!("{ID_PREFIX}{}", lease.id),
            job: lease.request.attempt_sha256.chars().take(16).collect(),
            attempt_sha256: lease.request.attempt_sha256.clone(),
            expires_at_ms: lease.expires_at_ms,
            completion,
        }
    }
}

#[derive(Default)]
pub(super) struct Watch {
    lease: Option<CodexWakeLease>,
}

impl Watch {
    #[implements("FR-058-AC-2", "FR-058-AC-3", "FR-062-AC-2")]
    pub(super) fn reconcile(
        &mut self,
        program: &ProgramDefinition,
        fleet: &FleetReport,
        lane: &str,
    ) -> recovery::RecoveryRow {
        let mut matching = fleet
            .rows
            .iter()
            .filter(|row| row.lane.eq_ignore_ascii_case(lane));
        let Some(row) = matching.next() else {
            return recovery::RecoveryRow::state(
                lane,
                "UNKNOWN",
                Some("no matching registered lane"),
            );
        };
        if matching.next().is_some()
            || fleet
                .defects
                .iter()
                .any(|defect| defect.is_lane_evidence_for(lane))
        {
            return recovery::RecoveryRow::state(
                lane,
                "UNKNOWN",
                Some("ambiguous or incomplete lane evidence"),
            );
        }
        let (mut relay, watcher) = match authenticate(program) {
            Ok(authority) => authority,
            Err(reason) => return recovery::RecoveryRow::state(lane, "UNKNOWN", Some(reason)),
        };
        let Some(snapshot) = recovery::refresh_tracker(&[row]) else {
            return recovery::RecoveryRow::state(
                lane,
                "UNKNOWN",
                Some("bounded tracker refresh failed"),
            );
        };
        let result = self
            .observe(program, fleet.run_ms, row, &mut relay, &watcher)
            .unwrap_or_else(|reason| recovery::RecoveryRow::state(lane, "UNKNOWN", Some(reason)));
        super::sources::record(
            program.name(),
            &[row],
            &snapshot,
            std::slice::from_ref(&result),
            fleet.run_ms,
        );
        result
    }

    fn observe(
        &mut self,
        program: &ProgramDefinition,
        source_time: i64,
        row: &LaneRow,
        relay: &mut relay_core::Relay,
        watcher: &WorkBinding,
    ) -> Result<recovery::RecoveryRow, &'static str> {
        let target = Target {
            program: program.name().into(),
            lane: row.lane.clone(),
        };
        let report = inspect_with_native(&target, false, Some(row), &mut None, None, &mut None)?;
        let now = crate::work_scope::now_ms();
        if report.program_revision != program.revision()
            || !fresh_ms(now, source_time, SOURCE_AGE_MS)
            || !report.native_complete
            || report.status == "UNKNOWN"
            || report.binding.kind != "codex"
        {
            return Err("current Codex assignment and build evidence unavailable");
        }
        let recipient = work_binding(&report.binding).ok_or("invalid native Codex binding")?;
        let builds = report
            .builds
            .as_deref()
            .ok_or("attributed build inventory unavailable")?;
        let previous = self.lease.as_ref().filter(|lease| {
            lease.expires_at_ms > now && same_assignment(lease, &report, watcher, &recipient)
        });
        if let Some(lease) = previous
            && let Some(completion) = completion_for(builds, lease, now)
        {
            let result = recover(
                recovery::eligible_row(row, &report),
                &report,
                lease,
                &completion,
                |request| {
                    relay
                        .recover_codex_wake(request, watcher, &recipient, true, &completion)
                        .map_err(|_| "protected Codex wake outcome unavailable")
                },
            )?;
            if matches!(result.outcome.as_str(), "QUEUED" | "DUPLICATE") {
                self.lease = None;
            }
            return Ok(result);
        }

        let request = running_request(&report, source_time, now, previous)?;
        let Some(request) = request else {
            return Ok(recovery::RecoveryRow::state(
                &row.lane,
                "SKIPPED",
                Some("no attributed running build"),
            ));
        };
        self.lease = relay
            .register_codex_wake(&request, watcher, &recipient)
            .map_err(|_| "Codex wake registration unavailable")?;
        let lease = self
            .lease
            .as_ref()
            .ok_or("Codex wake registration refused")?;
        let mut result = recovery::RecoveryRow::state(&row.lane, "WAIT_REGISTERED", None);
        result.ticket = Some(request.ticket);
        result.codex_wake = Some(RegisteredWake::new(lease, None));
        Ok(result)
    }
}

#[implements("FR-058-AC-2", "FR-058-AC-3")]
fn authenticate(
    program: &ProgramDefinition,
) -> Result<(relay_core::Relay, WorkBinding), &'static str> {
    let settings = load_core(Default::default()).map_err(|_| "relay configuration unavailable")?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_secs(1))
        .map_err(|_| "relay unavailable")?
        .with_prefix(settings.prefix.value);
    let coordinator = program
        .scope()
        .coordinator
        .as_deref()
        .ok_or("no registered coordinator")?;
    let caller = caller_lane(&mut relay, &settings.machine.value)
        .ok_or("verified coordinator unavailable")?;
    if !caller.to_string().eq_ignore_ascii_case(coordinator) {
        return Err("Codex wake watch requires the verified program coordinator");
    }
    let raw = crate::agents::run_with_output_limit(
        Command::new("agent-msg").args(["work", "snapshot"]),
        None,
        Duration::from_secs(2),
        1024 * 1024,
    )
    .map_err(|_| "coordinator work binding unavailable")?;
    let work: Snapshot =
        serde_json::from_str(&raw).map_err(|_| "invalid coordinator work snapshot")?;
    if work.version != 3
        || !work.binding.address.eq_ignore_ascii_case(coordinator)
        || !fresh_ms(
            crate::work_scope::now_ms(),
            work.observed_at_ms,
            SOURCE_AGE_MS,
        )
    {
        return Err("coordinator work binding changed");
    }
    let watcher = work_binding(&work.binding).ok_or("invalid coordinator work binding")?;
    Ok((relay, watcher))
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
fn same_assignment(
    lease: &CodexWakeLease,
    report: &Report,
    watcher: &WorkBinding,
    recipient: &WorkBinding,
) -> bool {
    let request = &lease.request;
    lease.watcher == *watcher
        && lease.recipient == *recipient
        && request.program == report.program
        && request.program_revision == report.program_revision
        && request.lane.eq_ignore_ascii_case(&report.lane)
        && request.scope_set_at_ms == report.scope_set_at_ms
        && report.assigned.contains(&request.ticket)
        && request.ticket_epoch_ms == report.epochs.since(&request.ticket, report.scope_set_at_ms)
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
fn running_request(
    report: &Report,
    observed_at_ms: i64,
    now: i64,
    previous: Option<&CodexWakeLease>,
) -> Result<Option<CodexWakeRequest>, &'static str> {
    let mut running = report.builds.iter().flatten().filter_map(|build| {
        let epoch = report.epochs.since(&build.ticket, report.scope_set_at_ms);
        let attempt = build.running_attempt(epoch, now)?;
        if previous.is_some_and(|prior| prior.request.attempt_sha256 != attempt.attempt_sha256) {
            return None;
        }
        Some(CodexWakeRequest {
            version: 1,
            program: report.program.clone(),
            program_revision: report.program_revision,
            lane: report.lane.clone(),
            scope_set_at_ms: report.scope_set_at_ms,
            ticket: build.ticket.clone(),
            ticket_epoch_ms: epoch,
            attempt_sha256: attempt.attempt_sha256,
            queued_at_ms: attempt.queued_at_ms,
            running_at_ms: attempt.running_at_ms,
            observed_at_ms: observed_at_ms.max(attempt.running_at_ms),
        })
    });
    let request = running.next();
    if running.next().is_some() {
        return Err("multiple running builds cannot establish one exact Codex wait");
    }
    Ok(request)
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
fn completion_for(
    builds: &[super::sources::Build],
    lease: &CodexWakeLease,
    now: i64,
) -> Option<CodexWakeCompletion> {
    let running = RunningAttempt {
        attempt_sha256: lease.request.attempt_sha256.clone(),
        queued_at_ms: lease.request.queued_at_ms,
        running_at_ms: lease.request.running_at_ms,
    };
    let terminal = builds
        .iter()
        .filter(|build| build.ticket == lease.request.ticket)
        .find_map(|build| build.terminal_attempt(&running, now))?;
    Some(CodexWakeCompletion {
        lease_id: lease.id.clone(),
        attempt_sha256: running.attempt_sha256,
        finished_at_ms: terminal.finished_at_ms,
        terminal_state: terminal.terminal_state.into(),
    })
}

#[implements("FR-058-AC-1", "FR-058-AC-2")]
fn recover(
    idle: bool,
    report: &Report,
    lease: &CodexWakeLease,
    completion: &CodexWakeCompletion,
    send: impl FnOnce(&relay_core::RecoveryRequest) -> Result<RecoveryOutcome, &'static str>,
) -> Result<recovery::RecoveryRow, &'static str> {
    let action = if completion.terminal_state == "succeeded" {
        "CHECK_WORK"
    } else {
        "CHECK_BUILD"
    };
    let subject = format!(
        "build-{}-{}",
        &completion.attempt_sha256[..16],
        completion.terminal_state
    );
    let ready = idle
        && report.status == "CONTINUE"
        && report.next.as_deref() == Some(lease.request.ticket.as_str())
        && report.action == Some(action)
        && report.subject.as_deref() == Some(subject.as_str());
    let (outcome, reason) = if ready {
        let request = recovery::wake_request(report)?;
        let sent = send(&request)?;
        let status = match sent {
            RecoveryOutcome::Queued => "QUEUED",
            RecoveryOutcome::Duplicate => "DUPLICATE",
            RecoveryOutcome::Refused => "REFUSED",
            _ => return Err("unexpected protected Codex wake outcome"),
        };
        (status, None)
    } else {
        (
            "SKIPPED",
            Some("the exact terminal build is not the current idle duty"),
        )
    };
    let mut result = recovery::RecoveryRow::state(&report.lane, outcome, reason);
    result.ticket = Some(lease.request.ticket.clone());
    result.action = Some(action);
    result.codex_wake = Some(RegisteredWake::new(lease, Some(completion.clone())));
    Ok(result)
}

#[cfg(test)]
mod tests;
