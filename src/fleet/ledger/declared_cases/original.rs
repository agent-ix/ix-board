// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Original causal/decision/commit storage in the existing case owner's database.
//!
//! These are storage primitives, not native authentication. The production owner adapter must
//! qualify original source, declarations and current permission before calling a writer or reader.
//! Schema migration leaves all preexisting cases as history; it creates no original proof for them.

use ix_factory_contracts::{
    Validate, codec,
    error::{ContractError, ErrorCode},
    role_turn::{
        M29ReadRequest, M29ReadResponse, OriginalDecisionKey, OriginalDecisionRecord,
        OriginalMoveCommit, SelectionResult,
    },
};
use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use super::{CaseRecord, CaseStore, adopt};

pub(crate) mod boundary;

pub(super) fn initialize(tx: &Transaction<'_>) -> Result<(), rusqlite::Error> {
    tx.execute_batch(
        "CREATE TABLE original_decision (
            original_key BLOB PRIMARY KEY NOT NULL,
            attempt_identity TEXT UNIQUE NOT NULL,
            decision_identity TEXT UNIQUE NOT NULL,
            payload BLOB NOT NULL);
         CREATE TABLE original_move_commit (
            original_key BLOB PRIMARY KEY NOT NULL REFERENCES original_decision(original_key),
            owning_identity TEXT UNIQUE NOT NULL,
            event_identity TEXT UNIQUE NOT NULL,
            outbox_identity TEXT UNIQUE NOT NULL,
            prior_case_payload BLOB NOT NULL,
            next_case_payload BLOB NOT NULL,
            payload BLOB NOT NULL);
         CREATE TABLE original_factory_outbox (
            outbox_identity TEXT PRIMARY KEY NOT NULL,
            event_identity TEXT UNIQUE NOT NULL,
            original_key BLOB UNIQUE NOT NULL REFERENCES original_move_commit(original_key),
            payload BLOB NOT NULL);
         CREATE TRIGGER original_decision_no_update BEFORE UPDATE ON original_decision
            BEGIN SELECT RAISE(ABORT,'original decision is append-only'); END;
         CREATE TRIGGER original_decision_no_delete BEFORE DELETE ON original_decision
            BEGIN SELECT RAISE(ABORT,'original decision is append-only'); END;
         CREATE TRIGGER original_move_commit_no_update BEFORE UPDATE ON original_move_commit
            BEGIN SELECT RAISE(ABORT,'original commit is append-only'); END;
         CREATE TRIGGER original_move_commit_no_delete BEFORE DELETE ON original_move_commit
            BEGIN SELECT RAISE(ABORT,'original commit is append-only'); END;
         CREATE TRIGGER original_factory_outbox_no_update BEFORE UPDATE ON original_factory_outbox
            BEGIN SELECT RAISE(ABORT,'original outbox is append-only'); END;
         CREATE TRIGGER original_factory_outbox_no_delete BEFORE DELETE ON original_factory_outbox
            BEGIN SELECT RAISE(ABORT,'original outbox is append-only'); END;",
    )
}

fn unavailable() -> ContractError {
    ContractError::new(ErrorCode::Unavailable, "original case store unavailable")
}

fn unreadable() -> ContractError {
    ContractError::new(ErrorCode::Unreadable, "original case record unreadable")
}

fn conflict() -> ContractError {
    ContractError::new(
        ErrorCode::ConflictingOriginals,
        "original identity has conflicting content",
    )
}

fn mismatch() -> ContractError {
    ContractError::new(ErrorCode::MismatchedPins, "original case pins differ")
}

fn identity(value: &impl serde::Serialize) -> Result<String, ContractError> {
    serde_json::to_string(value).map_err(|_| unreadable())
}

fn key_bytes(key: &OriginalDecisionKey) -> Result<Vec<u8>, ContractError> {
    codec::encode(key)
}

