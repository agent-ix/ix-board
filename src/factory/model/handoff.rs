// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stable identities, declarations and observations for named factory handoffs.

use serde::{Deserialize, Serialize};

use super::{
    CaseId, CommitId, EnvironmentId, ProgramId, PullRequestRef, Ticket, Timestamp, WaveId,
};

/// A stable output within the producing change and enclosing program.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OutputId {
    /// The producing change, or an explicit external producer.
    pub provider: String,
    /// The stable name of the artifact or observation.
    pub output: String,
}

impl std::fmt::Display for OutputId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.provider, self.output)
    }
}

/// The lifecycle subject of an operation. A member keeps its ticket identity when rebatchable.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationSubject {
    /// The change lifecycle governs the ticket.
    #[default]
    Change,
    /// A transition of a batch admits this ticket.
    BatchMember,
}

impl OperationSubject {
    pub(crate) fn is_change(&self) -> bool {
        *self == Self::Change
    }
}

/// The exact transition to which a handoff binds.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    /// The change that makes the move.
    pub change: String,
    /// The governing subject, omitted for change-only legacy records.
    #[serde(default, skip_serializing_if = "OperationSubject::is_change")]
    pub subject: OperationSubject,
    /// The state it leaves.
    pub from: String,
    /// The operation from the existing lifecycle.
    pub operation: String,
    /// The state it reaches.
    pub to: String,
}

impl std::fmt::Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {}{} ({} → {})",
            self.change,
            if self.subject.is_change() {
                ""
            } else {
                "batch member "
            },
            self.operation,
            self.from,
            self.to
        )
    }
}

/// The exact scope of a named input and its kind.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Scope {
    /// An agreed version of an interface.
    AgreedInterface {
        /// The contract revision the decision approves.
        contract: String,
    },
    /// A particular implementation landed on its integration target.
    LandedCode {
        /// The contract implemented by the candidate.
        contract: String,
        /// The repository the implementation landed in.
        repository: String,
        /// The required integration target.
        target: String,
        /// The implementation revision on that target.
        revision: String,
    },
    /// An independent witness's result on a specific case and candidate.
    WitnessedProof {
        /// The acceptance criterion witnessed.
        criterion: String,
        /// The exact candidate that was exercised.
        candidate: String,
        /// The case the witness ran or inspected.
        case: String,
        /// The rules applied during the observation.
        policy: String,
        /// The environment in which the observation was made.
        environment: String,
        /// The verified identity that performed the underlying work.
        executor: String,
    },
}

/// A requested output. Absence of a producing operation explicitly denotes an external input.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// Its identity in the plan.
    pub id: OutputId,
    /// The operation that produces it, absent only for an external input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub produced_at: Option<Operation>,
    /// Responsibility for supplying the output.
    pub owner: String,
    /// The verified decision owner, integration verifier or independent witness.
    pub issuer: String,
    /// The exact kind and scope of evidence required.
    pub scope: Scope,
}

/// One output required by a change operation.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Use {
    /// The input required by the operation.
    pub input: OutputId,
    /// The operation at which it is required.
    pub operation: Operation,
}

/// The selected forward path through a change's existing lifecycle.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ForwardPath {
    /// The ticket whose lifecycle supplies the path.
    pub change: String,
    /// The content identity of the lifecycle that supplied these moves.
    #[serde(default)]
    pub lifecycle: String,
    /// Verified handoff binding content for the change lifecycle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_binding_revision: Option<String>,
    /// Ordered forward operations. Recovery transitions remain in the lifecycle.
    pub operations: Vec<Operation>,
    /// Member admission alternatives from the batch lifecycle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admissions: Vec<Operation>,
    /// Content identity of the verified handoff and batch lifecycle exports.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admission_revision: Option<String>,
}

impl ForwardPath {
    /// All declared operation identities for this ticket.
    pub fn all_operations(&self) -> impl Iterator<Item = &Operation> {
        self.admissions.iter().chain(&self.operations)
    }
}

/// An output definition as recorded at a plan revision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    /// The named output before evidence is supplied.
    pub output: Output,
    /// The revision at which this definition was last changed.
    pub revision: u64,
}

/// Evidence asserted for a particular version of an output.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// The definition this attestation satisfies.
    pub output: OutputId,
    /// Which revision of the definition was verified.
    pub revision: u64,
    /// Exact scope of the actual observation.
    pub scope: Scope,
    /// A decision, integration record, or independently witnessed receipt.
    pub reference: String,
    /// Source of a new typed observation, when independently identified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<EvidenceSource>,
    /// When the original observation occurred, distinct from publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurred_at: Option<Timestamp>,
    /// Optional expiry, in Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<i64>,
}

