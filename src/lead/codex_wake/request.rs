// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Request-keyed build waits and their protected native Stop receipts.

use relay_core::{
    CodexWakeAdmission, CodexWakeAdmissionEvidence, CodexWakeCompletionV2, CodexWakeLeaseV2,
    CodexWakeProvider, CodexWakeRequestV2, CodexWakeTerminalAdmission,
};
use sha2::{Digest, Sha256};

use super::*;
use crate::{
    fleet::contract::ixbuild::{RequestObservation, RequestPhase},
    lead::declared_policy::{self, Input, RequestBuildIdentity, Resolution},
};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StopEvidence {
    pub(crate) lease: CodexWakeLeaseV2,
    observation: RequestObservation,
    assignment: AssignmentRevision,
    policy_sha256: String,
    case_state: String,
}

pub(super) struct AcceptedRequestWait {
    proof: StopEvidence,
    stop: StopReference,
}

impl AcceptedRequestWait {
    pub(super) fn recipient(&self) -> &WorkBinding {
        &self.proof.lease.recipient
    }

    fn matches(&self, lease: &CodexWakeLeaseV2) -> bool {
        let former = &self.proof.lease;
        former.id == lease.id
            && former.watcher == lease.watcher
            && (former.recipient == lease.recipient
                || same_thread_replacement(&former.recipient, &lease.recipient))
            && former.scope_revision == lease.scope_revision
            && former.retained_tickets == lease.retained_tickets
            && former.claim == lease.claim
            && former.expires_at_ms <= lease.expires_at_ms
            && same_request(&former.request, &lease.request)
            && former
                .admission
                .as_ref()
                .is_none_or(|value| lease.admission.as_ref() == Some(value))
    }
}

fn same_request(expected: &CodexWakeRequestV2, observed: &CodexWakeRequestV2) -> bool {
    observed.observed_at_ms >= expected.observed_at_ms
        && *expected
            == CodexWakeRequestV2 {
                observed_at_ms: expected.observed_at_ms,
                ..observed.clone()
            }
}

fn provider(row: &RequestObservation) -> CodexWakeProvider {
    CodexWakeProvider {
        host: row.host.clone(),
        store_id: row.store_id.clone(),
    }
}

fn same_source(request: &CodexWakeRequestV2, row: &RequestObservation) -> bool {
    request.request_id == row.request_id
        && request.ticket == row.ticket
        && request.queued_at_ms == row.queued_at_ms
        && request.provider == provider(row)
}

fn admission(row: &RequestObservation) -> Option<CodexWakeAdmission> {
    let evidence = row
        .admitted_at_ms
        .map(CodexWakeAdmissionEvidence::AdmittedAt)
        .or_else(|| row.running_at_ms.map(CodexWakeAdmissionEvidence::RunningAt))?;
    let attempt_sha256 = format!("{:x}", Sha256::digest(row.request_id.as_bytes()));
    Some(CodexWakeAdmission {
        job_id: attempt_sha256[..16].to_owned(),
        attempt_sha256,
        evidence,
    })
}

fn admission_matches(bound: &CodexWakeAdmission, row: &RequestObservation) -> bool {
    admission(row).is_some_and(|observed| {
        bound.job_id == observed.job_id
            && bound.attempt_sha256 == observed.attempt_sha256
            && match bound.evidence {
                CodexWakeAdmissionEvidence::AdmittedAt(at) => row.admitted_at_ms == Some(at),
                CodexWakeAdmissionEvidence::RunningAt(at) => row.running_at_ms == Some(at),
            }
    })
}

fn nonterminal(row: &RequestObservation) -> bool {
    !matches!(row.phase, RequestPhase::Terminal { .. })
}

fn stop_binding(lease: &CodexWakeLeaseV2, row: &RequestObservation) -> bool {
    match (&lease.admission, &row.phase) {
        (None, RequestPhase::Queued) => row.admitted_at_ms.is_none() && row.running_at_ms.is_none(),
        (Some(bound), RequestPhase::Admitted | RequestPhase::Running) => {
            admission_matches(bound, row)
        }
        _ => false,
    }
}

fn identity(
    lease: &CodexWakeLeaseV2,
    admission: Option<&CodexWakeAdmission>,
) -> RequestBuildIdentity {
    RequestBuildIdentity {
        case_id: lease.request.case_id.clone(),
        ticket: lease.request.ticket.clone(),
        parent_session: lease.recipient.session.to_string(),
        assignment_generation: lease.scope_revision.to_string(),
        request_id: lease.request.request_id.clone(),
        job_id: admission.map(|pair| pair.job_id.clone()),
        attempt_id: admission.map(|pair| pair.attempt_sha256.clone()),
    }
}

fn case_identity(
    case: &CaseRecord,
    row: &RequestObservation,
    pair: Option<&CodexWakeAdmission>,
) -> RequestBuildIdentity {
    RequestBuildIdentity {
        case_id: case.case_id.clone(),
        ticket: case.ticket.clone(),
        parent_session: case.binding.session.clone(),
        assignment_generation: case.scope_revision.clone(),
        request_id: row.request_id.clone(),
        job_id: pair.map(|pair| pair.job_id.clone()),
        attempt_id: pair.map(|pair| pair.attempt_sha256.clone()),
    }
}

fn policy_checkpoint<const N: usize>(
    phase: BuildPhase,
    state: &str,
    expected: RequestBuildIdentity,
    observed: RequestBuildIdentity,
    facts: [(&str, bool); N],
    result: EffectResult,
) -> Result<(), &'static str> {
    let policy =
        declared_policy::embedded().map_err(|_| "declared request wait policy unavailable")?;
    let decision = policy
        .evaluate(&Input::RequestBuild {
            phase,
            state: state.to_owned(),
            expected,
            observed,
            facts: facts
                .into_iter()
                .map(|(name, value)| (name.into(), Some(value)))
                .collect(),
        })
        .map_err(|_| "declared request wait policy rejected the evidence")?;
    (decision.resolution == Resolution::Matched && decision.effect.result == result)
        .then_some(())
        .ok_or("declared request wait policy refused the checkpoint")
}

