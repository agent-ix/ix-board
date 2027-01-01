// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! M74 exact candidate, authority, one-shot duty and publication custody contracts.
use super::Clock;
use crate::{
    identity::{QualifiedRef, SubjectRevision},
    protected_effect::{EffectBinding, NativeClaimRead, ProviderOutcome},
    scope::OriginalEvidence,
};
use serde::{Deserialize, Serialize};

/// The only release reasons accepted by standing authority, plus exact owner order.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    ProjectFinished,
    SecurityFix,
    OutsideBlocked,
    PackageOnly,
    OwnerOrdered,
}

/// Exact immutable repository/tag publication and prerequisite pin plan.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Exact repository identity.
    pub repository: QualifiedRef,
    /// Full immutable commit.
    pub commit: String,
    /// Exact version/tag, never a moving alias.
    pub tag: String,
    /// Earlier entry ordinals required before this entry.
    pub dependencies: Vec<usize>,
    /// Required package or listing publication channels.
    pub channels: Vec<QualifiedRef>,
    /// Exact dependent pin changes required before proceeding.
    pub pins: Vec<SubjectRevision>,
}

/// Protected frozen candidate; changing any term needs acceptance and authority again.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    /// Stable release identity and immutable candidate revision.
    pub revision: SubjectRevision,
    /// Exact finished project or containing early-release project.
    pub project: QualifiedRef,
    /// Exact declared reason.
    pub reason: Reason,
    /// Genuine scoped early-release ticket, when applicable.
    pub ticket: Option<QualifiedRef>,
    /// Original reason-specific proof, independently qualified.
    pub reason_evidence: Vec<OriginalEvidence>,
    /// Original author identities used for independence.
    pub authors: Vec<QualifiedRef>,
    /// One named release executor lane/principal.
    pub executor: QualifiedRef,
    /// Complete finite ordered publication plan.
    pub entries: Vec<Entry>,
}

/// One independently accepted delivery original bound to an exact candidate entry.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveredEntry {
    /// Exact repository, commit, tag, dependencies, channels and pins assessed.
    pub entry: Entry,
    /// Original merge, independent review and delivery/closure source binding.
    pub original: OriginalEvidence,
}

/// Exact original independent assessment and actual assessment acceptance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    /// Exact immutable candidate accepted.
    pub candidate: Candidate,
    /// Actual assessment authority principal.
    pub assessor: QualifiedRef,
    /// Required independently declared assessment method.
    pub method: SubjectRevision,
    /// Quoin evidence original.
    pub evidence: OriginalEvidence,
    /// Actual assessment authority acceptance, separate from the evidence.
    pub acceptance: OriginalEvidence,
    /// Independently accepted originals, one distinct binding per candidate entry.
    pub delivered: Vec<DeliveredEntry>,
}

/// Current authenticated release authority, never a KB rule or message observation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Authorization {
    /// Actual current delegated standing record at immutable revision.
    Standing {
        candidate: Candidate,
        record: SubjectRevision,
        issuer: QualifiedRef,
        evaluator: QualifiedRef,
        valid_until: Box<Clock>,
        reason_evidence: Vec<OriginalEvidence>,
    },
    /// Exact protected M23 decision and its original escalation binding.
    OwnerOrder {
        candidate: Candidate,
        owner: QualifiedRef,
        escalation: OriginalEvidence,
        decision: OriginalEvidence,
    },
}

/// Durable original claim and exact ordered release operation under M31.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dispatch {
    /// Exact immutable candidate.
    pub candidate: SubjectRevision,
    /// Current publication entry, or its exact pin operation.
    pub index: usize,
    /// Exact original provider operation binding.
    pub binding: EffectBinding,
    /// Durable original native claim readback, authoritative without E005.
    pub claim: NativeClaimRead,
    /// Original K31-3 timer; no local substitute.
    pub clock: Clock,
    /// Exact actual release execution lane/principal.
    pub executor: QualifiedRef,
    /// Latest tag readback used at dispatch.
    pub latest_tag: OriginalEvidence,
    /// Verified prerequisite pin/readback originals.
    pub prerequisite_pins: Vec<OriginalEvidence>,
}

