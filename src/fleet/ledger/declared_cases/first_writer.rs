// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Immutable governed case admission and atomic repair of its SQLite projection.

#[cfg(test)]
mod race_tests;
#[cfg(test)]
mod tests;

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use super::{CaseRecord, MAX_CASE_BYTES};

const UNAVAILABLE: &str = "protected first case record is unavailable";
const CONFLICT: &str = "protected first case record conflicts with current case authority";

fn key(prefix: &str, program: &str, ticket: &str) -> String {
    format!(
        "{prefix}board:case-authority:v1:{}:{}",
        program.to_ascii_lowercase(),
        ticket.to_ascii_uppercase()
    )
}

fn decode(raw: &str, program: &str, ticket: &str) -> Result<CaseRecord, &'static str> {
    if raw.len() > MAX_CASE_BYTES {
        return Err(CONFLICT);
    }
    let original: CaseRecord = serde_json::from_str(raw).map_err(|_| CONFLICT)?;
    if original.schema != 1
        || original.revision != 1
        || original.case_id.is_empty()
        || original.program != program
        || original.ticket != ticket
        || original.transition.at_ms <= 0
    {
        return Err(CONFLICT);
    }
    Ok(original)
}

fn read(
    connection: &mut redis::Connection,
    prefix: &str,
    program: &str,
    ticket: &str,
) -> Result<Option<CaseRecord>, &'static str> {
    let key = key(prefix, program, ticket);
    let raw: String = redis::cmd("GETRANGE")
        .arg(&key)
        .arg(0)
        .arg(MAX_CASE_BYTES)
        .query(connection)
        .map_err(|_| UNAVAILABLE)?;
    if raw.is_empty() {
        let present: bool = redis::cmd("EXISTS")
            .arg(&key)
            .query(connection)
            .map_err(|_| UNAVAILABLE)?;
        return if present { Err(CONFLICT) } else { Ok(None) };
    }
    decode(&raw, program, ticket).map(Some)
}

fn encode(record: &CaseRecord) -> Result<String, &'static str> {
    let raw = serde_json::to_string(record).map_err(|_| CONFLICT)?;
    decode(&raw, &record.program, &record.ticket)?;
    Ok(raw)
}

/// Publish the original records as one all-or-none operation under the caller's
/// exact protected journal and assignment fence and the SQLite writer lock.
#[implements("FR-057-AC-31")]
pub(super) fn publish(
    tx: &Transaction<'_>,
    candidates: &[CaseRecord],
    fence: impl FnOnce(&str, &mut redis::Connection) -> Result<(), &'static str>,
) -> Result<Vec<CaseRecord>, &'static str> {
    let (prefix, mut conn) = crate::halt::connect().map_err(|_| UNAVAILABLE)?;
    publish_on(tx, candidates, &prefix, &mut conn, fence)
}

fn publish_on(
    tx: &Transaction<'_>,
    candidates: &[CaseRecord],
    prefix: &str,
    conn: &mut redis::Connection,
    fence: impl FnOnce(&str, &mut redis::Connection) -> Result<(), &'static str>,
) -> Result<Vec<CaseRecord>, &'static str> {
    let keys: Vec<_> = candidates
        .iter()
        .map(|case| key(prefix, &case.program, &case.ticket))
        .collect();
    if keys.is_empty() || keys.iter().collect::<std::collections::BTreeSet<_>>().len() != keys.len()
    {
        return Err(CONFLICT);
    }
    redis::cmd("WATCH")
        .arg(&keys)
        .exec(conn)
        .map_err(|_| UNAVAILABLE)?;
    fence(prefix, conn)?;
    let mut pipeline = redis::pipe();
    pipeline.atomic();
    let mut originals = Vec::with_capacity(candidates.len());
    for (candidate, key) in candidates.iter().zip(keys) {
        if let Some(original) = read(conn, prefix, &candidate.program, &candidate.ticket)? {
            let mut comparable = candidate.clone();
            comparable.transition.at_ms = original.transition.at_ms;
            if comparable != original {
                return Err(CONFLICT);
            }
            originals.push(original);
        } else {
            let original = local_original(tx, candidate)?;
            pipeline.set(key, encode(&original)?).ignore();
            originals.push(original);
        }
    }
    pipeline.cmd("PING").ignore();
    pipeline
        .query::<Option<()>>(conn)
        .map_err(|_| UNAVAILABLE)?
        .ok_or(CONFLICT)?;
    Ok(originals)
}

