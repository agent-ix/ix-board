// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The opted-in enforced watch for one exact Codex lane's attributed build.

use std::{
    process::Command,
    time::{Duration, Instant},
};

use ix_trace_rs::implements;
use relay_core::{
    CodexWakeChildGuard, CodexWakeCompletion, CodexWakeLease, CodexWakeRegistration,
    CodexWakeRequest, RecoveryOutcome, config::load_core, work::WorkBinding,
};
use relay_work_wire::{Binding, Snapshot};
use serde::{Deserialize, Serialize};

use super::{
    EvaluationMode, Report, Target,
    declared_lane::{AttemptWaitStop, WaitStop},
    declared_policy::{BuildPhase, EffectResult},
    duty::Task,
    epochs::AssignmentRevision,
    fresh_ms, inspect_with_native_mode, recovery,
    sources::RunningAttempt,
};
use crate::{
    fleet::{
        FleetReport, LaneRow,
        activity::{NativeQuiescenceGap, guarded_native_quiescence, native_quiescence},
        ledger::declared_cases::{CaseRecord, Projection},
        live::caller_lane,
    },
    halt::{
        Context as StopContext, StopRecord, retain_declared_stop, saved_declared_stop, saved_stop,
    },
    program_registry::ProgramDefinition,
};

#[cfg(target_os = "linux")]
mod close_resume;
#[path = "declared_build.rs"]
mod declared_build;
pub(crate) mod request;
#[cfg(target_os = "linux")]
pub(crate) use close_resume::verify_case_resumes_settled;

// A hook predating the retained Stop journal must never accept a new wait.
const ID_PREFIX: &str = "codex-wake-v2:";
pub(super) const RECHECK_INTERVAL: Duration = Duration::from_secs(20);
const SOURCE_AGE_MS: i64 = 10_000;
const RESUMED_RENEWAL_WINDOW_MS: i64 = 2 * RECHECK_INTERVAL.as_millis() as i64;

pub(crate) fn lease_id(declared: &str) -> Option<&str> {
    let id = declared.strip_prefix(ID_PREFIX)?;
    (id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    .then_some(id)
}

pub(crate) fn work_binding(binding: &Binding) -> Option<WorkBinding> {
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

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct LeaseEvidence {
    watcher: String,
    recipient: WorkBinding,
    program_revision: u64,
    scope_revision: u64,
    scope_set_at_ms: i64,
    ticket_epoch_ms: i64,
    attempt_sha256: String,
    queued_at_ms: i64,
    running_at_ms: i64,
    expires_at_ms: i64,
    pub(crate) matches: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    declared_case: Option<DeclaredCaseProof>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct DeclaredCaseProof {
    case_id: String,
    assignment_generation: String,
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
    Ok(stock_stop_lease(id, expected)?.map(|lease| {
        LeaseEvidence::new(
            &lease,
            stop_match(&lease, expected, crate::work_scope::now_ms()),
        )
    }))
}

fn stock_stop_lease(
    id: &str,
    expected: &StopExpected<'_>,
) -> Result<Option<CodexWakeLease>, &'static str> {
    let settings = load_core(Default::default()).map_err(|_| "Codex wake registry unavailable")?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_millis(300))
        .map_err(|_| "Codex wake registry unavailable")?
        .with_prefix(settings.prefix.value);
    relay
        .read_codex_wake(&expected.recipient.address, id)
        .map_err(|_| "Codex wake registry unavailable")
}

/// Verify the native waiting declaration against the stock lease and protected case identity.
pub(crate) fn read_declared_stop_lease(
    wake: &str,
    job: &str,
    expected: &StopExpected<'_>,
    record: &CaseRecord,
) -> Result<Option<(LeaseEvidence, WaitStop)>, &'static str> {
    let Some(id) = lease_id(wake) else {
        return Ok(None);
    };
    let Some(lease) = stock_stop_lease(id, expected)? else {
        return Ok(None);
    };
    if !stop_match(&lease, expected, crate::work_scope::now_ms())
        || record.program != expected.program
        || record.ticket != expected.ticket
        || !record.lane.eq_ignore_ascii_case(&lease.request.lane)
        || &record.binding != expected.recipient
        || record.scope_set_at_ms != expected.scope_set_at_ms
        || record.assignment_epoch_ms != expected.ticket_epoch_ms
    {
        return Ok(None);
    }
    let Some(case) = declared_build::read(&lease.request, &lease.recipient)? else {
        return Ok(None);
    };
    let observed = declared_build::identity(
        &record.case_id,
        expected.ticket,
        &expected.recipient.session,
        &record.scope_revision,
        &expected.attempt.attempt_sha256,
    )?;
    if !case.agrees(&observed) || job != observed.job_id {
        return Ok(None);
    }
    let mut proof = LeaseEvidence::new(&lease, true);
    proof.declared_case = Some(DeclaredCaseProof {
        case_id: case.identity.case_id.clone(),
        assignment_generation: case.identity.assignment_generation.clone(),
    });
    Ok(Some((
        proof,
        WaitStop::Attempt(AttemptWaitStop {
            expected: case.identity,
            observed,
            registration_current: Some(true),
            running_build_verified: Some(true),
            native_wait_halt_matches: Some(true),
        }),
    )))
}

