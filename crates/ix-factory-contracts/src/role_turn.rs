// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Unverified M29 original decision/commit and read-only owner protocol.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::{
    Validate,
    error::ContractError,
    identity::{QualifiedRef, SubjectRevision},
    scope::{CaseAuthorityCut, EvidenceCut, OriginalEvidence},
    text,
};

/// Original causal lookup identity, including the protected pre-revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalDecisionKey {
    /// Original Board decision authority.
    pub authority: QualifiedRef,
    /// Issuer-qualified causal fact, never a current projection identity.
    pub causal_fact: QualifiedRef,
    /// Original unique decision/move-attempt binding.
    pub move_attempt: QualifiedRef,
    /// Exact supported case kind.
    pub case_kind: QualifiedRef,
    /// Exact stable case.
    pub case: QualifiedRef,
    /// Protected revision at the decision cut.
    pub pre_revision: String,
}

impl Validate for OriginalDecisionKey {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        for value in [
            &self.authority,
            &self.causal_fact,
            &self.move_attempt,
            &self.case_kind,
            &self.case,
        ] {
            value.validate()?;
        }
        text(&self.pre_revision)
    }
}

/// Exact original reason; recorded unknown/refusal/blocking is a successful lookup result.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalReason {
    /// Stable reason defined by the owning lifecycle.
    pub code: String,
    /// Named source or lifecycle owner.
    pub owner: QualifiedRef,
    /// Original evidence of that outcome at this cut.
    pub evidence: Vec<OriginalEvidence>,
}

/// Finite cardinality supplied by the pinned owner requirement, never a reader default.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptCardinality {
    /// Required distinct original instances for this predicate.
    pub minimum: u16,
    /// Maximum distinct original instances for this predicate.
    pub maximum: u16,
}

impl Validate for ReceiptCardinality {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        if self.minimum == 0 || self.maximum < self.minimum || self.maximum > 256 {
            return Err(ContractError::invalid(
                "invalid required receipt cardinality",
            ));
        }
        Ok(())
    }
}

/// Pinned receipt predicate known at selection, independently of a future instance's issued ID.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptRequirement {
    /// Actual original owner requirement declaration; absence is unknown, never synthesized.
    pub declaration: SubjectRevision,
    /// Declared semantic receipt fact/kind.
    pub kind: String,
    /// Exact declared producing issuer, without a future instance ID.
    pub issuer: String,
    /// Explicit finite count from the same declaration.
    pub cardinality: ReceiptCardinality,
    /// Original owner-decoded predicate: target/head/resource/policy/outcome and relative
    /// case/attempt/native joins, including any explicit composite-receipt reuse permission.
    pub constraints: OriginalEvidence,
}

impl Validate for ReceiptRequirement {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.declaration.validate()?;
        text(&self.kind)?;
        text(&self.issuer)?;
        self.cardinality.validate()?;
        self.constraints.validate()?;
        if self.constraints.source != self.declaration {
            return Err(ContractError::invalid(
                "receipt constraints have another declaration revision",
            ));
        }
        Ok(())
    }
}

/// Unverified binding of one actual original receipt instance to its pinned requirement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptBinding {
    /// Exact requirement declaration and revision satisfied by this instance.
    pub requirement: SubjectRevision,
    /// Actual original receipt identity/owner revision/bytes, issued after the real operation.
    pub receipt: OriginalEvidence,
}

impl Validate for ReceiptBinding {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.requirement.validate()?;
        self.receipt.validate()
    }
}

impl Validate for OriginalReason {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        text(&self.code)?;
        self.owner.validate()?;
        if self.evidence.len() > 256 {
            return Err(ContractError::invalid("reason evidence exceeds its bound"));
        }
        for evidence in &self.evidence {
            evidence.validate()?;
        }
        Ok(())
    }
}