pub(crate) fn exact_request<'a>(
    builds: &'a [super::super::sources::Build],
    ticket: &str,
    request_id: &str,
) -> Option<&'a RequestObservation> {
    let mut matching = builds
        .iter()
        .filter_map(|build| build.request_evidence.as_ref())
        .filter(|row| row.ticket == ticket && row.request_id == request_id);
    let row = matching.next()?;
    matching.next().is_none().then_some(row)
}

pub(crate) struct StopRequest<'a> {
    pub(crate) program_revision: u64,
    pub(crate) watcher: &'a str,
    pub(crate) recipient: &'a Binding,
    pub(crate) case: &'a CaseRecord,
    pub(crate) source: &'a RequestObservation,
    pub(crate) assignment: &'a AssignmentRevision,
    pub(crate) now: i64,
}

pub(crate) fn read_stop(
    wake: &str,
    expected: StopRequest<'_>,
) -> Result<Option<(StopEvidence, WaitStop)>, &'static str> {
    let Some(id) = lease_id(wake) else {
        return Ok(None);
    };
    let settings =
        load_core(Default::default()).map_err(|_| "request wake registry unavailable")?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_millis(300))
        .map_err(|_| "request wake registry unavailable")?
        .with_prefix(settings.prefix.value);
    let lease = relay
        .read_codex_wake_v2(&expected.recipient.address, id)
        .map_err(|_| "request wake registry unavailable")?;
    Ok(lease.and_then(|lease| verify_stop(lease, expected)))
}

#[implements("FR-057-AC-18")]
pub(crate) fn verify_stop(
    lease: CodexWakeLeaseV2,
    expected: StopRequest<'_>,
) -> Option<(StopEvidence, WaitStop)> {
    let source = expected.source;
    let case = expected.case;
    if lease.request.version != 2
        || lease.request.program_revision != expected.program_revision
        || !lease.watcher.address.eq_ignore_ascii_case(expected.watcher)
        || work_binding(expected.recipient).as_ref() != Some(&lease.recipient)
        || work_binding(&case.binding).as_ref() != Some(&lease.recipient)
        || !lease_matches_case(&lease, case)
        || expected.assignment.revision != case.scope_revision
        || expected.assignment.set_at_ms != case.scope_set_at_ms
        || expected.assignment.tickets.get(&case.ticket) != Some(&case.assignment_epoch_ms)
        || lease.expires_at_ms <= expected.now
        || !fresh_ms(expected.now, source.observed_at_ms, SOURCE_AGE_MS)
        || !same_source(&lease.request, source)
        || !stop_binding(&lease, source)
    {
        return None;
    }
    let pair = admission(source);
    let wait = WaitStop::Request {
        expected: identity(&lease, lease.admission.as_ref()),
        observed: case_identity(case, source, pair.as_ref()),
    };
    Some((
        StopEvidence {
            lease,
            observation: source.clone(),
            assignment: expected.assignment.clone(),
            policy_sha256: declared_policy::embedded_sha256()?.into(),
            case_state: case.state.clone(),
        },
        wait,
    ))
}

fn lease_matches_case(lease: &CodexWakeLeaseV2, case: &CaseRecord) -> bool {
    let request = &lease.request;
    request.case_id == case.case_id
        && request.ticket == case.ticket
        && request.program == case.program
        && request.lane.eq_ignore_ascii_case(&case.lane)
        && request.scope_set_at_ms == case.scope_set_at_ms
        && request.ticket_epoch_ms == case.assignment_epoch_ms
        && lease.scope_revision.to_string() == case.scope_revision
        && lease.recipient.session.as_str() == case.binding.session
        && case.build_start.as_ref().is_none_or(|binding| {
            binding.request_id() == request.request_id
                && binding.provider().host == request.provider.host
                && binding.provider().store_id == request.provider.store_id
        })
}

pub(crate) fn accepted_evidence(
    audit: &serde_json::Value,
    scope: i64,
) -> Option<(&str, StopEvidence)> {
    let facts = &audit["facts"];
    if audit["outcome"] != "allowed"
        || audit["action"] != "allow"
        || facts["assignment"]["since_ms"].as_i64() != Some(scope)
    {
        return None;
    }
    let mut receipts = facts["source_evidence"]
        .as_array()?
        .iter()
        .filter_map(|item| {
            let source = &item["source_evidence"];
            let registry = &source["registry"];
            let id = lease_id(registry["requested_id"].as_str()?)?;
            let proof: StopEvidence =
                serde_json::from_value(registry["codex_request"].clone()).ok()?;
            (source["kind"] == "wake"
                && source["verified"] == true
                && source["job"]["live"] == true
                && registry["available"] == true
                && source["job"]["id"] == proof.lease.request.request_id
                && item["ticket"]
                    .as_str()
                    .is_some_and(|ticket| ticket.eq_ignore_ascii_case(&proof.lease.request.ticket))
                && proof.lease.id == id
                && proof.lease.request.scope_set_at_ms == scope
                && proof.lease.request.version == 2
                && stop_binding(&proof.lease, &proof.observation)
                && same_source(&proof.lease.request, &proof.observation))
            .then_some((id, proof))
        });
    let receipt = receipts.next()?;
    receipts.next().is_none().then_some(receipt)
}

