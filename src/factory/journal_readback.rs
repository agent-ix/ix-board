// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M55 original owner dispositions and durable checkpoint readback.

use super::{event::EventId, model::ProgramId};

/// Per-stream prefix identity, independent of the raw program stream CAS.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StreamCut {
    pub(crate) program: ProgramId,
    pub(crate) program_instance: String,
    pub(crate) scope_revision: u64,
    pub(crate) stream: String,
    pub(crate) generation: u64,
}

/// Original case and definition pins from the authoritative admitted fact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CaseCut {
    pub(crate) kind: String,
    pub(crate) id: String,
    pub(crate) revision: u64,
    pub(crate) role_definition: String,
    pub(crate) role_revision: String,
    pub(crate) task_definition: String,
    pub(crate) task_revision: String,
    pub(crate) assignment_epoch: Option<u64>,
}

/// Exact Stage A admission coordinates. Sequence and physical log position can differ.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FactKey {
    pub(crate) stream: StreamCut,
    pub(crate) sequence: u64,
    pub(crate) position: u64,
    pub(crate) fact: EventId,
    pub(crate) source_issuer: String,
    pub(crate) line: Vec<u8>,
    pub(crate) source_record: String,
    pub(crate) source_revision: String,
    pub(crate) model_revision: String,
    pub(crate) evidence_cut: String,
    pub(crate) decision_inputs: Vec<String>,
    pub(crate) owner_operation: String,
    pub(crate) case: Option<CaseCut>,
}

/// Original Stage A batch lookup. Membership comes only from the protected journal.
pub(crate) struct PrefixRequest<'a> {
    pub(crate) stream: &'a StreamCut,
    pub(crate) batch: &'a str,
}

/// Owner-persisted prior cursor and its original admission identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AdmissionCursor {
    pub(crate) batch: Option<String>,
    pub(crate) sequence: u64,
    pub(crate) position: Option<u64>,
}

/// Immutable Stage A batch written in the original append transaction.
#[derive(Clone)]
pub(crate) struct StageAManifest {
    pub(crate) stream: StreamCut,
    pub(crate) previous: AdmissionCursor,
    pub(crate) end: AdmissionCursor,
    pub(crate) identity: String,
    pub(crate) canonical: Vec<u8>,
    pub(crate) facts: Vec<FactKey>,
}

/// A key and exact current value read from the owner transaction domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StoredValue {
    pub(crate) identity: String,
    pub(crate) bytes: Vec<u8>,
}

/// Original protected owner publication witness. No SQLite owner can supply this port.
#[derive(Clone)]
pub(crate) struct PublicationRecord {
    pub(crate) relay_domain: String,
    pub(crate) batch: String,
    pub(crate) stream: StreamCut,
    pub(crate) current: StoredValue,
    pub(crate) manifests: Vec<StoredValue>,
    pub(crate) checkpoints: Vec<StoredValue>,
    pub(crate) receipts: Vec<StoredValue>,
}

/// Opaque expected owner values for Tools to compare with the program/raw stream atomically.
pub(crate) struct PublicationFence(PublicationRecord);

impl PublicationFence {
    pub(crate) fn relay_domain(&self) -> &str {
        &self.0.relay_domain
    }
    pub(crate) fn stream(&self) -> &StreamCut {
        &self.0.stream
    }
    pub(crate) fn owner_values(&self) -> impl Iterator<Item = &StoredValue> {
        std::iter::once(&self.0.current)
            .chain(&self.0.manifests)
            .chain(&self.0.checkpoints)
            .chain(&self.0.receipts)
    }

    /// Called by the protected sink with its actual domain and current value.
    /// This check belongs inside the aggregate transaction, beside exact comparisons
    /// of all immutable owner values and program/raw stream state.
    pub(crate) fn check_current(
        &self,
        relay_domain: &str,
        current: &StoredValue,
    ) -> Result<(), Hold> {
        if self.0.relay_domain == relay_domain && &self.0.current == current {
            Ok(())
        } else {
            Err(Hold::PublicationUnavailable)
        }
    }
}