fn stored_decision(connection: &Connection, key: &[u8]) -> Result<Option<Vec<u8>>, ContractError> {
    connection
        .query_row(
            "SELECT payload FROM original_decision WHERE original_key=?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| unavailable())
}

fn stored_commit(connection: &Connection, key: &[u8]) -> Result<Option<Vec<u8>>, ContractError> {
    connection
        .query_row(
            "SELECT payload FROM original_move_commit WHERE original_key=?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| unavailable())
}

pub(super) fn joins_case(
    record: &OriginalDecisionRecord,
    case: &CaseRecord,
) -> Result<(), ContractError> {
    let scope = &record.scope;
    if scope.case.issued_id != case.case_id
        || scope.pre_revision != case.revision.to_string()
        || scope.program.subject.issued_id != case.program
        || scope.state != case.state
        || scope.assignment.revision != case.scope_revision
        || scope.assignment_epoch != case.assignment_epoch_ms.to_string()
        || scope.holder.issued_id != case.lane
        || scope.native_session.issued_id != case.binding.session
    {
        return Err(mismatch());
    }
    Ok(())
}

/// Preserve a newly qualified original decision. Equal retry reads the immutable original bytes.
/// Caller authentication and original evidence qualification belong to the protected owner adapter.
fn record_decision(
    store: &mut CaseStore,
    prior: &CaseRecord,
    record: &OriginalDecisionRecord,
) -> Result<Vec<u8>, ContractError> {
    record.validate()?;
    let key = key_bytes(&record.key)?;
    let payload = codec::encode(record)?;
    let tx = store
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| unavailable())?;
    if let Some(existing) = stored_decision(&tx, &key)? {
        return if existing == payload {
            Ok(existing)
        } else {
            Err(conflict())
        };
    }
    joins_case(record, prior)?;
    let revision = i64::try_from(prior.revision).map_err(|_| mismatch())?;
    adopt::read_current_revision(&tx, prior, revision).map_err(|_| mismatch())?;
    tx.execute(
        "INSERT INTO original_decision(original_key,attempt_identity,decision_identity,payload)
        VALUES(?1,?2,?3,?4)",
        params![
            key,
            identity(&record.key.move_attempt)?,
            identity(&record.decision.subject)?,
            payload
        ],
    )
    .map_err(|error| {
        if matches!(error, rusqlite::Error::SqliteFailure(ref cause, _)
                if cause.code == rusqlite::ErrorCode::ConstraintViolation)
        {
            conflict()
        } else {
            unavailable()
        }
    })?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(payload)
}

fn verify_commit(
    decision: &OriginalDecisionRecord,
    commit: &OriginalMoveCommit,
    prior: &CaseRecord,
    next: &CaseRecord,
) -> Result<(), ContractError> {
    verify_commit_shape(decision, commit, prior, next)?;
    if matches!(
        decision.outcome,
        SelectionResult::Move {
            protected: true,
            ..
        }
    ) {
        return Err(ContractError::new(
            ErrorCode::UnsupportedBoundary,
            "protected commit requires actual qualified native claim and provider receipt adapters",
        ));
    }
    Ok(())
}

pub(super) fn verify_commit_shape(
    decision: &OriginalDecisionRecord,
    commit: &OriginalMoveCommit,
    prior: &CaseRecord,
    next: &CaseRecord,
) -> Result<(), ContractError> {
    commit.validate()?;
    let SelectionResult::Move {
        transition,
        required_receipts,
        protected,
    } = &decision.outcome
    else {
        return Err(mismatch());
    };
    if commit.key != decision.key
        || commit.decision != decision.decision
        || &commit.transition != transition
        || *protected != commit.protected_effect.is_some()
        || commit.post_revision
            != prior
                .revision
                .checked_add(1)
                .ok_or_else(mismatch)?
                .to_string()
        || commit.post_state != next.state
        || commit.e161.subject.issuer != decision.key.authority.issuer
        || commit.outbox.issuer != decision.key.authority.issuer
        || commit.owning_commit.subject.issuer != decision.key.authority.issuer
    {
        return Err(mismatch());
    }
    let mut counts = std::collections::BTreeMap::new();
    let mut pairs = std::collections::BTreeSet::new();
    let mut instances = std::collections::BTreeSet::new();
    for binding in &commit.receipts {
        let requirement = required_receipts
            .iter()
            .find(|requirement| requirement.declaration == binding.requirement)
            .ok_or_else(mismatch)?;
        let identity = &binding.receipt.source.subject;
        if identity.kind != requirement.kind
            || identity.issuer != requirement.issuer
            || !pairs.insert((
                &binding.requirement.subject,
                &binding.requirement.revision,
                identity,
            ))
        {
            return Err(mismatch());
        }
        if !instances.insert(identity) {
            // A pinned owner decoder may permit composite reuse. No such qualified decoder is
            // installed here yet, so this storage-only entry point cannot establish permission.
            return Err(ContractError::new(
                ErrorCode::UnsupportedBoundary,
                "composite receipt reuse requires the qualified owning predicate decoder",
            ));
        }
        *counts
            .entry((&binding.requirement.subject, &binding.requirement.revision))
            .or_insert(0_u16) += 1;
    }
    for requirement in required_receipts {
        let count = counts
            .get(&(
                &requirement.declaration.subject,
                &requirement.declaration.revision,
            ))
            .copied()
            .unwrap_or(0);
        if !(requirement.cardinality.minimum..=requirement.cardinality.maximum).contains(&count) {
            return Err(mismatch());
        }
    }
    Ok(())
}

/// Commit a qualified owning business move and its sole original E161 outbox atomically.
/// No callback can dispatch a provider while this transaction is held. M06 callers supply the
/// actual owning next record; this primitive never performs a second M06 transition.
#[implements("FR-1592-AC-3")]
fn commit_original_move(
    store: &mut CaseStore,
    prior: &CaseRecord,
    mut next: CaseRecord,
    commit: &OriginalMoveCommit,
) -> Result<Vec<u8>, ContractError> {
    let key = key_bytes(&commit.key)?;
    let payload = codec::encode(commit)?;
    next.revision = prior.revision.checked_add(1).ok_or_else(mismatch)?;
    let prior_case_bytes = serde_json::to_vec(prior).map_err(|_| unreadable())?;
    let next_case_bytes = serde_json::to_vec(&next).map_err(|_| unreadable())?;
    let tx = store
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| unavailable())?;
    if let Some(existing) = stored_commit(&tx, &key)? {
        let original_cases: (Vec<u8>, Vec<u8>) = tx.query_row(
            "SELECT prior_case_payload,next_case_payload FROM original_move_commit WHERE original_key=?1",
            params![key], |row| Ok((row.get(0)?, row.get(1)?))).map_err(|_| unreadable())?;
        return if existing == payload && original_cases == (prior_case_bytes, next_case_bytes) {
            Ok(existing)
        } else {
            Err(conflict())
        };
    }
    let bytes = stored_decision(&tx, &key)?
        .ok_or_else(|| ContractError::new(ErrorCode::NoRecord, "original decision not recorded"))?;
    let decision: OriginalDecisionRecord = codec::decode(&bytes)?;
    joins_case(&decision, prior)?;
    verify_commit(&decision, commit, prior, &next)?;
    let revision = i64::try_from(prior.revision).map_err(|_| mismatch())?;
    adopt::read_current_revision(&tx, prior, revision).map_err(|_| mismatch())?;
    adopt::write_case_revision(&tx, prior, next).map_err(|_| mismatch())?;
    let event_identity = identity(&commit.e161.subject)?;
    let outbox_identity = identity(&commit.outbox)?;
    tx.execute("INSERT INTO original_move_commit
        (original_key,owning_identity,event_identity,outbox_identity,prior_case_payload,next_case_payload,payload)
        VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![key, identity(&commit.owning_commit.subject)?, event_identity, outbox_identity,
            prior_case_bytes, next_case_bytes, payload])
        .map_err(|_| conflict())?;
    // Store the immutable owner record as the outbox's source, not a newly invented E161 wire
    // payload. Publication must use the separately qualified catalogue encoder at delivery.
    tx.execute(
        "INSERT INTO original_factory_outbox
        (outbox_identity,event_identity,original_key,payload) VALUES(?1,?2,?3,?4)",
        params![outbox_identity, event_identity, key, payload],
    )
    .map_err(|_| conflict())?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(payload)
}