impl StopEvidence {
    pub(super) fn journal_matches(&self, context: &StopContext<'_>, observed_at_ms: i64) -> bool {
        self.lease.request.program == context.program
            && self
                .lease
                .recipient
                .address
                .eq_ignore_ascii_case(context.lane)
            && self.lease.recipient.session.as_str() == context.session
            && (self.observation.observed_at_ms..self.lease.expires_at_ms).contains(&observed_at_ms)
    }
}

/// Fence the accepted request and full assignment on the journal connection before EXEC.
#[implements("FR-057-AC-18", "FR-058-AC-5")]
pub(crate) fn fence_journal<'a>(
    connection: &mut redis::Connection,
    prefix: &str,
    event: &'a serde_json::Value,
    context: &StopContext<'_>,
    observed: i64,
) -> Result<Option<(i64, &'a str, i64)>, &'static str> {
    if event["action"] != "allow"
        || !event["facts"]["source_evidence"]
            .as_array()
            .is_some_and(|sources| {
                sources.iter().any(|source| {
                    source["source_evidence"]["registry"]
                        .get("codex_request")
                        .is_some()
                })
            })
    {
        return Ok(None);
    }
    let scope = event["facts"]["assignment"]["since_ms"]
        .as_i64()
        .ok_or("declared request Stop assignment unavailable")?;
    let (id, proof) = accepted_evidence(event, scope)
        .filter(|(_, proof)| proof.journal_matches(context, observed))
        .ok_or("declared request Stop receipt is incomplete, conflicting or expired")?;
    proof.watch_current(connection, prefix)?;
    Ok(Some((scope, id, proof.lease.expires_at_ms)))
}

impl StopEvidence {
    fn watch_current(
        &self,
        connection: &mut redis::Connection,
        prefix: &str,
    ) -> Result<(), &'static str> {
        use crate::lead::epochs::{read_scope_version, scope_versions_key};

        let request = &self.lease.request;
        let lane = request.lane.to_lowercase();
        let lease_key = format!("{prefix}codex-wake:{lane}");
        let scope_key = scope_versions_key(prefix);
        let program_key = format!("{prefix}program:{}", request.program);
        let pause_key = format!("{prefix}lane:pause");
        let unavailable = |_| "declared request Stop authority fence unavailable";
        redis::cmd("WATCH")
            .arg(&lease_key)
            .arg(&scope_key)
            .arg(&program_key)
            .arg(&pause_key)
            .exec(connection)
            .map_err(unavailable)?;
        let (revision, assignment) =
            read_scope_version(connection, &scope_key, &lane).map_err(unavailable)?;
        let (stored, program_revision, paused): (Option<String>, Option<u64>, bool) = redis::pipe()
            .get(&lease_key)
            .hget(&program_key, "revision")
            .cmd("HEXISTS")
            .arg(&pause_key)
            .arg(&lane)
            .query(connection)
            .map_err(unavailable)?;
        let current = stored
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .and_then(|mut raw| {
                serde_json::from_value::<CodexWakeLeaseV2>(raw["scoped"].take()).ok()
            });
        if current.as_ref() != Some(&self.lease)
            || program_revision != Some(request.program_revision)
            || paused
            || !self
                .assignment
                .matches_scope_version(revision.as_deref(), assignment.as_deref())
        {
            return Err(
                "declared request Stop registration, program or scope changed before commit",
            );
        }
        Ok(())
    }
}

pub(super) fn saved(report: &Report) -> Result<Option<AcceptedRequestWait>, &'static str> {
    let context = StopContext {
        program: &report.program,
        lane: &report.lane,
        session: &report.binding.session,
        child: None,
    };
    Ok(
        saved_declared_stop(&context, report.scope_set_at_ms)?.and_then(|record| {
            let (_, proof) = accepted_evidence(&record.decision, report.scope_set_at_ms)?;
            (proof.journal_matches(&context, record.observed_at_ms)
                && declared_policy::embedded_sha256() == Some(proof.policy_sha256.as_str()))
            .then_some(AcceptedRequestWait {
                proof,
                stop: StopReference {
                    stream_id: record.stream_id,
                    observed_at_ms: record.observed_at_ms,
                },
            })
        }),
    )
}