impl LeaseEvidence {
    fn new(lease: &CodexWakeLease, matches: bool) -> Self {
        Self {
            watcher: lease.watcher.address.clone(),
            recipient: lease.recipient.clone(),
            program_revision: lease.request.program_revision,
            scope_revision: lease.scope_revision,
            scope_set_at_ms: lease.request.scope_set_at_ms,
            ticket_epoch_ms: lease.request.ticket_epoch_ms,
            attempt_sha256: lease.request.attempt_sha256.clone(),
            queued_at_ms: lease.request.queued_at_ms,
            running_at_ms: lease.request.running_at_ms,
            expires_at_ms: lease.expires_at_ms,
            matches,
            declared_case: None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
struct StopReference {
    stream_id: String,
    observed_at_ms: i64,
}

struct AcceptedWait {
    ticket: String,
    id: String,
    stop: StopReference,
    evidence: LeaseEvidence,
}

#[derive(Debug)]
pub(crate) struct FencedRecipient(Binding);

impl FencedRecipient {
    pub(crate) fn binding(&self) -> &Binding {
        &self.0
    }
}

#[derive(Debug)]
pub(super) struct ResumedBuild {
    pub(super) former: FencedRecipient,
    pub(super) cases: Projection,
    pub(super) pending_move: bool,
}

#[implements("FR-057-AC-18", "FR-058-AC-2")]
fn accepted_wait(record: &StopRecord, report: &Report) -> Option<AcceptedWait> {
    accepted_wait_for_scope(record, report.scope_set_at_ms)
}

fn accepted_wait_for_scope(record: &StopRecord, scope_set_at_ms: i64) -> Option<AcceptedWait> {
    let (ticket, id, evidence) = accepted_wait_evidence(&record.decision, scope_set_at_ms)?;
    Some(AcceptedWait {
        ticket,
        id: id.into(),
        stop: StopReference {
            stream_id: record.stream_id.clone(),
            observed_at_ms: record.observed_at_ms,
        },
        evidence,
    })
}

fn accepted_wait_evidence(
    audit: &serde_json::Value,
    scope_set_at_ms: i64,
) -> Option<(String, &str, LeaseEvidence)> {
    let facts = &audit["facts"];
    if audit["outcome"] != "allowed"
        || audit["action"] != "allow"
        || facts["assignment"]["since_ms"].as_i64() != Some(scope_set_at_ms)
    {
        return None;
    }
    let mut waits = facts["source_evidence"]
        .as_array()?
        .iter()
        .filter_map(|item| {
            let ticket = item["ticket"].as_str()?;
            let source = &item["source_evidence"];
            let registry = &source["registry"];
            let id = lease_id(registry["requested_id"].as_str()?)?;
            let proof: LeaseEvidence = serde_json::from_value(registry["codex"].clone()).ok()?;
            (source["kind"] == "wake"
                && source["verified"] == true
                && source["job"]["live"] == true
                && proof.attempt_sha256.len() == 64
                && source["job"]["id"].as_str() == proof.attempt_sha256.get(..16)
                && registry["available"] == true
                && proof.matches)
                .then(|| (ticket.to_ascii_uppercase(), id, proof))
        });
    let wait = waits.next()?;
    waits.next().is_none().then_some(wait)
}

/// Select only an accepted declared wait for the protected journal index.
pub(crate) fn declared_stop_index<'a>(
    audit: &'a serde_json::Value,
    context: &StopContext<'_>,
    observed_at_ms: i64,
) -> Option<(i64, &'a str, i64)> {
    let scope = audit["facts"]["assignment"]["since_ms"].as_i64()?;
    if let Some((id, proof)) = request::accepted_evidence(audit, scope) {
        return proof.journal_matches(context, observed_at_ms).then_some((
            scope,
            id,
            proof.lease.expires_at_ms,
        ));
    }
    let (_, id, proof) = accepted_wait_evidence(audit, scope)?;
    (proof.declared_case.is_some()
        && proof.scope_set_at_ms == scope
        && proof.recipient.address.eq_ignore_ascii_case(context.lane)
        && proof.recipient.session.as_str() == context.session
        && (proof.running_at_ms..proof.expires_at_ms).contains(&observed_at_ms))
    .then_some((scope, id, proof.expires_at_ms))
}

pub(super) fn recipient_has_saved_wait(
    target: &Target,
    session: &str,
    scope_set_at_ms: i64,
) -> bool {
    saved_stop(&StopContext {
        program: &target.program,
        lane: &target.lane,
        session,
        child: None,
    })
    .ok()
    .flatten()
    .as_ref()
    .and_then(|record| accepted_wait_for_scope(record, scope_set_at_ms))
    .is_some()
}

fn declared_wait_for_scope(
    context: &StopContext<'_>,
    scope_set_at_ms: i64,
) -> Result<Option<AcceptedWait>, &'static str> {
    Ok(saved_declared_stop(context, scope_set_at_ms)?
        .as_ref()
        .and_then(|record| accepted_wait_for_scope(record, scope_set_at_ms))
        .filter(|wait| wait.evidence.declared_case.is_some()))
}

fn saved_wait(report: &Report) -> Result<Option<AcceptedWait>, &'static str> {
    let context = StopContext {
        program: &report.program,
        lane: &report.lane,
        session: &report.binding.session,
        child: None,
    };
    if report.declared_build_route {
        declared_wait_for_scope(&context, report.scope_set_at_ms)
    } else {
        Ok(saved_stop(&context)?
            .as_ref()
            .and_then(|record| accepted_wait(record, report)))
    }
}

impl AcceptedWait {
    #[implements("FR-058-AC-2", "FR-062-AC-2")]
    fn matches(&self, lease: &CodexWakeLease) -> bool {
        let mut expected = LeaseEvidence::new(lease, true);
        expected.expires_at_ms = self.evidence.expires_at_ms;
        expected
            .declared_case
            .clone_from(&self.evidence.declared_case);
        self.id == lease.id
            && self.ticket == lease.request.ticket
            && self.evidence == expected
            && self.evidence.expires_at_ms <= lease.expires_at_ms
            && (expected.running_at_ms..self.evidence.expires_at_ms)
                .contains(&self.stop.observed_at_ms)
    }
}

fn same_thread_replacement(former: &WorkBinding, current: &WorkBinding) -> bool {
    former.process_id != 0
        && current.process_id != 0
        && former.process_id != current.process_id
        && former.kind == "codex"
        && former.address == current.address
        && former.machine == current.machine
        && former.pane == current.pane
        && former.session == current.session
        && former.kind == current.kind
}

#[implements("FR-058-AC-5")]
fn fence_recipient(
    former: &WorkBinding,
    binding: &Binding,
    fence: impl FnOnce(u32) -> bool,
    verify_attachment: impl FnOnce(&Binding) -> Result<(), &'static str>,
) -> Result<FencedRecipient, &'static str> {
    let current = work_binding(binding).ok_or("invalid replacement native Codex binding")?;
    if !same_thread_replacement(former, &current) {
        return Err("replacement Codex binding differs beyond its process");
    }
    if !fence(former.process_id) {
        return Err("former Codex process is live or its absence is unverified");
    }
    verify_attachment(binding)?;
    let mut original = binding.clone();
    original.process_id = former.process_id;
    Ok(FencedRecipient(original))
}