fn local_original(
    tx: &Transaction<'_>,
    candidate: &CaseRecord,
) -> Result<CaseRecord, &'static str> {
    let current: Option<String> = tx
        .query_row(
            "SELECT case_id FROM declared_case_current WHERE program=?1 AND ticket=?2",
            params![candidate.program, candidate.ticket],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| UNAVAILABLE)?;
    if current.as_ref().is_some_and(|id| id != &candidate.case_id) {
        return Err(CONFLICT);
    }
    let history: Option<String> = tx
        .query_row(
            "SELECT payload FROM declared_case_event WHERE case_id=?1 AND revision=1",
            params![candidate.case_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| UNAVAILABLE)?;
    match history {
        Some(history) => {
            let original = decode(&history, &candidate.program, &candidate.ticket)?;
            let mut comparable = candidate.clone();
            comparable.transition.at_ms = original.transition.at_ms;
            (comparable == original).then_some(original).ok_or(CONFLICT)
        }
        None if current.is_some() => Err(CONFLICT),
        None => Ok(candidate.clone()),
    }
}

pub(super) fn originals(
    program: &str,
    tickets: &[String],
) -> Result<Vec<CaseRecord>, &'static str> {
    let (prefix, mut conn) = crate::halt::connect().map_err(|_| UNAVAILABLE)?;
    let mut originals = Vec::new();
    for ticket in tickets {
        if let Some(original) = read(&mut conn, &prefix, program, ticket)? {
            originals.push(original);
        }
    }
    Ok(originals)
}

/// Repair only records with exact original provider evidence. A later current
/// revision or any event from an incompatible case is never overwritten.
#[implements("FR-057-AC-31")]
pub(super) fn project(tx: &Transaction<'_>, original: &CaseRecord) -> Result<(), &'static str> {
    let expected = encode(original)?;
    let current: Option<(String, u64, String)> = tx.query_row(
        "SELECT case_id,revision,payload FROM declared_case_current WHERE program=?1 AND ticket=?2",
        params![original.program, original.ticket],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).optional().map_err(|_| UNAVAILABLE)?;
    let history: Option<String> = tx
        .query_row(
            "SELECT payload FROM declared_case_event WHERE case_id=?1 AND revision=1",
            params![original.case_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| UNAVAILABLE)?;
    if history.as_ref().is_some_and(|row| row != &expected) {
        return Err(CONFLICT);
    }
    if let Some((id, revision, payload)) = current {
        if id != original.case_id || revision == 0 || (revision == 1 && payload != expected) {
            return Err(CONFLICT);
        }
    } else {
        let latest: Option<(u64, String)> = tx.query_row(
            "SELECT revision,payload FROM declared_case_event WHERE case_id=?1 ORDER BY revision DESC LIMIT 1",
            params![original.case_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional().map_err(|_| UNAVAILABLE)?;
        let (revision, payload) = latest.unwrap_or_else(|| (1, expected.clone()));
        let record: CaseRecord = serde_json::from_str(&payload).map_err(|_| CONFLICT)?;
        if payload.len() > MAX_CASE_BYTES
            || record.program != original.program
            || record.ticket != original.ticket
            || record.case_id != original.case_id
            || record.revision != revision
            || revision == 0
        {
            return Err(CONFLICT);
        }
        tx.execute(
            "INSERT INTO declared_case_current(program,ticket,case_id,lane,assignment_epoch_ms,revision,payload)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![record.program, record.ticket, record.case_id, record.lane,
                record.assignment_epoch_ms, revision, payload],
        ).map_err(|_| UNAVAILABLE)?;
    }
    if history.is_none() {
        tx.execute(
            "INSERT INTO declared_case_event(case_id,revision,payload) VALUES(?1,1,?2)",
            params![original.case_id, expected],
        )
        .map_err(|_| UNAVAILABLE)?;
    }
    Ok(())
}

pub(super) fn repair(
    conn: &Connection,
    program: &str,
    tickets: &[String],
) -> Result<(), &'static str> {
    let originals = originals(program, tickets)?;
    if originals.is_empty() {
        return Ok(());
    }
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)
        .map_err(|_| UNAVAILABLE)?;
    for original in &originals {
        project(&tx, original)?;
    }
    tx.commit().map_err(|_| UNAVAILABLE)
}