/// An original observation of an agreement, exact repository change or case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EvidenceSource {
    /// A resolved decision record.
    Decision {
        /// Its stable reference.
        record: String,
    },
    /// An observed landed pull request.
    Repository {
        /// Repository and pull request identity.
        pull_request: PullRequestRef,
        /// Immutable revision observed at the required target.
        revision: CommitId,
    },
    /// An independent case observation of a candidate.
    Case {
        /// The case exercised.
        case: CaseId,
        /// The verified case revision.
        revision: u64,
        /// The session generation that exercised it.
        generation: u64,
        /// The witness record.
        record: String,
    },
}

/// A named delivery commitment with explicit membership and order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryWave {
    /// Identity in the enclosing program, including an explicit wave zero.
    pub id: WaveId,
    /// Delivery order.
    pub order: u32,
    /// Human-readable name.
    pub name: String,
    /// Intended outcome.
    pub purpose: String,
    /// Stable external milestone reference.
    pub milestone: String,
    /// Members in delivery order.
    pub members: Vec<Ticket>,
}

/// The approved owner and source of an exclusive environment.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    /// Resource whose occupancy is tracked.
    pub id: EnvironmentId,
    /// Verified editor authorized to confirm windows.
    pub owner: String,
    /// Provider or booking registry reference.
    pub source: String,
}

/// A request for an exclusive environment window for one operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceNeed {
    /// Operation that consumes the resource.
    pub operation: Operation,
    /// Requested resource.
    pub resource: EnvironmentId,
}

/// The source's attestation to a window in its booking registry.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    /// Program and operation covered.
    pub program: ProgramId,
    /// Exact requirement covered.
    pub need: ResourceNeed,
    /// External booking identity.
    pub booking: String,
    /// Approved booking source.
    pub source: String,
    /// First instant of the exclusive window.
    pub from: Timestamp,
    /// First instant after the window.
    pub until: Timestamp,
    /// The source's observation cut.
    pub observed_at: Timestamp,
}

/// A recorded attestation, timestamped and attributed by the plan editor.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Reservation {
    /// Authorized window and scope.
    pub window: Window,
    /// Verified environment owner.
    pub owner: String,
    /// Observation accepted by the editor at this time.
    pub recorded_at: Timestamp,
    /// When the same owner withdrew the booking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn_at: Option<Timestamp>,
}

/// An observation recorded through the program's trusted editor.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// What the issuer observed.
    pub claim: Claim,
    /// Provenance set by the editor from the verified caller.
    pub issuer: String,
    /// Unix milliseconds at publication.
    pub at_ms: i64,
    /// Whether this observation was explicitly withdrawn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withdrawn: bool,
}

/// The typed portion of the plan document. Empty legacy plans omit it entirely.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Handoffs {
    /// Whether the program opted into the versioned operation model.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub operation_model: bool,
    /// Forward operation bindings.
    pub paths: Vec<ForwardPath>,
    /// One definition per named output.
    pub outputs: Vec<Declaration>,
    /// All gates, using stable change identities across batch edits.
    pub uses: Vec<Use>,
    /// Observations and withdrawals of the currently defined output.
    pub observations: Vec<Observation>,
    /// Explicit delivery commitments.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waves: Vec<DeliveryWave>,
    /// Approved environment owners.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub environments: Vec<Environment>,
    /// Planned resource demands.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resource_needs: Vec<ResourceNeed>,
    /// Authorized resource observations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reservations: Vec<Reservation>,
    /// Member admissions recorded before later batch changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admitted: Vec<Operation>,
}

impl Handoffs {
    pub(crate) fn requires_provenance(&self, id: &OutputId) -> bool {
        self.uses
            .iter()
            .filter(|usage| &usage.input == id)
            .any(|usage| {
                usage.operation.subject == OperationSubject::BatchMember
                    || self
                        .path(&usage.operation.change)
                        .is_some_and(|path| path.change_binding_revision.is_some())
            })
    }

    /// Whether the plan has any named handoff records.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.operation_model
            && self.paths.is_empty()
            && self.outputs.is_empty()
            && self.uses.is_empty()
            && self.observations.is_empty()
            && self.waves.is_empty()
            && self.environments.is_empty()
            && self.resource_needs.is_empty()
            && self.reservations.is_empty()
            && self.admitted.is_empty()
    }

    /// Whether an assignment intersects changes taking part in this graph.
    #[must_use]
    pub fn concerns(&self, tickets: &[String]) -> bool {
        self.paths.iter().any(|path| tickets.contains(&path.change))
    }

    pub(crate) fn path(&self, change: &str) -> Option<&ForwardPath> {
        self.paths.iter().find(|path| path.change == change)
    }

    pub(crate) fn output(&self, id: &OutputId) -> Option<&Declaration> {
        self.outputs.iter().find(|o| &o.output.id == id)
    }
}