fn verify_replacement(
    program: &str,
    former: &WorkBinding,
    binding: &Binding,
) -> Result<FencedRecipient, &'static str> {
    #[cfg(target_os = "linux")]
    {
        if relay_core::machine_name().ok().as_ref() != Some(&former.machine) {
            return Err("replacement Codex process fencing requires the original local host");
        }
        fence_recipient(former, binding, former_pid_absent, |binding| {
            crate::agents::lead_eval::verify_resume_attachment(Some(program), binding)
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (program, former, binding);
        Err("local replacement Codex process fencing unavailable")
    }
}

#[cfg(target_os = "linux")]
fn former_pid_absent(pid: u32) -> bool {
    i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .is_some_and(|pid| rustix::process::test_kill_process(pid) == Err(rustix::io::Errno::SRCH))
}

pub(super) fn resume_projection_binding(report: &Report) -> Result<FencedRecipient, &'static str> {
    if !report.native_complete || !report.codex_delivery_known {
        return Err("replacement Codex native lifecycle unavailable");
    }
    if let Some(wait) = request::saved(report)? {
        return verify_replacement(&report.program, wait.recipient(), &report.binding);
    }
    let wait = saved_wait(report)?.ok_or("no accepted Stop for the replacement Codex thread")?;
    if wait.evidence.declared_case.is_none() {
        return Err("accepted Stop has no declared case receipt");
    }
    verify_replacement(&report.program, &wait.evidence.recipient, &report.binding)
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RegisteredWake {
    pub(super) wake: String,
    job: String,
    attempt_sha256: String,
    expires_at_ms: i64,
    request: CodexWakeRequest,
    watcher: WorkBinding,
    recipient: WorkBinding,
    scope_revision: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    accepted_stop: Option<StopReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    completion: Option<CodexWakeCompletion>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub(crate) enum WakeRegistration {
    Attempt(RegisteredWake),
    Request(Box<request::RegisteredRequest>),
}

impl From<RegisteredWake> for WakeRegistration {
    fn from(wake: RegisteredWake) -> Self {
        Self::Attempt(wake)
    }
}

impl RegisteredWake {
    fn new(
        lease: &CodexWakeLease,
        accepted_stop: Option<StopReference>,
        completion: Option<CodexWakeCompletion>,
    ) -> Self {
        Self {
            wake: format!("{ID_PREFIX}{}", lease.id),
            job: lease.request.attempt_sha256.chars().take(16).collect(),
            attempt_sha256: lease.request.attempt_sha256.clone(),
            expires_at_ms: lease.expires_at_ms,
            request: lease.request.clone(),
            watcher: lease.watcher.clone(),
            recipient: lease.recipient.clone(),
            scope_revision: lease.scope_revision,
            accepted_stop,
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
        let now = crate::work_scope::now_ms();
        let assigned_builds = match assigned_builds(row, now) {
            Ok(assigned_builds) => assigned_builds,
            Err(reason) => return recovery::RecoveryRow::state(lane, "UNKNOWN", Some(reason)),
        };
        if assigned_builds == AssignedBuilds::None {
            return recovery::RecoveryRow::state(
                lane,
                "SKIPPED",
                Some("no attributed running build"),
            );
        }
        let target = Target {
            program: program.name().into(),
            lane: row.lane.clone(),
        };
        let declared = super::read_work_with_timeout(&target, None, Duration::from_secs(2))
            .and_then(|work| {
                crate::agents::lead_eval::child_dispatch_enabled(&target.program, &work.binding)
                    .map_err(
                        |_| "verified native role configuration is unavailable or inconsistent",
                    )
            });
        let declared = match declared {
            Ok(declared) => declared,
            Err(reason) => return recovery::RecoveryRow::state(lane, "UNKNOWN", Some(reason)),
        };
        let cached_lease_active = self
            .lease
            .as_ref()
            .is_some_and(|lease| lease.expires_at_ms > now);
        if assigned_builds == AssignedBuilds::TerminalOnly && !cached_lease_active {
            match may_skip_terminal_row(program, row, declared) {
                Ok(true) => {
                    return recovery::RecoveryRow::state(
                        lane,
                        "SKIPPED",
                        Some("no attributed running build"),
                    );
                }
                Ok(false) => {}
                Err(reason) => return recovery::RecoveryRow::state(lane, "UNKNOWN", Some(reason)),
            }
        }
        let snapshot = if declared {
            None
        } else {
            let Some(snapshot) = recovery::codex_cached_tracker_snapshot(&[row]) else {
                return recovery::RecoveryRow::state(
                    lane,
                    "UNKNOWN",
                    Some("complete tracker cache unavailable"),
                );
            };
            Some(snapshot)
        };
        let result = self
            .observe(program, row, snapshot.as_ref(), &mut relay, &watcher)
            .unwrap_or_else(|reason| recovery::RecoveryRow::state(lane, "UNKNOWN", Some(reason)));
        if let Some(snapshot) = &snapshot {
            super::sources::record(
                program.name(),
                &[row],
                snapshot,
                std::slice::from_ref(&result),
                fleet.run_ms,
            );
        } else {
            super::sources::record_declared_build(program.name(), row, &result, fleet.run_ms);
        }
        result
    }

    fn observe(
        &mut self,
        program: &ProgramDefinition,
        row: &LaneRow,
        snapshot: Option<&crate::WorkspaceSnapshot>,
        relay: &mut relay_core::Relay,
        watcher: &WorkBinding,
    ) -> Result<recovery::RecoveryRow, &'static str> {
        let target = Target {
            program: program.name().into(),
            lane: row.lane.clone(),
        };
        let report = inspect_with_native_mode(
            &target,
            false,
            Some(row),
            snapshot,
            &mut None,
            None,
            &mut None,
            EvaluationMode::BuildWake,
        )?;
        let now = crate::work_scope::now_ms();
        if report.program_revision != program.revision() {
            return Err("Codex wake program revision changed");
        }
        if report.declared_build_route != snapshot.is_none() {
            return Err("Codex build authority changed during the watch observation");
        }
        if !report.native_complete || report.binding.kind != "codex" {
            return Err("verified Codex native lifecycle unavailable");
        }
        let source_time = row
            .activity
            .as_ref()
            .and_then(|activity| activity.sources.builds_observed_at_ms)
            .ok_or("ix-build status observation time unavailable")?;
        if !fresh_ms(now, source_time, SOURCE_AGE_MS) {
            return Err("ix-build status observation is stale or future");
        }
        let recipient = work_binding(&report.binding).ok_or("invalid native Codex binding")?;
        let builds = report
            .builds
            .as_deref()
            .ok_or("attributed build inventory unavailable")?;
        let declared = report.declared_build_route;
        if declared
            && super::declared_policy::embedded()
                .is_ok_and(|policy| policy.format() == super::declared_policy::PolicyFormat::V2)
        {
            let current = relay
                .read_current_codex_wake(&report.lane)
                .map_err(|_| "current declared build registration unavailable")?;
            match current {
                Some(CodexWakeRegistration::V1(lease)) => self.lease = Some(lease),
                Some(CodexWakeRegistration::V2(lease)) => {
                    return request::observe(
                        row,
                        &report,
                        relay,
                        watcher,
                        &recipient,
                        Some(lease),
                        source_time,
                    );
                }
                None => {
                    return request::observe(
                        row,
                        &report,
                        relay,
                        watcher,
                        &recipient,
                        None,
                        source_time,
                    );
                }
            }
        }
        let accepted = saved_wait(&report)?;
        if !declared
            && accepted
                .as_ref()
                .is_some_and(|wait| wait.evidence.declared_case.is_some())
        {
            return Err("accepted declared wait requires current declared role authority");
        }
        let prior = self.lease.as_ref().filter(|lease| {
            lease.expires_at_ms > now && same_assignment(lease, &report, watcher, &recipient)
        });
        let restored = if declared && let Some(wait) = &accepted {
            let stored = read_accepted_lease(relay, &report, wait, now)?;
            if recipient == wait.evidence.recipient {
                if !wait.matches(&stored) || !same_assignment(&stored, &report, watcher, &recipient)
                {
                    return Err(
                        "declared build lease no longer matches the accepted Stop and assignment",
                    );
                }
                Some(stored)
            } else {
                let expected = rebound_lease(wait, &stored, &recipient)
                    .filter(|lease| same_assignment(lease, &report, watcher, &recipient))
                    .ok_or("replacement Codex lease differs from the accepted wait")?;
                let (case, assignment) = declared_case_for_delivery(&report, wait, &expected)?;
                if !report.wake_tickets.contains(&expected.request.ticket)
                    || !resumed_attempt_is_current(builds, wait, &expected, source_time)
                {
                    return Err("replacement Codex build differs from the accepted attempt");
                }
                if stored == expected {
                    if let Some(request) =
                        resumed_renewal_request(builds, &stored, now, source_time)
                    {
                        Some(renew_resumed_wait(
                            &stored,
                            &request,
                            |until| {
                                declared_build::retain_for_renewal(
                                    &stored,
                                    &wait.evidence.recipient,
                                    &case,
                                    until,
                                )
                            },
                            || {
                                relay
                                    .renew_scoped_codex_wake_lease(&stored, &request)
                                    .map_err(|_| "resumed Codex wake renewal unavailable")
                            },
                        )?)
                    } else {
                        Some(stored)
                    }
                } else {
                    replacement_rebind_eligibility(row, &report, &expected, Some(&assignment), now)
                        .map_err(RebindGap::reason)?;
                    Some(rebind_from_stored(
                        &stored,
                        &expected,
                        |previous| {
                            verify_replacement(&report.program, previous, &report.binding)
                                .map(|_| ())
                        },
                        |stored, replacement| {
                            guarded_child_wake(&report, &assignment, |guard| {
                                relay
                                    .rebind_scoped_codex_wake_guarded(stored, replacement, guard)
                                    .map_err(|_| "replacement Codex wake lease rebind unavailable")
                            })
                        },
                    )?)
                }
            }
        } else {
            restore_wait(prior, accepted.as_ref(), |id| {
                relay
                    .read_codex_wake(&report.lane, id)
                    .map_err(|_| "Codex wake registration unavailable")
            })?
        };
        let previous = restored
            .as_ref()
            .filter(|lease| {
                lease.expires_at_ms > now && same_assignment(lease, &report, watcher, &recipient)
            })
            .or(prior);
        if declared && accepted.is_some() && previous.is_some() {
            retain_declared_stop(
                &StopContext {
                    program: &report.program,
                    lane: &report.lane,
                    session: &report.binding.session,
                    child: None,
                },
                report.scope_set_at_ms,
            )?;
        }
        if let Some(lease) = previous
            && let Some(completion) = completion_for(builds, lease, source_time)
        {
            let assignment = if declared
                && let Some(wait) = accepted
                    .as_ref()
                    .filter(|wait| accepted_terminal(&report, wait, lease, &completion))
            {
                let (case, assignment) = declared_case_for_delivery(&report, wait, lease)?;
                let task = terminal_duty(lease, &completion);
                let request =
                    recovery::wake_request(&report, &task.ticket, task.action, &task.subject)?;
                let spent = relay
                    .recovery_spent(&report.lane)
                    .map_err(|_| "declared build delivery claim unavailable")?;
                if spent.contains(&request.claim) {
                    let mut result = recovery::RecoveryRow::state(&report.lane, "DUPLICATE", None);
                    result.ticket = Some(lease.request.ticket.clone());
                    result.action = Some(task.action);
                    result.codex_wake = Some(
                        RegisteredWake::new(lease, Some(wait.stop.clone()), Some(completion))
                            .into(),
                    );
                    self.lease = None;
                    return Ok(result);
                }
                let observed = declared_build::identity(
                    &case.identity.case_id,
                    &lease.request.ticket,
                    &report.binding.session,
                    &assignment.revision,
                    &completion.attempt_sha256,
                )?;
                case.evaluate(
                    BuildPhase::Wake,
                    observed,
                    [
                        ("wait_registration_current", true),
                        ("terminal_build_verified", true),
                        ("accepted_wait_stop_matches", true),
                        ("delivery_unclaimed", true),
                    ],
                    EffectResult::Wake,
                )?;
                Some(assignment)
            } else {
                None
            };
            let idle = match assignment.as_ref() {
                Some(assignment) => {
                    governed_idle_delivery(row, &report, &recipient, assignment, now)
                }
                None => !declared && recovery::eligible_row(row, &report),
            };
            let result = recover(
                idle,
                &report,
                lease,
                &completion,
                accepted.as_ref(),
                |request| {
                    if declared {
                        let assignment = assignment
                            .as_ref()
                            .ok_or("governed build delivery requires a verified case assignment")?;
                        return guarded_child_wake(&report, assignment, |guard| {
                            relay
                                .recover_codex_wake_guarded(
                                    request,
                                    watcher,
                                    &recipient,
                                    true,
                                    &completion,
                                    guard,
                                )
                                .map_err(|_| "protected Codex wake outcome unavailable")
                        });
                    }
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

        if let Some(lease) = previous
            && let Some(wait) = &accepted
            && lease.recipient != wait.evidence.recipient
        {
            let mut result = recovery::RecoveryRow::state(&row.lane, "WAIT_REGISTERED", None);
            result.ticket = Some(lease.request.ticket.clone());
            result.codex_wake =
                Some(RegisteredWake::new(lease, Some(wait.stop.clone()), None).into());
            return Ok(result);
        }

        let request = running_request(&report, source_time, previous)?;
        let Some(request) = request else {
            return Ok(recovery::RecoveryRow::state(
                &row.lane,
                "SKIPPED",
                Some("no attributed running build"),
            ));
        };
        let declared_case = if declared {
            if report.declared_build_pending_move {
                return Err("declared build registration has a pending independent case move");
            }
            Some(registration_case(
                &report,
                &request,
                &recipient,
                accepted.as_ref().is_some_and(|wait| {
                    wait.evidence.declared_case.is_some()
                        && wait.ticket == request.ticket
                        && wait.evidence.attempt_sha256 == request.attempt_sha256
                }),
            )?)
        } else {
            None
        };
        let lease = relay
            .register_codex_wake(&request, watcher, &recipient)
            .map_err(|_| "Codex wake registration unavailable")?
            .ok_or("Codex wake registration refused")?;
        if let Some(case) = declared_case.as_ref() {
            declared_build::bind(&lease, case)?;
        }
        let mut result = recovery::RecoveryRow::state(&row.lane, "WAIT_REGISTERED", None);
        result.ticket = Some(request.ticket);
        let stop = accepted
            .filter(|accepted| accepted.matches(&lease))
            .map(|accepted| accepted.stop);
        result.codex_wake = Some(RegisteredWake::new(&lease, stop, None).into());
        self.lease = Some(lease);
        Ok(result)
    }
}

#[implements("FR-058-AC-5")]
fn read_accepted_lease(
    relay: &mut relay_core::Relay,
    report: &Report,
    wait: &AcceptedWait,
    now: i64,
) -> Result<CodexWakeLease, &'static str> {
    relay
        .read_codex_wake(&report.lane, &wait.id)
        .map_err(|_| "accepted Codex wake lease unavailable")?
        .filter(|lease| lease.expires_at_ms > now)
        .ok_or("accepted Codex wake lease is missing, expired, or no longer current")
}

fn resumed_attempt_is_current(
    builds: &[super::sources::Build],
    wait: &AcceptedWait,
    lease: &CodexWakeLease,
    observed_at_ms: i64,
) -> bool {
    if let Some(completion) = completion_for(builds, lease, observed_at_ms) {
        return wait.stop.observed_at_ms <= completion.finished_at_ms;
    }
    resumed_attempt_running(builds, lease, observed_at_ms)
}

fn resumed_attempt_running(
    builds: &[super::sources::Build],
    lease: &CodexWakeLease,
    observed_at_ms: i64,
) -> bool {
    let request = &lease.request;
    let mut running = builds
        .iter()
        .filter(|build| build.ticket == request.ticket)
        .filter_map(|build| build.running_attempt(request.ticket_epoch_ms, observed_at_ms));
    running.next().is_some_and(|attempt| {
        attempt.attempt_sha256 == request.attempt_sha256
            && attempt.queued_at_ms == request.queued_at_ms
            && attempt.running_at_ms == request.running_at_ms
    }) && running.next().is_none()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RebindGap {
    Recipient,
    Assignment,
    LaneClass,
    Paused,
    LaneEvidence,
    NativeBinding,
    ChildJournal(&'static str),
    Native(NativeQuiescenceGap),
    RelayInputUnavailable,
    RelayInputPending,
    BuildInventory,
    BuildFreshness,
    ClientInventory,
    ForegroundClient,
    CompetingBuild,
    ExactBuild,
}

impl RebindGap {
    fn reason(self) -> &'static str {
        match self {
            Self::Recipient => {
                "replacement Codex rebind recipient differs from the verified binding"
            }
            Self::Assignment => "replacement Codex rebind has a different session or assignment",
            Self::LaneClass => "replacement Codex rebind requires a waiting or idle lane",
            Self::Paused => "replacement Codex rebind is paused",
            Self::LaneEvidence => "replacement Codex rebind lane evidence is incomplete",
            Self::NativeBinding => {
                "replacement Codex rebind host, pane, or native binding is unverified"
            }
            Self::ChildJournal(reason) => reason,
            Self::Native(NativeQuiescenceGap::Turn) => {
                "replacement Codex rebind has an open or unverified native turn"
            }
            Self::Native(NativeQuiescenceGap::ToolInventory) => {
                "replacement Codex rebind native tool inventory is unavailable"
            }
            Self::Native(NativeQuiescenceGap::OpenTool) => {
                "replacement Codex rebind has an open native tool call"
            }
            Self::Native(NativeQuiescenceGap::WorkerInventory) => {
                "replacement Codex rebind native worker inventory is incomplete"
            }
            Self::Native(NativeQuiescenceGap::ActiveWorker) => {
                "replacement Codex rebind has an active native child"
            }
            Self::Native(NativeQuiescenceGap::Timing) => {
                "replacement Codex rebind native lifecycle timestamps are unverified"
            }
            Self::RelayInputUnavailable => {
                "replacement Codex rebind Relay input evidence is unavailable"
            }
            Self::RelayInputPending => "replacement Codex rebind has pending Relay input",
            Self::BuildInventory => "replacement Codex rebind build inventory is unavailable",
            Self::BuildFreshness => {
                "replacement Codex rebind build observation is missing, stale or future"
            }
            Self::ClientInventory => {
                "replacement Codex rebind foreground build client inventory is unavailable"
            }
            Self::ForegroundClient => "replacement Codex rebind has a foreground build client",
            Self::CompetingBuild => {
                "replacement Codex rebind requires exactly one running build and no queued builds"
            }
            Self::ExactBuild => {
                "replacement Codex rebind running build does not match the exact leased attempt"
            }
        }
    }
}

#[implements("FR-058-AC-5")]
fn replacement_rebind_eligibility(
    row: &LaneRow,
    report: &Report,
    expected: &CodexWakeLease,
    assignment: Option<&AssignmentRevision>,
    now: i64,
) -> Result<(), RebindGap> {
    let Some((builds, source_time)) =
        replacement_quiescence(row, report, &expected.recipient, assignment, now)?
    else {
        return Ok(());
    };
    if (builds.running, builds.queued) != (1, 0) {
        return Err(RebindGap::CompetingBuild);
    }
    if !resumed_attempt_running(&builds.tickets, expected, source_time) {
        return Err(RebindGap::ExactBuild);
    }
    Ok(())
}

#[implements("FR-058-AC-2", "FR-058-AC-5")]
fn governed_idle_delivery(
    row: &LaneRow,
    report: &Report,
    recipient: &WorkBinding,
    assignment: &AssignmentRevision,
    now: i64,
) -> bool {
    replacement_quiescence(row, report, recipient, Some(assignment), now)
        .is_ok_and(|active| active.is_none())
}

/// A rebind needs either ordinary idle evidence or a quiescent waiting lane
/// whose active producer work is separately accounted for by its exact lease.
fn replacement_quiescence<'a>(
    row: &'a LaneRow,
    report: &Report,
    recipient: &WorkBinding,
    assignment: Option<&AssignmentRevision>,
    now: i64,
) -> Result<Option<(&'a crate::fleet::activity::Builds, i64)>, RebindGap> {
    if work_binding(&report.binding).as_ref() != Some(recipient) {
        return Err(RebindGap::Recipient);
    }
    if report.declared_build_route != assignment.is_some() {
        return Err(RebindGap::ChildJournal(
            "governed build wake requires its current case assignment",
        ));
    }
    let activity = row.activity.as_ref().ok_or(RebindGap::LaneEvidence)?;
    let input = &activity.sources;
    let builds = input
        .builds
        .value
        .as_ref()
        .filter(|_| input.builds.unknown.is_none())
        .ok_or(RebindGap::BuildInventory)?;
    if builds
        .observed_client_count
        .ok_or(RebindGap::ClientInventory)?
        != 0
    {
        return Err(RebindGap::ForegroundClient);
    }
    if assignment.is_none() && recovery::eligible_row(row, report) {
        return Ok(None);
    }
    if row.pause.is_some() {
        return Err(RebindGap::Paused);
    }
    if !row.evidence_complete {
        return Err(RebindGap::LaneEvidence);
    }
    if !report.native_complete
        || !input.pane_live
        || input.host_probe.value != Some(true)
        || input.host_probe.unknown.is_some()
    {
        return Err(RebindGap::NativeBinding);
    }
    if !recovery::observed_assignment_matches(row, report)
        || input
            .turn
            .value
            .as_ref()
            .and_then(|turn| turn.session_id.value())
            != Some(&report.binding.session)
    {
        return Err(RebindGap::Assignment);
    }
    if activity.signals.turn_open != Some(false) {
        return Err(RebindGap::Native(NativeQuiescenceGap::Turn));
    }
    let queue = activity
        .signals
        .relay_input
        .ok_or(RebindGap::RelayInputUnavailable)?;
    if queue.queued != 0 || queue.in_flight != 0 {
        return Err(RebindGap::RelayInputPending);
    }
    if let Some(assignment) = assignment {
        current_child_fence(report)
            .and_then(|fence| fence.verify_empty_for(&report.program, &report.binding, assignment))
            .map_err(RebindGap::ChildJournal)?;
        guarded_native_quiescence(input, now).map_err(RebindGap::Native)?;
    } else {
        native_quiescence(input, now).map_err(RebindGap::Native)?;
    }
    let source_time = input
        .builds_observed_at_ms
        .filter(|at| fresh_ms(now, *at, SOURCE_AGE_MS))
        .ok_or(RebindGap::BuildFreshness)?;
    match row.class {
        crate::fleet::ClassKind::Idle
            if assignment.is_some()
                && (builds.running, builds.queued, builds.processes) == (0, 0, 0) =>
        {
            Ok(None)
        }
        crate::fleet::ClassKind::Waiting => Ok(Some((builds, source_time))),
        _ => Err(RebindGap::LaneClass),
    }
}

#[implements("FR-058-AC-5")]
fn resumed_renewal_request(
    builds: &[super::sources::Build],
    lease: &CodexWakeLease,
    now: i64,
    observed_at_ms: i64,
) -> Option<CodexWakeRequest> {
    ((1..=RESUMED_RENEWAL_WINDOW_MS).contains(&lease.expires_at_ms.saturating_sub(now))
        && observed_at_ms > lease.request.observed_at_ms
        && completion_for(builds, lease, observed_at_ms).is_none()
        && resumed_attempt_running(builds, lease, observed_at_ms))
    .then(|| CodexWakeRequest {
        observed_at_ms,
        ..lease.request.clone()
    })
}

fn verified_resumed_renewal(
    stored: &CodexWakeLease,
    renewed: &CodexWakeLease,
    request: &CodexWakeRequest,
) -> bool {
    let exact = CodexWakeLease {
        request: request.clone(),
        observed_at_ms: renewed.observed_at_ms,
        expires_at_ms: renewed.expires_at_ms,
        ..stored.clone()
    };
    renewed == &exact
        && renewed.observed_at_ms >= request.observed_at_ms
        && renewed.observed_at_ms > stored.observed_at_ms
        && renewed.expires_at_ms > stored.expires_at_ms
}

#[implements("FR-058-AC-5")]
fn renew_resumed_wait(
    stored: &CodexWakeLease,
    request: &CodexWakeRequest,
    retain_case: impl FnOnce(i64) -> Result<(), &'static str>,
    renew_lease: impl FnOnce() -> Result<Option<CodexWakeLease>, &'static str>,
) -> Result<CodexWakeLease, &'static str> {
    let duration = stored
        .expires_at_ms
        .checked_sub(stored.observed_at_ms)
        .filter(|duration| *duration > 0)
        .ok_or("resumed Codex wake has an invalid lease duration")?;
    // The pinned Relay grants the same duration and requires the old lease to
    // remain live at the CAS. Retain the original proof before any possible commit.
    let until = stored
        .expires_at_ms
        .checked_add(duration)
        .ok_or("resumed Codex wake retention deadline is invalid")?;
    retain_case(until)?;
    renew_lease()?
        .filter(|lease| {
            lease.expires_at_ms <= until && verified_resumed_renewal(stored, lease, request)
        })
        .ok_or("resumed Codex wake renewal refused or lease expired")
}

fn rebound_lease(
    wait: &AcceptedWait,
    stored: &CodexWakeLease,
    recipient: &WorkBinding,
) -> Option<CodexWakeLease> {
    let former = &wait.evidence.recipient;
    if wait.evidence.declared_case.is_none()
        || !same_thread_replacement(former, recipient)
        || (&stored.recipient != former && !same_thread_replacement(former, &stored.recipient))
    {
        return None;
    }
    let mut lease = stored.clone();
    lease.recipient = former.clone();
    if !wait.matches(&lease) {
        return None;
    }
    lease.recipient = recipient.clone();
    Some(lease)
}

#[implements("FR-058-AC-5")]
fn rebind_from_stored(
    stored: &CodexWakeLease,
    expected: &CodexWakeLease,
    fence: impl FnOnce(&WorkBinding) -> Result<(), &'static str>,
    rebind: impl FnOnce(&CodexWakeLease, &WorkBinding) -> Result<Option<CodexWakeLease>, &'static str>,
) -> Result<CodexWakeLease, &'static str> {
    fence(&stored.recipient)?;
    rebind(stored, &expected.recipient)?
        .filter(|lease| lease == expected)
        .ok_or("replacement Codex wake lease rebind was refused or the lease expired")
}

#[implements("FR-058-AC-2", "FR-058-AC-5")]
fn guarded_child_wake<T>(
    report: &Report,
    assignment: &AssignmentRevision,
    effect: impl FnOnce(CodexWakeChildGuard<'_>) -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    current_child_fence(report)?.with_wake_guard(
        &report.program,
        &report.binding,
        assignment,
        effect,
    )
}

fn current_child_fence(
    report: &Report,
) -> Result<&super::declared_child::JournalFence, &'static str> {
    report
        .child_journal_fence
        .as_ref()
        .ok_or("governed build wake requires a verified protected child journal fence")
}

fn declared_work(report: &Report) -> Result<(Snapshot, AssignmentRevision), &'static str> {
    let work = read_declared_work(report)?;
    if work.binding != report.binding
        || work.paused.is_some()
        || work.scope.as_ref().map(|scope| scope.set_at_ms) != Some(report.scope_set_at_ms)
    {
        return Err("declared build lane assignment changed");
    }
    let assignment = super::epochs::read_assignment_revision(&work)
        .ok_or("declared build assignment revision unavailable")?;
    Ok((work, assignment))
}