/// The seven Board E159 results; boundary authentication failure is not an eighth result.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "result", rename_all = "snake_case", deny_unknown_fields)]
pub enum SelectionResult {
    /// One owning declaration selected this exact transition.
    Move {
        /// Pinned owning transition, not a fixed Runtime move name.
        transition: SubjectRevision,
        /// Exact receipt declarations required before recording.
        required_receipts: Vec<ReceiptRequirement>,
        /// Whether the original owner requires M31 custody.
        protected: bool,
    },
    /// Terminal predicate with complete obligation inventory and withdrawn resume coverage.
    Terminal {
        /// Original inventory and terminal evidence.
        reason: OriginalReason,
    },
    /// Declared wait with verified resume coverage.
    Waiting {
        /// Original wait and coverage evidence.
        reason: OriginalReason,
    },
    /// All false guards and their owners are named.
    Blocked {
        /// Exact recorded blocker reason, including any declared refusal.
        reason: OriginalReason,
    },
    /// Original unknown at this cut, distinct from missing original records.
    Unknown {
        /// Exact source gap and owner.
        reason: OriginalReason,
    },
    /// Multiple applicable candidates.
    Ambiguous {
        /// Exact original candidate conflict.
        reason: OriginalReason,
    },
    /// No declared transition applies.
    NoApplicableTransition {
        /// Exact original lifecycle investigation reason.
        reason: OriginalReason,
    },
}

impl Validate for SelectionResult {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        match self {
            Self::Move {
                transition,
                required_receipts,
                ..
            } => {
                transition.validate()?;
                if required_receipts.len() > 256 {
                    return Err(ContractError::invalid(
                        "receipt declaration count exceeds its bound",
                    ));
                }
                let mut unique = std::collections::BTreeSet::new();
                let mut maximum_instances = 0_u32;
                for receipt in required_receipts {
                    receipt.validate()?;
                    maximum_instances += u32::from(receipt.cardinality.maximum);
                    if maximum_instances > 256 {
                        return Err(ContractError::invalid(
                            "aggregate required receipt count exceeds its bound",
                        ));
                    }
                    if !unique.insert((&receipt.declaration.subject, &receipt.declaration.revision))
                    {
                        return Err(ContractError::invalid("duplicate receipt declaration"));
                    }
                }
                Ok(())
            }
            Self::Terminal { reason }
            | Self::Waiting { reason }
            | Self::Blocked { reason }
            | Self::Unknown { reason }
            | Self::Ambiguous { reason }
            | Self::NoApplicableTransition { reason } => reason.validate(),
        }
    }
}

/// Unverified immutable original E159 disposition and all inputs that selected it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalDecisionRecord {
    /// Full original causal key.
    pub key: OriginalDecisionKey,
    /// Original Board decision identity and owner revision.
    pub decision: SubjectRevision,
    /// Original causal source bytes with its own issuer and revision.
    pub causal_source: OriginalEvidence,
    /// Exact assignment/declaration/native cut.
    pub scope: CaseAuthorityCut,
    /// Immutable evidence and original clock cut.
    pub evidence: EvidenceCut,
    /// Exact original seven-arm outcome.
    pub outcome: SelectionResult,
}

impl Validate for OriginalDecisionRecord {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.key.validate()?;
        self.decision.validate()?;
        self.causal_source.validate()?;
        self.scope.validate()?;
        self.evidence.validate()?;
        self.outcome.validate()?;
        if self.key.case != self.scope.case
            || self.key.pre_revision != self.scope.pre_revision
            || self.key.case_kind != self.scope.declarations.case_kind.subject
            || self.key.causal_fact != self.causal_source.source.subject
            || self.key.authority.issuer != self.decision.subject.issuer
        {
            return Err(ContractError::invalid(
                "original decision has inconsistent identity joins",
            ));
        }
        Ok(())
    }
}

/// References to an actual original protected operation; never a new Board invocation claim.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedEffectJoin {
    /// Original protected commit owner record.
    pub commit: OriginalEvidence,
    /// Original E160.
    pub first_e160: QualifiedRef,
    /// Original intent identity.
    pub intent: QualifiedRef,
    /// Original reservation and contention binding bytes.
    pub reservation: OriginalEvidence,
    /// Original owning adapter's durable native/source-qualified claim bytes.
    pub claim: OriginalEvidence,
    /// Provider's own receipt and original bytes; its issuer is never replaced with Board.
    pub provider_receipt: OriginalEvidence,
}

impl Validate for ProtectedEffectJoin {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.commit.validate()?;
        self.first_e160.validate()?;
        self.intent.validate()?;
        self.reservation.validate()?;
        self.claim.validate()?;
        self.provider_receipt.validate()
    }
}

