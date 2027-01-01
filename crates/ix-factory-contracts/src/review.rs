// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Strict M45/M46 original records. Decoding never authenticates their issuer.

use crate::{
    Validate,
    error::ContractError,
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
    text,
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Immutable complete reviewed member, including its freeze and test evidence.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// Original member identity/revision.
    pub candidate: SubjectRevision,
    /// Exact Git content head.
    pub head: String,
    /// Original freeze.
    pub freeze: OriginalEvidence,
    /// Exact scoped test evidence.
    pub tests: Vec<OriginalEvidence>,
}
/// Full single or batch subject. The anchor never substitutes for members.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    /// Immutable subject/membership revision.
    pub revision: SubjectRevision,
    /// Explicit wire anchor, one of the member heads.
    pub anchor: String,
    /// Complete ordered member set.
    pub members: Vec<Member>,
}
impl Validate for Subject {
    #[implements("FR-1685-AC-1")]
    fn validate(&self) -> Result<(), ContractError> {
        self.revision.validate()?;
        if self.members.is_empty() || self.members.len() > 256 {
            return Err(ContractError::invalid("invalid complete subject size"));
        }
        let mut ids = BTreeSet::new();
        for m in &self.members {
            m.candidate.validate()?;
            m.freeze.validate()?;
            if !head(&m.head) || !ids.insert(&m.candidate.subject) {
                return Err(ContractError::invalid(
                    "invalid or duplicate subject member",
                ));
            }
            for test in &m.tests {
                test.validate()?;
            }
        }
        if !self.members.iter().any(|m| m.head == self.anchor) {
            return Err(ContractError::invalid(
                "anchor is not a reviewed member head",
            ));
        }
        Ok(())
    }
}
/// Full lowercase Git object identity.
pub fn head(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// Immutable coordinates shared by all records of one review round.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewScope {
    /// Review identity, independent of SR display numbering.
    pub review: QualifiedRef,
    /// Original round.
    pub round: u64,
    /// Exact case revision.
    pub case: SubjectRevision,
    /// Exact current assignment declaration.
    pub assignment: SubjectRevision,
    /// Assignment custody epoch.
    pub epoch: String,
    /// Complete subject pins.
    pub subject: Subject,
    /// Governing M02 revision.
    pub design: SubjectRevision,
    /// Work author.
    pub author: QualifiedRef,
    /// Case lead.
    pub lead: QualifiedRef,
    /// Required approved M70 methods.
    pub methods: BTreeSet<String>,
    /// Approved prior review reference in the immutable protected request for a delta.
    pub prior: Option<SubjectRevision>,
}
impl Validate for ReviewScope {
    #[implements("FR-1685-AC-1")]
    fn validate(&self) -> Result<(), ContractError> {
        self.review.validate()?;
        self.case.validate()?;
        self.assignment.validate()?;
        self.subject.validate()?;
        self.design.validate()?;
        self.author.validate()?;
        self.lead.validate()?;
        text(&self.epoch)?;
        if self.round == 0 || self.methods.is_empty() {
            return Err(ContractError::invalid("missing round or methods"));
        }
        for m in &self.methods {
            text(m)?;
        }
        if let Some(prior) = &self.prior {
            prior.validate()?;
        }
        Ok(())
    }
}
/// Accepted M45 vocabulary.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ReviewState {
    Requested,
    Assigned,
    Examining,
    Recording,
    FindingsOpen,
    Interrupted,
    Resolved,
    Superseded,
    Withdrawn,
}
impl ReviewState {
    /// Whether fresh operating input may change this record.
    pub fn terminal(self) -> bool {
        matches!(self, Self::Resolved | Self::Superseded | Self::Withdrawn)
    }
}
/// Accepted M46 vocabulary. A read receipt is not a state.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum FindingState {
    Open,
    FixProposed,
    RejectionProposed,
    DeferralProposed,
    NoChangeProposed,
    AwaitingVerification,
    StillOpen,
    Fixed,
    Rejected,
    Deferred,
    AcceptedNoChange,
    Superseded,
}
impl FindingState {
    /// Terminal dispositions are immutable.
    pub fn terminal(self) -> bool {
        matches!(
            self,
            Self::Fixed
                | Self::Rejected
                | Self::Deferred
                | Self::AcceptedNoChange
                | Self::Superseded
        )
    }
}
/// Canonical proposal/disposition pairing.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Fix,
    Reject,
    Defer,
    NoChange,
}
/// Canonical E195 result.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Fixed,
    Rejected,
    Deferred,
    AcceptedNoChange,
    StillOpen,
}
/// Qualified native child observation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum NativePhase {
    Reserved,
    Started,
    Lost,
    Interrupted,
}
/// Original M31/Linear observation, not a new dispatch request.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PostingDisposition {
    DispatchObserved,
    AttemptRecovered,
    FinalRefused,
    Uncertain,
    ReconciledAbsent,
    ReconciliationPending,
    RecordedCurrent,
    RecordedStale,
}
/// Independent M31 custody fact.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Custody {
    Absent,
    Settled,
    Unresolved,
}
/// Exact independently authenticated retirement source class.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum RetirementKind {
    SubjectInvalidation,
    DesignInvalidation,
    Supersession,
    Withdrawal,
}
/// Capability resolved by the actual current assignment authority.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    /// Authenticated principal.
    pub principal: QualifiedRef,
    /// Exact original assignment.
    pub assignment: SubjectRevision,
    /// Current custody epoch.
    pub epoch: String,
    /// Runtime-bound generation.
    pub generation: QualifiedRef,
    /// Declared capabilities, never inferred from role names.
    pub capabilities: BTreeSet<String>,
}
/// Stable original finding assertion.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// Canonical E192 stable identity.
    pub id: QualifiedRef,
    /// Original member and reviewed head.
    pub member: Member,
    /// Independent author of this assertion.
    pub author: QualifiedRef,
    /// Original severity; it grants no disposition shortcut.
    pub severity: String,
    /// Attributable supporting originals.
    pub evidence: Vec<OriginalEvidence>,
}
/// Current immutable E193 proposal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    /// Monotonically advancing proposal revision.
    pub revision: u64,
    /// Canonical variant.
    pub kind: ProposalKind,
    /// Authenticated proposer.
    pub proposer: QualifiedRef,
    /// Attributable written reason.
    pub reason: String,
    /// Exact original supporting evidence.
    pub evidence: Vec<OriginalEvidence>,
    /// Verified M01/Linear linked-work intake, required for defer.
    pub linked_work: Option<OriginalEvidence>,
}
/// Original allocated M31 operation and attributable provider record.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Posting {
    /// Exact immutable original scope, including attempted full subject.
    pub scope: ReviewScope,
    /// Original reviewer generation.
    pub generation: QualifiedRef,
    /// Original M31 intent, stable key and attempt.
    pub intent: SubjectRevision,
    /// Original key, never reallocated during recovery.
    pub key: QualifiedRef,
    /// Original allocated attempt.
    pub attempt: QualifiedRef,
    /// Exact original operation identity, distinct from its allocated attempt.
    pub operation: QualifiedRef,
    /// Attributable same-attempt source discriminator.
    pub disposition: PostingDisposition,
    /// M31 custody readback.
    pub custody: Custody,
    /// Original independent reviewer represented by E191 author.
    pub reviewer: QualifiedRef,
    /// Exact declared method.
    pub method: String,
    /// Original independently fetched Linear record, when stored.
    pub record: Option<OriginalEvidence>,
    /// Attributable original dispatch/effect evidence; an allocation alone is not dispatch.
    pub dispatch: Option<OriginalEvidence>,
    /// Complete original intake inventory, explicitly empty when clean.
    pub findings: Vec<Finding>,
    /// Whether the original provider/intake inventory was read in full.
    pub complete: bool,
}
/// Current complete M46 projection, independently read by M45.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    /// Complete set attestation; a partial list cannot settle a review.
    pub complete: bool,
    /// Original IDs and current dispositions; None remains active.
    pub findings: Vec<(QualifiedRef, Option<Disposition>)>,
    /// Each original nonterminal finding's durable successor/discharge.
    pub carried: Vec<FindingCarry>,
}
/// Independent prior-review readback for the protected delta request.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PriorReview {
    /// Exact approved original review revision.
    pub review: SubjectRevision,
    /// Immutable prior terminal phase.
    pub state: ReviewState,
    /// Governing revision actually reviewed.
    pub design: SubjectRevision,
}
/// Current owner facts, each authenticated independently by the consuming adapter.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Facts {
    /// Applicable method/depth result independently read from M70.
    pub methods: Option<BTreeSet<String>>,
    /// Current independently qualified actor.
    pub actor: Option<Actor>,
    /// Current complete subject, including changed membership with unchanged anchor.
    pub subject: Option<Subject>,
    /// Exact current M02 revision.
    pub design: Option<SubjectRevision>,
    /// Original native reservation/start/outcome.
    pub native: Option<NativePhase>,
    /// Independently qualified original posting readback.
    pub posting: Option<Posting>,
    /// Complete M46 projection.
    pub inventory: Option<Inventory>,
    /// Original authorized supersession/withdrawal or design retirement.
    pub retirement: Option<OriginalEvidence>,
    /// Closed discriminator prevents an E196 from masquerading as E420 or design evidence.
    pub retirement_kind: Option<RetirementKind>,
    /// Exact original replacement/withdrawal arm for a new E196 decision.
    pub supersession_disposition: Option<Supersession>,
    /// Original immutable proposal.
    pub proposal: Option<Proposal>,
    /// Exact verification head independently read from M35/M43.
    pub head: Option<String>,
    /// M36 test evidence, explicit empty is valid only for non-fix.
    pub tests: Option<Vec<OriginalEvidence>>,
    /// Exact head against which the independent M36/policy test readback was issued.
    pub test_head: Option<String>,
    /// Reviewer attests governing rule unchanged.
    pub rule_unchanged: Option<bool>,
    /// Exact prior review is durably Resolved.
    pub prior: Option<PriorReview>,
    /// Exact original E194 covers correction's affected findings.
    pub correction: Option<OriginalEvidence>,
    /// Positively settled or absent original posting custody.
    pub custody: Option<Custody>,
    /// Unknown versus positively absent versus independently read linked-work intake.
    pub linked_work: Option<Option<OriginalEvidence>>,
}
/// Owner whose authentication is required for a factual cut.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum Source {
    Assignment,
    Native,
    Subject,
    Design,
    Posting,
    Inventory,
    Retirement,
    Proposal,
    Candidate,
    Tests,
    LinkedWork,
    Duty,
    PriorReview,
    Methods,
}
/// One attributed original fact, not a grant from its decoder.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFact {
    /// Independently owned fact kind.
    pub owner: Source,
    /// Original source bytes whose decoder establishes the named facts.
    pub original: OriginalEvidence,
}
/// Current immutable evidence cut from owner adapters.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Readback {
    /// Exact review scope being read.
    pub scope: ReviewScope,
    /// Exact protected local before revision.
    pub revision: u64,
    /// Qualified factual values; each populated field needs its owner source.
    pub facts: Facts,
    /// Attributable original source records.
    pub sources: Vec<SourceFact>,
}
/// Canonical operating input; transport cannot select a normalized row.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    OpenFinding { assertion: Finding },
    Admit { delta: bool },
    Assign,
    Start,
    ObservePosting,
    AcceptReview,
    Findings,
    MoveHead,
    Retire { design: bool },
    ApplySupersession,
    Withdraw,
    NativeEnded { interrupted: bool },
    Propose { proposal: Proposal },
    RequestVerification,
    Dispose { outcome: Disposition },
    Carry { withdrawal: bool },
    ReadReceipt,
}
/// Immutable original command identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    /// Original canonical request identity.
    pub id: QualifiedRef,
    /// Full exact original scope.
    pub scope: ReviewScope,
    /// Protected expected before revision.
    pub revision: u64,
    /// Target finding; absent for M45.
    pub finding: Option<QualifiedRef>,
    /// Authenticated original action.
    pub action: Action,
    /// Original source input retained through replay.
    pub original: OriginalEvidence,
    /// Original producer occurrence time; preserved through recovery and replay.
    pub occurred_at: String,
}
impl Validate for Command {
    #[implements("FR-1685-AC-2", "FR-1686-AC-4")]
    fn validate(&self) -> Result<(), ContractError> {
        self.id.validate()?;
        self.scope.validate()?;
        self.original.validate()?;
        text(&self.occurred_at)?;
        if let Some(id) = &self.finding {
            id.validate()?;
        }
        match &self.action {
            Action::OpenFinding { assertion } => assertion.validate()?,
            Action::Propose { proposal } => proposal.validate()?,
            _ => {}
        }
        Ok(())
    }
}
impl Validate for Finding {
    fn validate(&self) -> Result<(), ContractError> {
        self.id.validate()?;
        self.author.validate()?;
        self.member.candidate.validate()?;
        self.member.freeze.validate()?;
        text(&self.severity)?;
        if !head(&self.member.head) || self.evidence.is_empty() {
            return Err(ContractError::invalid(
                "finding lacks exact head or evidence",
            ));
        }
        for original in self.evidence.iter().chain(&self.member.tests) {
            original.validate()?;
        }
        Ok(())
    }
}
impl Validate for Proposal {
    fn validate(&self) -> Result<(), ContractError> {
        self.proposer.validate()?;
        if self.revision == 0
            || self.evidence.is_empty()
            || (self.kind != ProposalKind::Fix && self.reason.trim().is_empty())
        {
            return Err(ContractError::invalid(
                "proposal lacks revision, reason or supporting evidence",
            ));
        }
        for original in self.evidence.iter().chain(&self.linked_work) {
            original.validate()?;
        }
        Ok(())
    }
}

