// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M54-T15 protected cursor commit and immutable E239 readback.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use super::{
    event::EventId,
    model::{CommitId, ProgramId, Repository, Timestamp},
};

/// Original Repo request. Selectors do not establish provider identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RepoRequest {
    pub(crate) program: ProgramId,
    pub(crate) scope_revision: u64,
    pub(crate) repositories: Vec<Repository>,
    pub(crate) since: Option<Timestamp>,
    pub(crate) through: Timestamp,
}

/// One immutable gap and its exact stream/cut within the original request.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RepairKey {
    pub(crate) request: RepoRequest,
    pub(crate) gap: EventId,
    pub(crate) repository: Repository,
    pub(crate) stream: String,
    pub(crate) generation: u64,
    pub(crate) model_revision: String,
    pub(crate) cut: String,
}

/// Each independently qualified GitHub history facet.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) enum Facet {
    Membership,
    Timeline,
    Push,
    Status,
    Mergeability,
}

const FACETS: [Facet; 5] = [
    Facet::Membership,
    Facet::Timeline,
    Facet::Push,
    Facet::Status,
    Facet::Mergeability,
];

/// Stable result codes for source progress and owner readback.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum Hold {
    #[error("M54 issuer or current native handler is not enrolled")]
    AuthorityUnavailable,
    #[error("original interval coverage is unavailable")]
    CoverageUnavailable,
    #[error("qualified E239 codec is unavailable")]
    CodecUnavailable,
    #[error("original E239 record is unavailable")]
    ReceiptUnavailable,
    #[error("cursor commit/readback is unavailable or uncertain")]
    StoreUnavailable,
    #[error("cursor or enrollment changed")]
    Stale,
    #[error("original key names different evidence")]
    Conflict,
}

/// Protected controller identity, constructed only by the owner adapter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Issuer {
    pub(crate) principal: String,
    pub(crate) account: String,
    pub(crate) credential_namespace: String,
    pub(crate) repository_id: String,
    pub(crate) grant_revision: String,
}

impl Issuer {
    pub(crate) fn principal(&self) -> &str {
        &self.principal
    }

    pub(crate) fn account(&self) -> &str {
        &self.account
    }

    pub(crate) fn credential_namespace(&self) -> &str {
        &self.credential_namespace
    }

