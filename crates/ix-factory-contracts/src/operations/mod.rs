// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Unverified M57/M64/M74 owner records. Owning adapters authenticate every original.

pub mod cadence;
pub mod measurement;
pub mod release;

use crate::{
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Machine whose protected owner record is addressed.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Machine {
    Cadence,
    Measurement,
    Release,
}

/// Capability resolved by the owning authority, independently of display labels.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    DeclareJob,
    ControlJob,
    Schedule,
    Work,
    Supervise,
    NativeHandle,
    DeclareSeries,
    Collect,
    PublishMeasurement,
    MeasurementClock,
    OpenRelease,
    FreezeRelease,
    AssessRelease,
    AuthorizeRelease,
    PublishRelease,
    ObserveRelease,
    WithdrawRelease,
}

/// Actual governing authority pins; absence of assignment is positively evidenced.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AuthorityBasis {
    /// Exact workflow definition, case and native generation.
    Workflow {
        /// Existing shared M12/M28 authority cut, including all independent definition pins.
        current: Box<crate::scope::CaseAuthorityCut>,
    },
    /// Autonomous native producer declaration and exact positive no-assignment proof.
    Native {
        declaration: SubjectRevision,
        no_assignment: Box<OriginalEvidence>,
    },
}

/// Current source-owned capability, authenticated rather than accepted from a command.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Authority {
    /// Actual authenticated principal.
    pub principal: QualifiedRef,
    /// Exact governed subject.
    pub subject: QualifiedRef,
    /// Owning record revision at the read cut.
    pub revision: u64,
    /// Independently resolved capabilities.
    pub capabilities: BTreeSet<Capability>,
    /// Immutable authority basis.
    pub basis: AuthorityBasis,
}

/// Original policy-pinned clock reading; values never cross domains implicitly.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    /// Owning native clock instance.
    pub owner: QualifiedRef,
    /// Original time domain.
    pub domain: String,
    /// Stable timer identity and generation.
    pub instance: SubjectRevision,
    /// Original duration/absolute-deadline policy.
    pub policy: SubjectRevision,
    /// Original arming cause.
    pub arming: QualifiedRef,
    /// Absolute original deadline in this domain.
    pub deadline: u64,
    /// Actual owner observation in the same domain.
    pub observed: u64,
}

/// Typed command payload. A decoded payload has no source or effect authority.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "machine",
    content = "operation",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Action {
    Cadence(Box<cadence::Action>),
    Measurement(Box<measurement::Action>),
    Release(Box<release::Action>),
}

/// One immutable original command against an expected owner revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    /// Issuer-qualified original occurrence key.
    pub id: QualifiedRef,
    /// Exact machine subject.
    pub subject: QualifiedRef,
    /// Expected current owner revision, zero before creation.
    pub revision: u64,
    /// Authenticated current input/handling principal; original producers retain their own bytes.
    pub actor: QualifiedRef,
    /// Compiled accepted artifact digest.
    pub model: String,
    /// Actual original source bytes and revision.
    pub original: OriginalEvidence,
    /// Operation and its unverified input data.
    pub action: Action,
}

/// Current native handling request for one already captured source-write operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Recovery {
    /// Stable current handling occurrence.
    pub id: QualifiedRef,
    /// Original source operation; never allocate an alternate native pend.
    pub operation: QualifiedRef,
    /// Exact original owner subject.
    pub subject: QualifiedRef,
    /// Actual current native handling principal, distinct from the originating workflow actor.
    pub handler: QualifiedRef,
    /// Authenticated original handling request, containing no credential material.
    pub original: OriginalEvidence,
}

/// One owner-authenticated observation. Every variant has a distinct source contract.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Fact {
    Authority(Box<Authority>),
    Clock(Box<Clock>),
    Job(Box<cadence::Declaration>),
    Due(Box<cadence::DueEvaluation>),
    Run(Box<cadence::Run>),
    Completion(Box<cadence::Completion>),
    Supervisor(Box<cadence::Loss>),
    Deferral(Box<cadence::Deferral>),
    Series(Box<measurement::Declaration>),
    Sample(Box<measurement::Sample>),
    MeasurementClaim(Box<measurement::Claim>),
    MeasurementTarget(Box<measurement::TargetReceipt>),
    MeasurementSlot(Box<measurement::TargetSlot>),
    Journal(Box<measurement::JournalReceipt>),
    Candidate(Box<release::Candidate>),
    Assessment(Box<release::Assessment>),
    ReleaseAuthority(Box<release::Authorization>),
    ReleaseClaim(Box<release::Dispatch>),
    ReleaseProvider(Box<release::ProviderReceipt>),
    DecisionRoute(Box<release::DecisionRoute>),
    Duty(Box<release::Duty>),
    ReleaseResume(Box<release::Resume>),
    ReleaseAbsence(Box<release::Absence>),
}

