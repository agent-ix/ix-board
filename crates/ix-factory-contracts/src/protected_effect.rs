// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Unverified original M31 records. Only the owner evaluates their joins and current custody.

use crate::{
    Validate,
    error::ContractError,
    identity::{QualifiedRef, SubjectRevision},
    role_turn::{OriginalDecisionRecord, OriginalMoveCommit},
    scope::OriginalEvidence,
    text,
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectIdentity {
    pub decision: OriginalDecisionRecord,
    pub intent: SubjectRevision,
    pub attempt: QualifiedRef,
    pub conflict_key: QualifiedRef,
    pub provider: QualifiedRef,
    pub arguments: OriginalEvidence,
    pub recovery_lookup: QualifiedRef,
    pub model: SubjectRevision,
    pub policy: SubjectRevision,
    pub native_authority: QualifiedRef,
    pub clock: QualifiedRef,
    pub authorization_deadline: u64,
    pub reservation_deadline: u64,
    pub readback_budget_ms: u64,
}
impl Validate for EffectIdentity {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.decision.validate()?;
        self.intent.validate()?;
        self.attempt.validate()?;
        self.conflict_key.validate()?;
        self.provider.validate()?;
        self.arguments.validate()?;
        self.recovery_lookup.validate()?;
        self.model.validate()?;
        self.policy.validate()?;
        self.native_authority.validate()?;
        self.clock.validate()?;
        if self.model.subject.issued_id != "M31"
            || !matches!(
                self.decision.outcome,
                crate::role_turn::SelectionResult::Move {
                    protected: true,
                    ..
                }
            )
            || self.authorization_deadline == 0
            || self.reservation_deadline == 0
            || self.reservation_deadline > self.authorization_deadline
            || self.readback_budget_ms == 0
        {
            return Err(ContractError::invalid(
                "invalid protected intent or finite deadlines",
            ));
        }
        Ok(())
    }
}

impl EffectIdentity {
    /// Compare original coordinates only; this never authenticates the source or grants authority.
    #[implements("FR-1592-AC-6")]
    pub fn validate_binding(&self, b: &EffectBinding) -> Result<(), ContractError> {
        b.validate()?;
        let crate::role_turn::SelectionResult::Move { transition, .. } = &self.decision.outcome
        else {
            return Err(ContractError::invalid("binding has no selected move"));
        };
        let s = &self.decision.scope;
        if b.intent != self.intent
            || b.first_e160 != self.decision.key.move_attempt
            || b.attempt != self.attempt
            || b.case != s.case
            || b.pre_revision != s.pre_revision
            || b.assignment_epoch != s.assignment_epoch
            || b.native_generation != s.native_generation
            || b.provider != self.provider
            || b.arguments != self.arguments
            || b.recovery_lookup != self.recovery_lookup
            || &b.selected_transition != transition
            || b.evidence_cut != self.decision.evidence.identity
        {
            return Err(ContractError::invalid(
                "effect binding differs from original intent",
            ));
        }
        Ok(())
    }
}

