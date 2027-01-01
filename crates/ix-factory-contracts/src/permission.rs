// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Unverified source enrollment/pend/readback contracts for the single Runtime permission CAS.
//!
//! These are owner-internal representations, not source adoption or an invocation permit. A
//! native owner must authenticate the production participant and install its original operation
//! in the actual permission transaction. No Board transaction can claim that native commit.

use serde::{Deserialize, Serialize};

use crate::{
    Validate,
    error::ContractError,
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
    text,
};

/// Exact native permission scope of one original authorized operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionScope {
    /// Actual Runtime permission authority instance.
    pub native_authority: QualifiedRef,
    /// Actual permission tenant/namespace.
    pub tenant: QualifiedRef,
    /// Exact current case at the original authorization.
    pub case: SubjectRevision,
    /// Original current assignment and epoch.
    pub assignment: SubjectRevision,
    /// Independently compared assignment epoch.
    pub assignment_epoch: String,
    /// Actual native generation.
    pub native_generation: QualifiedRef,
    /// Original first E160, not an adapter-generated alternate attempt.
    pub first_e160: QualifiedRef,
    /// Original owning effect intent.
    pub intent: QualifiedRef,
    /// Exact original Board admission.
    pub admission: QualifiedRef,
    /// Exact selected transition.
    pub transition: SubjectRevision,
}

impl Validate for PermissionScope {
    fn validate(&self) -> Result<(), ContractError> {
        self.native_authority.validate()?;
        self.tenant.validate()?;
        self.case.validate()?;
        self.assignment.validate()?;
        text(&self.assignment_epoch)?;
        self.native_generation.validate()?;
        self.first_e160.validate()?;
        self.intent.validate()?;
        self.admission.validate()?;
        self.transition.validate()
    }
}

/// Exact enrolled source member; neither ticket text nor source-local time is its key.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourcePermissionKey {
    /// Exact original source participant identity.
    pub participant: QualifiedRef,
    /// Original registration epoch; replacement cannot erase old custody.
    pub participant_epoch: String,
    /// Actual source subject and revision, never a Board mirror.
    pub source: SubjectRevision,
    /// Exact semantic guard/member under its model or policy revision.
    pub guard: SubjectRevision,
    /// Exact original native case/assignment/intent scope.
    pub scope: PermissionScope,
}

impl Validate for SourcePermissionKey {
    fn validate(&self) -> Result<(), ContractError> {
        self.participant.validate()?;
        text(&self.participant_epoch)?;
        self.source.validate()?;
        self.guard.validate()?;
        self.scope.validate()
    }
}

/// Proposed enrollment of an actual source writer, requiring native owner authentication.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourcePermissionRegistration {
    /// Unique original enrollment operation.
    pub operation: QualifiedRef,
    /// Exact member to enroll.
    pub key: SourcePermissionKey,
    /// Source authority instance and revision.
    pub authority: SubjectRevision,
    /// Authenticated actual source mutation adapter.
    pub adapter: SubjectRevision,
    /// Protected production endpoint binding.
    pub endpoint: SubjectRevision,
    /// Qualified source decoder at an immutable revision.
    pub decoder: SubjectRevision,
    /// Actual adopted source first-invalidity ordering contract.
    pub adoption: OriginalEvidence,
}

impl Validate for SourcePermissionRegistration {
    fn validate(&self) -> Result<(), ContractError> {
        self.operation.validate()?;
        self.key.validate()?;
        self.authority.validate()?;
        self.adapter.validate()?;
        self.endpoint.validate()?;
        self.decoder.validate()?;
        self.adoption.validate()
    }
}

/// Lifetime qualification in the native permission clock domain, not a timestamp conversion.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PermissionValidity {
    /// Actual source dispatch validity is enforced in this qualified native domain.
    NativeCutoff {
        /// Exact native owner clock identity.
        clock: QualifiedRef,
        /// Cutoff evaluated by the native trusted store at its atomic claim decision.
        not_after: u64,
        /// Actual same-domain/source-contract qualification, not a cached conversion.
        qualification: OriginalEvidence,
    },
    /// No autonomous expiry under the exact adopted source validity contract.
    NonExpiring {
        /// Actual owner contract proving this property; invalidation adoption is still required.
        qualification: OriginalEvidence,
    },
}