fn read_declared_work(report: &Report) -> Result<Snapshot, &'static str> {
    #[cfg(test)]
    if let Some(work) = tests::readback_fixture() {
        return Ok(work);
    }
    super::read_work_with_timeout(
        &Target {
            program: report.program.clone(),
            lane: report.lane.clone(),
        },
        None,
        Duration::from_secs(2),
    )
}

fn current_declared_case<'a>(
    report: &'a Report,
    ticket: &str,
) -> Result<(&'a CaseRecord, super::epochs::AssignmentRevision), &'static str> {
    let view = report
        .declared_build_cases
        .as_ref()
        .filter(|view| view.missing_tickets.is_empty() && view.cases.len() == report.assigned.len())
        .ok_or("complete protected case projection unavailable for declared build")?;
    let (work, assignment) = declared_work(report)?;
    if view.cases.iter().any(|case| {
        case.binding != work.binding
            || case.scope_revision != assignment.revision
            || Some(&case.assignment_epoch_ms) != assignment.tickets.get(&case.ticket)
    }) {
        return Err("declared build case projection changed with the assignment");
    }
    let case = view
        .cases
        .iter()
        .find(|case| case.ticket == ticket)
        .ok_or("running build has no exact declared case")?;
    Ok((case, assignment))
}

#[implements("FR-058-AC-5")]
fn declared_case_for_delivery(
    report: &Report,
    wait: &AcceptedWait,
    lease: &CodexWakeLease,
) -> Result<(declared_build::CaseLease, super::epochs::AssignmentRevision), &'static str> {
    let (case, assignment) = if wait.matches(lease) {
        if report.declared_build_pending_move {
            return Err("declared build wake has a pending independent case move");
        }
        current_declared_case(report, &lease.request.ticket)?
    } else {
        let resumed = report
            .resumed_build
            .as_ref()
            .ok_or("protected case projection unavailable for replacement Codex")?;
        if resumed.pending_move {
            return Err("replacement Codex build wake has a pending independent case move");
        }
        let (work, assignment) = declared_work(report)?;
        let fenced = verify_replacement(&report.program, &wait.evidence.recipient, &work.binding)?;
        if fenced.binding() != resumed.former.binding()
            || rebound_lease(wait, lease, &lease.recipient).as_ref() != Some(lease)
            || !same_assignment(lease, report, &lease.watcher, &lease.recipient)
            || work_binding(&work.binding).as_ref() != Some(&lease.recipient)
            || resumed.cases.cases.iter().any(|case| {
                &case.binding != fenced.binding()
                    || case.scope_revision != assignment.revision
                    || Some(&case.assignment_epoch_ms) != assignment.tickets.get(&case.ticket)
            })
        {
            return Err("replacement Codex case changed with the assignment");
        }
        let case = resumed
            .cases
            .cases
            .iter()
            .find(|case| case.ticket == lease.request.ticket)
            .ok_or("accepted build has no exact protected case for replacement Codex")?;
        (case, assignment)
    };
    let case_lease = matching_declared_case(wait, lease)?;
    let observed = case_lease.observe(
        &lease.request,
        &wait.evidence.recipient,
        &assignment.revision,
    )?;
    if assignment.revision.parse::<u64>().ok() != Some(lease.scope_revision)
        || assignment.tickets.get(&lease.request.ticket) != Some(&lease.request.ticket_epoch_ms)
        || !case_lease.agrees(&observed)
        || !case_lease.matches_case(case)
    {
        return Err("declared build wake case changed");
    }
    Ok((case_lease, assignment))
}

