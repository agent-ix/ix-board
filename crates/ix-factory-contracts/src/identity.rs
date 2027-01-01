// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Issuer-qualified references retain the complete kind/issuer/issued-ID tuple.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::{Validate, error::ContractError, text};

/// Unverified source identity. Equal labels from different issuers are different identities.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QualifiedRef {
    /// Owner-declared object kind.
    pub kind: String,
    /// Exact issuing authority identity.
    pub issuer: String,
    /// Identity assigned by that issuer.
    pub issued_id: String,
}

impl Validate for QualifiedRef {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        text(&self.kind)?;
        text(&self.issuer)?;
        text(&self.issued_id)
    }
}

/// An immutable revision coordinate remains separate from its subject identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SubjectRevision {
    /// Exact subject, never a bare display label.
    pub subject: QualifiedRef,
    /// Original revision in the subject owner's domain.
    pub revision: String,
}

impl Validate for SubjectRevision {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.subject.validate()?;
        text(&self.revision)
    }
}