fn terminal_completion(
    lease: &CodexWakeLeaseV2,
    accepted: &AcceptedRequestWait,
    terminal: &RequestObservation,
    now: i64,
) -> Option<CodexWakeCompletionV2> {
    let original = &accepted.proof.observation;
    let RequestPhase::Terminal {
        state,
        finished_at_ms,
        event_sequence: Some(event),
    } = &terminal.phase
    else {
        return None;
    };
    if !accepted.matches(lease)
        || !same_source(&lease.request, terminal)
        || original.owner != terminal.owner
        || !fresh_ms(now, terminal.observed_at_ms, SOURCE_AGE_MS)
        || terminal.observed_at_ms < original.observed_at_ms
        || !(original.next_event_sequence..terminal.next_event_sequence).contains(event)
    {
        return None;
    }
    let admission = match (&lease.admission, admission(terminal)) {
        (None, None) if matches!(state.as_str(), "cancelled" | "refused") => {
            CodexWakeTerminalAdmission::NeverAdmitted
        }
        (Some(bound), Some(_)) if admission_matches(bound, terminal) => {
            CodexWakeTerminalAdmission::Admitted(bound.clone())
        }
        _ => return None,
    };
    Some(CodexWakeCompletionV2 {
        request_id: terminal.request_id.clone(),
        provider: provider(terminal),
        terminal_observed_at_ms: terminal.observed_at_ms,
        accepted_nonterminal_observed_at_ms: original.observed_at_ms,
        accepted_nonterminal_next_event_sequence: original.next_event_sequence,
        terminal_event_sequence: *event,
        finished_at_ms: *finished_at_ms,
        terminal_state: state.clone(),
        admission,
    })
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RegisteredRequest {
    wake: String,
    job: String,
    request: CodexWakeRequestV2,
    watcher: WorkBinding,
    recipient: WorkBinding,
    scope_revision: u64,
    expires_at_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    admission: Option<CodexWakeAdmission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    accepted_stop: Option<StopReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    completion: Option<CodexWakeCompletionV2>,
}

fn result(
    lease: &CodexWakeLeaseV2,
    accepted: Option<&AcceptedRequestWait>,
    completion: Option<CodexWakeCompletionV2>,
    outcome: &str,
    reason: Option<&str>,
) -> recovery::RecoveryRow {
    let mut row = recovery::RecoveryRow::state(&lease.request.lane, outcome, reason);
    row.ticket = Some(lease.request.ticket.clone());
    row.action = completion
        .as_ref()
        .map(|completion| terminal_task(lease, completion).action);
    row.codex_wake = Some(WakeRegistration::Request(Box::new(RegisteredRequest {
        wake: format!("{ID_PREFIX}{}", lease.id),
        job: lease.request.request_id.clone(),
        request: lease.request.clone(),
        watcher: lease.watcher.clone(),
        recipient: lease.recipient.clone(),
        scope_revision: lease.scope_revision,
        expires_at_ms: lease.expires_at_ms,
        admission: lease.admission.clone(),
        accepted_stop: accepted.map(|wait| wait.stop.clone()),
        completion,
    })));
    row
}

pub(super) fn terminal_task(lease: &CodexWakeLeaseV2, completion: &CodexWakeCompletionV2) -> Task {
    Task {
        ticket: lease.request.ticket.clone(),
        action: if completion.terminal_state == "succeeded" {
            "CHECK_WORK"
        } else {
            "CHECK_BUILD"
        },
        subject: format!(
            "build-request-{}-{}",
            lease.request.request_id, completion.terminal_state
        ),
    }
}

fn selected_request<'a>(
    report: &Report,
    builds: &'a [super::super::sources::Build],
    source_time: i64,
) -> Result<Option<&'a RequestObservation>, &'static str> {
    let mut candidates = builds
        .iter()
        .filter_map(|build| build.request_evidence.as_ref())
        .filter(|source| {
            source.observed_at_ms == source_time
                && nonterminal(source)
                && report.wake_tickets.contains(&source.ticket)
                && report
                    .declared_build_cases
                    .as_ref()
                    .and_then(|view| view.cases.iter().find(|case| case.ticket == source.ticket))
                    .is_none_or(|case| {
                        case.build_start
                            .as_ref()
                            .is_none_or(|binding| binding.matches_request(case, source))
                    })
        });
    let selected = candidates.next();
    if candidates.next().is_some() {
        return Err("more than one verified request would register a declared wait");
    }
    Ok(selected)
}

fn current_case<'a>(
    report: &'a Report,
    lease: &CodexWakeLeaseV2,
    recipient: &WorkBinding,
    accepted: Option<&AcceptedRequestWait>,
) -> Result<(&'a CaseRecord, AssignmentRevision), &'static str> {
    if lease.request.program != report.program
        || lease.request.program_revision != report.program_revision
        || !lease.request.lane.eq_ignore_ascii_case(&report.lane)
        || lease.request.scope_set_at_ms != report.scope_set_at_ms
        || work_binding(&report.binding).as_ref() != Some(recipient)
    {
        return Err(
            "declared request wait is outside the current program, recipient or assignment",
        );
    }
    let ticket = &lease.request.ticket;
    let resumed = accepted.filter(|wait| wait.recipient() != recipient);
    let (case, assignment) = if let Some(wait) = resumed {
        let projected = report
            .resumed_build
            .as_ref()
            .filter(|resumed| !resumed.pending_move)
            .ok_or("verified original case is unavailable for the resumed request wait")?;
        let (work, assignment) = declared_work(report)?;
        let former = verify_replacement(&report.program, wait.recipient(), &work.binding)?;
        if former.binding() != projected.former.binding()
            || work_binding(&work.binding).as_ref() != Some(recipient)
            || projected.cases.cases.iter().any(|case| {
                &case.binding != former.binding()
                    || case.scope_revision != assignment.revision
                    || assignment.tickets.get(&case.ticket) != Some(&case.assignment_epoch_ms)
            })
        {
            return Err("resumed request wait case changed with its assignment");
        }
        let case = projected
            .cases
            .cases
            .iter()
            .find(|case| &case.ticket == ticket)
            .ok_or("resumed request wait has no exact protected case")?;
        (case, assignment)
    } else {
        if report.declared_build_pending_move {
            return Err("declared request wait has a pending independent case move");
        }
        current_declared_case(report, ticket)?
    };
    if assignment.revision.parse::<u64>().ok() != Some(lease.scope_revision)
        || assignment.tickets.get(ticket) != Some(&lease.request.ticket_epoch_ms)
        || !lease_matches_case(lease, case)
        || accepted.is_some_and(|wait| wait.proof.case_state != case.state || !wait.matches(lease))
    {
        return Err("declared request no longer matches the protected case and assignment");
    }
    Ok((case, assignment))
}

fn register(
    report: &Report,
    source: &RequestObservation,
    relay: &mut relay_core::Relay,
    watcher: &WorkBinding,
    recipient: &WorkBinding,
) -> Result<CodexWakeLeaseV2, &'static str> {
    if report.declared_build_pending_move {
        return Err("declared request registration has a pending independent case move");
    }
    let (case, assignment) = current_declared_case(report, &source.ticket)?;
    let epoch = *assignment
        .tickets
        .get(&source.ticket)
        .ok_or("request assignment epoch unavailable")?;
    let generation = assignment
        .revision
        .parse::<u64>()
        .map_err(|_| "request assignment revision unavailable")?;
    let request = CodexWakeRequestV2 {
        version: 2,
        program: report.program.clone(),
        program_revision: report.program_revision,
        lane: report.binding.address.clone(),
        scope_set_at_ms: report.scope_set_at_ms,
        ticket: source.ticket.clone(),
        ticket_epoch_ms: epoch,
        case_id: case.case_id.clone(),
        request_id: source.request_id.clone(),
        provider: provider(source),
        queued_at_ms: source.queued_at_ms,
        observed_at_ms: source.observed_at_ms,
    };
    let observed_pair = admission(source);
    let expected = case_identity(case, source, None);
    let observed = case_identity(case, source, observed_pair.as_ref());
    let bound = case.program == request.program
        && case.scope_set_at_ms == request.scope_set_at_ms
        && case.lane.eq_ignore_ascii_case(&request.lane)
        && case.assignment_epoch_ms == epoch
        && work_binding(&case.binding).as_ref() == Some(recipient)
        && case
            .build_start
            .as_ref()
            .is_none_or(|binding| binding.matches_request(case, source));
    policy_checkpoint(
        BuildPhase::Register,
        &case.state,
        expected,
        observed,
        [
            (
                "accepted_nonterminal_build_request_verified",
                nonterminal(source) && source.queued_at_ms >= epoch,
            ),
            ("registration_binding_matches", bound),
        ],
        EffectResult::RegisterWait,
    )?;
    let lease = relay
        .register_codex_wake_v2(&request, watcher, recipient)
        .map_err(|_| "declared request registration unavailable")?
        .filter(|lease| {
            same_request(&lease.request, &request)
                && lease.watcher == *watcher
                && lease.recipient == *recipient
                && lease.scope_revision == generation
        })
        .ok_or("declared request registration was refused")?;
    Ok(lease)
}

