// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Named outputs and the operations that need them, within the revisioned plan.

mod bindings;
mod graph;
mod write;

pub(crate) use bindings::Bindings;
pub(crate) use graph::Graph;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
pub(crate) use write::{
    Command, Edit, Value as HandoffRecord, apply_activity, is_activity, journal, topology_events,
    typed_activity,
};

use super::{
    PlanCode, PlanError,
    document::{Kind, Plan},
    rules::Rules,
};
pub use crate::factory::model::handoff::{
    Claim, Declaration, ForwardPath, Handoffs, Observation, Operation, OperationSubject, Output,
    OutputId, Scope, Use,
};
use crate::factory::model::{
    ProgramId, Timestamp,
    handoff::{DeliveryWave, Reservation, ResourceNeed},
};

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

/// A named close with an unusable trigger cannot fall back to ordinary tracker closure.
#[implements("FR-075-AC-33")]
pub(super) fn is_tracker_close(
    pack: &crate::flow::pack::Pack,
    operation: &Operation,
) -> Result<bool, &'static str> {
    use crate::factory::event::{Empty, Payload};

    let Some(rule) = pack
        .operations
        .get(&operation.operation)
        .filter(|_| operation.subject.is_change())
    else {
        return Ok(false);
    };
    let payload = Payload::TrackerTicketClosed(Empty {});
    let event = payload.kind().trigger();
    let mut close_triggers = rule
        .on
        .iter()
        .filter(|trigger| trigger.event() == event)
        .peekable();
    if close_triggers.peek().is_none() {
        return Ok(false);
    }
    if rule.cancels || rule.returns_to_previous {
        return Err("a named tracker-close operation cannot cancel or return");
    }
    let payload = serde_json::json!(payload);
    if !close_triggers.any(|trigger| trigger.matches(&event, &payload)) {
        return Err("a named tracker-close trigger cannot match the empty close payload");
    }
    Ok(true)
}

/// At a given cut, the named operations, their dependencies, and their independent release.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    /// Observation cut in Unix milliseconds.
    pub at_ms: i64,
    /// Operations in plan order, including held and completed operations.
    pub operations: Vec<OperationRow>,
    /// Version and cuts of the full factory projection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<ProjectionIdentity>,
    /// Declared delivery waves, separate from dependency levels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delivery_waves: Vec<DeliveryWave>,
    /// Approved environment bookings present at the same cut.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reservations: Vec<Reservation>,
    /// Complete operation edges and named-input evidence at this cut.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edges: Vec<OperationEdge>,
    /// Output provenance and downstream operation paths evaluated at this cut.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<OutputProjection>,
}

/// A named output, its observations and all declared downstream paths.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OutputProjection {
    /// The requirement and declaration revision.
    pub declaration: Declaration,
    /// Current evidence status, absent for a verified output.
    pub missing: Option<Missing>,
    /// Original observations available at this cut.
    pub observations: Vec<Observation>,
    /// Historical claims without a typed source or occurrence time.
    pub legacy_observations: usize,
    /// Operation paths reachable from each direct use.
    pub paths: Vec<Vec<Operation>>,
}
/// A structural predecessor or a named evidence edge.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OperationEdge {
    /// Producing operation or structural predecessor, absent for outside producers.
    pub from: Option<Operation>,
    /// Consumer operation.
    pub to: Operation,
    /// Named evidence for this edge, absent for structural precedence.
    pub input: Option<OutputId>,
    /// Current refusal reason, absent for a valid observation or a structural edge.
    pub missing: Option<Missing>,
}
/// Identity of an operation projection at a specific plan and observation cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionIdentity {
    /// Wire contract.
    pub format: String,
    /// Program owning the operation identities.
    pub program: ProgramId,
    /// Plan revision visible at the cut, when recorded.
    pub revision: Option<u64>,
    /// Occurrence cutoff.
    pub at: Timestamp,
    /// Recording cutoff, distinct when requested.
    pub known_at: Option<Timestamp>,
    /// Content identity of the governing change lifecycle.
    pub lifecycle: Option<String>,
    /// Content identity of the member admission export.
    pub admissions: Option<String>,
}

impl Projection {
    /// Whether there is any operation data to publish.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty() && self.delivery_waves.is_empty() && self.reservations.is_empty()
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
    /// A declared alternative outside the selected forward member route.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alternative: bool,
    /// The mandatory evidence that prevents the operation right now.
    pub holds: Vec<Hold>,
    /// Direct operation dependencies in the complete graph.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub predecessors: Vec<Operation>,
    /// Named inputs used at this operation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<OutputId>,
    /// Direct successors in the complete graph.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successors: Vec<Operation>,
    /// Current planned and observed stages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_state: Option<String>,
    /// Replayed state at the same cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_state: Option<String>,
    /// Environment resource requested at this operation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<ResourceNeed>,
    /// Forecasts available at this cut with an immutable result for this operation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forecasts: Vec<crate::factory::forecast::OperationForecastLink>,
    /// Availability of the immutable operation forecast join at this cut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forecast_status: Option<ForecastStatus>,
    /// Governing dispatch stage for a member admission.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dispatch_stage: Option<crate::factory::event::Stage>,
}

