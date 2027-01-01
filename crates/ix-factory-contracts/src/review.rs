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
    pub carried: BTreeSet<QualifiedRef>,
}
/// Current owner facts, each authenticated independently by the consuming adapter.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Facts {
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
    /// Original immutable proposal.
    pub proposal: Option<Proposal>,
    /// Exact verification head independently read from M35/M43.
    pub head: Option<String>,
    /// M36 test evidence, explicit empty is valid only for non-fix.
    pub tests: Option<Vec<OriginalEvidence>>,
    /// Reviewer attests governing rule unchanged.
    pub rule_unchanged: Option<bool>,
    /// Exact prior review is durably Resolved.
    pub prior_resolved: Option<bool>,
    /// Exact original E194 covers correction's affected findings.
    pub correction: Option<OriginalEvidence>,
    /// Positively settled or absent original posting custody.
    pub custody: Option<Custody>,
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
}
impl Validate for Command {
    #[implements("FR-1685-AC-2", "FR-1686-AC-4")]
    fn validate(&self) -> Result<(), ContractError> {
        self.id.validate()?;
        self.scope.validate()?;
        self.original.validate()?;
        if let Some(id) = &self.finding {
            id.validate()?;
        }
        Ok(())
    }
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