    pub(crate) fn repository_id(&self) -> &str {
        &self.repository_id
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Cursor {
    pub(crate) repair: RepairKey,
    pub(crate) revision: u64,
    pub(crate) watermark: Option<Timestamp>,
    pub(crate) repairing: bool,
    pub(crate) enrolled: Issuer,
}

/// Qualified, immutable original E239. The payload bytes are owned by the wire codec.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ResumeReceipt(StoredReceipt);

/// Immutable pull population and optional head/base pin from the provider seal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PullCut {
    pub(crate) provider_id: String,
    pub(crate) revisions: Option<(CommitId, CommitId)>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoredReceipt {
    pub(crate) operation: String,
    pub(crate) repair: RepairKey,
    pub(crate) issuer: Issuer,
    pub(crate) event_ref: String,
    pub(crate) watermark: Timestamp,
    pub(crate) completed_observation: Timestamp,
    pub(crate) page_record: String,
    pub(crate) coverage_seal: String,
    pub(crate) pulls: Vec<PullCut>,
    pub(crate) facets: BTreeMap<Facet, String>,
    pub(crate) canonical: Vec<u8>,
}

impl ResumeReceipt {
    pub(crate) fn repair(&self) -> &RepairKey {
        &self.0.repair
    }

    pub(crate) fn issuer(&self) -> &Issuer {
        &self.0.issuer
    }

    pub(crate) fn event_ref(&self) -> &str {
        &self.0.event_ref
    }

    pub(crate) fn watermark(&self) -> Timestamp {
        self.0.watermark
    }

    pub(crate) fn facets(&self) -> &BTreeMap<Facet, String> {
        &self.0.facets
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.0.canonical
    }
}

/// Inputs independently read from the current grant and the original provider seal.
/// The trusted adapter supplies it after decoding independently owned records.
#[derive(Clone)]
pub(crate) struct QualifiedRepair {
    pub(crate) expected: Cursor,
    pub(crate) receipt: StoredReceipt,
}

/// An exact original-operation key plus the caller's durable gap coordinates.
pub(crate) struct OriginalResume<'a> {
    pub(crate) operation: &'a str,
    pub(crate) repair: &'a RepairKey,
}

/// Current native read scope, distinct from the issuer's original workflow grant.
#[derive(Clone)]
pub(crate) struct NativeRead {
    pub(crate) repair: RepairKey,
    pub(crate) issuer: Issuer,
}

/// Protected M54 composition port. Implementations resolve grants, coverage and
/// canonical E239 from the independent owner sources. The caller supplies lookup
/// coordinates only. No provider fetch or issuance is part of either read.
pub(crate) trait ControllerEvidence {
    fn current_repair(&self, request: &OriginalResume<'_>) -> Result<QualifiedRepair, Hold>;
    fn native_read(&self, request: &OriginalResume<'_>) -> Result<NativeRead, Hold>;
}

/// The unenrolled route cannot resolve an M54 writer or native reader.
#[derive(Default)]
pub(crate) struct Unenrolled;

impl ControllerEvidence for Unenrolled {
    fn current_repair(&self, _: &OriginalResume<'_>) -> Result<QualifiedRepair, Hold> {
        Err(Hold::AuthorityUnavailable)
    }

    fn native_read(&self, _: &OriginalResume<'_>) -> Result<NativeRead, Hold> {
        Err(Hold::AuthorityUnavailable)
    }
}

/// Protected owner adapter. The default configuration performs no reads or writes.
pub(crate) struct SourceCursor<E = Unenrolled> {
    ledger: Option<Connection>,
    evidence: E,
}

impl Default for SourceCursor {
    fn default() -> Self {
        Self {
            ledger: None,
            evidence: Unenrolled,
        }
    }
}

impl<E: ControllerEvidence> SourceCursor<E> {
    /// Compose an authenticated evidence adapter with the private owner ledger.
    /// The owner provisions `m54_cursor(stream, body)` and
    /// `m54_outbox(operation, event_ref, receipt)` with unique stream, operation
    /// and event keys, and serializes enrollment changes through the cursor CAS.
    pub(crate) fn bind(ledger: Connection, evidence: E) -> Self {
        Self {
            ledger: Some(ledger),
            evidence,
        }
    }
    /// Issue through M54-T15. Tools calls this with the original repair, never with proofs of its own.
    pub(crate) fn finish_repair(
        &mut self,
        request: &OriginalResume<'_>,
    ) -> Result<ResumeReceipt, Hold> {
        let qualified = self.evidence.current_repair(request)?;
        if &qualified.expected.repair != request.repair
            || qualified.receipt.operation != request.operation
        {
            return Err(Hold::Stale);
        }
        commit(
            self.ledger.as_mut().ok_or(Hold::StoreUnavailable)?,
            request.operation,
            &qualified,
        )
    }

    /// Read after loss or redelivery. This needs current native permission and the original pins.
    pub(crate) fn original_resume(
        &self,
        request: &OriginalResume<'_>,
    ) -> Result<ResumeReceipt, Hold> {
        let reader = self.evidence.native_read(request)?;
        if &reader.repair != request.repair {
            return Err(Hold::Stale);
        }
        let ledger = self.ledger.as_ref().ok_or(Hold::StoreUnavailable)?;
        let receipt = read_receipt(ledger, request.operation)?.ok_or(Hold::ReceiptUnavailable)?;
        if &receipt.repair != request.repair
            || receipt.operation != request.operation
            || receipt.issuer != reader.issuer
        {
            return Err(Hold::Conflict);
        }
        validate_receipt(&receipt)?;
        Ok(ResumeReceipt(receipt))
    }
}

fn validate_receipt(receipt: &StoredReceipt) -> Result<(), Hold> {
    let repair = &receipt.repair;
    let request = &repair.request;
    if request.scope_revision == 0
        || repair.generation == 0
        || !request.repositories.contains(&repair.repository)
        || request
            .repositories
            .windows(2)
            .any(|pair| pair[0] >= pair[1])
        || request.since.is_some_and(|since| since > request.through)
        || receipt.completed_observation < request.through
        || receipt.watermark < receipt.completed_observation
        || receipt.page_record.trim().is_empty()
        || receipt.coverage_seal.trim().is_empty()
        || receipt
            .pulls
            .iter()
            .any(|pull| pull.provider_id.trim().is_empty())
        || receipt
            .pulls
            .windows(2)
            .any(|pair| pair[0].provider_id >= pair[1].provider_id)
        || FACETS.iter().any(|facet| {
            receipt
                .facets
                .get(facet)
                .is_none_or(|r| r.trim().is_empty())
        })
    {
        return Err(Hold::CoverageUnavailable);
    }
    let issuer = &receipt.issuer;
    if [
        &repair.stream,
        &repair.model_revision,
        &repair.cut,
        &issuer.principal,
        &issuer.account,
        &issuer.credential_namespace,
        &issuer.repository_id,
        &issuer.grant_revision,
    ]
    .into_iter()
    .any(|value| value.trim().is_empty())
    {
        return Err(Hold::AuthorityUnavailable);
    }
    if receipt.event_ref.trim().is_empty() || receipt.canonical.is_empty() {
        return Err(Hold::CodecUnavailable);
    }
    Ok(())
}

fn read_receipt(ledger: &Connection, operation: &str) -> Result<Option<StoredReceipt>, Hold> {
    let body: Option<Vec<u8>> = ledger
        .query_row(
            "SELECT receipt FROM m54_outbox WHERE operation = ?1",
            [operation],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| Hold::StoreUnavailable)?;
    body.map(|bytes| serde_json::from_slice(&bytes).map_err(|_| Hold::StoreUnavailable))
        .transpose()
}

// M54-T15 owns both writes. SQLite's immediate transaction fences the current
// cursor/grant snapshot and the single outbox identity, including exact retries.
fn commit(
    ledger: &mut Connection,
    operation: &str,
    repair: &QualifiedRepair,
) -> Result<ResumeReceipt, Hold> {
    let QualifiedRepair { expected, receipt } = repair;
    validate_receipt(receipt)?;
    if operation.trim().is_empty()
        || receipt.operation != operation
        || receipt.watermark
            != expected
                .watermark
                .map_or(receipt.completed_observation, |old| {
                    old.max(receipt.completed_observation)
                })
        || !expected.repairing
        || expected.repair != receipt.repair
        || expected.enrolled != receipt.issuer
    {
        return Err(Hold::Stale);
    }

    let tx = ledger
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| Hold::StoreUnavailable)?;
    if let Some(original) = read_receipt(&tx, operation)? {
        return if original == *receipt {
            Ok(ResumeReceipt(original))
        } else {
            Err(Hold::Conflict)
        };
    }

    let stream = &expected.repair.stream;
    let existing_event: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM m54_outbox WHERE event_ref = ?1)",
            [&receipt.event_ref],
            |row| row.get(0),
        )
        .map_err(|_| Hold::StoreUnavailable)?;
    if existing_event {
        return Err(Hold::Conflict);
    }

