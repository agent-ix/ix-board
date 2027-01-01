// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A command is only a lookup. Each applicable custodian must independently
//! retain the exact immutable input under its own deployment ACL. The same
//! values remain watched until the document, index and original commit.
use super::*;
use crate::program_registry;
use ix_trace_rs::implements;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reservation {
    operation: Original,
    activation: String,
    revision: u64,
    valid_from: i64,
    valid_until: i64,
    subject: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Command {
    Case(Box<crate::fleet::ledger::declared_cases::original::boundary::Operation>),
    Pass(Box<pass::Request>),
    Control(control::Request),
    Assignment(Box<assignment::Request>),
    Intervention(Box<intervention::Request>),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    original: Original,
    command: Command,
}

/// A source can authorize only its own port. A decoded proposal, the
/// controller's identity and an enrollment are never owner receipts.
#[implements("FR-055-AC-29", "FR-1572-AC-5")]
pub(super) fn require(
    j: &mut Journal<'_>,
    owner: &'static str,
    subject: &impl Serialize,
) -> Result<Original, Hold> {
    let active = activation(&j.program)?;
    let revision = j.program.revision();
    let snapshot = j.pin()?;
    let source = snapshot.sources.get(owner).ok_or(Hold::Unverified(owner))?;
    let record: Reservation = serde_json::from_str(source).map_err(|_| Hold::Unverified(owner))?;
    let now = crate::work_scope::now_ms();
    if !record.operation.valid()
        || record.operation.issuer != owner
        || record.activation != active
        || record.revision != revision
        || record.valid_from <= 0
        || record.valid_from > now
        || record.valid_until <= now
        || record.subject != digest(subject)?
    {
        return Err(Hold::Unverified(owner));
    }
    Ok(record.operation)
}

#[implements("FR-055-AC-29", "FR-1572-AC-5")]
pub(crate) fn advance(name: &str, id: &str) -> Result<(), Hold> {
    let mut db = program_registry::connect().map_err(|_| Hold::Unverified("program store"))?;
    let p = program_registry::fetch(&mut db, name).map_err(|_| Hold::Unverified("M03 program"))?;
    apply(&mut Journal::open(&mut db, &p)?, id)
}

#[implements("FR-055-AC-29", "FR-1572-AC-5")]
fn apply(j: &mut Journal<'_>, id: &str) -> Result<(), Hold> {
    let raw = j
        .pin()?
        .sources
        .get("Controller")
        .ok_or(Hold::Unverified("controller original"))?;
    let envelope: Envelope =
        serde_json::from_str(raw).map_err(|_| Hold::Unverified("controller original"))?;
    let op = &envelope.original;
    if !op.valid() || op.id != id {
        return Err(Hold::Conflict);
    }
    match envelope.command {
        Command::Case(request) => request
            .execute(j.program.name())
            .map_err(|_| Hold::Unverified("M29/M31 protected original")),
        Command::Pass(request) => pass::accept(j, op, &request),
        Command::Control(request) => control::accept(j, op, request),
        Command::Assignment(request) => assignment::accept(j, op, *request),
        Command::Intervention(request) => intervention::accept(j, op, *request),
    }
}

#[cfg(test)]
pub(crate) fn witness(
    db: &mut crate::program_store::MemoryStore,
    name: &str,
    owners: &[&str],
    subject: &impl Serialize,
) {
    let p = crate::program_registry::fetch(db, name).unwrap();
    for owner in owners {
        let seal = Reservation {
            activation: activation(&p).unwrap(),
            revision: p.revision(),
            operation: journal::key(owner, subject).unwrap(),
            valid_from: 1,
            valid_until: i64::MAX,
            subject: digest(subject).unwrap(),
        };
        db.owner_sources
            .insert(owner.to_string(), serde_json::to_string(&seal).unwrap());
    }
}