/// Read exact original bytes without selection, writes, outbox enqueue or effect invocation.
/// The production reader must open `CaseStore::reader_for_fleet` and independently qualify current
/// native read permission and original custody before calling this storage primitive.
fn read_original(
    store: &CaseStore,
    request: &M29ReadRequest,
) -> Result<M29ReadResponse, ContractError> {
    request.validate()?;
    let schema: i64 = store
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| unavailable())?;
    if schema == 1 {
        return Err(ContractError::new(
            ErrorCode::NoRecord,
            "historical cases have no original record",
        ));
    }
    if schema != super::SCHEMA && schema != 2 {
        return Err(ContractError::new(
            ErrorCode::UnsupportedVersion,
            "unsupported case store schema",
        ));
    }
    // One read transaction preserves a coherent decision/commit pair across a concurrent writer.
    let tx = store
        .connection
        .unchecked_transaction()
        .map_err(|_| unavailable())?;
    let key = key_bytes(&request.key)?;
    let decision_bytes = stored_decision(&tx, &key)?
        .ok_or_else(|| ContractError::new(ErrorCode::NoRecord, "original decision not recorded"))?;
    let decision: OriginalDecisionRecord = codec::decode(&decision_bytes)?;
    if decision.key != request.key
        || decision.scope != request.expected_scope
        || decision.evidence != request.expected_evidence
    {
        return Err(mismatch());
    }
    let commit_bytes = stored_commit(&tx, &key)?;
    let commit = commit_bytes
        .as_deref()
        .map(codec::decode::<OriginalMoveCommit>)
        .transpose()?;
    if let Some(commit) = &commit {
        let original_outbox: Option<(String, Vec<u8>)> = tx.query_row(
            "SELECT event_identity,payload FROM original_factory_outbox WHERE outbox_identity=?1
             AND original_key=?2", params![identity(&commit.outbox)?, key],
            |row| Ok((row.get(0)?, row.get(1)?))).optional().map_err(|_| unavailable())?;
        if original_outbox
            != Some((
                identity(&commit.e161.subject)?,
                commit_bytes.clone().ok_or_else(unreadable)?,
            ))
        {
            return Err(unreadable());
        }
    }
    let response = M29ReadResponse {
        decision,
        decision_bytes,
        commit,
        commit_bytes,
    };
    response.validate()?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(response)
}

#[cfg(all(test, unix))]
pub(super) mod tests;