fn registration_case(
    report: &Report,
    request: &CodexWakeRequest,
    recipient: &WorkBinding,
    accepted_declared_wait: bool,
) -> Result<declared_build::CaseLease, &'static str> {
    let (current, assignment) = current_declared_case(report, &request.ticket)?;
    if let Some(case) = declared_build::read(request, recipient)? {
        let observed = case.observe(request, recipient, &assignment.revision)?;
        if case.agrees(&observed) && case.matches_case(current) {
            return Ok(case);
        }
        return Err("declared build registration changed its case binding");
    }
    if accepted_declared_wait {
        return Err("accepted declared wait has no exact case lease");
    }
    declared_build::CaseLease::admit(current, request, recipient, &assignment.revision)
}

fn matching_declared_case(
    wait: &AcceptedWait,
    lease: &CodexWakeLease,
) -> Result<declared_build::CaseLease, &'static str> {
    let proof = wait
        .evidence
        .declared_case
        .as_ref()
        .ok_or("accepted Stop has no declared case receipt")?;
    let case = declared_build::read(&lease.request, &wait.evidence.recipient)?
        .ok_or("accepted declared wait has no exact case lease")?;
    if proof.case_id != case.identity.case_id
        || proof.assignment_generation != case.identity.assignment_generation
    {
        return Err("accepted Stop does not match the declared case lease");
    }
    Ok(case)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AssignedBuilds {
    None,
    Unfinished,
    TerminalOnly,
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
fn assigned_builds(row: &LaneRow, now: i64) -> Result<AssignedBuilds, &'static str> {
    let activity = row
        .activity
        .as_ref()
        .ok_or("attributed build inventory unavailable")?;
    let source_time = activity
        .sources
        .builds_observed_at_ms
        .ok_or("ix-build status observation time unavailable")?;
    if !fresh_ms(now, source_time, SOURCE_AGE_MS) {
        return Err("ix-build status observation is stale or future");
    }
    let builds = activity
        .sources
        .builds
        .value
        .as_ref()
        .filter(|_| activity.sources.builds.unknown.is_none())
        .ok_or("attributed build inventory unavailable")?;
    let scope = row
        .scope
        .as_ref()
        .ok_or("current ticket assignment unavailable")?;
    if scope.refs.is_empty() || scope.set_at_ms <= 0 || scope.set_at_ms > source_time {
        return Err("current ticket assignment unavailable");
    }
    let mut assigned = std::collections::BTreeSet::new();
    for reference in &scope.refs {
        if reference.kind != crate::work_scope::ScopeRefKind::Ticket
            || !crate::work_scope::is_ticket_identifier(&reference.id)
            || !assigned.insert(reference.id.to_ascii_uppercase())
        {
            return Err("current ticket assignment unavailable");
        }
    }
    let mut matching = builds
        .tickets
        .iter()
        .filter(|build| assigned.contains(&build.ticket.to_ascii_uppercase()));
    let Some(first) = matching.next() else {
        return Ok(AssignedBuilds::None);
    };
    Ok(
        if first.finished.is_none() || matching.any(|build| build.finished.is_none()) {
            AssignedBuilds::Unfinished
        } else {
            AssignedBuilds::TerminalOnly
        },
    )
}

