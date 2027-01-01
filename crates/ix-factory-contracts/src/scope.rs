// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Immutable declarations, original evidence and exact assignment/native coordinates.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::{
    Validate,
    error::ContractError,
    identity::{QualifiedRef, SubjectRevision},
    text,
};

/// Original attributable bytes are preserved, never reissued by a reader.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalEvidence {
    /// Issuer-qualified original record and owner revision.
    pub source: SubjectRevision,
    /// Exact original bytes; interpretation requires the owning source's decoder.
    pub bytes: Vec<u8>,
}

impl Validate for OriginalEvidence {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.source.validate()?;
        if self.bytes.is_empty() || self.bytes.len() > 64 * 1024 {
            return Err(ContractError::invalid(
                "original evidence is empty or exceeds its bound",
            ));
        }
        Ok(())
    }
}

/// Role, task-kind and owning lifecycle declarations at independently pinned revisions.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeclarationBinding {
    /// Role declaration; no fixed role-name catalogue is imposed.
    pub role: SubjectRevision,
    /// Assigned task-kind declaration.
    pub task_kind: SubjectRevision,
    /// Supported case-kind declaration.
    pub case_kind: SubjectRevision,
    /// Owning business lifecycle; separate from common M29 phases.
    pub lifecycle: SubjectRevision,
    /// Exact operating model used to select the transition.
    pub model: SubjectRevision,
}

impl Validate for DeclarationBinding {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        for binding in [
            &self.role,
            &self.task_kind,
            &self.case_kind,
            &self.lifecycle,
            &self.model,
        ] {
            binding.validate()?;
        }
        Ok(())
    }
}

/// Exact Board case/assignment cut and independently current native coordinates.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CaseAuthorityCut {
    /// Protected program revision.
    pub program: SubjectRevision,
    /// Stable exact case identity.
    pub case: QualifiedRef,
    /// Current protected pre-revision, not the original adoption revision.
    pub pre_revision: String,
    /// Current business state in the owning lifecycle.
    pub state: String,
    /// Original assignment identity and current revision.
    pub assignment: SubjectRevision,
    /// Assignment epoch, independently compared.
    pub assignment_epoch: String,
    /// Runtime-issued assignment binding to this same selected member.
    pub role_assignment: QualifiedRef,
    /// Exact adopted holder.
    pub holder: QualifiedRef,
    /// Exact native session identity.
    pub native_session: QualifiedRef,
    /// Independently current native generation.
    pub native_generation: QualifiedRef,
    /// Current native active grant, authenticated by Runtime rather than serde.
    pub grant: SubjectRevision,
    /// Active original E075 adoption, retaining its immutable adoption revision in original bytes.
    pub adoption: OriginalEvidence,
    /// Independently pinned open declarations.
    pub declarations: DeclarationBinding,
}

impl Validate for CaseAuthorityCut {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.program.validate()?;
        self.case.validate()?;
        text(&self.pre_revision)?;
        text(&self.state)?;
        self.assignment.validate()?;
        text(&self.assignment_epoch)?;
        self.role_assignment.validate()?;
        self.holder.validate()?;
        self.native_session.validate()?;
        self.native_generation.validate()?;
        self.grant.validate()?;
        self.adoption.validate()?;
        self.declarations.validate()
    }
}

/// Exact evidence inputs and clock record used for one immutable decision cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCut {
    /// Original evidence-cut identity and revision.
    pub identity: SubjectRevision,
    /// Ordered exact original evidence; order is retained rather than normalized by a reader.
    pub inputs: Vec<OriginalEvidence>,
    /// Qualified source-clock reading and its original owner record.
    pub clock: OriginalEvidence,
}

impl Validate for EvidenceCut {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.identity.validate()?;
        if self.inputs.len() > 256 {
            return Err(ContractError::invalid(
                "evidence input count exceeds its bound",
            ));
        }
        let mut sources = std::collections::BTreeSet::new();
        for input in &self.inputs {
            input.validate()?;
            if !sources.insert(&input.source.subject) {
                return Err(ContractError::invalid("duplicate evidence source"));
            }
        }
        self.clock.validate()
    }
}