/// Qualified original provider settlement/readback for one exact operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderReceipt {
    /// Exact original protected dispatch.
    pub dispatch: Dispatch,
    /// Exact repository/commit/tag tuple observed at the provider.
    pub entry: Entry,
    /// Original effect result, distinguishing absent/applied/unknown.
    pub outcome: ProviderOutcome,
    /// Required channel provider readbacks.
    pub channels: Vec<OriginalEvidence>,
    /// Settled exact dependent pin operations.
    pub pins: Vec<OriginalEvidence>,
    /// Original independent provider truth.
    pub original: OriginalEvidence,
    /// Actual independent observer, distinct from author/executor.
    pub observer: QualifiedRef,
}

/// Exact source-owned absent/order/request lookup and qualified genuine-ticket route.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionRoute {
    /// Exact immutable candidate.
    pub candidate: SubjectRevision,
    /// Genuine reason ticket that owns the decision route.
    pub ticket: QualifiedRef,
    /// Original positive complete-source absence proof for this exact order.
    pub absence: OriginalEvidence,
    /// Actual declared authorized M23 route.
    pub route: SubjectRevision,
    /// Original one-shot request identity reserved before any call.
    pub request: QualifiedRef,
}

/// Original protected one-shot request, retained across candidate replacement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DutyRequest {
    /// Stable original key.
    pub key: QualifiedRef,
    /// Original protected opening occurrence.
    pub opening: OriginalEvidence,
    /// Original immutable opening candidate and complete terms.
    pub candidate: Candidate,
    /// Source-declared deadline, unset holds only the duty.
    pub deadline: Option<Clock>,
}

/// Actual M68 admission/settlement under the original one-shot request key.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Duty {
    /// Exact original immutable request.
    pub request: DutyRequest,
    /// Actual independently captured admission/duty instance.
    pub instance: SubjectRevision,
    /// Original admitted deadline pin.
    pub deadline: Clock,
    /// Actual original M68 admission.
    pub admission: OriginalEvidence,
    /// Exact original accepted terminal outcome.
    pub terminal: Option<OriginalEvidence>,
    /// Independent acceptance/waiver and custody acknowledgement.
    pub settlement: Option<OriginalEvidence>,
}

/// Exact independently verified hold clearance before authorized continuation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Resume {
    /// Exact immutable current candidate.
    pub candidate: SubjectRevision,
    /// Original retained hold being cleared.
    pub hold: OriginalEvidence,
    /// Actual source-owned clearance and settled-custody readback.
    pub clearance: OriginalEvidence,
}

/// Positive complete provider/owner proof of no publication or unsettled write.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Absence {
    /// Exact original candidate.
    pub candidate: SubjectRevision,
    /// Complete ordered provider scope whose absence was verified.
    pub entries: Vec<Entry>,
    /// Actual complete-source negative readback and coverage.
    pub original: OriginalEvidence,
}

/// Release owner phases.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Open,
    GatheringEvidence,
    Accepted,
    Held,
    Authorized,
    Publishing,
    Published,
    Confirmed,
    Withdrawn,
}

/// Complete durable release custody and append-only published prefix.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Current immutable candidate.
    pub candidate: Candidate,
    /// Current phase.
    pub state: State,
    /// Exact current independently accepted assessment.
    pub assessment: Option<Assessment>,
    /// Exact current qualified authority.
    pub authorization: Option<Authorization>,
    /// Sole original unresolved dispatch.
    pub dispatch: Option<Dispatch>,
    /// Append-only exact publication/pin readbacks.
    pub publications: Vec<ProviderReceipt>,
    /// Independent final confirmations.
    pub confirmations: Vec<ProviderReceipt>,
    /// One original decision request per immutable candidate.
    pub decisions: Vec<DecisionRoute>,
    /// Original one-shot request with opening terms.
    pub duty_request: DutyRequest,
    /// Exact M68 original disposition, absent is a named duty hold.
    pub duty: Option<Duty>,
    /// Attributable retained hold and missing-owner evidence.
    pub hold: Option<OriginalEvidence>,
    /// Original independently confirmable terminal outcome.
    pub terminal: Option<OriginalEvidence>,
    /// Original external facts retained without adopted issuer authority.
    pub observations: Vec<OriginalEvidence>,
}

/// M74 operations; original foreign evidence comes only through its owning port.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Open {
        candidate: Candidate,
        duty: Box<DutyRequest>,
    },
    Freeze {
        candidate: Candidate,
    },
    ObserveSource,
    Assess,
    Hold,
    Authorize,
    RequestOrder,
    ObserveClaim,
    ObserveDispatch,
    ObservePublication,
    Uncertain,
    Reconcile,
    Refused,
    Confirm,
    Withdraw,
    ObservePlugin,
    ObservePins,
    ReadDuty,
}