/// Why an exact disposition or checkpoint could not be proved.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum Hold {
    #[error("current native journal read permission is unavailable")]
    HandlerUnavailable,
    #[error("original journal admission is unavailable")]
    AdmissionUnavailable,
    #[error("original owner disposition is unavailable")]
    OwnerUnavailable,
    #[error("original M31 protected commit is unavailable")]
    ProtectedUnavailable,
    #[error("original M32 classification is unavailable")]
    DivergenceUnavailable,
    #[error("completed original journal checkpoint is unavailable")]
    CheckpointUnavailable,
    #[error("stream prefix is empty or noncontiguous")]
    Prefix,
    #[error("owner readback disagrees with original admission or checkpoint")]
    Mismatch,
    #[error("original Stage A manifest is unavailable")]
    ManifestUnavailable,
    #[error("publication owner values cannot be fenced in this Relay domain")]
    PublicationUnavailable,
}

/// Authenticated original owner nonacceptance kind (T12).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Nonacceptance {
    Refused,
    Blocked,
    KnownUnknown,
}

/// Original M29 Board compare-and-commit; its receipt is read by original operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CaseMove {
    pub(crate) commit: String,
    pub(crate) transition: String,
    pub(crate) post_state: String,
    pub(crate) post_revision: u64,
    pub(crate) e161: String,
    pub(crate) outbox: String,
}

/// M31 original E160, reservation/intent, dispatch claim and owning receipt references.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProtectedKey {
    pub(crate) commit: String,
    pub(crate) e160: String,
    pub(crate) intent: String,
    pub(crate) reservation: String,
    pub(crate) claim: String,
}

