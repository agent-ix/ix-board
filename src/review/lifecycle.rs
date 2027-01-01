// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Authoritative M45/M46 transitions and protected writer (FR-1685, FR-1686).
//! Owner ports authenticate originals; representation and historical comments grant no authority.

pub mod clocks;
mod finding;
pub mod ports;
pub mod store;
mod transition;

use ix_factory_contracts::{identity::QualifiedRef, review::*, scope::OriginalEvidence};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

/// Stable machine-specific refusal, distinct from unavailable owner evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    UnknownEvidence,
    WrongScope,
    StaleRevision,
    Unauthorized,
    Conflict,
    Closed,
    ReviewClosed,
    ReviewAlreadyOpen,
    ReviewerNotIndependent,
    ReviewerNotQualified,
    NoLinkedTicket,
    NoCorrectionHead,
    OutcomeMismatch,
    MissingCarry,
    WrongPhase,
    IncompleteInventory,
    UnsettledCustody,
    InvalidDelta,
}
impl Refusal {
    /// Stable code for consumers; never branch on diagnostic prose.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnknownEvidence => "unknown_evidence",
            Self::WrongScope => "wrong_scope",
            Self::StaleRevision => "stale_revision",
            Self::Unauthorized => "unauthorized",
            Self::Conflict => "conflicting_originals",
            Self::Closed => "finding_closed",
            Self::ReviewClosed => "review_closed",
            Self::ReviewAlreadyOpen => "review_already_open",
            Self::ReviewerNotIndependent => "reviewer_not_independent",
            Self::ReviewerNotQualified => "reviewer_not_qualified",
            Self::NoLinkedTicket => "no_linked_ticket",
            Self::NoCorrectionHead => "no_correction_head",
            Self::OutcomeMismatch => "outcome_mismatch",
            Self::MissingCarry => "missing_carry",
            Self::WrongPhase => "wrong_phase",
            Self::IncompleteInventory => "incomplete_inventory",
            Self::UnsettledCustody => "unsettled_custody",
            Self::InvalidDelta => "invalid_delta",
        }
    }
    /// All stable codes.
    pub fn all() -> &'static [Self] {
        &[
            Self::UnknownEvidence,
            Self::WrongScope,
            Self::StaleRevision,
            Self::Unauthorized,
            Self::Conflict,
            Self::Closed,
            Self::ReviewClosed,
            Self::ReviewAlreadyOpen,
            Self::ReviewerNotIndependent,
            Self::ReviewerNotQualified,
            Self::NoLinkedTicket,
            Self::NoCorrectionHead,
            Self::OutcomeMismatch,
            Self::MissingCarry,
            Self::WrongPhase,
            Self::IncompleteInventory,
            Self::UnsettledCustody,
            Self::InvalidDelta,
        ]
    }
    /// Resolve a stable code.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::all().iter().copied().find(|r| r.as_str() == code)
    }
}
/// Persisted owner state. Complete originals are retained independently of projections.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Immutable original review scope.
    pub scope: ReviewScope,
    /// Protected local version.
    pub revision: u64,
    /// Review lifecycle phase.
    pub review_state: ReviewState,
    /// Bound independent reviewer and generation.
    pub reviewer: Option<Actor>,
    /// Original allocated attempt and complete receipt inventory.
    pub posting: Option<Posting>,
    /// Current verified subject for correction verification, preserving original pins.
    pub verification_subject: Option<Subject>,
    /// Canonical intake and projection of findings.
    pub findings: Vec<FindingRecord>,
    /// Whether original E191 was committed.
    pub recorded: bool,
    /// Original E196 receipt.
    pub supersession: Option<OriginalEvidence>,
    /// Whether the stored receipt is current-applicable.
    pub applicable: bool,
}
impl Record {
    /// Exact joined owner source. Round and local revision cannot alias another round's claims.
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    pub fn source(&self) -> ix_factory_contracts::identity::SubjectRevision {
        ix_factory_contracts::identity::SubjectRevision {
            subject: self.scope.review.clone(),
            revision: format!("{}/{}", self.scope.round, self.revision),
        }
    }
}
/// One stable finding and its immutable current proposal/verification.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingRecord {
    /// Original assertion.
    pub original: Finding,
    /// Exposed only after canonical full inventory agrees with original E191.
    pub exposed: bool,
    /// Current accepted phase.
    pub state: FindingState,
    /// Current E193 proposal, with previous versions retained in history.
    pub proposal: Option<Proposal>,
    /// Every superseded proposal.
    pub history: Vec<Proposal>,
    /// Immutable original E194 candidate and proposal version.
    pub verification: Option<(u64, String)>,
    /// Original verified terminal or StillOpen disposition.
    pub disposition: Option<Disposition>,
    /// Attributable lead reads; these do not change lifecycle state or age.
    pub receipts: Vec<OriginalEvidence>,
}
/// One original canonical event. Its payload uses the declared catalogue fields only.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "event", deny_unknown_fields)]
pub enum Publication {
    /// Original independent review after provider readback.
    E191 { body: ReviewRecorded },
    /// Original review supersession decision.
    E196 { body: ReviewSuperseded },
    /// Original stable finding intake.
    E192 { body: FindingOpened },
    /// Original attributed proposal intake.
    E193 { body: DispositionProposed },
    /// Original exact proposal/candidate verification request.
    E194 { body: VerificationRequested },
    /// Original independent reviewer disposition.
    E195 { body: FindingDisposed },
    /// Original authorized withdrawal after complete custody and carry checks.
    E420 { body: ReviewWithdrawn },
}
/// Selected operation, exact resulting owner state and original outbox.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// Accepted normalized table row, or qualified canonical intake operation.
    pub row: String,
    /// Complete next state.
    pub next: Record,
    /// Refusal rows may retain state while recording their declared refusal.
    pub refusal: Option<Refusal>,
    /// Exact canonical events newly committed, never foreign issuer events.
    pub events: Vec<Publication>,
    /// These accepted core rows authorize no provider effect directly.
    pub effects: Vec<QualifiedRef>,
    /// Original independently attributable evidence for this decision.
    pub evidence: Vec<OriginalEvidence>,
}
pub(crate) struct Qualified {
    pub(crate) facts: Facts,
    pub(crate) evidence: Vec<OriginalEvidence>,
}

#[cfg(test)]
mod tests;