fn ensure_admission(
    case: &CaseRecord,
    lease: &mut CodexWakeLeaseV2,
    source: &RequestObservation,
    relay: &mut relay_core::Relay,
) -> Result<(), &'static str> {
    let Some(pair) = admission(source) else {
        return lease
            .admission
            .is_none()
            .then_some(())
            .ok_or("registered admission conflicts with the provider request");
    };
    let compatible = lease
        .admission
        .as_ref()
        .is_none_or(|bound| admission_matches(bound, source));
    policy_checkpoint(
        BuildPhase::Admit,
        &case.state,
        identity(lease, lease.admission.as_ref()),
        case_identity(case, source, Some(&pair)),
        [
            ("wait_registration_current", true),
            ("build_admission_verified", true),
            ("admission_binding_compatible", compatible),
        ],
        EffectResult::BindBuildAttempt,
    )?;
    if lease.admission.is_none() {
        let stored = relay
            .bind_codex_wake_admission_v2(lease, &pair)
            .map_err(|_| "request admission binding unavailable")?
            .ok_or("request admission binding was refused")?;
        let read = relay
            .read_codex_wake_v2(&lease.request.lane, &lease.id)
            .map_err(|_| "request admission readback unavailable")?
            .ok_or("request admission readback was missing")?;
        let expected = CodexWakeLeaseV2 {
            admission: Some(pair),
            ..lease.clone()
        };
        if read != stored || read != expected {
            return Err("request admission readback did not retain the exact atomic pair");
        }
        *lease = read;
    }
    Ok(())
}

#[implements("FR-058-AC-5")]
fn rebind(
    row: &LaneRow,
    report: &Report,
    source: &RequestObservation,
    lease: &CodexWakeLeaseV2,
    accepted: &AcceptedRequestWait,
    assignment: &AssignmentRevision,
    apply: impl FnOnce() -> Result<Option<CodexWakeLeaseV2>, &'static str>,
) -> Result<CodexWakeLeaseV2, &'static str> {
    let recipient =
        work_binding(&report.binding).ok_or("invalid replacement native Codex binding")?;
    if !accepted.matches(lease)
        || !same_thread_replacement(&lease.recipient, &recipient)
        || !same_thread_replacement(accepted.recipient(), &recipient)
    {
        return Err("replacement Codex binding differs from the original accepted request wait");
    }
    replacement_request_eligibility(
        row,
        report,
        &recipient,
        source,
        assignment,
        crate::work_scope::now_ms(),
    )?;
    verify_replacement(&report.program, &lease.recipient, &report.binding)?;
    let expected = CodexWakeLeaseV2 {
        recipient,
        ..lease.clone()
    };
    apply()?
        .filter(|lease| *lease == expected)
        .ok_or("request lease rebind refused or expired")
}

#[implements("FR-058-AC-5")]
pub(super) fn replacement_request_eligibility(
    row: &LaneRow,
    report: &Report,
    recipient: &WorkBinding,
    source: &RequestObservation,
    assignment: &AssignmentRevision,
    now: i64,
) -> Result<(), &'static str> {
    let active = replacement_quiescence(row, report, recipient, Some(assignment), now)
        .map_err(RebindGap::reason)?;
    match (&source.phase, active) {
        (RequestPhase::Terminal { .. }, None) => Ok(()),
        (RequestPhase::Queued | RequestPhase::Admitted, Some((builds, at)))
            if (builds.running, builds.queued) == (0, 1) && source.observed_at_ms == at =>
        {
            Ok(())
        }
        (RequestPhase::Running, Some((builds, at)))
            if (builds.running, builds.queued) == (1, 0) && source.observed_at_ms == at =>
        {
            Ok(())
        }
        _ => Err("replacement Codex has work besides the exact accepted request"),
    }
}