/// Normalized catalogue GitCommit value.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GitCommit {
    pub hash: String,
}
/// Normalized catalogue ReviewMethod value.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewMethod {
    pub name: String,
}
/// Closed E196 disposition; source evidence stays on the owner decision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Supersession {
    Replaced { head: GitCommit },
    Withdrawn { reason: String },
}
/// Canonical E191 v1 body, shared by the writer and strict reader.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewRecorded {
    pub occurred_at: String,
    pub review: QualifiedRef,
    pub exact_head: GitCommit,
    pub method: ReviewMethod,
    pub author: QualifiedRef,
    pub record_id: OriginalEvidence,
}
/// Canonical E196 v1 body, shared by the writer and strict reader.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSuperseded {
    pub occurred_at: String,
    pub review: QualifiedRef,
    pub disposition: Supersession,
}
/// Canonical E192 v1 body.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingOpened {
    pub occurred_at: String,
    pub review: QualifiedRef,
    pub finding: Finding,
    pub evidence: Vec<OriginalEvidence>,
    pub severity: FindingSeverity,
}
/// Attributable original severity value; no severity grants verification permission.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingSeverity {
    pub level: String,
}
/// Canonical E193 v1 body.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DispositionProposed {
    pub occurred_at: String,
    pub finding: Finding,
    pub proposed_result: Proposal,
    pub supporting_evidence: Vec<OriginalEvidence>,
}
/// Canonical E194 v1 body.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationRequested {
    pub occurred_at: String,
    pub finding: Finding,
    pub correction_head: GitCommit,
    pub targeted_tests: Vec<OriginalEvidence>,
}
/// Normalized catalogue disposition value.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingDisposition {
    pub result: Disposition,
}
/// Canonical E195 v1 body.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingDisposed {
    pub occurred_at: String,
    pub finding: Finding,
    pub outcome: FindingDisposition,
    pub evidence: Vec<OriginalEvidence>,
    pub applicable_head: GitCommit,
}
/// Exact original carry evidence for one stable finding.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FindingCarry {
    pub finding: QualifiedRef,
    pub original: OriginalEvidence,
}
/// Canonical E420 v1 body.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewWithdrawn {
    pub occurred_at: String,
    pub review: QualifiedRef,
    pub cause: OriginalEvidence,
    pub open_findings: Vec<Finding>,
    pub carry_forward: Vec<FindingCarry>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-1685-AC-1", "FR-1686-AC-4")]
    fn review_contract_rejects_unknown_fields_and_retired_state() {
        assert!(serde_json::from_str::<Facts>(r#"{"made_up":true}"#).is_err());
        assert!(serde_json::from_str::<FindingState>(r#""Acknowledged""#).is_err());
        assert!(serde_json::from_str::<Action>(r#"{"kind":"assign","row":"M45-T001"}"#).is_err());
        assert!(head(&"a".repeat(40)));
        assert!(!head(&"A".repeat(40)));
    }
}