fn stop_may_have_codex_wake(record: &StopRecord) -> bool {
    let decision = &record.decision;
    decision["outcome"] == "allowed"
        && decision["action"] == "allow"
        && decision["facts"]["source_evidence"]
            .as_array()
            .is_some_and(|items| {
                items.iter().any(|item| {
                    item["source_evidence"]["kind"] == "wake"
                        && item["source_evidence"]["registry"]["requested_id"]
                            .as_str()
                            .is_some_and(|id| id.starts_with(ID_PREFIX))
                })
            })
}

fn may_skip_terminal_build(stop: Option<&StopRecord>) -> bool {
    !stop.is_some_and(stop_may_have_codex_wake)
}

fn may_skip_terminal_row(
    program: &ProgramDefinition,
    row: &LaneRow,
    declared: bool,
) -> Result<bool, &'static str> {
    let session = row
        .session_id
        .as_deref()
        .filter(|session| !session.trim().is_empty())
        .ok_or("verified lane session unavailable")?;
    let context = StopContext {
        program: program.name(),
        lane: &row.lane,
        session,
        child: None,
    };
    if declared {
        let scope = row
            .scope
            .as_ref()
            .ok_or("current ticket assignment unavailable")?;
        Ok(may_skip_terminal_build(
            saved_declared_stop(&context, scope.set_at_ms)?.as_ref(),
        ))
    } else {
        Ok(may_skip_terminal_build(saved_stop(&context)?.as_ref()))
    }
}

