// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M55 original owner dispositions and durable checkpoint readback.

use super::{
    event::EventId,
    model::ProgramId,
    source_cursor::{CommittedCut, Issuer, RepairKey, ResumeReceipt},
};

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

/// Recovery cut lookup. A batch hint can check the owner's tail but cannot select it.
pub(crate) struct PrefixRequest<'a> {
    pub(crate) stream: &'a StreamCut,
    pub(crate) original_cut: &'a str,
    pub(crate) batch_hint: Option<&'a str>,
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

/// Terminal Stage A position independently read from current owner state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AdmissionTail {
    pub(crate) stream: StreamCut,
    pub(crate) original_cut: String,
    pub(crate) prior: AdmissionCursor,
    pub(crate) end: AdmissionCursor,
    pub(crate) current: StoredValue,
    pub(crate) required_repairs: Vec<RequiredRepair>,
    pub(crate) required_commit: Option<String>,
}

/// Original RepairKey and E239 identity named by the authoritative current owner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RequiredRepair {
    pub(crate) repair: RepairKey,
    pub(crate) issuer: Issuer,
    pub(crate) event_ref: String,
}

/// A qualified scoped E239 and the protected key containing its canonical event bytes.
#[derive(Clone)]
pub(crate) struct ScopedReceipt {
    pub(crate) receipt: ResumeReceipt,
    pub(crate) value: StoredValue,
}

/// Original protected owner publication witness. No SQLite owner can supply this port.
#[derive(Clone)]
pub(crate) struct CommitAdmission {
    /// Exact program-log input at which M55 admitted the separate controller seal.
    pub(crate) original: FactKey,
    pub(crate) value: StoredValue,
}

#[derive(Clone)]
pub(crate) struct PublicationRecord {
    pub(crate) relay_domain: String,
    pub(crate) tail: AdmissionTail,
    pub(crate) manifests: Vec<StoredValue>,
    pub(crate) checkpoints: Vec<StoredValue>,
    pub(crate) receipts: Vec<ScopedReceipt>,
    pub(crate) admitted_commit: Option<CommitAdmission>,
}

/// Opaque expected owner values for Tools to compare with the program/raw stream atomically.
pub(crate) struct PublicationFence(
    PublicationRecord,
    Vec<Checkpoint>,
    Option<(CommittedCut, StoredValue)>,
);

impl PublicationFence {
    pub(crate) fn committed(&self) -> Option<(&CommittedCut, &StoredValue, &StoredValue)> {
        let (cut, checkpoint) = self.2.as_ref()?;
        Some((cut, &self.0.admitted_commit.as_ref()?.value, checkpoint))
    }
    /// The original checkpoints verified against the publication, without a second read.
    pub(crate) fn checkpoints(&self) -> &[Checkpoint] {
        &self.1
    }

    pub(crate) fn relay_domain(&self) -> &str {
        &self.0.relay_domain
    }
    pub(crate) fn admitted_tail(&self) -> &AdmissionTail {
        &self.0.tail
    }
    pub(crate) fn stream(&self) -> &StreamCut {
        &self.0.tail.stream
    }
    pub(crate) fn receipts(&self) -> &[ScopedReceipt] {
        &self.0.receipts
    }
    pub(crate) fn owner_values(&self) -> impl Iterator<Item = &StoredValue> {
        std::iter::once(&self.0.tail.current)
            .chain(&self.0.manifests)
            .chain(&self.0.checkpoints)
            .chain(self.0.admitted_commit.iter().map(|a| &a.value))
            .chain(self.2.iter().map(|(cut, _)| &cut.canonical))
            .chain(self.2.iter().flat_map(|(cut, _)| &cut.grants))
            .chain(self.0.receipts.iter().map(|receipt| &receipt.value))
    }

