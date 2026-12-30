// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{ops::RangeInclusive, path::Path};

use relay_core::receipts::{ReceiptCoverageReason, ReceiptExport, ReceiptOutcome};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Result, evidence};
use crate::code_lead_eval::lifecycle::{InitialAssignment, verify_assignment_binding};

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct OriginalProof {
    pub(super) original: String,
    pub(super) recipient: String,
    claim_digest: String,
    rendered_body_sha256: String,
    sent_at_ms: i64,
    pub(super) assigned_at_ms: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReceiptCoverage {
    Complete,
    Pending,
    TrimStartup(i64),
}

pub(super) fn receipt_coverage(
    report: &ReceiptExport,
    requested: RangeInclusive<i64>,
    original: &OriginalProof,
    coordinator: &str,
) -> Result<ReceiptCoverage> {
    use ReceiptCoverageReason::{BeforeInstrumentation, ObservationPending};

    let (since, until) = requested.into_inner();
    let unavailable = || {
        format!(
            "Fleet receipt export does not cover the complete private interval: reasons={}, pending_observations={}, requested={}..{}, covered={:?}..{:?}",
            json!(report.reasons),
            report.pending_observations,
            report.requested_since_ms,
            report.requested_until_ms,
            report.covered_since_ms,
            report.covered_until_ms,
        )
    };
    let (startup, pending) = match report.reasons.as_slice() {
        [] => (false, false),
        [BeforeInstrumentation] => (true, false),
        [ObservationPending] => (false, true),
        [BeforeInstrumentation, ObservationPending]
        | [ObservationPending, BeforeInstrumentation] => (true, true),
        _ => return Err(unavailable().into()),
    };
    let start = report
        .instrumentation_start_ms
        .filter(|start| *start > 0 && *start <= until)
        .ok_or_else(unavailable)?;
    if report.requested_since_ms != since
        || report.requested_until_ms != until
        || report.has_more
        || report.next_cursor.is_some()
        || report.retention_boundary_ms > since
        || report.recording_gap_start_ms.is_some()
        || report.recording_gap_end_ms.is_some()
        || (report.pending_observations > 0) != pending
        || report.complete != report.reasons.is_empty()
        || (start > since) != startup
        || report.covered_since_ms != Some(since.max(start))
        || report.covered_until_ms != Some(until)
    {
        return Err(unavailable().into());
    }
    if startup {
        let enqueued_at = original
            .original
            .split_once('-')
            .and_then(|(millis, _)| millis.parse::<i64>().ok());
        let queue = report.events.iter().map(|row| &row.event).find(|event| {
            event.original_id == original.original || event.target == original.recipient
        });
        // The missing prefix must be entirely before the authenticated enqueue.
        // An older retained event, retention, or an interrupted write cannot anchor it.
        if since != original.assigned_at_ms
            || enqueued_at.is_none_or(|at| !(start..=until).contains(&at))
            || !queue.is_some_and(|event| {
                event.original_id == original.original
                    && event.event_id == format!("{}/enqueue/queued", original.original)
                    && event.target == original.recipient
                    && event.sender == coordinator
                    && event.outcome == ReceiptOutcome::Queued
                    && event.attempt_id.is_none()
                    && (start..=until).contains(&event.observed_at_ms)
                    && event.event_time_ms == Some(event.observed_at_ms)
            })
        {
            return Err(format!(
                "{}; instrumentation trim lacks the exact Fleet enqueue",
                unavailable()
            )
            .into());
        }
        return Ok(ReceiptCoverage::TrimStartup(start));
    }
    if pending {
        Ok(ReceiptCoverage::Pending)
    } else {
        Ok(ReceiptCoverage::Complete)
    }
}

pub(super) struct Chain<'a> {
    pub(super) attempt: &'a str,
    started: i64,
    delivered: Option<i64>,
    ack: Option<i64>,
}

