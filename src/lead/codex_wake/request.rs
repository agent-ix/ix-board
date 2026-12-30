// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Request-keyed build waits and their protected native Stop receipts.

use relay_core::{
    CodexWakeAdmission, CodexWakeAdmissionEvidence, CodexWakeCompletionV2, CodexWakeLeaseV2,
    CodexWakeProvider, CodexWakeRequestV2, CodexWakeTerminalAdmission,
};
use sha2::{Digest, Sha256};

use super::*;
use crate::fleet::contract::ixbuild::{RequestObservation, RequestPhase};
use crate::lead::declared_policy::{self, Input, RequestBuildIdentity, Resolution};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StopEvidence {
    pub(crate) lease: CodexWakeLeaseV2,
    observation: RequestObservation,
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
}

pub(super) fn accepted_evidence(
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