#[implements("FR-058-AC-2", "FR-058-AC-3")]
fn restore_wait(
    cached: Option<&CodexWakeLease>,
    accepted: Option<&AcceptedWait>,
    read: impl FnOnce(&str) -> Result<Option<CodexWakeLease>, &'static str>,
) -> Result<Option<CodexWakeLease>, &'static str> {
    let Some(accepted) = accepted.filter(|stop| cached.is_none_or(|lease| lease.id != stop.id))
    else {
        return Ok(None);
    };
    Ok(read(&accepted.id)?.filter(|lease| accepted.matches(lease)))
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
    let watcher =
        current_caller_binding(coordinator).ok_or("coordinator work binding unavailable")?;
    Ok((relay, watcher))
}

fn current_caller_binding(address: &str) -> Option<WorkBinding> {
    let raw = crate::agents::run_with_output_limit(
        Command::new("agent-msg").args(["work", "snapshot"]),
        None,
        Duration::from_secs(2),
        1024 * 1024,
    )
    .ok()?;
    let work: Snapshot = serde_json::from_str(&raw).ok()?;
    if work.version != 3
        || !work.binding.address.eq_ignore_ascii_case(address)
        || !fresh_ms(
            crate::work_scope::now_ms(),
            work.observed_at_ms,
            SOURCE_AGE_MS,
        )
    {
        return None;
    }
    work_binding(&work.binding)
}

/// The existing reminder opens a read-only check in the genuine recipient's native pane.
#[implements("FR-057-AC-8", "FR-058-AC-2")]
pub(super) fn read_recipient(report: &Report, eligible: impl FnOnce(&str) -> bool) -> Option<Task> {
    let accepted = saved_wait(report).ok()??;
    if !eligible(&accepted.ticket) {
        return None;
    }
    read_recipient_wait(report, &accepted).ok().flatten()
}

#[implements("FR-058-AC-5")]
pub(super) fn read_exact_recipient(report: &Report, id: &str) -> Result<Task, &'static str> {
    if report.declared_build_route
        && let Some(wait) = request::saved(report)?
    {
        return request::read_recipient(report, id, &wait);
    }
    let wait = saved_wait(report)?
        .ok_or("accepted Stop for the requested Codex build wake unavailable")?;
    exact_recipient_task(report, &wait, id, read_recipient_wait)
}