/// Result of matching an operation to the issued forecast archive.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ForecastStatus {
    /// An exact issued placement was available.
    Joined,
    /// The issued archive could not be read or was incomplete.
    ArchiveUnavailable,
    /// The archive holds only forecasts of other plan revisions.
    RevisionMismatch,
    /// An issued record for this revision omitted the operation.
    OperationMissing,
    /// No issuance at this cut.
    NotIssued,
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
        .with_admissions(rules.of(Kind::Batch).ok(), kind_rules)
        .holds(op)
        .first()
    {
        return Err(PlanError::new(PlanCode::Handoff, hold.to_string()));
    }
    Ok(())
}

#[implements("FR-075-AC-33", "FR-055-AC-27")]
pub(crate) fn check_members(
    plan: &Plan,
    rules: &Rules,
    members: &[String],
    at: i64,
    applies: impl Fn(&Operation) -> bool,
) -> Result<(), PlanError> {
    let change = rules.of(Kind::Change).ok();
    let graph = Graph::new(
        plan,
        &plan.handoffs,
        change.map(|rules| &rules.lifecycle),
        at,
    )
    .with_admissions(rules.of(Kind::Batch).ok(), change);
    if let Some(hold) = graph.member_hold(members, applies) {
        return Err(PlanError::new(PlanCode::Handoff, hold.to_string()));
    }
    Ok(())
}

#[implements("FR-081-AC-9", "FR-088-AC-26")]
pub(crate) fn record_admission(plan: &mut Plan, batch: &str, applies: impl Fn(&Operation) -> bool) {
    let Some(container) = plan.batch(batch) else {
        return;
    };
    let admitted = container
        .members
        .iter()
        .filter_map(|member| plan.handoffs.path(member))
        .flat_map(|path| &path.admissions)
        .filter(|op| applies(op))
        .cloned()
        .collect::<Vec<_>>();
    plan.handoffs.admitted.extend(admitted);
    plan.handoffs.admitted.sort();
    plan.handoffs.admitted.dedup();
}

/// The member admissions still ahead of `members` that giving them a lane now would rely on.
#[implements("FR-055-AC-27")]
pub(crate) fn pending_admissions(
    plan: &Plan,
    rules: &Rules,
    members: &[String],
) -> Result<Vec<Operation>, PlanError> {
    let stage = assignment_stage(plan, rules, members)?;
    let batch = rules.of(Kind::Batch).ok();
    let bindings = batch.and_then(|kind| Bindings::load(kind).ok());
    let pending = |op: &&Operation| {
        if let Some(model) = &bindings
            && model.matching(op).and_then(|entry| entry.dispatch_stage()) != Some(stage)
        {
            return false;
        }
        match plan
            .batches
            .iter()
            .find(|batch| !batch.status.ended && batch.members.contains(&op.change))
        {
            Some(batch) => op.from == batch.status.state,
            None => batch.is_none_or(|kind| op.from == kind.lifecycle.start()),
        }
    };
    Ok(members
        .iter()
        .filter_map(|member| plan.handoffs.path(member))
        .flat_map(|path| &path.admissions)
        .filter(pending)
        .cloned()
        .collect())
}

pub(crate) fn assignment_stage(
    plan: &Plan,
    rules: &Rules,
    members: &[String],
) -> Result<crate::factory::event::Stage, PlanError> {
    use crate::factory::event::Stage;
    let paths: Vec<_> = members
        .iter()
        .filter_map(|ticket| plan.handoffs.path(ticket))
        .filter(|path| !path.admissions.is_empty())
        .collect();
    if paths.is_empty() {
        return Ok(Stage::Code);
    }
    let batch = rules
        .of(Kind::Batch)
        .map_err(|error| PlanError::new(PlanCode::Handoff, error.message))?;
    let bindings =
        Bindings::load(batch).map_err(|reason| PlanError::new(PlanCode::Handoff, reason))?;
    let mut admitted = None;
    for path in paths {
        let from = plan
            .batches
            .iter()
            .find(|b| !b.status.ended && b.members.contains(&path.change))
            .map_or_else(|| batch.lifecycle.start(), |b| b.status.state.as_str());
        let stage = path
            .admissions
            .iter()
            .find(|operation| operation.from == from)
            .and_then(|operation| bindings.matching(operation))
            .and_then(bindings::Binding::dispatch_stage);
        if let Some(stage) = stage {
            if admitted.is_some_and(|prior| prior != stage) {
                return Err(PlanError::new(
                    PlanCode::Handoff,
                    "admit spec and code members separately",
                ));
            }
            admitted = Some(stage);
        }
    }
    Ok(admitted.unwrap_or(Stage::Code))
}