/// M32's original conflict observation and immutable disposition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Divergence {
    pub(crate) observation: String,
    pub(crate) competing_records: [String; 2],
    pub(crate) classification: String,
    pub(crate) e211_outbox: Option<(String, String)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum OwnerResult {
    Observed,
    CaseAccepted {
        movement: CaseMove,
        protected: Option<ProtectedKey>,
    },
    Nonacceptance {
        kind: Nonacceptance,
        reason: String,
    },
    Conflict {
        observation: String,
        competing_records: [String; 2],
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct OwnerRecord {
    pub(crate) original: FactKey,
    pub(crate) receipt: String,
    pub(crate) outcome: OwnerResult,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ProtectedRecord {
    pub(crate) original: FactKey,
    pub(crate) key: ProtectedKey,
    pub(crate) movement: CaseMove,
    pub(crate) provider_receipts: Vec<String>,
}

#[derive(Clone)]
pub(crate) struct ConflictRecord {
    pub(crate) original: FactKey,
    pub(crate) result: Divergence,
}

/// A verified original disposition. The signed/authenticated owner decoder lives
/// at the protected source, and has no caller-facing witness constructor here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct OriginalDisposition {
    owner: OwnerRecord,
    protected: Option<ProtectedRecord>,
    divergence: Option<Divergence>,
}

impl OriginalDisposition {
    pub(crate) fn original(&self) -> &FactKey {
        &self.owner.original
    }

    pub(crate) fn owner_receipt(&self) -> &str {
        &self.owner.receipt
    }

    pub(crate) fn nonacceptance(&self) -> Option<(Nonacceptance, &str)> {
        match &self.owner.outcome {
            OwnerResult::Nonacceptance { kind, reason } => Some((*kind, reason)),
            _ => None,
        }
    }

    pub(crate) fn case_move(&self) -> Option<&CaseMove> {
        match &self.owner.outcome {
            OwnerResult::CaseAccepted { movement, .. } => Some(movement),
            _ => None,
        }
    }

    pub(crate) fn provider_receipts(&self) -> Option<&[String]> {
        self.protected
            .as_ref()
            .map(|record| record.provider_receipts.as_slice())
    }

    pub(crate) fn divergence(&self) -> Option<&Divergence> {
        self.divergence.as_ref()
    }
}

/// A completed durable Stage B checkpoint for the exact immutable admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Checkpoint {
    disposition: OriginalDisposition,
    value: StoredValue,
}

impl Checkpoint {
    pub(crate) fn disposition(&self) -> &OriginalDisposition {
        &self.disposition
    }

    pub(crate) fn reference(&self) -> &str {
        &self.value.identity
    }
}

/// Validated durable Stage B prefix. Tools performs the Stage C compare-and-swap.
#[derive(Debug)]
pub(crate) struct DurablePrefix {
    manifests: Vec<StoredValue>,
    checkpoints: Vec<Checkpoint>,
}

impl DurablePrefix {
    pub(crate) fn checkpoints(&self) -> &[Checkpoint] {
        &self.checkpoints
    }
}

/// Original immutable Stage B record read from the journal checkpoint store.
#[derive(Clone)]
pub(crate) struct CheckpointRecord {
    pub(crate) owner: OwnerRecord,
    pub(crate) protected: Option<ProtectedRecord>,
    pub(crate) divergence: Option<Divergence>,
    pub(crate) value: StoredValue,
}

/// Trusted composition boundary for the native journal and independent owners.
/// Inputs are original lookup coordinates. Implementations resolve protected
/// stores and validate their owner codec, identity, and authority before returning
/// readback. They cannot accept a caller-provided checkpoint or decision as proof.
pub(crate) trait OriginalSources {
    fn authorize_reader(&self, stream: &StreamCut) -> Result<(), Hold>;
    fn admitted(&self, stream: &StreamCut, position: u64) -> Result<FactKey, Hold>;
    fn owner(&self, original: &FactKey) -> Result<OwnerRecord, Hold>;
    fn m31(&self, original: &FactKey, key: &ProtectedKey) -> Result<ProtectedRecord, Hold>;
    fn m32(&self, original: &FactKey, observation: &str) -> Result<ConflictRecord, Hold>;
    fn checkpoint(&self, original: &FactKey) -> Result<CheckpointRecord, Hold>;
    fn prior_cursor(&self, stream: &StreamCut) -> Result<AdmissionCursor, Hold>;
    fn manifest(&self, stream: &StreamCut, batch: &str) -> Result<StageAManifest, Hold>;
    fn publication(&self, _: &StreamCut, _: &str) -> Result<PublicationRecord, Hold> {
        Err(Hold::PublicationUnavailable)
    }
}

/// Default adapter for an unenrolled journal.
#[derive(Default)]
pub(crate) struct Unenrolled;

impl OriginalSources for Unenrolled {
    fn authorize_reader(&self, _: &StreamCut) -> Result<(), Hold> {
        Err(Hold::HandlerUnavailable)
    }

    fn admitted(&self, _: &StreamCut, _: u64) -> Result<FactKey, Hold> {
        Err(Hold::AdmissionUnavailable)
    }

    fn owner(&self, _: &FactKey) -> Result<OwnerRecord, Hold> {
        Err(Hold::OwnerUnavailable)
    }

    fn m31(&self, _: &FactKey, _: &ProtectedKey) -> Result<ProtectedRecord, Hold> {
        Err(Hold::ProtectedUnavailable)
    }

    fn m32(&self, _: &FactKey, _: &str) -> Result<ConflictRecord, Hold> {
        Err(Hold::DivergenceUnavailable)
    }

    fn checkpoint(&self, _: &FactKey) -> Result<CheckpointRecord, Hold> {
        Err(Hold::CheckpointUnavailable)
    }

    fn prior_cursor(&self, _: &StreamCut) -> Result<AdmissionCursor, Hold> {
        Err(Hold::CheckpointUnavailable)
    }

    fn manifest(&self, _: &StreamCut, _: &str) -> Result<StageAManifest, Hold> {
        Err(Hold::ManifestUnavailable)
    }
}

/// Read-only M55 transition adapter.
#[derive(Default)]
pub(crate) struct JournalReadback<S = Unenrolled> {
    sources: S,
}

impl<S: OriginalSources> JournalReadback<S> {
    /// Compose authenticated owner adapters. The consuming route receives opaque results.
    pub(crate) fn bind(sources: S) -> Self {
        Self { sources }
    }
    /// M55-T11/T12. Read the same original disposition without making an owner decision.
    pub(crate) fn original(&self, expected: &FactKey) -> Result<OriginalDisposition, Hold> {
        self.sources.authorize_reader(&expected.stream)?;
        let admitted = self.sources.admitted(&expected.stream, expected.position)?;
        if &admitted != expected || admitted.line.is_empty() {
            return Err(Hold::Mismatch);
        }
        let owner = self.sources.owner(&admitted)?;
        if owner.original != admitted || owner.receipt.trim().is_empty() {
            return Err(Hold::Mismatch);
        }

        let mut disposition = OriginalDisposition {
            owner: owner.clone(),
            protected: None,
            divergence: None,
        };
        match &owner.outcome {
            OwnerResult::Observed => {
                if admitted.case.is_some() {
                    return Err(Hold::Mismatch);
                }
            }
            OwnerResult::CaseAccepted {
                movement,
                protected,
            } => {
                let case = admitted.case.as_ref().ok_or(Hold::Mismatch)?;
                if case.revision.checked_add(1) != Some(movement.post_revision)
                    || !present([
                        &movement.commit,
                        &movement.transition,
                        &movement.post_state,
                        &movement.e161,
                        &movement.outbox,
                    ])
                {
                    return Err(Hold::Mismatch);
                }
                if let Some(key) = protected {
                    disposition.protected = Some(self.read_protected(&admitted, key, movement)?);
                }
            }
            OwnerResult::Nonacceptance { reason, .. } => {
                if reason.trim().is_empty() {
                    return Err(Hold::Mismatch);
                }
            }
            OwnerResult::Conflict {
                observation,
                competing_records,
            } => {
                let conflict = self.sources.m32(&admitted, observation)?;
                let outcome = &conflict.result;
                if conflict.original != admitted
                    || &outcome.observation != observation
                    || &outcome.competing_records != competing_records
                    || !present([
                        observation,
                        &outcome.classification,
                        &competing_records[0],
                        &competing_records[1],
                    ])
                    || competing_records[0] == competing_records[1]
                    || outcome
                        .e211_outbox
                        .as_ref()
                        .is_some_and(|(event, outbox)| !present([event, outbox]))
                {
                    return Err(Hold::Mismatch);
                }
                disposition.divergence = Some(outcome.clone());
            }
        }
        Ok(disposition)
    }

    fn read_protected(
        &self,
        admitted: &FactKey,
        key: &ProtectedKey,
        movement: &CaseMove,
    ) -> Result<ProtectedRecord, Hold> {
        let proof = self.sources.m31(admitted, key)?;
        if &proof.original != admitted
            || &proof.key != key
            || &proof.movement != movement
            || !present([
                &key.commit,
                &key.e160,
                &key.intent,
                &key.reservation,
                &key.claim,
            ])
            || proof.provider_receipts.is_empty()
            || !present(&proof.provider_receipts)
        {
            return Err(Hold::Mismatch);
        }
        Ok(proof)
    }

    /// M55-T13 eligibility. Read each durable checkpoint in contiguous source
    /// sequence, while permitting unrelated program records between physical positions.
    pub(crate) fn durable_prefix(
        &self,
        request: &PrefixRequest<'_>,
    ) -> Result<DurablePrefix, Hold> {
        self.sources.authorize_reader(request.stream)?;
        let prior = self.sources.prior_cursor(request.stream)?;
        let mut chain = self.manifest_chain(request, &prior)?;
        let mut result = DurablePrefix {
            manifests: Vec::new(),
            checkpoints: Vec::new(),
        };
        while let Some(batch) = chain.pop() {
            result.manifests.push(StoredValue {
                identity: batch.identity,
                bytes: batch.canonical,
            });
            for fact in batch.facts {
                let original = self.original(&fact)?;
                let checkpoint = self.sources.checkpoint(&fact)?;
                if checkpoint.owner != original.owner
                    || checkpoint.protected != original.protected
                    || checkpoint.divergence != original.divergence
                    || checkpoint.value.identity.trim().is_empty()
                    || checkpoint.value.bytes.is_empty()
                {
                    return Err(Hold::Mismatch);
                }
                result.checkpoints.push(Checkpoint {
                    disposition: original,
                    value: checkpoint.value,
                });
            }
        }
        Ok(result)
    }

    fn manifest_chain(
        &self,
        request: &PrefixRequest<'_>,
        prior: &AdmissionCursor,
    ) -> Result<Vec<StageAManifest>, Hold> {
        let mut batch = request.batch.to_owned();
        let mut expected = None;
        let mut chain = Vec::new();
        loop {
            let manifest = self.sources.manifest(request.stream, &batch)?;
            if &manifest.stream != request.stream
                || manifest.end.batch.as_deref() != Some(batch.as_str())
                || expected.as_ref().is_some_and(|end| &manifest.end != end)
                || manifest.previous.sequence < prior.sequence
            {
                return Err(Hold::Prefix);
            }
            validate_manifest(&manifest)?;
            let reached_prior = &manifest.previous == prior;
            expected = Some(manifest.previous.clone());
            if !reached_prior {
                batch = manifest.previous.batch.clone().ok_or(Hold::Prefix)?;
            }
            chain.push(manifest);
            if reached_prior {
                return Ok(chain);
            }
        }
    }

    /// Bind the complete independently admitted prefix and original scoped E239 records
    /// to an authoritative owner record in the aggregate sink's Relay transaction domain.
    pub(crate) fn publication_fence(
        &self,
        request: &PrefixRequest<'_>,
        relay_domain: &str,
    ) -> Result<PublicationFence, Hold> {
        let prefix = self.durable_prefix(request)?;
        let record = self.sources.publication(request.stream, request.batch)?;
        if record.relay_domain != relay_domain
            || record.batch != request.batch
            || relay_domain.trim().is_empty()
            || &record.stream != request.stream
            || request.stream.program_instance.trim().is_empty()
            || record.manifests != prefix.manifests
            || record.checkpoints.iter().ne(prefix
                .checkpoints
                .iter()
                .map(|checkpoint| &checkpoint.value))
            || record.receipts.is_empty()
        {
            return Err(Hold::PublicationUnavailable);
        }
        let fence = PublicationFence(record);
        let mut identities = std::collections::BTreeSet::new();
        if fence.owner_values().any(|value| {
            value.identity.trim().is_empty()
                || value.bytes.is_empty()
                || !identities.insert(&value.identity)
        }) {
            return Err(Hold::PublicationUnavailable);
        }
        Ok(fence)
    }
}

fn validate_manifest(manifest: &StageAManifest) -> Result<(), Hold> {
    let mut sequence = manifest.previous.sequence;
    let mut position = manifest.previous.position;
    for fact in &manifest.facts {
        if fact.stream != manifest.stream
            || sequence.checked_add(1) != Some(fact.sequence)
            || position.is_some_and(|previous| fact.position <= previous)
        {
            return Err(Hold::Prefix);
        }
        sequence = fact.sequence;
        position = Some(fact.position);
    }
    if manifest.facts.is_empty()
        || manifest.identity.trim().is_empty()
        || manifest.canonical.is_empty()
        || manifest.end.sequence != sequence
        || manifest.end.position != position
    {
        return Err(Hold::Prefix);
    }
    Ok(())
}

fn present<'a>(references: impl IntoIterator<Item = &'a String>) -> bool {
    references
        .into_iter()
        .all(|reference| !reference.trim().is_empty())
}

#[cfg(test)]
#[path = "journal_readback/tests.rs"]
mod tests;