pub(super) fn delivery_chain<'a>(
    export: &'a Value,
    original: &OriginalProof,
    coordinator: &str,
) -> std::result::Result<Option<Chain<'a>>, String> {
    let events = export["events"]
        .as_array()
        .ok_or("Fleet receipt export has no events")?;
    let exact: Vec<_> = events
        .iter()
        .map(|row| &row["event"])
        .filter(|event| {
            event["target"] == original.recipient || event["original_id"] == original.original
        })
        .collect();
    let [queued, later @ ..] = exact.as_slice() else {
        return Err("the verified private Fleet original has no queue receipt".into());
    };
    if queued["outcome"] != "queued"
        || !queued["attempt_id"].is_null()
        || exact.iter().any(|event| {
            event["original_id"] != original.original
                || event["sender"] != coordinator
                || event["target"] != original.recipient
        })
    {
        return Err(
            "private recipient received a competing Fleet original or different sender".into(),
        );
    }
    let queued = observed(queued)
        .filter(|at| *at >= original.assigned_at_ms && *at >= original.sent_at_ms)
        .ok_or("Fleet queue receipt has invalid ordering against the exact assignment")?;
    let [start, tail @ ..] = later else {
        return Ok(None);
    };
    let attempt = start["attempt_id"]
        .as_str()
        .filter(|attempt| attempt.starts_with("claim/"))
        .ok_or("Fleet original did not use a protected claim attempt")?;
    let started = observed(start)
        .filter(|at| *at >= queued && start["outcome"] == "attempt_started")
        .ok_or("Fleet original is missing its exact attempt start")?;
    let mut chain = Chain {
        attempt,
        started,
        delivered: None,
        ack: None,
    };
    for event in tail {
        if event["attempt_id"] != attempt {
            return Err("the Fleet original has multiple delivery attempts".into());
        }
        match event["outcome"].as_str() {
            Some("delivered")
                if chain.delivered.is_none()
                    && chain.ack.is_none()
                    && event["evidence"] == "codex_queued" =>
            {
                chain.delivered = Some(
                    observed(event)
                        .filter(|at| *at >= started)
                        .ok_or("Fleet delivery precedes its attempt")?,
                );
            }
            Some("acknowledged") if chain.ack.is_none() => {
                chain.ack = Some(
                    observed(event)
                        .filter(|at| *at >= chain.delivered.unwrap_or(started))
                        .ok_or("Fleet acknowledgment precedes its attempt")?,
                );
            }
            _ => {
                return Err(format!(
                    "unexpected private Fleet receipt outcome: {}",
                    event["outcome"]
                ));
            }
        }
    }
    Ok(Some(chain))
}

fn observed(event: &Value) -> Option<i64> {
    event["observed_at_ms"].as_i64().filter(|at| *at > 0)
}

pub(super) struct Settlement {
    pub(super) turn: String,
    pub(super) client_message: String,
}

pub(super) fn settlement(
    receipt: &Value,
    original: &OriginalProof,
    session: &str,
    chain: &Chain<'_>,
) -> std::result::Result<Option<Settlement>, String> {
    if receipt.is_null() {
        return Ok(None);
    }
    if receipt["schema"] != 1
        || receipt["recipient"] != original.recipient
        || receipt["session"] != session
        || receipt["claim"]["original_id"] != original.original
        || receipt["claim"]["attempt_id"] != chain.attempt
        || receipt["batch"].as_u64().is_none_or(|batch| batch == 0)
    {
        return Err(
            "protected Fleet receipt is for a different original, attempt or native recipient"
                .into(),
        );
    }
    if !receipt["failure"].is_null() || !receipt["observed_late"].is_null() {
        return Err(format!(
            "protected Fleet receipt did not settle normally: {}",
            receipt["failure"]
        ));
    }
    let consumed = &receipt["consumed"];
    if consumed.is_null() || chain.ack.is_none() {
        return Ok(None);
    }
    let turn = native_uuid(&consumed["turn"])
        .ok_or("protected Fleet receipt has no native consumption turn")?;
    let client_message = native_uuid(&consumed["client_message"])
        .ok_or("protected Fleet receipt has no native client ID")?;
    let consumed_at = consumed["first_observed_at_ms"]
        .as_i64()
        .filter(|at| {
            chain
                .ack
                .is_some_and(|ack| chain.started <= *at && *at <= ack)
        })
        .ok_or("protected Fleet consumption is outside its attempt and acknowledgment")?;
    let acceptance = &receipt["acceptance"];
    // Relay can first witness the input already in the native turn. When a
    // queue acceptance exists, it has its own identity and delivered receipt.
    let consistent_acceptance = if acceptance.is_null() {
        chain.delivered.is_none()
    } else {
        acceptance["session"] == session
            && acceptance["client_message"] == client_message
            && native_uuid(&acceptance["queued_submission"]).is_some()
            && acceptance["first_observed_at_ms"]
                .as_i64()
                .is_some_and(|at| {
                    chain.started <= at
                        && at <= consumed_at
                        && chain.delivered.is_some_and(|event| event >= at)
                })
    };
    if consumed["session"] != session || !consistent_acceptance {
        return Err("protected Fleet consumption disagrees with the exact native client, session or queue acceptance".into());
    }
    Ok(Some(Settlement {
        turn: turn.to_owned(),
        client_message: client_message.to_owned(),
    }))
}