/// Original successful owning-business compare-and-commit, not a current-state inference.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalMoveCommit {
    /// Exact original decision/attempt key.
    pub key: OriginalDecisionKey,
    /// Original Board decision referenced by this commit.
    pub decision: SubjectRevision,
    /// Pinned selected transition.
    pub transition: SubjectRevision,
    /// Original owning-business commit identity and revision.
    pub owning_commit: SubjectRevision,
    /// Exact new case revision.
    pub post_revision: String,
    /// Exact new business state.
    pub post_state: String,
    /// Verified original receipts for this transition.
    pub receipts: Vec<ReceiptBinding>,
    /// Sole original E161 identity and owner revision.
    pub e161: SubjectRevision,
    /// Stable owning E161 outbox identity.
    pub outbox: QualifiedRef,
    /// Present only when the original selected move was protected.
    pub protected_effect: Option<ProtectedEffectJoin>,
}

impl Validate for OriginalMoveCommit {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.key.validate()?;
        self.decision.validate()?;
        self.transition.validate()?;
        self.owning_commit.validate()?;
        text(&self.post_revision)?;
        text(&self.post_state)?;
        self.e161.validate()?;
        self.outbox.validate()?;
        if self.post_revision == self.key.pre_revision || self.receipts.len() > 256 {
            return Err(ContractError::invalid(
                "invalid original move revision or receipt count",
            ));
        }
        for receipt in &self.receipts {
            receipt.validate()?;
        }
        if let Some(effect) = &self.protected_effect {
            effect.validate()?;
            if effect.first_e160 != self.key.move_attempt {
                return Err(ContractError::invalid(
                    "protected claim belongs to another E160",
                ));
            }
        }
        Ok(())
    }
}

/// Exact read-only lookup input; it cannot reserve, claim, select or publish.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct M29ReadRequest {
    /// Full original lookup key.
    pub key: OriginalDecisionKey,
    /// Exact requested original pins; current permission is qualified independently by the owner.
    pub expected_scope: CaseAuthorityCut,
    /// Exact original evidence/model cut.
    pub expected_evidence: EvidenceCut,
}

impl Validate for M29ReadRequest {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.key.validate()?;
        self.expected_scope.validate()?;
        self.expected_evidence.validate()?;
        if self.key.case != self.expected_scope.case
            || self.key.pre_revision != self.expected_scope.pre_revision
            || self.key.case_kind != self.expected_scope.declarations.case_kind.subject
        {
            return Err(ContractError::invalid("lookup key and expected cut differ"));
        }
        Ok(())
    }
}

/// Exact original readback. Deserialization never authenticates its issuer or native permission.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct M29ReadResponse {
    /// Original immutable decision bytes and interpreted value must agree under the shared codec.
    pub decision: OriginalDecisionRecord,
    /// Original owner-encoded decision bytes.
    pub decision_bytes: Vec<u8>,
    /// Exact original successful commit when one exists.
    pub commit: Option<OriginalMoveCommit>,
    /// Exact original commit bytes, present iff `commit` is present.
    pub commit_bytes: Option<Vec<u8>>,
}

impl Validate for M29ReadResponse {
    #[implements("FR-1592-AC-6", "FR-1592-AC-7")]
    fn validate(&self) -> Result<(), ContractError> {
        self.decision.validate()?;
        if self.decision_bytes.is_empty()
            || self.decision_bytes.len() > crate::codec::MAX_REQUEST_BYTES
        {
            return Err(ContractError::invalid(
                "original decision bytes exceed their bound",
            ));
        }
        if crate::codec::decode::<OriginalDecisionRecord>(&self.decision_bytes)? != self.decision {
            return Err(ContractError::invalid(
                "decision value differs from its original bytes",
            ));
        }
        crate::codec::encode(&self.decision)?;
        match (&self.commit, &self.commit_bytes) {
            (None, None) => Ok(()),
            (Some(commit), Some(bytes))
                if !bytes.is_empty() && bytes.len() <= crate::codec::MAX_REQUEST_BYTES =>
            {
                commit.validate()?;
                if commit.key != self.decision.key || commit.decision != self.decision.decision {
                    return Err(ContractError::invalid(
                        "readback commit and decision differ",
                    ));
                }
                if crate::codec::decode::<OriginalMoveCommit>(bytes)? != *commit {
                    return Err(ContractError::invalid(
                        "commit value differs from its original bytes",
                    ));
                }
                crate::codec::encode(commit)?;
                Ok(())
            }
            _ => Err(ContractError::invalid(
                "commit value and original bytes must be present together",
            )),
        }
    }

    #[implements("FR-1592-AC-7")]
    fn encoded_limit(&self) -> usize {
        crate::codec::MAX_M29_RESPONSE_BYTES
    }
}