fn exact_recipient_task(
    report: &Report,
    wait: &AcceptedWait,
    id: &str,
    read: impl FnOnce(&Report, &AcceptedWait) -> Result<Option<Task>, &'static str>,
) -> Result<Task, &'static str> {
    if wait.id != id || !report.wake_tickets.contains(&wait.ticket) {
        return Err("requested Codex build wake does not match the current accepted Stop");
    }
    read(report, wait)?.ok_or("Codex build wake is unspent or its terminal attempt is unavailable")
}

fn read_recipient_wait(
    report: &Report,
    accepted: &AcceptedWait,
) -> Result<Option<Task>, &'static str> {
    if !report.codex_delivery_known {
        return Err("current Codex delivery evidence unavailable");
    }
    let now = crate::work_scope::now_ms();
    let settings = load_core(Default::default()).map_err(|_| "Codex wake registry unavailable")?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_millis(350))
        .map_err(|_| "Codex wake registry unavailable")?
        .with_prefix(settings.prefix.value);
    let lease = read_accepted_lease(&mut relay, report, accepted, now)?;
    let caller = readback_caller(&mut relay, &settings.machine.value, &report.lane)?;
    if caller != lease.recipient {
        return Err("Codex readback caller is outside the current lease");
    }
    if report.declared_build_route || accepted.evidence.declared_case.is_some() {
        if !report.declared_build_route {
            return Err("accepted declared wait requires current declared role authority");
        }
        #[cfg(not(target_os = "linux"))]
        return Err("declared build readback requires the local verified Codex host");
        #[cfg(target_os = "linux")]
        {
            verify_native_readback(&report.binding)?;
            declared_case_for_delivery(report, accepted, &lease)?;
        }
    }
    let local_builds;
    let builds = if report.declared_build_route {
        report
            .builds
            .as_deref()
            .ok_or("attributed build inventory unavailable")?
    } else {
        local_builds =
            super::sources::local_builds(&report.lane, Instant::now() + Duration::from_millis(500))
                .ok_or("attributed build inventory unavailable")?;
        &local_builds
    };
    let spent = relay
        .recovery_spent(&report.lane)
        .map_err(|_| "Codex wake delivery claim unavailable")?;
    Ok(recipient_task(
        report,
        &lease,
        accepted,
        &caller,
        builds,
        &spent,
        crate::work_scope::now_ms(),
    ))
}

fn readback_caller(
    relay: &mut relay_core::Relay,
    machine: &relay_core::MachineName,
    lane: &str,
) -> Result<WorkBinding, &'static str> {
    #[cfg(test)]
    if let Some(fixture) = tests::readback_fixture() {
        return work_binding(&fixture.binding).ok_or("invalid test readback caller");
    }
    let caller = caller_lane(relay, machine).ok_or("verified Codex readback caller unavailable")?;
    if !caller.to_string().eq_ignore_ascii_case(lane) {
        return Err("Codex readback caller is outside the assigned lane");
    }
    current_caller_binding(lane).ok_or("Codex readback binding unavailable")
}

#[cfg(target_os = "linux")]
fn verify_native_readback(binding: &Binding) -> Result<(), &'static str> {
    #[cfg(test)]
    if let Some(fixture) = tests::readback_fixture() {
        return (fixture.binding == *binding)
            .then_some(())
            .ok_or("test readback caller changed");
    }
    crate::agents::lead_eval::verify_declared_wake_caller(binding)
}

#[implements("FR-057-AC-8", "FR-058-AC-1", "FR-058-AC-2")]
fn recipient_task(
    report: &Report,
    lease: &CodexWakeLease,
    accepted: &AcceptedWait,
    caller: &WorkBinding,
    builds: &[super::sources::Build],
    spent: &[String],
    now: i64,
) -> Option<Task> {
    if !report.codex_delivery_known
        || lease.expires_at_ms <= now
        || work_binding(&report.binding).as_ref() != Some(caller)
        || !same_assignment(lease, report, &lease.watcher, caller)
    {
        return None;
    }
    let completion = completion_for(builds, lease, now)?;
    let task = terminal_duty(lease, &completion);
    let request = recovery::wake_request(report, &task.ticket, task.action, &task.subject).ok()?;
    (accepted_terminal(report, accepted, lease, &completion) && spent.contains(&request.claim))
        .then_some(task)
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
    previous: Option<&CodexWakeLease>,
) -> Result<Option<CodexWakeRequest>, &'static str> {
    let mut running = report.builds.iter().flatten().filter_map(|build| {
        let epoch = report.epochs.since(&build.ticket, report.scope_set_at_ms);
        let attempt = build.running_attempt(epoch, observed_at_ms)?;
        if !report.wake_tickets.contains(&build.ticket)
            || previous.is_some_and(|prior| prior.request.attempt_sha256 != attempt.attempt_sha256)
        {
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
            observed_at_ms,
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
fn terminal_duty(lease: &CodexWakeLease, completion: &CodexWakeCompletion) -> Task {
    Task {
        ticket: lease.request.ticket.clone(),
        action: if completion.terminal_state == "succeeded" {
            "CHECK_WORK"
        } else {
            "CHECK_BUILD"
        },
        subject: format!(
            "build-{}-{}",
            &completion.attempt_sha256[..16],
            completion.terminal_state
        ),
    }
}

fn accepted_terminal(
    report: &Report,
    accepted: &AcceptedWait,
    lease: &CodexWakeLease,
    completion: &CodexWakeCompletion,
) -> bool {
    (accepted.matches(lease)
        || (report.declared_build_route
            && report.resumed_build.as_ref().is_some_and(|resumed| {
                !resumed.pending_move
                    && work_binding(resumed.former.binding()).as_ref()
                        == Some(&accepted.evidence.recipient)
            })
            && rebound_lease(accepted, lease, &lease.recipient).as_ref() == Some(lease)))
        && completion.lease_id == lease.id
        && completion.attempt_sha256 == lease.request.attempt_sha256
        && accepted.stop.observed_at_ms <= completion.finished_at_ms
}

#[implements("FR-058-AC-1", "FR-058-AC-2")]
fn recover(
    idle: bool,
    report: &Report,
    lease: &CodexWakeLease,
    completion: &CodexWakeCompletion,
    accepted: Option<&AcceptedWait>,
    send: impl FnOnce(&relay_core::RecoveryRequest) -> Result<RecoveryOutcome, &'static str>,
) -> Result<recovery::RecoveryRow, &'static str> {
    let task = terminal_duty(lease, completion);
    let accepted = accepted.filter(|wait| accepted_terminal(report, wait, lease, completion));
    let ticket = &task.ticket;
    let competing_work = report.executing.contains(ticket)
        || report
            .builds
            .iter()
            .flatten()
            .any(|build| &build.ticket == ticket && build.finished.is_none());
    let ready =
        idle && !competing_work && report.wake_tickets.contains(ticket) && accepted.is_some();
    let (outcome, reason) = if ready {
        let request = recovery::wake_request(report, ticket, task.action, &task.subject)?;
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
            Some("accepted Stop or current idle delivery unavailable"),
        )
    };
    let mut result = recovery::RecoveryRow::state(&report.lane, outcome, reason);
    result.ticket = Some(lease.request.ticket.clone());
    result.action = Some(task.action);
    result.codex_wake = Some(
        RegisteredWake::new(
            lease,
            accepted.map(|wait| wait.stop.clone()),
            Some(completion.clone()),
        )
        .into(),
    );
    Ok(result)
}

#[cfg(test)]
mod tests;