impl Validate for PermissionValidity {
    fn validate(&self) -> Result<(), ContractError> {
        match self {
            Self::NativeCutoff {
                clock,
                not_after,
                qualification,
            } => {
                clock.validate()?;
                if *not_after == 0 {
                    return Err(ContractError::invalid("native permission cutoff is zero"));
                }
                qualification.validate()
            }
            Self::NonExpiring { qualification } => qualification.validate(),
        }
    }
}

/// Only Valid can participate in an actual native claim; decoding it cannot install that state.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionStatus {
    /// Qualified current source under complete adopted semantics.
    Valid,
    /// Native denial installed before the source's own first effective invalid/pending boundary.
    PendingInvalidation,
    /// Authoritative invalid source.
    Invalid,
    /// Missing or unreadable source qualification.
    Unknown,
}

/// Source marker proposed to the actual native owner, not an authoritative Board cache.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourcePermissionMarker {
    /// Exact enrolled member and scope.
    pub key: SourcePermissionKey,
    /// Original actual source bytes and revision.
    pub evidence: OriginalEvidence,
    /// Qualified lifetime. Unsupported foreign-clock sources cannot supply a usable Valid marker.
    pub validity: PermissionValidity,
    /// Exact proposed permission state.
    pub status: PermissionStatus,
}

impl Validate for SourcePermissionMarker {
    fn validate(&self) -> Result<(), ContractError> {
        self.key.validate()?;
        self.evidence.validate()?;
        self.validity.validate()?;
        if self.evidence.source != self.key.source {
            return Err(ContractError::invalid(
                "marker evidence belongs to another source revision",
            ));
        }
        Ok(())
    }
}

/// Exact original native pend operation, delivered before source invalidity becomes effective.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PendSourcePermission {
    /// Issuer-qualified original invalidation identity, reused on every retry.
    pub operation: QualifiedRef,
    /// Exact enrolled member and affected original operation scope.
    pub key: SourcePermissionKey,
    /// Actual original invalidation request bytes.
    pub invalidation: OriginalEvidence,
    /// Original causal source input, independently issued.
    pub causal_input: OriginalEvidence,
    /// Previous owner revision before its first effective invalid/pending boundary.
    pub previous_owner_revision: String,
    /// Stable owner-defined invalidity reason.
    pub reason: String,
}

impl Validate for PendSourcePermission {
    fn validate(&self) -> Result<(), ContractError> {
        self.operation.validate()?;
        self.key.validate()?;
        self.invalidation.validate()?;
        self.causal_input.validate()?;
        text(&self.previous_owner_revision)?;
        text(&self.reason)
    }
}

/// Original native commit readback; equal retry returns these bytes, never a fresh permission.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalPermissionDisposition {
    /// Exact original registration/pend operation.
    pub operation: QualifiedRef,
    /// Immutable canonical request bytes actually accepted by the native owner.
    pub request_bytes: Vec<u8>,
    /// Actual committed native Snapshot revision/CAS identity.
    pub native_commit: SubjectRevision,
    /// Original native owner audit bytes and identity.
    pub audit: OriginalEvidence,
    /// Installed native permission state.
    pub status: PermissionStatus,
    /// Exact original affected source/member/claim scope.
    pub key: SourcePermissionKey,
}

impl Validate for OriginalPermissionDisposition {
    fn validate(&self) -> Result<(), ContractError> {
        self.operation.validate()?;
        if self.request_bytes.is_empty()
            || self.request_bytes.len() > crate::codec::MAX_REQUEST_BYTES
        {
            return Err(ContractError::invalid(
                "original permission request bytes exceed their bound",
            ));
        }
        self.native_commit.validate()?;
        self.audit.validate()?;
        self.key.validate()?;
        let mut metadata = self.clone();
        metadata.request_bytes.clear();
        if crate::codec::envelope_size(&metadata)? > crate::codec::MAX_PERMISSION_METADATA_BYTES {
            return Err(ContractError::invalid(
                "permission receipt metadata exceeds its bound",
            ));
        }
        Ok(())
    }

    fn encoded_limit(&self) -> usize {
        crate::codec::MAX_PERMISSION_RESPONSE_BYTES
    }
}

/// Read only the original committed native operation; current projection is not a substitute.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReadOriginalPermissionDisposition {
    /// Exact original operation identity.
    pub operation: QualifiedRef,
    /// Exact original affected key and scope.
    pub key: SourcePermissionKey,
}

impl Validate for ReadOriginalPermissionDisposition {
    fn validate(&self) -> Result<(), ContractError> {
        self.operation.validate()?;
        self.key.validate()
    }
}
