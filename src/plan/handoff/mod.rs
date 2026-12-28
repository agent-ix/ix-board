// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Named outputs and the operations that need them, within the revisioned plan.

mod graph;
mod write;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::document::{Kind, Plan};
use super::rules::Rules;
use super::{PlanCode, PlanError};

pub(crate) use graph::Graph;
pub(crate) use write::{Command, apply_activity, is_activity, topology_events};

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

/// The exact transition to which a handoff binds.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    /// The change that makes the move.
    pub change: String,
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
            "{} {} ({} → {})",
            self.change, self.operation, self.from, self.to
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
    /// Ordered forward operations. Recovery transitions remain in the lifecycle.
    pub operations: Vec<Operation>,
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
    /// Optional expiry, in Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<i64>,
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
    /// Forward operation bindings.
    pub paths: Vec<ForwardPath>,
    /// One definition per named output.
    pub outputs: Vec<Declaration>,
    /// All gates, using stable change identities across batch edits.
    pub uses: Vec<Use>,
    /// Observations and withdrawals of the currently defined output.
    pub observations: Vec<Observation>,
}

impl Handoffs {
    /// Whether the plan has any named handoff records.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
            && self.outputs.is_empty()
            && self.uses.is_empty()
            && self.observations.is_empty()
    }

    /// Whether an assignment intersects changes taking part in this graph.
    #[must_use]
    pub fn concerns(&self, tickets: &[String]) -> bool {
        self.paths.iter().any(|path| tickets.contains(&path.change))
    }

    pub(crate) fn path(&self, change: &str) -> Option<&ForwardPath> {
        self.paths.iter().find(|path| path.change == change)
    }

    fn output(&self, id: &OutputId) -> Option<&Declaration> {
        self.outputs.iter().find(|o| &o.output.id == id)
    }
}

/// The availability of a mandatory input.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Missing {
    /// No matching observation has been recorded.
    Unobserved,
    /// Every matching observation has expired.
    Expired,
    /// The issuer's observation was withdrawn.
    Withdrawn,
    /// Distinct current observations conflict.
    Conflicting,
    /// No applicable issuer, declaration or exact observation was found.
    Unverified,
    /// The lifecycle binding cannot be validated under the supplied rules.
    LifecycleUnavailable,
    /// The operation leaves the selected path without a declared recovery or cancellation.
    OffPath,
}

/// A named reason for holding the operation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hold {
    /// Which operation is held.
    pub operation: Operation,
    /// Its unmet input, absent when the operation's binding cannot be read.
    pub input: Option<OutputId>,
    /// Who supplies the input.
    pub owner: Option<String>,
    /// The exact observation scope required for release, when the output is known.
    pub expected: Option<Scope>,
    /// Which declaration revision the evidence must attest.
    pub declared_at: Option<u64>,
    /// What is missing.
    pub reason: Missing,
}

impl std::fmt::Display for Hold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {:?}", self.operation, self.reason)?;
        if let Some(input) = &self.input {
            write!(f, " input {input}")?;
        }
        if let Some(owner) = &self.owner {
            write!(f, " (owner {owner})")?;
        }
        Ok(())
    }
}

/// At a given cut, the named operations, their dependencies, and their independent release.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    /// Observation cut in Unix milliseconds.
    pub at_ms: i64,
    /// Operations in plan order, including held and completed operations.
    pub operations: Vec<OperationRow>,
}

impl Projection {
    /// Whether there is any operation data to publish.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

/// An operation in a possible wave, or its unresolved prerequisites.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OperationRow {
    /// Stable identity even when a batch moves or spans several waves.
    pub operation: Operation,
    /// Current live container, when present.
    pub batch: Option<String>,
    /// This operation matches the change's current planned stage.
    pub next: bool,
    /// Earlier named operations, including through other inputs and waits.
    pub ancestors: Vec<Operation>,
    /// Open stage forecast. Completed and unplaced operations have no level.
    pub wave: Option<usize>,
    /// The plan has reached this operation's destination along the selected path.
    pub completed: bool,
    /// The mandatory evidence that prevents the operation right now.
    pub holds: Vec<Hold>,
}

#[implements("FR-081-AC-9")]
pub(crate) fn check(plan: &Plan, rules: &Rules, op: &Operation, at: i64) -> Result<(), PlanError> {
    if plan.handoffs.path(&op.change).is_none() {
        return Ok(());
    }
    let kind_rules = rules.of(Kind::Change).ok();
    if kind_rules.is_some_and(|r| {
        r.pack
            .operations
            .get(&op.operation)
            .is_some_and(|declared| declared.cancels)
    }) {
        return Ok(());
    }
    let lifecycle = kind_rules.map(|r| &r.lifecycle);
    if let Some(hold) = Graph::new(plan, &plan.handoffs, lifecycle, at)
        .holds(op)
        .first()
    {
        return Err(PlanError::new(PlanCode::Handoff, hold.to_string()));
    }
    Ok(())
}