fn native_uuid(value: &Value) -> Option<&str> {
    let id = value.as_str()?;
    (id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }))
    .then_some(id)
}

pub(super) fn recipient(work: &Value) -> Result<String> {
    let binding = &work["binding"];
    let machine = evidence::exact_text(binding, "machine")?.parse()?;
    let session = evidence::exact_text(binding, "session")?.parse()?;
    Ok(relay_core::AgentName::for_session(&machine, &session).to_string())
}

pub(super) fn verify_original(
    root: &Path,
    entry: &Value,
    authority: &Value,
    lane: &str,
    coordinator: &str,
    tickets: &[String],
) -> Result<OriginalProof> {
    let work = &authority["work"];
    let epoch = &authority["epoch"];
    let binding: relay_work_wire::Binding = serde_json::from_value(work["binding"].clone())?;
    let scope: ix_board::work_scope::Scope = serde_json::from_value(work["scope"].clone())?;
    let expected_recipient = recipient(work)?;
    let metadata = &entry["_relay"];
    let original = evidence::exact_text(metadata, "original")?;
    let mut message = entry.clone();
    message
        .as_object_mut()
        .ok_or("Fleet inbox entry is not an object")?
        .remove("_relay");
    let message: relay_core::Message = serde_json::from_value(message)?;
    verify_assignment_binding(
        &binding,
        &scope,
        &InitialAssignment {
            original_id: original,
            message: &message,
        },
    )?;
    let stamp = message
        .assignment
        .as_ref()
        .ok_or("Fleet inbox row has no managed assignment stamp")?;
    let assigned_at_ms = epoch["set_at_ms"]
        .as_i64()
        .ok_or("Fleet scope has no protected assignment time")?;
    let claim_digest = current_claim(root, lane, coordinator, tickets, assigned_at_ms)?;
    if binding.address != lane
        || scope.set_by != coordinator
        || scope.set_at_ms != assigned_at_ms
        || !(1..=assigned_at_ms).contains(&message.sent_at_ms)
        || metadata["recipient"] != expected_recipient
        || !metadata["attempt"].is_null()
        || stamp.recipient.as_str() != expected_recipient
        || Some(stamp.revision) != epoch["revision"].as_str().and_then(|rev| rev.parse().ok())
        || stamp.digest != claim_digest
    {
        return Err("Fleet original differs from the current durable assignment claim or exact native recipient".into());
    }
    Ok(OriginalProof {
        original: original.into(),
        recipient: expected_recipient,
        claim_digest,
        rendered_body_sha256: format!(
            "{:x}",
            Sha256::digest(message.text.replace('\n', "\n    ").as_bytes())
        ),
        sent_at_ms: message.sent_at_ms,
        assigned_at_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending_export(
        sent: i64,
        assigned: i64,
        queued: i64,
        started: i64,
        until: i64,
        sender: &str,
    ) -> (OriginalProof, Value) {
        let original = OriginalProof {
            original: format!("{queued}-0/1"),
            recipient: "session/test/fleet".into(),
            claim_digest: "1a".repeat(32),
            rendered_body_sha256: "2b".repeat(32),
            sent_at_ms: sent,
            assigned_at_ms: assigned,
        };
        let reasons = if queued > assigned {
            json!(["before_instrumentation", "observation_pending"])
        } else {
            json!(["observation_pending"])
        };
        let report = json!({
            "requested_since_ms":assigned,"requested_until_ms":until,
            "covered_since_ms":queued,"covered_until_ms":until,
            "instrumentation_start_ms":queued,"retention_boundary_ms":assigned-604_800_000,
            "recording_gap_start_ms":null,"recording_gap_end_ms":null,
            "pending_observations":1,"complete":false,"reasons":reasons,
            "next_cursor":null,"has_more":false,
            "events":[
                {"cursor":format!("{queued}-0"),"event":{
                    "event_id":format!("{}/enqueue/queued", original.original),
                    "original_id":original.original,"attempt_id":null,
                    "outcome":"queued","sender":sender,"target":original.recipient,
                    "event_time_ms":queued,"observed_at_ms":queued,"evidence":null,"reason":null,
                }},
                {"cursor":format!("{started}-0"),"event":{
                    "event_id":format!("{}/claim/session/test/fleet/1/attempt_started", original.original),
                    "original_id":original.original,"attempt_id":"claim/session/test/fleet/1",
                    "outcome":"attempt_started","sender":sender,"target":original.recipient,
                    "event_time_ms":started,"observed_at_ms":started,"evidence":null,"reason":null,
                }}
            ],
        });
        (original, report)
    }

    #[test]
    fn fleet_startup_and_pending_exports_follow_the_observed_b4_and_c_sequence() {
        let session = "01a2c757-1c71-7612-b668-91d4732061c6";
        let turn = "01a2c758-1111-7111-8111-123456789abc";
        let client = "01a2c758-2222-7222-8222-123456789abc";
        for (sent, assigned, queued, started, until, sender) in [
            (
                1_798_648_127_188,
                1_798_648_127_188,
                1_798_648_127_189,
                1_798_648_130_351,
                1_798_648_130_823,
                "titan:bd-b4-shared:coordinator",
            ),
            (
                1_798_648_120_808,
                1_798_648_120_809,
                1_798_648_120_809,
                1_798_648_123_011,
                1_798_648_123_479,
                "titan:swm1500-shared-c-dry:coordinator",
            ),
        ] {
            let (original, mut report) =
                pending_export(sent, assigned, queued, started, until, sender);
            let classify = |value: &Value, since, end| {
                receipt_coverage(
                    &serde_json::from_value(value.clone()).unwrap(),
                    since..=end,
                    &original,
                    sender,
                )
            };
            if assigned < queued {
                assert_eq!(
                    classify(&report, assigned, until).unwrap(),
                    ReceiptCoverage::TrimStartup(queued)
                );
                report["requested_since_ms"] = json!(queued);
                report["reasons"] = json!(["observation_pending"]);
            }
            assert_eq!(
                classify(&report, queued, until).unwrap(),
                ReceiptCoverage::Pending
            );
            let waiting = delivery_chain(&report, &original, sender).unwrap().unwrap();
            let ack = until + 20;
            let receipt = json!({
                "schema":1,"recipient":original.recipient,"session":session,"batch":1,
                "claim":{"original_id":original.original,"attempt_id":waiting.attempt},"acceptance":null,
                "consumed":{"session":session,"turn":turn,"client_message":client,"first_observed_at_ms":ack-1},
            });
            assert!(
                settlement(&receipt, &original, session, &waiting)
                    .unwrap()
                    .is_none()
            );
            report["requested_until_ms"] = json!(ack + 1);
            report["covered_until_ms"] = json!(ack + 1);
            report["complete"] = json!(true);
            report["pending_observations"] = json!(0);
            report["reasons"] = json!([]);
            report["events"].as_array_mut().unwrap().push(json!({
                "cursor":format!("{ack}-0"),"event":{
                    "event_id":format!("{}/claim/session/test/fleet/1/acknowledged", original.original),
                    "original_id":original.original,"attempt_id":"claim/session/test/fleet/1",
                    "outcome":"acknowledged","sender":sender,"target":original.recipient,
                    "event_time_ms":ack,"observed_at_ms":ack,"evidence":null,"reason":null,
                },
            }));
            assert_eq!(
                classify(&report, queued, ack + 1).unwrap(),
                ReceiptCoverage::Complete
            );
            let settled = delivery_chain(&report, &original, sender).unwrap().unwrap();
            let proof = settlement(&receipt, &original, session, &settled)
                .unwrap()
                .unwrap();
            assert_eq!(
                (proof.turn.as_str(), proof.client_message.as_str()),
                (turn, client)
            );
        }
    }

    #[test]
    fn fleet_export_rejects_unanchored_trim_unknown_coverage_and_partial_pages() {
        let (original, mut report) = pending_export(20, 20, 21, 25, 30, "coordinator");
        let classify = |value: &Value| {
            let page = serde_json::from_value(value.clone())?;
            receipt_coverage(&page, 20..=30, &original, "coordinator")
        };
        let mut missing = report.clone();
        missing["events"][0]["event"]["sender"] = json!("other-sender");
        assert!(
            classify(&missing)
                .unwrap_err()
                .to_string()
                .contains("exact Fleet enqueue")
        );
        missing = report.clone();
        missing["instrumentation_start_ms"] = json!(22);
        missing["covered_since_ms"] = json!(22);
        assert!(classify(&missing).is_err());
        for reason in [
            "recording_gap",
            "retention",
            "source_unavailable",
            "cursor_evicted",
            "unknown",
        ] {
            let mut broken = report.clone();
            broken["reasons"]
                .as_array_mut()
                .unwrap()
                .push(json!(reason));
            assert!(classify(&broken).unwrap_err().to_string().contains(reason));
        }
        report["has_more"] = json!(true);
        report["next_cursor"] = json!("25-0");
        assert!(classify(&report).is_err());
    }

    #[test]
    fn protected_consumption_without_queue_acceptance_requires_an_exact_ack() {
        let original = OriginalProof {
            original: "1798642105811-0/1".into(),
            recipient: "session/native/test".into(),
            sent_at_ms: 1_798_642_105_805,
            assigned_at_ms: 1_798_642_105_810,
            claim_digest: "1a".repeat(32),
            rendered_body_sha256: "2b".repeat(32),
        };
        let sender = "titan:bd-dry-core:coordinator";
        let attempt = "claim/session/native/test/1";
        let session = "01a2c757-1c71-7612-b668-91d4732061c6";
        let turn = "01a2c758-1111-7111-8111-123456789abc";
        let client = "01a2c758-2222-7222-8222-123456789abc";
        let row = |outcome: &str,
                   attempt: Option<&str>,
                   observed_at_ms: i64,
                   evidence: Option<&str>| {
            json!({"event":{"outcome":outcome,"attempt_id":attempt,"observed_at_ms":observed_at_ms,
                "evidence":evidence,"original_id":original.original,"sender":sender,"target":original.recipient}})
        };
        let mut export = json!({"events":[
            row("queued",None,1_798_642_105_811,None),
            row("attempt_started",Some(attempt),1_798_642_105_812,None),
            row("acknowledged",Some(attempt),1_798_642_105_818,None),
        ]});
        let mut receipt = json!({
            "schema":1,"recipient":original.recipient,"session":session,"batch":1,
            "claim":{"original_id":original.original,"attempt_id":attempt},"acceptance":null,
            "consumed":{"session":session,"turn":turn,"client_message":client,"first_observed_at_ms":1_798_642_105_817_i64},
        });
        let chain = delivery_chain(&export, &original, sender).unwrap().unwrap();
        let settled = settlement(&receipt, &original, session, &chain)
            .unwrap()
            .unwrap();
        assert_eq!(
            (settled.turn.as_str(), settled.client_message.as_str()),
            (turn, client)
        );

        let mut no_ack = export.clone();
        no_ack["events"].as_array_mut().unwrap().pop();
        let pending = delivery_chain(&no_ack, &original, sender).unwrap().unwrap();
        assert!(
            settlement(&receipt, &original, session, &pending)
                .unwrap()
                .is_none()
        );

        let mut competing = export.clone();
        competing["events"][2]["event"]["original_id"] = json!("1798642105813-0/1");
        assert!(delivery_chain(&competing, &original, sender).is_err());
        let mut backwards = export.clone();
        backwards["events"][1]["event"]["observed_at_ms"] = json!(original.sent_at_ms);
        assert!(delivery_chain(&backwards, &original, sender).is_err());

        export["events"].as_array_mut().unwrap().insert(
            2,
            row(
                "delivered",
                Some(attempt),
                1_798_642_105_816,
                Some("codex_queued"),
            ),
        );
        let queued = delivery_chain(&export, &original, sender).unwrap().unwrap();
        assert!(settlement(&receipt, &original, session, &queued).is_err());
        receipt["acceptance"] = json!({"session":session,"client_message":client,
            "queued_submission":"01a2c758-3333-7333-8333-123456789abc",
            "first_observed_at_ms":1_798_642_105_815_i64});
        assert!(
            settlement(&receipt, &original, session, &queued)
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn original_may_precede_the_exact_committed_assignment() {
        let scope_at = 1_798_642_105_810_i64;
        let sent_at = 1_798_642_105_805_i64;
        let original = "1798642105811-0/1";
        let lane = "titan:bd-dry-core:lead";
        let coordinator = "titan:bd-dry-core:coordinator";
        let session = "01a2c757-1c71-7612-b668-91d4732061c6";
        let ticket = "SWM-1523";
        let tickets = [ticket.to_owned()];
        let scope = json!({
            "refs":[{"kind":"ticket","id":ticket,"label":null}],
            "description":null,"set_at_ms":scope_at,"set_by":coordinator,
        });
        let work = json!({"scope":scope,"binding":{
            "address":lane,"kind":"codex","machine":"titan",
            "pane":"w1:p1","session":session,"process_id":1,
        }});
        let recipient = recipient(&work).unwrap();
        let authority = json!({"work":work,"epoch":{"set_at_ms":scope_at,"revision":"1"}});
        let scope: ix_board::work_scope::Scope = serde_json::from_value(scope).unwrap();
        let wire = relay_core::LaneScope::from(&scope);
        let body = format!(
            "ASSIGNMENT for lane {lane}: work these 1 ticket(s) in order, starting with {ticket}.\n\n=== 1/1 {ticket} ===\nFixture work\n"
        );
        let claim = Sha256::digest(
            serde_json::to_vec(&(
                lane,
                &wire.refs,
                &wire.description,
                &wire.set_by,
                coordinator,
                &recipient,
                &body,
                false,
            ))
            .unwrap(),
        );
        let temp = tempfile::tempdir().unwrap();
        let ledger = Connection::open(temp.path().join("fleet.sqlite3")).unwrap();
        ledger.execute_batch(
            "CREATE TABLE assignment_history(id INTEGER, lane TEXT, ticket TEXT,
                sender_addr TEXT, assigned_at INTEGER, replaced_at INTEGER);
             CREATE TABLE assignment_claim(assignment_id INTEGER, assigned_at INTEGER, claim BLOB);",
        ).unwrap();
        ledger
            .execute(
                "INSERT INTO assignment_history VALUES(1, ?1, ?2, ?3, ?4, NULL)",
                (lane, ticket, coordinator, scope_at),
            )
            .unwrap();
        let claim_bytes: &[u8] = claim.as_ref();
        ledger
            .execute(
                "INSERT INTO assignment_claim VALUES(1, ?1, ?2)",
                (scope_at, claim_bytes),
            )
            .unwrap();
        let mut entry = json!({
            "from":coordinator,"to":lane,"text":body,"sent_at_ms":sent_at,
            "assignment":{"schema":"managed_assignment_v1","authority":coordinator,"lane":lane,
                "recipient":recipient,"session":session,"revision":1,"digest":format!("{claim:x}")},
            "_relay":{"original":original,"recipient":recipient},
        });
        let verify = |entry: &Value| {
            verify_original(temp.path(), entry, &authority, lane, coordinator, &tickets)
        };
        let proof = verify(&entry).unwrap();
        assert_eq!(
            (proof.sent_at_ms, proof.assigned_at_ms),
            (sent_at, scope_at)
        );
        for invalid in [0, scope_at + 1] {
            entry["sent_at_ms"] = json!(invalid);
            assert!(verify(&entry).is_err());
        }
    }
}

fn current_claim(
    root: &Path,
    lane: &str,
    coordinator: &str,
    tickets: &[String],
    at: i64,
) -> Result<String> {
    let ledger =
        Connection::open_with_flags(root.join("fleet.sqlite3"), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut query = ledger.prepare(
        "SELECT lower(hex(claim.claim)), length(claim.claim)
         FROM assignment_history history JOIN assignment_claim claim
         ON claim.assignment_id = history.id AND claim.assigned_at = history.assigned_at
         WHERE history.lane = ?1 AND history.ticket = ?2 AND history.sender_addr = ?3
           AND history.assigned_at = ?4 AND history.replaced_at IS NULL LIMIT 2",
    )?;
    let claims = query
        .query_map((lane, tickets.join(","), coordinator, at), |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, usize>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let [(claim, 32)] = claims.as_slice() else {
        return Err(
            "Fleet ledger has no unique current 32-byte claim for the exact ordered ticket scope"
                .into(),
        );
    };
    Ok(claim.clone())
}
