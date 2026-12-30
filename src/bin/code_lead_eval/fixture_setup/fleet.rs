// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{Result, evidence};
use crate::code_lead_eval::lifecycle::{InitialAssignment, verify_assignment_binding};

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct OriginalProof {
    original: String,
    recipient: String,
    claim_digest: String,
    rendered_body_sha256: String,
    assigned_at_ms: i64,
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
        || message.sent_at_ms != assigned_at_ms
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
        assigned_at_ms,
    })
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