/// Original bytes independently authenticated against their typed decoded fact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// Actual original source identity and bytes.
    pub original: OriginalEvidence,
    /// Source-decoded value; decoder/issuer qualification belongs to the port.
    pub fact: Fact,
}

/// Exact immutable owner cut for this command; missing facts remain unknown.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Readback {
    /// Exact command whose source lookup was performed.
    pub command: QualifiedRef,
    /// Exact governed subject.
    pub subject: QualifiedRef,
    /// Expected owner revision compared by the read.
    pub revision: u64,
    /// Independently attributable originals.
    pub observations: Vec<Observation>,
}

/// Closed original owner state stored by every writer and reader.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "machine",
    content = "record",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Record {
    Cadence(Box<cadence::Record>),
    Measurement(Box<measurement::Record>),
    Release(Box<release::Record>),
}

/// Attributable original publication committed with its owner disposition.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Publication {
    /// Issuer-qualified original publication identity.
    pub id: QualifiedRef,
    /// Canonical event kind or unnumbered protected owner request.
    pub kind: String,
    /// Exact original causation.
    pub cause: QualifiedRef,
    /// Exact governed subject.
    pub subject: QualifiedRef,
    /// Complete committed typed owner record.
    pub record: Record,
}

/// Permitted downstream request; only its owning protected adapter may dispatch it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    PublishMeasurement {
        attempt: measurement::Attempt,
    },
    JournalMeasurement {
        attempt: measurement::Attempt,
    },
    ReleaseOperation {
        candidate: release::Candidate,
        index: usize,
    },
    Reconcile {
        attempt: QualifiedRef,
    },
    OwnerDecision {
        route: release::DecisionRoute,
    },
    ReleaseDuty {
        request: release::DutyRequest,
    },
    SettleDuty {
        request: release::DutyRequest,
        terminal: QualifiedRef,
    },
    Divergence {
        original: OriginalEvidence,
    },
}

/// Stable refusal catalog; diagnostic prose is never a discriminant.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    UnknownEvidence,
    Unauthorized,
    WrongScope,
    InvalidDeclaration,
    DuplicateJob,
    AlreadyClaimed,
    StaleRun,
    StaleRevision,
    Conflict,
    WrongPhase,
    MissingReceipt,
    UnsettledCustody,
    IncompleteCoverage,
    WrongCandidate,
    NotIndependent,
    Terminal,
}
impl Refusal {
    /// Stable wire code; diagnostic wording is independent of this catalog.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnknownEvidence => "unknown_evidence",
            Self::Unauthorized => "unauthorized",
            Self::WrongScope => "wrong_scope",
            Self::InvalidDeclaration => "invalid_declaration",
            Self::DuplicateJob => "duplicate_job",
            Self::AlreadyClaimed => "already_claimed",
            Self::StaleRun => "stale_run",
            Self::StaleRevision => "stale_revision",
            Self::Conflict => "conflicting_originals",
            Self::WrongPhase => "wrong_phase",
            Self::MissingReceipt => "missing_receipt",
            Self::UnsettledCustody => "unsettled_custody",
            Self::IncompleteCoverage => "incomplete_coverage",
            Self::WrongCandidate => "wrong_candidate",
            Self::NotIndependent => "not_independent",
            Self::Terminal => "terminal",
        }
    }
    /// Every stable refusal code.
    pub fn all() -> &'static [Self] {
        &[
            Self::UnknownEvidence,
            Self::Unauthorized,
            Self::WrongScope,
            Self::InvalidDeclaration,
            Self::DuplicateJob,
            Self::AlreadyClaimed,
            Self::StaleRun,
            Self::StaleRevision,
            Self::Conflict,
            Self::WrongPhase,
            Self::MissingReceipt,
            Self::UnsettledCustody,
            Self::IncompleteCoverage,
            Self::WrongCandidate,
            Self::NotIndependent,
            Self::Terminal,
        ]
    }
    /// Decode an exact known wire code.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::all()
            .iter()
            .copied()
            .find(|value| value.as_str() == code)
    }
}

/// Exact owner disposition retained for replay, including effect/outbox identities.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    /// Original accepted decision row (before normalized alternatives).
    pub row: String,
    /// Current accepted artifact digest.
    pub model: String,
    /// Revision after this decision.
    pub revision: u64,
    /// Resulting complete owner state.
    pub next: Option<Record>,
    /// Declared refusal, if any.
    pub refusal: Option<Refusal>,
    /// Exact original fact publications.
    pub publications: Vec<Publication>,
    /// Exact permitted downstream requests, never invocation permission.
    pub effects: Vec<Effect>,
    /// Authenticated source originals used by this decision.
    pub evidence: Vec<OriginalEvidence>,
}
