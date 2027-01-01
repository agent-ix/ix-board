// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Exact profile, clock and original-key references for Board duties.

use serde::{Deserialize, Serialize};

use super::forecast::ClockInstant;
use crate::identity::{QualifiedRef, SubjectRevision};

/// Source profile used to verify a principal's original lifecycle.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Principal {
    /// Runtime owns the exact independent session and lifecycle proof.
    Runtime {
        /// Actual authenticated principal.
        holder: QualifiedRef,
        /// Exact owner-qualified Runtime session instance.
        session: SubjectRevision,
        /// Independently verified assignment.
        assignment: SubjectRevision,
        /// Applicable seats and epochs at the pinned owner grant.
        binding: SubjectRevision,
    },
    /// The declared service owner has an actual instance and lifecycle generation.
    Service {
        /// Actual authenticated service principal.
        holder: QualifiedRef,
        /// Exact service instance and generation.
        instance: SubjectRevision,
        /// Positive owner-issued autonomous/no-assignment proof.
        autonomy: SubjectRevision,
    },
}
impl Principal {
    /// The exact independently authenticated actor.
    pub fn holder(&self) -> &QualifiedRef {
        match self {
            Self::Runtime { holder, .. } | Self::Service { holder, .. } => holder,
        }
    }
}

/// Pinned role, work definition, case and receiving contract.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DutyDefinition {
    /// Current original role declaration.
    pub role: SubjectRevision,
    /// Exact task definition revision.
    pub task: SubjectRevision,
    /// Governing duty case and revision.
    pub case: SubjectRevision,
    /// Declaration owned by the principal lifecycle issuer.
    pub principal_profile: SubjectRevision,
    /// Independently authorized accepting profile.
    pub receiver: SubjectRevision,
    /// Required artifact profile.
    pub artifact: SubjectRevision,
}

/// Original M70 plan and agreed-method scope. Aliases do not alter these pins.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgreedMethod {
    /// Governing plan and exact original revision.
    pub plan: SubjectRevision,
    /// Original E281 agreement record/revision.
    pub agreement: SubjectRevision,
    /// Exact independently verified required method and definition revision.
    pub method: SubjectRevision,
}

/// Immutable original-key terms of the one-shot receiving contract.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Protected requesting owner.
    pub owner: QualifiedRef,
    /// Permanent key issued by that owner.
    pub key: String,
    /// The exact protected original request and revision.
    pub original: SubjectRevision,
    /// Original application, release opening or assessment initiation.
    pub origin: SubjectRevision,
    /// Separately approved scope and purpose.
    pub purpose: SubjectRevision,
    /// Owner-defined role/case/artifact responsibilities.
    pub definition: DutyDefinition,
    /// Original deadline, in the scope's actual clock domain.
    pub deadline: ClockInstant,
    /// The independently approved deadline policy.
    pub deadline_policy: SubjectRevision,
    /// Original clock identity and arming basis.
    pub clock: SubjectRevision,
    /// Independently qualified M70 scope if selected by the owning request kind.
    pub method: Option<AgreedMethod>,
}