#[implements("FR-058-AC-5")]
#[allow(clippy::too_many_arguments)]
pub(super) fn observe(
    row: &LaneRow,
    report: &Report,
    relay: &mut relay_core::Relay,
    watcher: &WorkBinding,
    recipient: &WorkBinding,
    stored: Option<CodexWakeLeaseV2>,
    source_time: i64,
) -> Result<recovery::RecoveryRow, &'static str> {
    if !report.codex_delivery_known {
        return Err("verified Codex request wait lifecycle unavailable");
    }
    let now = crate::work_scope::now_ms();
    let builds = report
        .builds
        .as_deref()
        .ok_or("attributed request inventory unavailable")?;
    let saved = saved(report)?;
    let (mut lease, source) = if let Some(lease) = stored {
        let request = &lease.request;
        if lease.expires_at_ms <= now
            || lease.watcher != *watcher
            || request.program != report.program
            || request.program_revision != report.program_revision
            || !request.lane.eq_ignore_ascii_case(&report.lane)
            || request.scope_set_at_ms != report.scope_set_at_ms
            || !report.wake_tickets.contains(&request.ticket)
        {
            return Err("request registration differs from the current lane assignment");
        }
        let source = exact_request(builds, &request.ticket, &request.request_id)
            .filter(|source| same_source(request, source) && source.observed_at_ms == source_time)
            .ok_or(
                "exact current provider observation for the registered request is unavailable",
            )?;
        (lease, source)
    } else {
        let Some(source) = selected_request(report, builds, source_time)? else {
            return Ok(recovery::RecoveryRow::state(
                &report.lane,
                "SKIPPED",
                Some("no exact accepted nonterminal build request"),
            ));
        };
        if saved
            .as_ref()
            .is_some_and(|wait| same_source(&wait.proof.lease.request, source))
        {
            return Err("accepted request wait expired or its registration is unavailable");
        }
        (register(report, source, relay, watcher, recipient)?, source)
    };
    let accepted = saved
        .as_ref()
        .filter(|wait| wait.proof.lease.id == lease.id);
    let (case, assignment) = current_case(report, &lease, recipient, accepted)?;
    if lease.recipient != *recipient {
        let accepted = accepted.ok_or("replacement request wait has no original accepted Stop")?;
        lease = rebind(row, report, source, &lease, accepted, &assignment, || {
            guarded_child_wake(report, &assignment, |guard| {
                relay
                    .rebind_scoped_codex_wake_v2_guarded(&lease, recipient, guard)
                    .map_err(|_| "request lease rebind unavailable")
            })
        })?;
        if nonterminal(source) {
            return Ok(result(
                &lease,
                Some(accepted),
                None,
                "WAIT_REGISTERED",
                None,
            ));
        }
    }
    if let Some(accepted) = accepted {
        if source.owner != accepted.proof.observation.owner {
            return Err("accepted request has a different attributed provider owner");
        }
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
    let spent = relay
        .recovery_spent(&report.lane)
        .map_err(|_| "request-stable wake claim unavailable")?
        .contains(&lease.claim);
    if !spent {
        ensure_admission(case, &mut lease, source, relay)?;
    }
    if nonterminal(source) {
        if !spent
            && (1..=RESUMED_RENEWAL_WINDOW_MS).contains(&lease.expires_at_ms.saturating_sub(now))
            && source_time > lease.request.observed_at_ms
        {
            let request = CodexWakeRequestV2 {
                observed_at_ms: source_time,
                ..lease.request.clone()
            };
            lease = relay
                .renew_scoped_codex_wake_lease_v2(&lease, &request)
                .map_err(|_| "request lease renewal unavailable")?
                .ok_or("request lease renewal refused or expired")?;
        }
        return Ok(result(&lease, accepted, None, "WAIT_REGISTERED", None));
    }
    let Some(accepted) = accepted else {
        return Ok(result(
            &lease,
            None,
            None,
            "SKIPPED",
            Some("terminal request has no accepted waiting Stop"),
        ));
    };
    let completion = terminal_completion(&lease, accepted, source, now)
        .ok_or("terminal request did not prove the original accepted wait and provider order")?;
    if spent {
        return Ok(result(
            &lease,
            Some(accepted),
            Some(completion),
            "DUPLICATE",
            None,
        ));
    }
    if !governed_idle_delivery(row, report, recipient, &assignment, now)
        || report.executing.contains(&lease.request.ticket)
    {
        return Ok(result(
            &lease,
            Some(accepted),
            Some(completion),
            "SKIPPED",
            Some("current idle delivery unavailable"),
        ));
    }
    let task = terminal_task(&lease, &completion);
    let wake = recovery::wake_request(report, &task.ticket, task.action, &task.subject)?;
    let pair = lease.admission.as_ref();
    policy_checkpoint(
        BuildPhase::Wake,
        &case.state,
        identity(&lease, pair),
        case_identity(case, source, pair),
        [
            ("wait_registration_current", true),
            ("terminal_build_verified", true),
            ("terminal_request_binding_matches", true),
            ("accepted_wait_stop_matches", true),
            ("delivery_unclaimed", true),
        ],
        EffectResult::Wake,
    )?;
    let outcome = match guarded_child_wake(report, &assignment, |guard| {
        relay
            .recover_codex_wake_v2_guarded(&wake, &lease, true, &completion, guard)
            .map_err(|_| "protected request wake outcome unavailable")
    })? {
        RecoveryOutcome::Queued => "QUEUED",
        RecoveryOutcome::Duplicate => "DUPLICATE",
        RecoveryOutcome::Refused => "REFUSED",
        _ => return Err("unexpected protected request wake outcome"),
    };
    Ok(result(
        &lease,
        Some(accepted),
        Some(completion),
        outcome,
        None,
    ))
}