    let prior = serde_json::to_vec(expected).map_err(|_| Hold::StoreUnavailable)?;
    let next = Cursor {
        revision: expected.revision.checked_add(1).ok_or(Hold::Stale)?,
        watermark: Some(receipt.watermark),
        repairing: false,
        ..expected.clone()
    };
    let next = serde_json::to_vec(&next).map_err(|_| Hold::StoreUnavailable)?;
    let changed = tx
        .execute(
            "UPDATE m54_cursor SET body = ?1 WHERE stream = ?2 AND body = ?3",
            params![next, stream, prior],
        )
        .map_err(|_| Hold::StoreUnavailable)?;
    if changed != 1 {
        return Err(Hold::Stale);
    }
    let bytes = serde_json::to_vec(receipt).map_err(|_| Hold::StoreUnavailable)?;
    tx.execute(
        "INSERT INTO m54_outbox(operation, event_ref, receipt) VALUES (?1, ?2, ?3)",
        params![operation, receipt.event_ref, bytes],
    )
    .map_err(|_| Hold::StoreUnavailable)?;
    tx.commit().map_err(|_| Hold::StoreUnavailable)?;
    Ok(ResumeReceipt(receipt.clone()))
}

#[cfg(test)]
#[path = "source_cursor/tests.rs"]
mod tests;