    /// Called by the protected sink with its actual domain and current value.
    /// This check belongs inside the aggregate transaction, beside exact comparisons
    /// of all immutable owner values and program/raw stream state.
    pub(crate) fn check_current(
        &self,
        relay_domain: &str,
        current: &StoredValue,
    ) -> Result<(), Hold> {
        if self.0.relay_domain == relay_domain && &self.0.tail.current == current {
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
    tail: AdmissionTail,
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
// The bootstrapped production adapter holds. Authentic owner integration belongs
// inside this module; consumers cannot implement this bound to mint a fence.
mod owner {
    pub trait Sealed {}
}
pub(crate) trait OriginalSources: owner::Sealed {
    /// Independent M54 controller readback, never the journal projection.
    fn committed(&self, _: &AdmissionTail) -> Result<CommittedCut, Hold> {
        Err(Hold::OwnerUnavailable)
    }
    fn authorize_reader(&self, stream: &StreamCut) -> Result<(), Hold>;
    fn admitted(&self, stream: &StreamCut, position: u64) -> Result<FactKey, Hold>;
    fn owner(&self, original: &FactKey) -> Result<OwnerRecord, Hold>;
    fn m31(&self, original: &FactKey, key: &ProtectedKey) -> Result<ProtectedRecord, Hold>;
    fn m32(&self, original: &FactKey, observation: &str) -> Result<ConflictRecord, Hold>;
    fn checkpoint(&self, original: &FactKey) -> Result<CheckpointRecord, Hold>;
    fn prior_cursor(&self, stream: &StreamCut) -> Result<AdmissionCursor, Hold>;
    fn manifest(&self, stream: &StreamCut, batch: &str) -> Result<StageAManifest, Hold>;
    fn admitted_tail(&self, stream: &StreamCut, original_cut: &str) -> Result<AdmissionTail, Hold>;
    fn publication(&self, _: &AdmissionTail) -> Result<PublicationRecord, Hold> {
        Err(Hold::PublicationUnavailable)
    }
}

/// Default adapter for an unenrolled journal.
#[derive(Default)]
pub(crate) struct Unenrolled;
impl owner::Sealed for Unenrolled {}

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

    fn admitted_tail(&self, _: &StreamCut, _: &str) -> Result<AdmissionTail, Hold> {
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
    #[cfg(test)]
    fn bind(sources: S) -> Self {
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
        let tail = self
            .sources
            .admitted_tail(request.stream, request.original_cut)?;
        if &tail.stream != request.stream
            || tail.original_cut != request.original_cut
            || tail.original_cut.trim().is_empty()
            || tail.prior != prior
            || tail.end.sequence <= prior.sequence
            || request
                .batch_hint
                .is_some_and(|hint| tail.end.batch.as_deref() != Some(hint))
        {
            return Err(Hold::Prefix);
        }
        let mut chain = self.manifest_chain(&tail, &prior)?;
        let mut admitted = Vec::new();
        let mut result = DurablePrefix {
            tail,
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
                admitted.push(fact);
                result.checkpoints.push(Checkpoint {
                    disposition: original,
                    value: checkpoint.value,
                });
            }
        }
        super::advance::replay::replay(
            request.stream,
            prior.sequence,
            &admitted,
            &result.checkpoints,
        )?;
        Ok(result)
    }

    fn manifest_chain(
        &self,
        tail: &AdmissionTail,
        prior: &AdmissionCursor,
    ) -> Result<Vec<StageAManifest>, Hold> {
        let mut expected = tail.end.clone();
        let mut chain = Vec::new();
        loop {
            let batch = expected.batch.as_deref().ok_or(Hold::Prefix)?;
            let manifest = self.sources.manifest(&tail.stream, batch)?;
            if manifest.stream != tail.stream
                || manifest.end != expected
                || manifest.previous.sequence < prior.sequence
            {
                return Err(Hold::Prefix);
            }
            validate_manifest(&manifest)?;
            let reached_prior = &manifest.previous == prior;
            expected = manifest.previous.clone();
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
        let record = self.sources.publication(&prefix.tail)?;
        if record.relay_domain != relay_domain
            || relay_domain.trim().is_empty()
            || record.tail != prefix.tail
            || request.stream.program_instance.trim().is_empty()
            || record.manifests != prefix.manifests
            || record.checkpoints.iter().ne(prefix
                .checkpoints
                .iter()
                .map(|checkpoint| &checkpoint.value))
            || !qualified_repairs(&record.tail, &record.receipts)
        {
            return Err(Hold::PublicationUnavailable);
        }
        let committed = match (&record.tail.required_commit, &record.admitted_commit) {
            (None, None) if !record.receipts.is_empty() => None,
            (Some(seal), Some(admitted)) => {
                let cut = self.sources.committed(&record.tail)?;
                let mut matches = prefix.checkpoints.iter().filter(|checkpoint| {
                    &checkpoint.disposition().original().source_record == seal
                });
                let checkpoint = matches.next().ok_or(Hold::CheckpointUnavailable)?;
                let fact = checkpoint.disposition().original();
                if matches.next().is_some()
                    || !cut.verifies(request.stream, request.original_cut)
                    || &cut.canonical.identity != seal
                    || cut.canonical.bytes != admitted.value.bytes
                    || fact != &admitted.original
                    || fact.evidence_cut != request.original_cut
                    || fact.model_revision != cut.work.model_revision
                    || checkpoint.disposition().owner.outcome != OwnerResult::Observed
                    || record
                        .receipts
                        .iter()
                        .any(|r| r.receipt.event_ref() == seal)
                {
                    return Err(Hold::Mismatch);
                }
                Some((cut, checkpoint.value.clone()))
            }
            _ => return Err(Hold::PublicationUnavailable),
        };
        let fence = PublicationFence(record, prefix.checkpoints, committed);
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

fn qualified_repairs(tail: &AdmissionTail, receipts: &[ScopedReceipt]) -> bool {
    if tail.required_repairs.len() != receipts.len() {
        return false;
    }
    let mut originals = std::collections::BTreeMap::new();
    for scoped in receipts {
        let repair = scoped.receipt.repair();
        if originals
            .insert((&repair.gap, &repair.repository), scoped)
            .is_some()
        {
            return false;
        }
    }
    let mut events = std::collections::BTreeSet::new();
    tail.required_repairs.iter().all(|expected| {
        let repair = &expected.repair;
        let Some(scoped) = originals.remove(&(&repair.gap, &repair.repository)) else {
            return false;
        };
        let receipt = &scoped.receipt;
        repair.request.program == tail.stream.program
            && repair.program_instance == tail.stream.program_instance
            && events.insert(&expected.event_ref)
            && receipt.repair() == repair
            && receipt.issuer() == &expected.issuer
            && receipt.event_ref() == expected.event_ref
            && receipt.canonical_bytes() == scoped.value.bytes.as_slice()
    })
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
pub(super) mod tests;