/// External original source fact coordinates, compared to the immutable intent by the owner.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectBinding {
    pub intent: SubjectRevision,
    pub first_e160: QualifiedRef,
    pub attempt: QualifiedRef,
    pub case: QualifiedRef,
    pub pre_revision: String,
    pub assignment_epoch: String,
    pub native_generation: QualifiedRef,
    pub provider: QualifiedRef,
    pub arguments: OriginalEvidence,
    pub recovery_lookup: QualifiedRef,
    pub selected_transition: SubjectRevision,
    pub evidence_cut: SubjectRevision,
}
impl Validate for EffectBinding {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.intent.validate()?;
        self.first_e160.validate()?;
        self.attempt.validate()?;
        self.case.validate()?;
        text(&self.pre_revision)?;
        text(&self.assignment_epoch)?;
        self.native_generation.validate()?;
        self.provider.validate()?;
        self.arguments.validate()?;
        self.recovery_lookup.validate()?;
        self.selected_transition.validate()?;
        self.evidence_cut.validate()
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderOutcome {
    Acknowledged,
    Applied,
    NotSent,
    Absent,
    Different,
    Unknown,
    RolledBack,
}
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimDisposition {
    UnclaimedSealed,
    Spent,
    Unknown,
}
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlKind {
    Cancel,
    GenerationFenced,
    Interrupted,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorityRead {
    pub original: OriginalEvidence,
    pub scope: crate::scope::CaseAuthorityCut,
    pub selected_transition: SubjectRevision,
    pub policy: SubjectRevision,
    pub disposition: AuthorityDisposition,
    pub intent_max_ms: u64,
    pub grant_expires_at: u64,
    pub readback_budget_ms: u64,
}
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthorityDisposition {
    Allowed,
    Refused,
    Unknown,
}
impl Validate for AuthorityRead {
    fn validate(&self) -> Result<(), ContractError> {
        self.original.validate()?;
        self.scope.validate()?;
        self.selected_transition.validate()?;
        self.policy.validate()?;
        if self.intent_max_ms == 0 || self.grant_expires_at == 0 || self.readback_budget_ms == 0 {
            return Err(ContractError::invalid(
                "missing revision-pinned finite authority/provider budget",
            ));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NativeClaimRead {
    pub original: OriginalEvidence,
    pub binding: EffectBinding,
    pub reservation: Option<SubjectRevision>,
    pub admission: Option<SubjectRevision>,
    pub disposition: ClaimDisposition,
    pub clock: QualifiedRef,
    pub claimed_at: Option<u64>,
    pub permission: Option<AuthorityRead>,
}
/// Original adapter admission payload. Decoding establishes representation, never authority.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdmissionRead {
    pub original: OriginalEvidence,
    pub binding: EffectBinding,
    pub scope: crate::scope::CaseAuthorityCut,
    pub reservation: SubjectRevision,
    pub authorization: SubjectRevision,
    pub conflict_key: QualifiedRef,
    pub policy: SubjectRevision,
    pub clock: QualifiedRef,
    pub effective_deadline: u64,
}
impl Validate for AdmissionRead {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.original.validate()?;
        self.binding.validate()?;
        self.scope.validate()?;
        self.reservation.validate()?;
        self.authorization.validate()?;
        self.conflict_key.validate()?;
        self.policy.validate()?;
        self.clock.validate()?;
        if self.effective_deadline == 0 {
            return Err(ContractError::invalid("missing finite admission cutoff"));
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderRead {
    pub original: OriginalEvidence,
    pub binding: EffectBinding,
    pub claim: Option<SubjectRevision>,
    pub original_reconciliation_claim: Option<SubjectRevision>,
    pub original_reconciliation_acceptance: Option<SubjectRevision>,
    pub outcome: ProviderOutcome,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconciliationRead {
    pub original: OriginalEvidence,
    pub binding: EffectBinding,
    pub obligation: SubjectRevision,
    pub claim: SubjectRevision,
    pub native_claim: Option<SubjectRevision>,
    pub principal: QualifiedRef,
    pub epoch: String,
    pub ordinal: u64,
    pub budget: SubjectRevision,
    pub clock: QualifiedRef,
    pub deadline: u64,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconciliationClockRead {
    pub original: OriginalEvidence,
    pub clock: QualifiedRef,
    pub tick: u64,
    pub obligation: SubjectRevision,
    pub claim: SubjectRevision,
    pub epoch: String,
    pub ordinal: u64,
    pub budget: SubjectRevision,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ControlRead {
    pub original: OriginalEvidence,
    pub binding: EffectBinding,
    pub kind: ControlKind,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CorrectionRead {
    pub original: OriginalEvidence,
    pub binding: EffectBinding,
    pub provider_result: SubjectRevision,
    pub outcome: ProviderOutcome,
    pub commit: Option<OriginalMoveCommit>,
}

/// Original owner facts; None means unknown/unavailable, not an asserted true predicate.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectFacts {
    pub authority: Option<AuthorityRead>,
    pub current_case: Option<crate::scope::CaseAuthorityCut>,
    pub reservation: Option<SubjectRevision>,
    pub admission: Option<AdmissionRead>,
    pub native_claim: Option<NativeClaimRead>,
    pub provider: Option<ProviderRead>,
    pub reconciliation: Option<ReconciliationRead>,
    pub reconciliation_due: Option<ReconciliationClockRead>,
    pub control: Option<ControlRead>,
    pub correction: Option<CorrectionRead>,
    pub business_commit: Option<OriginalMoveCommit>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectInput {
    pub original: OriginalEvidence,
    pub event: String,
    pub actor: String,
    pub model: SubjectRevision,
    pub row_id: String,
    pub clock: QualifiedRef,
    pub now: u64,
    pub facts: Box<EffectFacts>,
}
impl Validate for EffectInput {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.original.validate()?;
        text(&self.event)?;
        text(&self.actor)?;
        self.model.validate()?;
        text(&self.row_id)?;
        self.clock.validate()?;
        self.facts.validate()
    }
}

impl Validate for EffectFacts {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        // Validate every supplied record, including facts not used by a selected row.
        let f = self;
        if let Some(a) = &f.authority {
            a.validate()?;
        }
        if let Some(c) = &f.current_case {
            c.validate()?;
        }
        for r in [&f.reservation].into_iter().flatten() {
            r.validate()?;
        }
        if let Some(a) = &f.admission {
            a.validate()?;
        }
        if let Some(c) = &f.native_claim {
            c.original.validate()?;
            c.binding.validate()?;
            c.clock.validate()?;
            if let Some(a) = &c.permission {
                a.validate()?;
            }
            for v in [&c.reservation, &c.admission].into_iter().flatten() {
                v.validate()?;
            }
            if c.disposition == ClaimDisposition::Spent
                && (c.reservation.is_none()
                    || c.admission.is_none()
                    || c.claimed_at.is_none()
                    || c.permission.is_none())
            {
                return Err(ContractError::invalid(
                    "spent claim lacks original reservation/admission",
                ));
            }
        }
        if let Some(p) = &f.provider {
            p.original.validate()?;
            p.binding.validate()?;
            if let Some(v) = &p.claim {
                v.validate()?;
            }
            for v in [
                &p.original_reconciliation_claim,
                &p.original_reconciliation_acceptance,
            ]
            .into_iter()
            .flatten()
            {
                v.validate()?;
            }
        }
        if let Some(r) = &f.reconciliation {
            r.original.validate()?;
            r.binding.validate()?;
            r.obligation.validate()?;
            r.claim.validate()?;
            if let Some(native) = &r.native_claim {
                native.validate()?;
            }
            r.principal.validate()?;
            text(&r.epoch)?;
            r.budget.validate()?;
            r.clock.validate()?;
            if r.deadline == 0 {
                return Err(ContractError::invalid("zero reconciliation deadline"));
            }
            if r.ordinal == 0 {
                return Err(ContractError::invalid("zero reconciliation ordinal"));
            }
        }
        if let Some(d) = &f.reconciliation_due {
            d.original.validate()?;
            d.clock.validate()?;
            d.obligation.validate()?;
            d.claim.validate()?;
            text(&d.epoch)?;
            d.budget.validate()?;
            if d.ordinal == 0 {
                return Err(ContractError::invalid("zero reconciliation ordinal"));
            }
        }
        if let Some(c) = &f.control {
            c.original.validate()?;
            c.binding.validate()?;
        }
        if let Some(c) = &f.correction {
            c.original.validate()?;
            c.binding.validate()?;
            c.provider_result.validate()?;
            if let Some(v) = &c.commit {
                v.validate()?;
            }
        }
        if let Some(c) = &f.business_commit {
            c.validate()?;
        }
        Ok(())
    }
}

/// Append-only local graph. This record is not a provider invocation permit.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectRecord {
    pub identity: EffectIdentity,
    pub revision: u64,
    pub state: String,
    pub last_clock: u64,
    pub authorization: Option<AuthorityRead>,
    pub reservation: Option<SubjectRevision>,
    pub admission: Option<AdmissionRead>,
    pub claim: Option<NativeClaimRead>,
    pub readback_deadline: Option<u64>,
    pub provider_result: Option<ProviderRead>,
    pub reconciliation: Option<ReconciliationRead>,
    pub reconciliation_acceptance: Option<SubjectRevision>,
    pub correction: Option<CorrectionRead>,
    pub commit: Option<OriginalMoveCommit>,
    pub inputs: Vec<EffectInput>,
}
impl Validate for EffectRecord {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.identity.validate()?;
        text(&self.state)?;
        if !matches!(
            self.state.as_str(),
            "Proposed"
                | "Authorized"
                | "Reserved"
                | "Dispatching"
                | "Submitted"
                | "ReadingBack"
                | "CommitUnknown"
                | "Verified"
                | "Reconciling"
                | "Committed"
                | "Refused"
                | "Abandoned"
        ) {
            return Err(ContractError::invalid("unknown M31 phase"));
        }
        let invalid_phase = match self.state.as_str() {
            "Proposed" => {
                self.authorization.is_some()
                    || self.reservation.is_some()
                    || self.admission.is_some()
                    || self.claim.is_some()
            }
            "Authorized" => {
                self.authorization.is_none()
                    || self.reservation.is_some()
                    || self.admission.is_some()
                    || self.claim.is_some()
            }
            "Reserved" => {
                self.authorization.is_none()
                    || self.reservation.is_none()
                    || self.admission.is_some()
                    || self.claim.is_some()
            }
            "Dispatching" => {
                self.authorization.is_none()
                    || self.reservation.is_none()
                    || self.admission.is_none()
                    || self.claim.is_some()
            }
            "Submitted" | "ReadingBack" | "Verified" => self.claim.is_none(),
            "Committed" => self.commit.is_none(),
            "Abandoned" => {
                !self.provider_result.as_ref().is_some_and(|p| {
                    matches!(
                        p.outcome,
                        ProviderOutcome::Absent | ProviderOutcome::RolledBack
                    )
                }) && !self.correction.as_ref().is_some_and(|c| {
                    matches!(
                        c.outcome,
                        ProviderOutcome::Absent | ProviderOutcome::RolledBack
                    )
                })
            }
            _ => false,
        };
        if invalid_phase {
            return Err(ContractError::invalid(
                "M31 phase lacks its original graph records",
            ));
        }
        if self.revision == 0
            || self.revision < self.inputs.len() as u64
            || self.revision > self.inputs.len() as u64 + 1
            || self.inputs.len() > 256
        {
            return Err(ContractError::invalid("invalid bounded effect history"));
        }
        for input in &self.inputs {
            input.validate()?;
            if input.model != self.identity.model || input.clock != self.identity.clock {
                return Err(ContractError::invalid(
                    "effect history has foreign model or clock",
                ));
            }
        }
        if self
            .inputs
            .first()
            .is_none_or(|v| v.original.source.subject != self.identity.decision.key.move_attempt)
            || self.inputs.last().is_none_or(|v| v.now > self.last_clock)
        {
            return Err(ContractError::invalid(
                "effect history differs from original attempt or clock",
            ));
        }
        EffectFacts {
            authority: self.authorization.clone(),
            reservation: self.reservation.clone(),
            admission: self.admission.clone(),
            native_claim: self.claim.clone(),
            provider: self.provider_result.clone(),
            reconciliation: self.reconciliation.clone(),
            correction: self.correction.clone(),
            business_commit: self.commit.clone(),
            ..EffectFacts::default()
        }
        .validate()?;
        let expected_readback = self
            .claim
            .as_ref()
            .and_then(|n| n.claimed_at)
            .and_then(|start| start.checked_add(self.identity.readback_budget_ms));
        if self.readback_deadline != expected_readback {
            return Err(ContractError::invalid(
                "readback clock differs from original native claim",
            ));
        }
        if let Some(a) = &self.authorization {
            if a.scope != self.identity.decision.scope || a.policy != self.identity.policy {
                return Err(ContractError::invalid(
                    "authorization has foreign original scope",
                ));
            }
        }
        if let Some(a) = &self.admission {
            self.identity.validate_binding(&a.binding)?;
            if a.scope != self.identity.decision.scope
                || self.reservation.as_ref() != Some(&a.reservation)
                || self.authorization.as_ref().map(|v| &v.original.source) != Some(&a.authorization)
                || a.conflict_key != self.identity.conflict_key
                || a.policy != self.identity.policy
                || a.clock != self.identity.clock
                || a.effective_deadline > self.identity.reservation_deadline
                || self
                    .authorization
                    .as_ref()
                    .is_none_or(|v| a.effective_deadline > v.grant_expires_at)
            {
                return Err(ContractError::invalid(
                    "admission has foreign original scope or cutoff",
                ));
            }
        }
        if let Some(n) = &self.claim {
            self.identity.validate_binding(&n.binding)?;
            if n.reservation != self.reservation
                || n.admission.as_ref() != self.admission.as_ref().map(|a| &a.original.source)
            {
                return Err(ContractError::invalid(
                    "claim has foreign reservation/admission",
                ));
            }
            if n.claimed_at.is_some_and(|at| {
                self.admission
                    .as_ref()
                    .is_none_or(|a| at >= a.effective_deadline)
            }) {
                return Err(ContractError::invalid(
                    "native claim exceeds original admission cutoff",
                ));
            }
        }
        if let Some(p) = &self.provider_result {
            self.identity.validate_binding(&p.binding)?;
            if p.claim.as_ref() != self.claim.as_ref().map(|n| &n.original.source) {
                return Err(ContractError::invalid(
                    "provider result has foreign original claim",
                ));
            }
            if p.original_reconciliation_claim
                .as_ref()
                .is_some_and(|claim| {
                    self.reconciliation
                        .as_ref()
                        .is_none_or(|r| &r.claim != claim)
                })
                || p.original_reconciliation_acceptance
                    .as_ref()
                    .is_some_and(|a| self.reconciliation_acceptance.as_ref() != Some(a))
            {
                return Err(ContractError::invalid(
                    "provider result has foreign reconciliation custody",
                ));
            }
        }
        if let Some(r) = &self.reconciliation {
            self.identity.validate_binding(&r.binding)?;
        }
        match (&self.reconciliation, &self.reconciliation_acceptance) {
            (None, None) => {}
            (Some(_), Some(a)) => {
                a.validate()?;
                if a.subject != self.identity.intent.subject
                    || a.revision
                        .parse::<u64>()
                        .ok()
                        .is_none_or(|v| v == 0 || v > self.revision)
                {
                    return Err(ContractError::invalid(
                        "invalid original M31 custody acceptance",
                    ));
                }
            }
            _ => {
                return Err(ContractError::invalid(
                    "M14 source and M31 custody acceptance differ",
                ));
            }
        }
        if let Some(c) = &self.correction {
            self.identity.validate_binding(&c.binding)?;
        }
        Ok(())
    }
}

/// Exact original owner bytes alongside their decoded representation; still unverified.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectReadback {
    pub record: Box<EffectRecord>,
    pub original_bytes: Vec<u8>,
}
impl Validate for EffectReadback {
    #[implements("FR-1592-AC-6", "FR-1592-AC-7")]
    fn validate(&self) -> Result<(), ContractError> {
        self.record.validate()?;
        crate::codec::encode(self.record.as_ref())?;
        let original: EffectRecord = crate::codec::decode(&self.original_bytes)?;
        if original != *self.record {
            return Err(ContractError::invalid("M31 original bytes differ"));
        }
        Ok(())
    }
    // One bounded record plus its bounded byte array costs at most 5N plus fixed framing.
    // The existing 10N+4096 original-record profile covers this without enlarging requests.
    fn encoded_limit(&self) -> usize {
        crate::codec::MAX_M29_RESPONSE_BYTES
    }
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectLookup {
    pub identity: EffectIdentity,
    pub reservation: Option<SubjectRevision>,
    pub admission: Option<SubjectRevision>,
    pub claim: Option<SubjectRevision>,
    pub business_commit: Option<SubjectRevision>,
    pub e161: Option<SubjectRevision>,
    pub outbox: Option<QualifiedRef>,
}
impl Validate for EffectLookup {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.identity.validate()?;
        for r in [
            &self.reservation,
            &self.admission,
            &self.claim,
            &self.business_commit,
            &self.e161,
        ]
        .into_iter()
        .flatten()
        {
            r.validate()?;
        }
        if let Some(r) = &self.outbox {
            r.validate()?;
        }
        Ok(())
    }
}