#[implements("FR-058-AC-5")]
pub(super) fn read_recipient(
    report: &Report,
    id: &str,
    accepted: &AcceptedRequestWait,
) -> Result<Task, &'static str> {
    if !report.codex_delivery_known
        || id != accepted.proof.lease.id
        || !report
            .wake_tickets
            .contains(&accepted.proof.lease.request.ticket)
    {
        return Err("requested Codex wake does not match the accepted request Stop");
    }
    let settings =
        load_core(Default::default()).map_err(|_| "request wake registry unavailable")?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, Duration::from_millis(350))
        .map_err(|_| "request wake registry unavailable")?
        .with_prefix(settings.prefix.value);
    let lease = relay
        .read_codex_wake_v2(&report.lane, id)
        .map_err(|_| "request wake registry unavailable")?
        .filter(|lease| accepted.matches(lease))
        .ok_or("original request registration is unavailable or changed")?;
    let caller = readback_caller(&mut relay, &settings.machine.value, &report.lane)
        .ok()
        .filter(|caller| {
            *caller == lease.recipient && work_binding(&report.binding).as_ref() == Some(caller)
        })
        .ok_or("request wake readback caller does not match the live recipient")?;
    #[cfg(not(target_os = "linux"))]
    {
        let _ = caller;
        Err("request wake readback requires the local verified Codex host")
    }
    #[cfg(target_os = "linux")]
    {
        verify_native_readback(&report.binding)?;
        current_case(report, &lease, &caller, Some(accepted))?;
        let builds = report
            .builds
            .as_deref()
            .ok_or("fresh local provider inventory unavailable")?;
        let source = exact_request(builds, &lease.request.ticket, &lease.request.request_id)
            .ok_or("current exact terminal request unavailable")?;
        let now = crate::work_scope::now_ms();
        if lease.expires_at_ms <= now
            || report.executing.contains(&lease.request.ticket)
            || !relay
                .recovery_spent(&report.lane)
                .map_err(|_| "request-stable wake claim unavailable")?
                .contains(&lease.claim)
        {
            return Err(
                "request registration expired, has competing activity, or has no spent wake claim",
            );
        }
        let completion = terminal_completion(&lease, accepted, source, now)
            .ok_or("request terminal source did not prove the original accepted wait")?;
        Ok(terminal_task(&lease, &completion))
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    fn queued() -> RequestObservation {
        RequestObservation {
            host: "titan".into(),
            store_id: "provider-store".into(),
            owner: "titan:fixture:lead".into(),
            ticket: "SWM-1389".into(),
            request_id: "accepted-provider-request".into(),
            observed_at_ms: 5_000,
            next_event_sequence: 42,
            queued_at_ms: 2_000,
            admitted_at_ms: None,
            running_at_ms: None,
            phase: RequestPhase::Queued,
        }
    }

    fn accepted(source: RequestObservation) -> AcceptedRequestWait {
        let recipient = WorkBinding {
            address: "titan:fixture:lead".into(),
            machine: "titan".parse().unwrap(),
            pane: "w1:p1".parse().unwrap(),
            session: "native-thread".parse().unwrap(),
            process_id: 11,
            kind: "codex".into(),
        };
        let mut watcher = recipient.clone();
        watcher.address = "titan:fixture:coordinator".into();
        watcher.pane = "w1:p2".parse().unwrap();
        watcher.session = "coordinator-thread".parse().unwrap();
        watcher.process_id = 12;
        AcceptedRequestWait {
            proof: StopEvidence {
                lease: CodexWakeLeaseV2 {
                    id: "a".repeat(64),
                    request: CodexWakeRequestV2 {
                        version: 2,
                        program: "AIDLC".into(),
                        program_revision: 8,
                        lane: recipient.address.clone(),
                        scope_set_at_ms: 1_500,
                        ticket_epoch_ms: 1_500,
                        ticket: source.ticket.clone(),
                        case_id: "case-1".into(),
                        request_id: source.request_id.clone(),
                        provider: provider(&source),
                        queued_at_ms: source.queued_at_ms,
                        observed_at_ms: source.observed_at_ms,
                    },
                    watcher,
                    recipient,
                    scope_revision: 3,
                    retained_tickets: vec![source.ticket.clone()],
                    observed_at_ms: 5_100,
                    expires_at_ms: 70_100,
                    admission: admission(&source),
                    claim: "b".repeat(64),
                },
                observation: source,
                assignment: AssignmentRevision {
                    revision: "3".into(),
                    set_at_ms: 1_500,
                    tickets: std::collections::BTreeMap::from([("SWM-1389".into(), 1_500)]),
                },
                policy_sha256: "pinned-policy".into(),
                case_state: "Building".into(),
            },
            stop: StopReference {
                stream_id: "5200-1".into(),
                observed_at_ms: 5_200,
            },
        }
    }

    fn terminal(
        mut source: RequestObservation,
        state: &str,
        event_sequence: Option<u64>,
    ) -> RequestObservation {
        source.observed_at_ms = 5_300;
        source.next_event_sequence = 44;
        source.phase = RequestPhase::Terminal {
            state: state.into(),
            finished_at_ms: 4_999,
            event_sequence,
        };
        source
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-5")]
    fn queued_stop_can_settle_a_cancel_or_refusal_committed_before_the_stop_journal() {
        let waiting = accepted(queued());
        let lease = &waiting.proof.lease;
        for state in ["cancelled", "refused"] {
            let source = terminal(queued(), state, Some(42));
            let wake = terminal_completion(lease, &waiting, &source, 5_400).unwrap();
            assert_eq!(wake.admission, CodexWakeTerminalAdmission::NeverAdmitted);
            assert!(wake.finished_at_ms < waiting.stop.observed_at_ms);
            assert!(wake.finished_at_ms < wake.accepted_nonterminal_observed_at_ms);
        }
        assert!(
            terminal_completion(
                lease,
                &waiting,
                &terminal(queued(), "succeeded", Some(42)),
                5_400
            )
            .is_none()
        );
        for sequence in [None, Some(41), Some(44)] {
            let source = terminal(queued(), "cancelled", sequence);
            assert!(terminal_completion(lease, &waiting, &source, 5_400).is_none());
        }
        let mut wrong_store = terminal(queued(), "refused", Some(42));
        wrong_store.store_id = "different-store".into();
        assert!(terminal_completion(lease, &waiting, &wrong_store, 5_400).is_none());
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-5")]
    fn queued_stop_retains_original_proof_through_admission_and_rebind() {
        let original = accepted(queued());
        let mut lease = original.proof.lease.clone();
        assert!(stop_binding(&lease, &queued()));
        let mut running = queued();
        running.phase = RequestPhase::Running;
        running.admitted_at_ms = Some(4_000);
        running.running_at_ms = Some(4_500);
        assert!(!stop_binding(&lease, &running));
        lease.admission = admission(&running);
        assert!(stop_binding(&lease, &running));
        assert!(!stop_binding(&lease, &queued()));

        lease.recipient.process_id = 13;
        lease.expires_at_ms += 10_000;
        lease.request.observed_at_ms += 1_000;
        let completed = terminal(running, "succeeded", Some(43));
        let wake = terminal_completion(&lease, &original, &completed, 5_400).unwrap();
        assert_eq!(
            wake.admission,
            CodexWakeTerminalAdmission::Admitted(lease.admission.clone().unwrap())
        );
        assert!(original.proof.lease.admission.is_none());
        assert_eq!(original.recipient().process_id, 11);
        assert_eq!(wake.accepted_nonterminal_next_event_sequence, 42);
        lease.recipient.session = "foreign-thread".parse().unwrap();
        assert!(terminal_completion(&lease, &original, &completed, 5_400).is_none());
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-058-AC-5")]
    fn queued_stop_journal_fences_live_request_and_assignment_at_commit() {
        use serde_json::json;
        let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
            return;
        };
        let client = redis::Client::open(url.as_str()).unwrap();
        let mut journal = client.get_connection().unwrap();
        let mut writer = client.get_connection().unwrap();
        let waiting = accepted(queued());
        let proof = &waiting.proof;
        let registry = &proof.lease;
        let request = &registry.request;
        let prefix = format!(
            "test:request-stop:{}:{}:",
            std::process::id(),
            crate::work_scope::now_ms()
        );
        let lease_key = format!("{prefix}codex-wake:{}", request.lane);
        let epoch_key = crate::lead::epochs::scope_versions_key(&prefix);
        let program_key = format!("{prefix}program:{}", request.program);
        let context = StopContext {
            program: &request.program,
            lane: &request.lane,
            session: registry.recipient.session.as_str(),
            child: None,
        };
        let audit = json!({
            "outcome":"allowed", "action":"allow", "facts": {
                "assignment":{"since_ms":request.scope_set_at_ms},
                "source_evidence":[{
                    "ticket":request.ticket,"source_evidence":{
                        "kind":"wake","verified":true,"job":{"id":request.request_id,"live":true},
                        "registry":{"available":true,"requested_id":format!("{ID_PREFIX}{}", registry.id),
                            "codex_request":proof}
                    }
                }]
            }
        });
        redis::pipe()
            .atomic()
            .set(&lease_key, json!({"scoped":registry}).to_string())
            .ignore()
            .hset(&epoch_key, &request.lane, &proof.assignment.revision)
            .ignore()
            .hset(
                &epoch_key,
                format!("epoch:{}", request.lane),
                json!(proof.assignment).to_string(),
            )
            .ignore()
            .hset(&program_key, "revision", request.program_revision)
            .ignore()
            .exec(&mut writer)
            .unwrap();
        let indexed = (
            request.scope_set_at_ms,
            registry.id.as_str(),
            registry.expires_at_ms,
        );
        assert_eq!(
            fence_journal(
                &mut journal,
                &prefix,
                &audit,
                &context,
                waiting.stop.observed_at_ms
            )
            .unwrap(),
            Some(indexed)
        );
        let receipt = format!("{prefix}receipt");
        assert_eq!(
            redis::pipe()
                .atomic()
                .set(&receipt, "accepted")
                .ignore()
                .query::<Option<()>>(&mut journal)
                .unwrap(),
            Some(())
        );
        assert!(
            fence_journal(
                &mut journal,
                &prefix,
                &audit,
                &context,
                registry.expires_at_ms
            )
            .is_err()
        );
        assert_eq!(
            fence_journal(
                &mut journal,
                &prefix,
                &audit,
                &context,
                waiting.stop.observed_at_ms
            )
            .unwrap(),
            Some(indexed)
        );
        redis::cmd("HSET")
            .arg(&epoch_key)
            .arg(&request.lane)
            .arg("4")
            .exec(&mut writer)
            .unwrap();
        assert_eq!(
            redis::pipe()
                .atomic()
                .set(&receipt, "stale")
                .ignore()
                .query::<Option<()>>(&mut journal)
                .unwrap(),
            None
        );
        assert_eq!(
            redis::cmd("GET")
                .arg(&receipt)
                .query::<String>(&mut writer)
                .unwrap(),
            "accepted"
        );
        assert!(
            fence_journal(
                &mut journal,
                &prefix,
                &audit,
                &context,
                waiting.stop.observed_at_ms
            )
            .is_err()
        );
    }
}
