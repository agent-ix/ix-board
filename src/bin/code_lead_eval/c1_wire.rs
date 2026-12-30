// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exact request identities carried by v1 and protected v2 wait evidence.

use relay_core::{
    CodexWakeAdmission, CodexWakeAdmissionEvidence, CodexWakeLeaseV2, CodexWakeRequestV2,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub(in crate::code_lead_eval) fn v2(wake: &Value) -> bool {
    wake["request"]["version"] == 2
}

pub(in crate::code_lead_eval) fn digest(id: &str) -> String {
    format!("{:x}", Sha256::digest(id.as_bytes()))
}

pub(in crate::code_lead_eval) fn full_request_id(id: &str) -> bool {
    id.len() <= 128
        && id.rsplit_once(":r").is_some_and(|(store, sequence)| {
            !store.is_empty()
                && store
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_:-".contains(&b))
                && !sequence.is_empty()
                && sequence.bytes().all(|b| b.is_ascii_digit())
        })
}

pub(in crate::code_lead_eval) fn matches_request(wake: &Value, id: &str) -> bool {
    if v2(wake) {
        full_request_id(id) && wake["request"]["request_id"] == id && wake["job"] == id
    } else {
        let digest = digest(id);
        v1_attempt_matches(wake, &digest)
    }
}

pub(in crate::code_lead_eval) fn same_request(left: &Value, right: &Value) -> bool {
    if v2(left) != v2(right) {
        return false;
    }
    if v2(left) {
        let (Ok(left), Ok(mut right)) = (
            serde_json::from_value::<CodexWakeRequestV2>(left["request"].clone()),
            serde_json::from_value::<CodexWakeRequestV2>(right["request"].clone()),
        ) else {
            return false;
        };
        right.observed_at_ms = left.observed_at_ms;
        left == right
    } else {
        left["attempt_sha256"]
            .as_str()
            .is_some_and(|id| v1_attempt_matches(left, id) && v1_attempt_matches(right, id))
    }
}

fn v1_attempt_matches(wake: &Value, digest: &str) -> bool {
    wake["attempt_sha256"] == digest
        && wake["request"]
            .get("attempt_sha256")
            .is_none_or(|value| value == digest)
}

pub(in crate::code_lead_eval) fn verify_v2_request(
    wake: &Value,
) -> Result<CodexWakeRequestV2, String> {
    let request: CodexWakeRequestV2 = serde_json::from_value(wake["request"].clone())
        .map_err(|_| "malformed protected v2 request identity")?;
    if !matches_request(wake, &request.request_id)
        || request.case_id.is_empty()
        || request.provider.host.is_empty()
        || !request
            .request_id
            .rsplit_once(":r")
            .is_some_and(|(store, _)| store == request.provider.store_id)
        || request.program_revision == 0
        || !wake["scope_revision"]
            .as_u64()
            .is_some_and(|revision| revision > 0)
        || !(1..=request.scope_set_at_ms).contains(&request.ticket_epoch_ms)
        || !(request.scope_set_at_ms..=request.observed_at_ms).contains(&request.queued_at_ms)
    {
        return Err("invalid protected v2 request, case, provider or assignment identity".into());
    }
    Ok(request)
}

pub(in crate::code_lead_eval) fn admission(
    wake: &Value,
) -> Result<Option<CodexWakeAdmission>, String> {
    let value = &wake["admission"];
    if value.is_null() {
        return Ok(None);
    }
    let admission: CodexWakeAdmission =
        serde_json::from_value(value.clone()).map_err(|_| "malformed v2 admission evidence")?;
    let request = verify_v2_request(wake)?;
    let at = match admission.evidence {
        CodexWakeAdmissionEvidence::AdmittedAt(at) | CodexWakeAdmissionEvidence::RunningAt(at) => {
            at
        }
    };
    if !matches_derived_attempt(&admission, &request.request_id) || at < request.queued_at_ms {
        return Err("v2 admission disagrees with the exact provider request".into());
    }
    Ok(Some(admission))
}

fn matches_derived_attempt(admission: &CodexWakeAdmission, request: &str) -> bool {
    let digest = digest(request);
    admission.job_id == digest[..16] && admission.attempt_sha256 == digest
}

pub(in crate::code_lead_eval) fn admission_matches(
    admission: &CodexWakeAdmission,
    observation: &Value,
) -> bool {
    match admission.evidence {
        CodexWakeAdmissionEvidence::AdmittedAt(at) => {
            observation["admitted_at_ms"].as_i64() == Some(at)
        }
        CodexWakeAdmissionEvidence::RunningAt(at) => {
            observation["running_at_ms"].as_i64() == Some(at)
        }
    }
}

/// The exact v2 registry fragment written in an allowed native Stop. An optional
/// later watcher observation may add admission, but cannot change the case or lease.
pub(in crate::code_lead_eval) fn stop_v2<'a>(
    event: &'a Value,
    ticket: &str,
    lane: &str,
    session: &str,
    job: &str,
    wake_id: &str,
    stop_at: i64,
) -> Result<&'a Value, String> {
    let facts = &event["facts"];
    let mut matching = facts["source_evidence"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let source = &entry["source_evidence"];
            let registry = &source["registry"];
            (entry["ticket"] == ticket
                && source["kind"] == "wake"
                && source["verified"] == true
                && source["job"]["id"] == job
                && source["job"]["live"] == true
                && registry["requested_id"] == wake_id
                && registry["available"] == true)
                .then_some(&registry["codex_request"])
                .filter(|value| !value.is_null())
        });
    let proof = matching
        .next()
        .ok_or("accepted Stop has no protected v2 request evidence")?;
    if matching.next().is_some() {
        return Err("accepted Stop has competing protected v2 request evidence".into());
    }
    let lease: CodexWakeLeaseV2 = serde_json::from_value(proof["lease"].clone())
        .map_err(|_| "accepted Stop has a malformed protected v2 lease")?;
    let request = &lease.request;
    let observation = &proof["observation"];
    let assignment = &proof["assignment"];
    let revision = lease.scope_revision.to_string();
    let at = observation["observed_at_ms"]
        .as_i64()
        .ok_or("accepted Stop has no provider observation timestamp")?;
    let queued = observation["phase"] == "queued"
        && observation.get("admitted_at_ms") == Some(&Value::Null)
        && observation.get("running_at_ms") == Some(&Value::Null);
    let in_flight = match &lease.admission {
        None => queued,
        Some(bound) => {
            matches!(observation["phase"].as_str(), Some("admitted" | "running"))
                && matches_derived_attempt(bound, job)
                && admission_matches(bound, observation)
                && (observation["phase"] != "running"
                    || observation["running_at_ms"]
                        .as_i64()
                        .is_some_and(|started| started <= at))
        }
    };
    if wake_id.strip_prefix("codex-wake-v2:") != Some(lease.id.as_str())
        || !full_request_id(job)
        || request.version != 2
        || request.case_id.is_empty()
        || request.program_revision == 0
        || request.request_id != job
        || !job
            .rsplit_once(":r")
            .is_some_and(|(store, _)| store == request.provider.store_id)
        || request.lane != lane
        || request.ticket != ticket
        || lease.recipient.address != lane
        || lease.recipient.session.as_str() != session
        || lease.recipient.kind != "codex"
        || facts["assignment"]["since_ms"] != request.scope_set_at_ms
        || assignment["revision"].as_str() != Some(revision.as_str())
        || assignment["set_at_ms"] != request.scope_set_at_ms
        || assignment["tickets"].get(ticket).and_then(Value::as_i64)
            != Some(request.ticket_epoch_ms)
        || !(1..=request.scope_set_at_ms).contains(&request.ticket_epoch_ms)
        || observation["request_id"] != job
        || observation["owner"] != lane
        || observation["ticket"] != ticket
        || observation["host"] != request.provider.host
        || observation["store_id"] != request.provider.store_id
        || observation["queued_at_ms"] != request.queued_at_ms
        || !(request.scope_set_at_ms..=at).contains(&request.queued_at_ms)
        || !(at..lease.expires_at_ms).contains(&stop_at)
        || !observation["next_event_sequence"]
            .as_u64()
            .is_some_and(|sequence| sequence > 0)
        || !in_flight
    {
        return Err(
            "protected v2 Stop conflicts with the native request, case or assignment".into(),
        );
    }
    Ok(proof)
}

pub(in crate::code_lead_eval) fn stop_matches_wake(proof: &Value, wake: &Value) -> bool {
    let lease = &proof["lease"];
    let request = &wake["request"];
    let accepted_request = &lease["request"];
    let mut stable_request = request.clone();
    stable_request["observed_at_ms"] = accepted_request["observed_at_ms"].clone();
    lease["id"].as_str().is_some_and(|id| {
        wake["wake"]
            .as_str()
            .and_then(|wake| wake.strip_prefix("codex-wake-v2:"))
            == Some(id)
    }) && accepted_request == &stable_request
        && lease["recipient"] == wake["recipient"]
        && lease["watcher"] == wake["watcher"]
        && lease["scope_revision"] == wake["scope_revision"]
        && (lease["admission"].is_null() || lease["admission"] == wake["admission"])
}
