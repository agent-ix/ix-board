// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M12 ordered assignment originals. The stream holds the complete immutable
//! issue even after a later fenced or partially transferred revision.
use super::super::{Case, change, governing, grant};
use super::*;
use crate::{fleet::assign::AssignReport, program_store::ProgramStore};
use ix_factory_contracts::{
    Validate,
    event::{AssignmentCaseBindingReadbackV2, AssignmentEpoch},
    identity::{QualifiedRef, SubjectRevision},
    scope::{CaseAuthorityCut, DeclarationBinding, OriginalEvidence},
};
use ix_trace_rs::implements;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Member {
    pub(in crate::plan::authority) case: SubjectRevision,
    pub(in crate::plan::authority) declarations: DeclarationBinding,
    pub(in crate::plan::authority) epoch: u64,
    pub(in crate::plan::authority) change: Option<(Case, grant::Claim)>,
    pub(in crate::plan::authority) eligibility: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Route {
    Native,
    Relay,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Proposal {
    pub(super) id: Original,
    program: SubjectRevision,
    pass: (Original, u64, Original),
    actor: String,
    pub(super) lane: String,
    control: u64,
    plan: Original,
    role: SubjectRevision,
    pub(super) route: Route,
    pub(super) members: Vec<Member>,
    slots: BTreeSet<String>,
    reservation: Original,
    capacity: capacity::Capacity,
    deadline: Option<i64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Native {
    invocation: QualifiedRef,
    attempt: QualifiedRef,
    holder: QualifiedRef,
    session: QualifiedRef,
    generation: QualifiedRef,
    seat: SubjectRevision,
    role_assignment: QualifiedRef,
    turn: QualifiedRef,
    grant: SubjectRevision,
    dispatch: Original,
    receipt: Original,
    order: Original,
    revision: u64,
    epochs: Vec<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    message: Original,
    proof: Original,
    generation: QualifiedRef,
    assignment: Original,
    order: u64,
    epochs: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    delivery_scope: Option<SuccessorDelivery>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuccessorDelivery {
    attempt: Original,
    session: QualifiedRef,
}

#[derive(Serialize)]
struct SuccessorLineage<'a> {
    adoption: &'a Original,
    issued: &'a handoff::Issued,
    delivery: &'a Receipt,
    consumption: &'a Receipt,
    native: &'a Native,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SuccessorRelayProof {
    relay: Original,
    dispatch: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Issue {
    proposal: Proposal,
    spends: Vec<grant::Spend>,
    changes: Vec<change::assignment::Request>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offered: Option<Box<handoff::Basis>>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Adoption {
    native: Native,
    receipt: OriginalEvidence,
    successors: BTreeMap<String, u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offered: Option<AdoptionCommit>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AdoptionCommit {
    operation: Original,
    case: SubjectRevision,
    owner: handoff::CaseOwnerProof,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    relay: Option<SuccessorRelayProof>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseAttempt {
    attempted: SubjectRevision,
    current: CaseRead,
    recipient: DeclarationBinding,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseRead {
    observed: SubjectRevision,
    owner: Original,
    issued: handoff::Issued,
    declarations: DeclarationBinding,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Phase {
    Proposed,
    Reserved,
    Committed,
    DispatchPending,
    Delivered,
    Adopted,
    Active,
    TransferPending,
    Released,
    Superseded,
    Refused,
    Cancelled,
}
impl Phase {
    fn terminal(self) -> bool {
        matches!(
            self,
            Self::Released | Self::Superseded | Self::Refused | Self::Cancelled
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Move {
    proposal: Proposal,
    revision: u64,
    order: u64,
    phase: Phase,
    previous: Option<Phase>,
    issue: Option<Issue>,
    appends: Vec<Issue>,
    returned: BTreeSet<String>,
    message: Option<Receipt>,
    delivery: Option<Receipt>,
    consumption: Option<Receipt>,
    uptake: Option<Native>,
    adopted: Option<Adoption>,
    active: BTreeSet<String>,
    fenced: BTreeSet<String>,
    transferred: BTreeSet<String>,
    offered: Option<(Original, String)>,
    event: Option<Original>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    uncertain: Option<Original>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    transfer_request: Option<Box<handoff::Origin>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offer_withdrawal: Option<Box<OfferWithdrawal>>,
}

#[implements("FR-1593-AC-3")]
pub(super) fn change_identity(rows: &[journal::Record], subject: &QualifiedRef) -> Option<Case> {
    moves(rows)
        .rev()
        .flat_map(|m| &m.proposal.members)
        .find_map(|member| {
            if &member.case.subject == subject {
                member.change.as_ref().map(|(case, _)| case.clone())
            } else {
                None
            }
        })
}

fn moves(rows: &[journal::Record]) -> impl DoubleEndedIterator<Item = &Move> {
    records(rows)
        .flat_map(|(_, r)| match &r.movement {
            Movement::Assignment(m)
            | Movement::Delivery {
                assignment: Some(m),
                ..
            } => [Some(m.as_ref()), None],
            Movement::Transfer {
                source, successor, ..
            } => [Some(source.as_ref()), Some(successor.as_ref())],
            _ => [None, None],
        })
        .flatten()
}

fn current<'a>(rows: &'a [journal::Record], id: &Original) -> Option<&'a Move> {
    moves(rows).rev().find(|m| &m.proposal.id == id)
}

/// Read one exact committed member from the already authenticated M12 owner journal.
///
/// The caller supplies only the two lookup coordinates. Every returned pin is copied from the
/// current Move/Member originals, never assembled from a Build request. Requester and operation
/// are intentionally left to ix-build's authenticated original request owner.
pub(in crate::plan::authority) fn case_binding_readback_v2(
    journal: &Journal<'_>,
    assignment: &QualifiedRef,
    case: &SubjectRevision,
) -> Result<AssignmentCaseBindingReadbackV2, Hold> {
    assignment.validate().map_err(|_| Hold::Conflict)?;
    case.validate().map_err(|_| Hold::Conflict)?;
    if assignment.kind != "assignment" || assignment.issuer != "Board" {
        return Err(Hold::Conflict);
    }
    let id = Original {
        issuer: "M12".into(),
        id: assignment.issued_id.clone(),
    };
    let movement = current(&journal.rows, &id).ok_or(Hold::Unverified("M12 assignment"))?;
    if movement.issue.is_none()
        || movement.phase.terminal()
        || movement.fenced.contains(&case.subject.issued_id)
        || movement.transferred.contains(&case.subject.issued_id)
        || movement.returned.contains(&case.subject.issued_id)
    {
        return Err(Hold::Refused("M12 current assignment member"));
    }
    let member = movement
        .issue
        .iter()
        .chain(&movement.appends)
        .flat_map(|issue| &issue.proposal.members)
        .find(|member| member.case == *case)
        .ok_or(Hold::Unverified("M12 exact AssignmentCaseBinding"))?;
    let binding = AssignmentCaseBindingReadbackV2 {
        assignment: assignment.clone(),
        assignment_revision: movement.order.to_string(),
        case: member.case.subject.clone(),
        case_revision: member.case.revision.clone(),
        role_definition: member.declarations.role.subject.clone(),
        role_definition_revision: member.declarations.role.revision.clone(),
        task_kind_definition: member.declarations.task_kind.subject.clone(),
        task_kind_definition_revision: member.declarations.task_kind.revision.clone(),
        assignment_epoch: AssignmentEpoch {
            assignment: assignment.clone(),
            epoch: member.epoch,
        },
        program_revision: Some(movement.proposal.program.clone()),
    };
    binding.validate().map_err(|_| Hold::Conflict)?;
    Ok(binding)
}

/// Return the M12-owned binding for one exact current member to the authenticated assigned lane.
/// The request contains only lookup coordinates; all returned revisions and declarations are
/// copied from the recovered Board owner journal.
pub(crate) fn read_case_binding_v2(
    name: &str,
    assignment: QualifiedRef,
    case: SubjectRevision,
) -> Result<AssignmentCaseBindingReadbackV2, Hold> {
    let caller = crate::program_registry::caller_address()
        .map_err(|_| Hold::Unverified("M12 authenticated reader"))?;
    let mut store =
        crate::program_registry::connect().map_err(|_| Hold::Unverified("program store"))?;
    let program = crate::program_registry::fetch(&mut store, name).map_err(|_| Hold::Stale)?;
    if !program.scope().protected() {
        return Err(Hold::Refused("M12 protected program"));
    }
    let journal = Journal::recover(&mut store, &program)?;
    case_binding_readback_v2_for_caller(&journal, &assignment, &case, &caller)
}

fn case_binding_readback_v2_for_caller(
    journal: &Journal<'_>,
    assignment: &QualifiedRef,
    case: &SubjectRevision,
    caller: &str,
) -> Result<AssignmentCaseBindingReadbackV2, Hold> {
    let id = Original {
        issuer: "M12".into(),
        id: assignment.issued_id.clone(),
    };
    let movement = current(&journal.rows, &id).ok_or(Hold::Unverified("M12 assignment"))?;
    if movement.proposal.lane != caller {
        return Err(Hold::Refused("M12 assigned lane reader"));
    }
    case_binding_readback_v2(journal, assignment, case)
}

/// Read an authenticated M12 case binding using a caller-provided Board store.
///
/// This keeps the Board owner and its persistence real for dependent crates while
/// preserving the session-derived caller check used by the production adapter.
pub(crate) fn case_binding_readback_v2_from_store(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &ProgramDefinition,
    assignment: &QualifiedRef,
    case: &SubjectRevision,
) -> Result<AssignmentCaseBindingReadbackV2, Hold> {
    let caller = crate::program_registry::caller_address()
        .map_err(|_| Hold::Unverified("M12 authenticated reader"))?;
    let current = crate::program_registry::fetch(store, program.name()).map_err(|_| Hold::Stale)?;
    let same_scope =
        serde_json::to_value(current.scope()).ok() == serde_json::to_value(program.scope()).ok();
    if current.revision() != program.revision() || !same_scope {
        return Err(Hold::Stale);
    }
    let journal = Journal::recover(store, &current)?;
    case_binding_readback_v2_for_caller(&journal, assignment, case, &caller)
}

#[implements("FR-1572-AC-1", "FR-1572-AC-3")]
pub(super) fn verify_claims(index: &Index, rows: &[journal::Record]) -> Result<(), Hold> {
    let mut seen = BTreeSet::new();
    for movement in moves(rows).rev() {
        let id = &movement.proposal.id;
        if seen.insert(id)
            && movement
                .claims()?
                .iter()
                .any(|k| index.claims.get(k) != Some(id))
        {
            return Err(Hold::Conflict);
        }
    }
    Ok(())
}

impl Proposal {
    #[implements("FR-1572-AC-1", "FR-1572-AC-5")]
    fn validate(&self, j: &mut Journal<'_>) -> Result<(), Hold> {
        self.validate_for(j, None)
    }
    fn validate_for(&self, j: &mut Journal<'_>, prior: Option<&Move>) -> Result<(), Hold> {
        self.validate_basis(j, prior, false)
    }

    fn validate_basis(
        &self,
        j: &mut Journal<'_>,
        prior: Option<&Move>,
        offered: bool,
    ) -> Result<(), Hold> {
        if !self.id.valid()
            || self.id.issuer != "M12"
            || self.program.subject.issued_id != j.program.name()
            || self.program.validate().is_err()
            || self.program.revision != activation(&j.program)?
            || self.pass != pass::working(j, &self.actor)?
            || j.program.scope().assigner() != Some(self.actor.as_str())
            || control::enabled(j, &self.lane)? != self.control
            || self.role.validate().is_err()
            || self.members.is_empty()
            || self.slots.is_empty()
            || self.slots.iter().any(|s| s.trim().is_empty())
            || self.deadline.is_some_and(|d| d <= 0)
            || !self.reservation.valid()
        {
            return Err(Hold::Stale);
        }
        let mut sample = self.capacity.clone();
        j.valid_until = Some(j.valid_until.unwrap_or(i64::MAX).min(sample.expires));
        let now = crate::work_scope::now_ms();
        let kind = digest(&(
            &self.role,
            self.members
                .iter()
                .map(|m| &m.declarations.task_kind)
                .collect::<Vec<_>>(),
        ))?;
        if sample.status != capacity::Status::Available
            || sample.control != self.control
            || sample.lane != self.lane
            || self.reservation.issuer != "M13"
        {
            return Err(Hold::Unverified("M13 exact scoped offer"));
        }
        sample.classify(
            &kind,
            now,
            sample.complete,
            sample.overload,
            sample.recovered,
        );
        if sample
            .room(&kind, now)
            .is_none_or(|n| usize::try_from(n).map_or(true, |room| room < self.slots.len()))
        {
            return Err(Hold::Unverified("M13 fresh room"));
        }
        let mut seen = BTreeSet::new();
        let mut reservations = BTreeSet::new();
        for member in &self.members {
            if !seen.insert(&member.case.subject)
                || member.case.validate().is_err()
                || member.declarations.validate().is_err()
                || member.declarations.role != self.role
                || !member.eligibility.valid()
                || member.epoch == 0
            {
                return Err(Hold::Conflict);
            }
            if let Some((case, claim)) = &member.change {
                if !reservations.insert(&claim.reservation)
                    || !offered
                        && spends(&j.rows).any(|s| {
                            s.claim.reservation == claim.reservation
                                || (s.claim.ticket == case.ticket
                                    && s.claim.grant.approval == claim.grant.approval)
                        })
                    || case.program != j.program.name()
                    || case.ticket != claim.ticket
                    || !offered && claim.lane != self.lane
                    || case.revision.to_string() != member.case.revision
                    || claim.grant.plan != self.plan
                    || if let Some(source) = prior {
                        source.proposal.plan != self.plan
                            || source.assigned(j, &case.ticket)? != *case
                    } else {
                        !governing::includes(&j.rows, &self.plan, case)
                    }
                    || !governing::covers_edges(&j.rows, &self.plan, &j.program.scope().plan)?
                    || j.program.scope().plan.change(&case.ticket).is_none_or(|c| {
                        c.status.ended
                            || c.status.state != if prior.is_some() { "Assigned" } else { "Ready" }
                    })
                {
                    return Err(Hold::Stale);
                }
                if !offered {
                    claim.qualify(&j.program, &j.rows)?;
                }
            }
        }
        Ok(())
    }
    fn epochs(&self) -> Vec<u64> {
        self.members.iter().map(|m| m.epoch).collect()
    }
    fn projection(&self, kind: &str) -> Result<Option<Original>, Hold> {
        if self.members.iter().all(|m| m.change.is_some()) {
            return journal::key(kind, self).map(Some);
        }
        Ok(None)
    }
}

impl Move {
    pub(super) fn uses_handoff_codec(&self) -> bool {
        self.transfer_request.is_some()
            || self.offer_withdrawal.is_some()
            || self
                .issue
                .as_ref()
                .is_some_and(|issue| issue.offered.is_some())
    }

    #[implements("FR-1572-AC-6")]
    fn missed(&self, now: i64) -> Result<i64, Hold> {
        let deadline = self
            .proposal
            .deadline
            .ok_or(Hold::Unverified("M12 configured uptake deadline"))?;
        if !matches!(
            self.phase,
            Phase::Committed | Phase::DispatchPending | Phase::Delivered
        ) || self.issue.is_none()
            || self.uptake.is_some()
            || self.adopted.is_some()
            || now < deadline
        {
            return Err(Hold::Stale);
        }
        Ok(deadline)
    }

    #[implements("FR-1572-AC-1", "FR-1572-AC-3")]
    fn claims(&self) -> Result<BTreeSet<String>, Hold> {
        let mut claims = BTreeSet::new();
        if self.phase == Phase::Proposed || self.phase.terminal() {
            return Ok(claims);
        }
        claims.insert(digest(&(
            "lane-role",
            &self.proposal.lane,
            &self.proposal.role.subject,
        ))?);
        for slot in &self.proposal.slots {
            claims.insert(digest(&("slot", slot))?);
        }
        for member in &self.proposal.members {
            if self.transferred.contains(&member.case.subject.issued_id)
                || self.returned.contains(&member.case.subject.issued_id)
            {
                continue;
            }
            claims.insert(digest(&("case", &member.case.subject))?);
            if let Some((case, claim)) = &member.change {
                claims.insert(digest(&("reservation", &claim.reservation))?);
                claims.insert(digest(&("ticket", &case.ticket))?);
                claims.insert(digest(&("grant", &claim.grant.approval, &case.ticket))?);
            }
        }
        Ok(claims)
    }
    #[implements("FR-1572-AC-1", "FR-1572-AC-3")]
    pub(super) fn fence(&self, index: &mut Index, rows: &[journal::Record]) -> Result<(), Hold> {
        let id = &self.proposal.id;
        let prior = current(rows, id);
        if prior.map_or(0, |m| m.revision).checked_add(1) != Some(self.revision)
            || prior.is_some_and(|m| m.phase.terminal())
        {
            return Err(Hold::Stale);
        }
        if self.phase != Phase::Proposed && !self.phase.terminal() {
            for member in &self.proposal.members {
                if prior.is_some_and(|m| {
                    m.phase != Phase::Proposed
                        && m.proposal
                            .members
                            .iter()
                            .any(|old| old.case.subject == member.case.subject)
                }) {
                    continue;
                }
                let epoch = digest(&("epoch", &member.case.subject))?;
                if index
                    .epochs
                    .insert(epoch, member.epoch)
                    .is_some_and(|prior| prior >= member.epoch)
                {
                    return Err(Hold::Conflict);
                }
            }
        }
        let old = prior.map(Self::claims).transpose()?.unwrap_or_default();
        let next = self.claims()?;
        for key in &old {
            if index.claims.get(key) != Some(id) {
                return Err(Hold::Conflict);
            }
        }
        for key in next.difference(&old) {
            if index.claims.insert(key.clone(), id.clone()).is_some() {
                return Err(Hold::Conflict);
            }
        }
        for key in old.difference(&next) {
            index.claims.remove(key);
        }
        Ok(())
    }
    fn save(
        mut self,
        j: &mut Journal<'_>,
        op: &Original,
        event: Option<Original>,
    ) -> Result<Self, Hold> {
        self.revision = self.revision.checked_add(1).ok_or(Hold::Stale)?;
        self.event = event;
        commit(j, op, Movement::Assignment(Box::new(self.clone())))?;
        Ok(self)
    }
    #[implements("FR-1572-AC-1", "FR-1572-AC-3")]
    fn propose(j: &mut Journal<'_>, proposal: Proposal) -> Result<Self, Hold> {
        if let Some(prior) = current(&j.rows, &proposal.id) {
            return if prior.proposal == proposal {
                Ok(prior.clone())
            } else {
                Err(Hold::Conflict)
            };
        }
        proposal.validate(j)?;
        let op = journal::key("M12-T01", &proposal.id)?;
        let event = proposal.projection("E071")?;
        Self {
            proposal,
            revision: 0,
            order: 1,
            phase: Phase::Proposed,
            previous: None,
            issue: None,
            appends: vec![],
            returned: BTreeSet::new(),
            message: None,
            delivery: None,
            consumption: None,
            uptake: None,
            adopted: None,
            active: BTreeSet::new(),
            fenced: BTreeSet::new(),
            transferred: BTreeSet::new(),
            offered: None,
            event: None,
            uncertain: None,
            transfer_request: None,
            offer_withdrawal: None,
        }
        .save(j, &op, event)
    }
    #[implements("FR-1572-AC-1", "FR-1572-AC-3")]
    fn reserve(mut self, j: &mut Journal<'_>) -> Result<Self, Hold> {
        if self.phase != Phase::Proposed {
            return Err(Hold::Stale);
        }
        self.proposal.validate(j)?;
        for member in &self.proposal.members {
            if let Some((case, claim)) = &member.change
                && spends(&j.rows).any(|s| {
                    s.claim.ticket == case.ticket && s.claim.grant.approval == claim.grant.approval
                })
            {
                return Err(Hold::Conflict);
            }
        }
        self.phase = Phase::Reserved;
        let op = journal::key("M12-T02", &self.proposal.id)?;
        let event = self.proposal.projection("E072")?;
        self.save(j, &op, event)
    }
    #[implements("FR-1572-AC-1", "FR-1572-AC-3")]
    fn issue(mut self, j: &mut Journal<'_>) -> Result<Self, Hold> {
        if self.phase != Phase::Reserved
            || self.uncertain.is_some()
            || current(&j.rows, &self.proposal.id) != Some(&self)
        {
            return Err(Hold::Stale);
        }
        self.proposal.validate(j)?;
        let p = &self.proposal;
        let mut spends = Vec::new();
        let mut changes = Vec::new();
        for member in &p.members {
            if let Some((case, claim)) = &member.change {
                let spend = claim.spend(&p.id, member.epoch)?;
                changes.push(change::assignment::Request::new(
                    case, &p.lane, &spend, member,
                )?);
                spends.push(spend);
            }
        }
        let op = journal::key("M12-T05", &p.id)?;
        let event = p.projection("E073")?;
        self.issue = Some(Issue {
            proposal: p.clone(),
            spends,
            changes,
            offered: None,
        });
        self.phase = Phase::Committed;
        self.save(j, &op, event)
    }
    #[implements("FR-1572-AC-3", "FR-1572-AC-5")]
    fn append(mut self, j: &mut Journal<'_>, op: &Original, delta: Proposal) -> Result<Self, Hold> {
        if current(&j.rows, &self.proposal.id) != Some(&self)
            || !matches!(
                self.phase,
                Phase::Committed
                    | Phase::DispatchPending
                    | Phase::Delivered
                    | Phase::Adopted
                    | Phase::Active
            )
            || !self.fenced.is_empty()
            || delta.id != self.proposal.id
            || delta.role != self.proposal.role
            || delta.lane != self.proposal.lane
            || delta.route != self.proposal.route
            || delta.plan != self.proposal.plan
            || delta.control != self.proposal.control
            || !delta.slots.is_disjoint(&self.proposal.slots)
            || delta.members.iter().any(|m| {
                self.proposal
                    .members
                    .iter()
                    .any(|old| old.case.subject == m.case.subject)
            })
            || *op != journal::key("M12-T19", &(self.order, &delta))?
        {
            return Err(Hold::Conflict);
        }
        delta.validate(j)?;
        let mut additions = Issue {
            proposal: delta.clone(),
            spends: vec![],
            changes: vec![],
            offered: None,
        };
        for member in &delta.members {
            if let Some((case, claim)) = &member.change {
                if spends(&j.rows).any(|s| {
                    s.claim.ticket == case.ticket && s.claim.grant.approval == claim.grant.approval
                }) {
                    return Err(Hold::Conflict);
                }
                let spend = claim.spend(&delta.id, member.epoch)?;
                additions.changes.push(change::assignment::Request::new(
                    case,
                    &delta.lane,
                    &spend,
                    member,
                )?);
                additions.spends.push(spend);
            }
        }
        let event = delta.projection("E074")?;
        self.order = self.order.checked_add(1).ok_or(Hold::Stale)?;
        self.uptake = None;
        self.adopted = None;
        self.message = None;
        self.delivery = None;
        self.consumption = None;
        // T19 preserves the owner phase. A delivery or native proof from
        // the previous revision cannot attest the enlarged member set.
        self.appends.push(additions);
        self.proposal.members.extend(delta.members);
        self.proposal.slots.extend(delta.slots);
        self.save(j, op, event)
    }
    #[implements("FR-1572-AC-2")]
    fn assigned(&self, j: &Journal<'_>, ticket: &str) -> Result<Case, Hold> {
        let mut matches = self
            .issue
            .iter()
            .chain(&self.appends)
            .flat_map(|i| &i.changes)
            .filter(|r| r.ticket() == ticket);
        let req = matches.next().ok_or(Hold::Stale)?;
        if matches.next().is_some() {
            return Err(Hold::Conflict);
        }
        let (assigned, _) = change::assignment::historical(j, req)?;
        change::assignment::current_case(j, &assigned).map(|(current, _)| current)
    }
    fn deliver_changes(&self, j: &mut Journal<'_>) -> Result<(), Hold> {
        let issue = self.issue.as_ref().ok_or(Hold::Stale)?;
        if current(&j.rows, &self.proposal.id).and_then(|m| m.issue.as_ref()) != Some(issue) {
            return Err(Hold::Conflict);
        }
        for request in self
            .issue
            .iter()
            .chain(&self.appends)
            .flat_map(|i| &i.changes)
        {
            change::assignment::apply(j, request)?;
        }
        Ok(())
    }
    #[implements("FR-1572-AC-2")]
    fn relay(mut self, j: &mut Journal<'_>, receipt: Receipt) -> Result<Self, Hold> {
        let p = &self.proposal;
        if p.route != Route::Relay
            || receipt.assignment != p.id
            || receipt.order != self.order
            || receipt.epochs != p.epochs()
            || !receipt.proof.valid()
            || !receipt.message.valid()
            || receipt.generation.validate().is_err()
        {
            return Err(Hold::Stale);
        }
        if self
            .issue
            .as_ref()
            .is_some_and(|issue| issue.offered.is_some())
            && matches!(receipt.proof.issuer.as_str(), "E098" | "E101")
        {
            let paired = if receipt.proof.issuer == "E098" {
                self.consumption.as_ref()
            } else {
                self.delivery.as_ref()
            };
            if receipt
                .delivery_scope
                .as_ref()
                .is_none_or(|scope| !scope.attempt.valid() || scope.session.validate().is_err())
                || paired.is_some_and(|other| other.delivery_scope != receipt.delivery_scope)
            {
                return Err(Hold::Unverified(
                    "M12 exact successor Relay attempt and session",
                ));
            }
        }
        let op = receipt.proof.clone();
        match (self.phase, op.issuer.as_str()) {
            (
                Phase::DispatchPending | Phase::Delivered | Phase::Active | Phase::Adopted,
                "E094",
            ) if self.order > 1 && self.message.is_none() => {
                self.message = Some(receipt);
            }
            (Phase::Committed, "E094") => {
                self.phase = Phase::DispatchPending;
                self.message = Some(receipt);
            }
            (Phase::Committed, "E095") => {}
            (Phase::DispatchPending | Phase::Delivered, "E107")
                if self.message.as_ref().is_some_and(|old| {
                    old.message == receipt.message && old.generation != receipt.generation
                }) =>
            {
                self.message = Some(receipt);
                self.phase = Phase::DispatchPending;
                self.delivery = None;
                self.consumption = None;
                self.uptake = None;
            }
            (Phase::DispatchPending | Phase::Delivered | Phase::Adopted | Phase::Active, kind)
                if self.message.as_ref().is_some_and(|r| {
                    r.message == receipt.message && r.generation == receipt.generation
                }) =>
            {
                match kind {
                    "E098" if self.delivery.is_none() => {
                        if self.phase == Phase::DispatchPending {
                            self.phase = Phase::Delivered;
                        }
                        self.delivery = Some(receipt);
                    }
                    "E101" if self.consumption.is_none() => self.consumption = Some(receipt),
                    "E342" if matches!(self.phase, Phase::DispatchPending | Phase::Delivered) => {
                        self.phase = Phase::Committed;
                        self.message = None;
                        self.delivery = None;
                        self.consumption = None;
                    }
                    _ => return Err(Hold::Conflict),
                }
            }
            _ => return Err(Hold::Stale),
        }
        self.save(j, &op, None)
    }
    #[implements("FR-1572-AC-2")]
    fn acknowledge(
        mut self,
        j: &mut Journal<'_>,
        native: Native,
        dispatch: &Original,
    ) -> Result<Self, Hold> {
        if !matches!(
            self.phase,
            Phase::Committed | Phase::DispatchPending | Phase::Delivered
        ) && !(self.order > 1 && matches!(self.phase, Phase::Adopted | Phase::Active))
            || native.order != self.proposal.id
            || native.revision != self.order
            || native.epochs != self.proposal.epochs()
            || native.holder.issued_id != self.proposal.lane
            || native.dispatch != *dispatch
            || dispatch.issuer != "E067"
            || !dispatch.valid()
            || native.receipt.issuer != "E333"
            || !native.receipt.valid()
            || native.seat.validate().is_err()
            || native.grant.validate().is_err()
            || [
                &native.holder,
                &native.session,
                &native.generation,
                &native.role_assignment,
                &native.turn,
                &native.invocation,
                &native.attempt,
            ]
            .iter()
            .any(|v| v.validate().is_err())
        {
            return Err(Hold::Unverified("M26 dispatch and M27 seat for E333"));
        }
        let op = native.receipt.clone();
        self.uptake = Some(native);
        self.save(j, &op, None)
    }
    #[implements("FR-1572-AC-2")]
    #[implements("FR-1584-AC-6")]
    fn adoption_guards(&self, j: &Journal<'_>, native: &Native) -> Result<(), Hold> {
        if native.order != self.proposal.id
            || native.revision != self.order
            || native.epochs != self.proposal.epochs()
            || self.uptake.as_ref() != Some(native)
            || self.adopted.is_some()
            || !self.fenced.is_empty()
            || current(&j.rows, &self.proposal.id) != Some(self)
        {
            return Err(Hold::Stale);
        }
        match (&self.proposal.route, self.phase) {
            (Route::Native, Phase::Committed | Phase::Active | Phase::Adopted) => {}
            (Route::Relay, Phase::Delivered | Phase::Active | Phase::Adopted)
                if self
                    .delivery
                    .as_ref()
                    .is_some_and(|r| r.generation == native.generation)
                    && self
                        .consumption
                        .as_ref()
                        .is_some_and(|r| r.generation == native.generation) => {}
            _ => return Err(Hold::Unverified("original delivery and E101")),
        }
        if let Some(basis) = self.issue.as_ref().and_then(|issue| issue.offered.as_ref())
            && self.consumption.as_ref().is_some_and(|receipt| {
                basis
                    .acceptance
                    .matches_offer_consumption(&receipt.message, &receipt.proof)
            })
        {
            return Err(Hold::Unverified("independent successor E101"));
        }
        Ok(())
    }

    fn adopt(self, j: &mut Journal<'_>, native: &Native) -> Result<Self, Hold> {
        self.adopt_with_case(j, native, None)
    }

    #[implements("FR-1584-AC-5", "FR-1584-AC-6")]
    fn adopt_with_case(
        mut self,
        j: &mut Journal<'_>,
        native: &Native,
        case: Option<AdoptionCommit>,
    ) -> Result<Self, Hold> {
        self.adoption_guards(j, native)?;
        let issue = self.issue.as_ref().ok_or(Hold::Conflict)?;
        if issue.offered.is_some() != case.is_some() {
            return Err(Hold::Unverified("M12 offered adoption case compare"));
        }
        let mut successors = BTreeMap::new();
        for request in self
            .issue
            .iter()
            .chain(&self.appends)
            .flat_map(|i| &i.changes)
        {
            let case = change::assignment::successor(j, request)?;
            successors.insert(case.ticket, case.revision);
        }
        let body = (
            &issue,
            &self.appends,
            &native,
            &self.delivery,
            &self.consumption,
            &successors,
        );
        let op = match &case {
            Some(case) => journal::key("E075", &(body, case))?,
            None => journal::key("E075", &body)?,
        };
        let receipt = OriginalEvidence {
            source: SubjectRevision {
                subject: QualifiedRef {
                    kind: "adoption".into(),
                    issuer: "Board".into(),
                    issued_id: op.id.clone(),
                },
                revision: self.order.to_string(),
            },
            // The owner record already retains every field in body. E075
            // addresses those exact bytes. Copying the full issue again as
            // a JSON byte array can exceed the journal limit on transfer.
            bytes: serde_json::to_vec(&(&op, native, &successors)).map_err(|_| Hold::Conflict)?,
        };
        receipt.validate().map_err(|_| Hold::Conflict)?;
        self.adopted = Some(Adoption {
            native: native.clone(),
            receipt,
            successors,
            offered: case,
        });
        if self.phase != Phase::Active {
            self.phase = Phase::Adopted;
        }
        self.save(j, &op, Some(op.clone()))
    }
}

#[implements("FR-1572-AC-2")]
pub(in crate::plan::authority) fn issued_change(
    rows: &[journal::Record],
    request: &change::assignment::Request,
) -> bool {
    moves(rows).any(|m| {
        m.issue
            .iter()
            .chain(&m.appends)
            .any(|issue| issue.changes.contains(request))
            && current(rows, &m.proposal.id).is_some_and(|head| {
                !head.phase.terminal() && head.fenced.is_empty() && head.issue == m.issue
            })
    })
}

#[implements("FR-1572-AC-1", "FR-1572-AC-3")]
pub(in crate::plan::authority) fn spends(
    rows: &[journal::Record],
) -> impl Iterator<Item = &grant::Spend> {
    moves(rows)
        .filter(|m| current(rows, &m.proposal.id) == Some(*m))
        .flat_map(|m| m.issue.iter().chain(&m.appends))
        .flat_map(|i| &i.spends)
}

/// Resolve an exact command through the issuing owner. Legacy scopes do not
/// establish either a proposal or a successful provider publication.
pub(super) fn lane_free(rows: &[journal::Record], lane: &str) -> bool {
    !moves(rows).any(|m| {
        m.proposal.lane == lane && current(rows, &m.proposal.id) == Some(m) && !m.phase.terminal()
    })
}
pub(super) fn settled(rows: &[journal::Record]) -> Result<(), Hold> {
    if moves(rows).any(|m| current(rows, &m.proposal.id) == Some(m) && !m.phase.terminal()) {
        return Err(Hold::Unverified("M12 outstanding custody"));
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Input {
    Reserve,
    Issue,
    Propose(Box<Proposal>),
    Append(Box<Proposal>),
    Relay(Receipt),
    Supersede(Receipt, Box<Proposal>, Original),
    Uptake(Box<Native>, Original),
    Adopt(Box<Native>),
    AdoptOffered {
        native: Box<Native>,
        case: Box<CaseAttempt>,
    },
    Update(Disposition),
    MissedUptake(Box<intervention::Ledger>),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    assignment: Original,
    revision: u64,
    input: Input,
}

#[implements("FR-1572-AC-1", "FR-1572-AC-2", "FR-1572-AC-5")]
fn authorize(j: &mut Journal<'_>, p: &Proposal) -> Result<(), Hold> {
    if capacity::exact(&j.rows, &p.capacity) != Some(&p.capacity) {
        return Err(Hold::Unverified("M13 original E081 offer"));
    }
    ingress::require(j, "Seat", &(p, &p.pass))?;
    ingress::require(j, "Declaration", &(&p.role, &p.members))?;
    ingress::require(j, "Resource", &(&p.capacity, &p.reservation, &p.slots))?;
    ingress::require(j, "Custody", &(&p.lane, &p.members, &p.slots))?;
    ingress::require(j, "Case", &(&p.plan, &p.members))?;
    if p.members.iter().any(|m| m.change.is_some()) {
        let planner = j
            .program
            .scope()
            .planner
            .clone()
            .ok_or(Hold::Unverified("M05 planner"))?;
        ingress::require(j, "Planner", &(planner, &p.plan, &p.members, &p.lane))?;
        approved(&j.rows, p)?;
    }
    Ok(())
}

#[implements("FR-1572-AC-1", "FR-1572-AC-2", "FR-1572-AC-5", "FR-1584-AC-7")]
pub(super) fn accept(j: &mut Journal<'_>, op: &Original, request: Request) -> Result<(), Hold> {
    let prior = current(&j.rows, &request.assignment).cloned();
    if prior.as_ref().map_or(0, |m| m.revision) != request.revision {
        return Err(Hold::Stale);
    }
    let subject = (op, &request);
    match &request.input {
        Input::Propose(p)
            if p.id == request.assignment
                && op == &journal::key("M12-T01", &p.id)?
                && prior.is_none() =>
        {
            authorize(j, p)?;
            Move::propose(j, *p.clone())?;
        }
        Input::Reserve | Input::Issue => {
            let m = prior.ok_or(Hold::Stale)?;
            let reserve = matches!(&request.input, Input::Reserve);
            if *op != journal::key(if reserve { "M12-T02" } else { "M12-T05" }, &m.proposal.id)? {
                return Err(Hold::Conflict);
            }
            authorize(j, &m.proposal)?;
            if reserve {
                m.reserve(j)?;
            } else {
                m.issue(j)?.deliver_changes(j)?;
            }
        }
        Input::Append(delta) => {
            authorize(j, delta)?;
            let before = prior.ok_or(Hold::Stale)?;
            let appended = before.append(j, op, *delta.clone())?;
            appended.deliver_changes(j)?;
        }
        Input::Relay(r) if &r.proof == op => {
            ingress::require(j, "Relay", &subject)?;
            prior.ok_or(Hold::Stale)?.relay(j, r.clone())?;
        }
        Input::Supersede(receipt, successor, settlement)
            if receipt.proof == *op && op.issuer == "E106" =>
        {
            let mut m = prior.ok_or(Hold::Stale)?;
            if m.proposal.route != Route::Relay
                || !matches!(
                    m.phase,
                    Phase::Committed | Phase::DispatchPending | Phase::Delivered
                )
                || receipt.assignment != m.proposal.id
                || receipt.order != m.order
                || receipt.epochs != m.proposal.epochs()
                || m.message.as_ref().is_some_and(|prev| {
                    prev.message != receipt.message || prev.generation != receipt.generation
                })
                || !receipt.message.valid()
                || !m.fenced.is_empty()
            {
                return Err(Hold::Conflict);
            }
            for authority in [
                "Relay",
                "Custody",
                "Seat",
                "Resource",
                "Case",
                "Declaration",
                "Planner",
            ] {
                ingress::require(j, authority, &subject)?;
            }
            approved(&j.rows, successor)?;
            if capacity::exact(&j.rows, &successor.capacity) != Some(&successor.capacity) {
                return Err(Hold::Stale);
            }
            m.fenced = m
                .proposal
                .members
                .iter()
                .map(|m| m.case.subject.issued_id.clone())
                .collect();
            m.previous = Some(m.phase);
            m.phase = Phase::TransferPending;
            m.transfer(j, op, settlement, successor, &None)?;
        }
        Input::Uptake(n, dispatch) if &n.receipt == op => {
            verify_opening(j, n)?;
            ingress::require(j, "Dispatch", &subject)?;
            ingress::require(j, "Seat", &subject)?;
            prior
                .ok_or(Hold::Stale)?
                .acknowledge(j, *n.clone(), dispatch)?;
        }
        Input::Adopt(n) => {
            let m = prior.ok_or(Hold::Stale)?;
            let _ = authorize_adoption(j, &m, op, n, &subject)?;
            m.adopt(j, n)?;
        }
        Input::AdoptOffered { native, case } => {
            let m = prior.ok_or(Hold::Stale)?;
            let relay = authorize_adoption(j, &m, op, native, &subject)?;
            m.adopt_offered(j, op, native, case, relay)?;
        }
        Input::MissedUptake(duty) => {
            let m = prior.ok_or(Hold::Stale)?;
            let deadline = m.missed(crate::work_scope::now_ms())?;
            if !duty.uptake_seat().valid() || duty.uptake_seat().issuer != "M27" {
                return Err(Hold::Unverified("M27 exact missed uptake seat"));
            }
            let absence = (
                "E333.complete_absence",
                &m.proposal.id,
                m.order,
                m.proposal.epochs(),
                &m.proposal.lane,
                duty.uptake_seat(),
                duty.uptake_generation(),
                deadline,
            );
            let readback = ingress::require(j, "Runtime", &absence)?;
            if m.proposal.route == Route::Relay {
                ingress::require(j, "Relay", &subject)?;
            }
            if &journal::key("E084", &absence)? != op {
                return Err(Hold::Conflict);
            }
            intervention::missed_uptake(
                j,
                op,
                &m.proposal.id,
                &m.proposal.actor,
                deadline,
                duty,
                &readback,
            )?;
        }
        Input::Update(Disposition::FenceOffer(offer)) => {
            let before = prior.ok_or(Hold::Stale)?;
            let authority = handoff::OriginAuthority {
                coordinator: ingress::require(j, "Operator", &subject)?,
                declaration: ingress::require(j, "Declaration", &subject)?,
                case: ingress::require(j, "Case", &subject)?,
                registration: ingress::require(j, "Seat", &subject)?,
            };
            before.fence_offer(j, op, authority, offer)?;
        }
        Input::Update(Disposition::WithdrawOffer(withdrawal)) => {
            let before = prior.ok_or(Hold::Stale)?;
            ingress::require(j, "Custody", &subject)?;
            ingress::require(j, "Case", &subject)?;
            before.withdraw_offer(j, op, withdrawal)?;
        }
        Input::Update(Disposition::Transfer {
            settled,
            successor,
            offer: Some(acted),
        }) => {
            let before = prior.ok_or(Hold::Stale)?;
            for owner in ["Resource", "Declaration", "Case", "Custody"] {
                ingress::require(j, owner, &subject)?;
            }
            if capacity::exact(&j.rows, &successor.capacity) != Some(&successor.capacity) {
                return Err(Hold::Unverified("M13 original E081 offer"));
            }
            let basis = handoff::qualify_issue(j, op, settled, acted, &before, successor)?;
            before.transfer_with_basis(
                j,
                op,
                settled,
                successor,
                &Some(acted.clone()),
                Some(basis),
            )?;
        }
        Input::Update(d) => {
            let owner = match d {
                Disposition::Activate(_) => "Case",
                Disposition::Return(..) => {
                    ingress::require(j, "Case", &subject)?;
                    "Custody"
                }
                Disposition::Deny | Disposition::Fence(_) => "Operator",
                Disposition::Replace(_) => {
                    ingress::require(j, "Seat", &subject)?;
                    "Dispatch"
                }
                Disposition::Uncertain(_) => "Resource",
                Disposition::Elapsed(_) => {
                    ingress::require(j, "Resource", &subject)?;
                    "Custody"
                }
                Disposition::Offer(_)
                | Disposition::FenceOffer(_)
                | Disposition::WithdrawOffer(_) => {
                    return Err(Hold::Refused(
                        "M12 offered handoff requires owner originals",
                    ));
                }
                Disposition::Transfer { successor, .. } => {
                    for authority in [
                        "Relay",
                        "Seat",
                        "Planner",
                        "Resource",
                        "Declaration",
                        "Case",
                    ] {
                        ingress::require(j, authority, &subject)?;
                    }
                    approved(&j.rows, successor)?;
                    if capacity::exact(&j.rows, &successor.capacity) != Some(&successor.capacity)
                        || successor.program.subject.issued_id != j.program.name()
                    {
                        return Err(Hold::Conflict);
                    }
                    "Custody"
                }
                Disposition::Rollback(_) => {
                    ingress::require(j, "Relay", &subject)?;
                    "Custody"
                }
                Disposition::Release | Disposition::Withdraw => "Custody",
            };
            ingress::require(j, owner, &subject)?;
            prior.ok_or(Hold::Stale)?.update(j, op, d.clone())?;
        }
        _ => return Err(Hold::Conflict),
    }
    Ok(())
}

#[implements("FR-1572-AC-2", "FR-1584-AC-6")]
fn authorize_adoption(
    j: &mut Journal<'_>,
    movement: &Move,
    op: &Original,
    native: &Native,
    subject: &impl Serialize,
) -> Result<Option<SuccessorRelayProof>, Hold> {
    verify_opening(j, native)?;
    let offered = movement
        .issue
        .as_ref()
        .and_then(|issue| issue.offered.as_ref());
    if offered.is_some() {
        ingress::require(j, "Runtime", native)?;
    }
    ingress::require(j, "Seat", subject)?;
    ingress::require(j, "Declaration", subject)?;
    if control::enabled(j, &movement.proposal.lane)? != movement.proposal.control {
        return Err(Hold::Stale);
    }
    match (&movement.proposal.route, offered) {
        (Route::Relay, Some(basis)) => {
            let lineage = movement.successor_lineage(op, &basis.issued, native)?;
            Ok(Some(SuccessorRelayProof {
                relay: ingress::require(j, "Relay", &lineage)?,
                dispatch: ingress::require(j, "Dispatch", &lineage)?,
            }))
        }
        (route, _) => {
            ingress::require(j, "Dispatch", subject)?;
            if *route == Route::Relay {
                ingress::require(j, "Relay", subject)?;
            }
            Ok(None)
        }
    }
}

#[implements("FR-1572-AC-1", "FR-1572-AC-2", "FR-1572-AC-5")]
pub(in crate::plan::authority) fn assign(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    actor: &str,
    tickets: &[String],
    lane: &str,
) -> Result<AssignReport, Hold> {
    let mut j = Journal::open(store, p)?;
    let pass = pass::working(&j, actor)?;
    if tickets.is_empty() || tickets.iter().collect::<BTreeSet<_>>().len() != tickets.len() {
        return Err(Hold::Conflict);
    }
    let mut orders = moves(&j.rows).filter(|m| {
        current(&j.rows, &m.proposal.id) == Some(m)
            && matches!(
                m.phase,
                Phase::Proposed | Phase::Reserved | Phase::Committed
            )
            && m.proposal.pass == pass
            && m.proposal.lane == lane
            && m.proposal.actor == actor
            && m.proposal.members.len() == tickets.len()
            && m.proposal
                .members
                .iter()
                .filter_map(|m| m.change.as_ref().map(|(case, _)| &case.ticket))
                .eq(tickets)
    });
    let proposal = orders
        .next()
        .ok_or(Hold::Unverified(
            "M12 original coordinator order and owner reservations",
        ))?
        .proposal
        .clone();
    if orders.next().is_some() {
        return Err(Hold::Conflict);
    }
    drop(orders);
    let mut order = Move::propose(&mut j, proposal)?;
    if order.phase == Phase::Proposed {
        authorize(&mut j, &order.proposal)?;
        order = order.reserve(&mut j)?;
    }
    if order.phase == Phase::Reserved {
        authorize(&mut j, &order.proposal)?;
        order = order.issue(&mut j)?;
    }
    if order.phase == Phase::Committed {
        order.deliver_changes(&mut j)?;
    }
    Err(Hold::Unverified("M17 exact committed publication receipt"))
}

impl Move {
    #[implements("FR-1572-AC-2", "FR-1584-AC-6")]
    fn successor_lineage<'a>(
        &'a self,
        op: &'a Original,
        issued: &'a handoff::Issued,
        native: &'a Native,
    ) -> Result<SuccessorLineage<'a>, Hold> {
        let delivery = self
            .delivery
            .as_ref()
            .ok_or(Hold::Unverified("M12 original successor E098"))?;
        let consumption = self
            .consumption
            .as_ref()
            .ok_or(Hold::Unverified("M12 original successor E101"))?;
        if delivery.proof.issuer != "E098"
            || consumption.proof.issuer != "E101"
            || delivery.message != consumption.message
            || delivery.delivery_scope.is_none()
            || delivery.delivery_scope != consumption.delivery_scope
            || delivery
                .delivery_scope
                .as_ref()
                .is_none_or(|scope| scope.session != native.session)
            || delivery.generation != native.generation
            || consumption.generation != native.generation
        {
            return Err(Hold::Unverified(
                "M12 exact successor Relay and Runtime lineage",
            ));
        }
        Ok(SuccessorLineage {
            adoption: op,
            issued,
            delivery,
            consumption,
            native,
        })
    }

    #[implements("FR-1584-AC-7")]
    fn fence_offer(
        mut self,
        j: &mut Journal<'_>,
        op: &Original,
        authority: handoff::OriginAuthority,
        request: &handoff::TransferRequest,
    ) -> Result<Self, Hold> {
        let member = self
            .proposal
            .members
            .iter()
            .find(|member| member.case.subject == request.member.subject)
            .ok_or(Hold::Unverified("M12 offered predecessor member"))?;
        let revision = if let Some((case, _)) = &member.change {
            self.assigned(j, &case.ticket)?.revision.to_string()
        } else {
            member.case.revision.clone()
        };
        let id = member.case.subject.issued_id.clone();
        let cases = BTreeSet::from([id.clone()]);
        if !request.valid()
            || request.recipient.declarations != member.declarations
            || request.member.revision != revision
            || request.epoch != member.epoch
            || (member.change.is_some() && request.case_owner != "M06")
            || request.successor == self.proposal.id
            || request.recipient.lane == self.proposal.lane
            || j.program.scope().assigner() != Some(request.coordinator.as_str())
            || (request.sender != request.coordinator && request.sender != self.proposal.lane)
            || current(&j.rows, &request.successor).is_some()
            || self.issue.is_none()
            || &journal::key("E076", &(&self.proposal.id, self.order, request))? != op
            || self.returned.contains(&id)
            || self.transferred.contains(&id)
            || protection::writing(&j.rows, &self.proposal.id)
            || moves(&j.rows).any(|movement| {
                movement
                    .transfer_request
                    .as_ref()
                    .is_some_and(|old| old.request.send == request.send && &old.operation != op)
            })
        {
            return Err(Hold::Refused("M12 exact Coordinator transfer request"));
        }
        let fence = if self.phase == Phase::TransferPending {
            let existing = self
                .transfer_request
                .as_ref()
                .filter(|_| self.fenced == cases)
                .ok_or(Hold::Unverified("M12 exact offered predecessor fence"))?;
            existing.fence.clone()
        } else {
            if !self.fenced.is_empty()
                || !matches!(
                    self.phase,
                    Phase::Committed
                        | Phase::DispatchPending
                        | Phase::Delivered
                        | Phase::Adopted
                        | Phase::Active
                )
            {
                return Err(Hold::Stale);
            }
            self.previous = Some(self.phase);
            self.phase = Phase::TransferPending;
            self.fenced = cases;
            op.clone()
        };
        self.transfer_request = Some(Box::new(handoff::Origin {
            operation: op.clone(),
            fence,
            authorization: authority,
            predecessor: self.proposal.id.clone(),
            predecessor_lane: self.proposal.lane.clone(),
            order: self.order,
            request: request.clone(),
        }));
        self.save(j, op, None)
    }

    #[implements("FR-1584-AC-3", "FR-1584-AC-5", "FR-1584-AC-6")]
    fn adopt_offered(
        self,
        j: &mut Journal<'_>,
        op: &Original,
        native: &Native,
        case: &CaseAttempt,
        relay: Option<SuccessorRelayProof>,
    ) -> Result<(), Hold> {
        self.adoption_guards(j, native)?;
        let issue = self.issue.as_ref().ok_or(Hold::Stale)?;
        let basis = issue
            .offered
            .as_ref()
            .ok_or(Hold::Unverified("M12 offered issue"))?;
        let [member] = self.proposal.members.as_slice() else {
            return Err(Hold::Unverified("M12 exact offered adoption member"));
        };
        if basis.issued.order != self.order
            || basis.issued.epoch != member.epoch
            || basis.issued.member != member.case
            || &journal::key(
                "M12-AdoptionRequested",
                &(&basis.issued, native, &case.attempted),
            )? != op
        {
            return Err(Hold::Conflict);
        }
        if member.declarations != basis.origin.request.recipient.declarations
            || member.declarations != case.recipient
            || member.declarations != case.current.declarations
        {
            return Err(Hold::Unverified(
                "M12 exact offered role and task-kind declarations",
            ));
        }
        let read = &case.current;
        let expected = match issue.changes.as_slice() {
            [request] => {
                let (expected, _) = change::assignment::historical(j, request)?;
                let (local, owner) = change::assignment::current_case(j, &expected)?;
                if read.owner != owner || read.observed.revision != local.revision.to_string() {
                    return Err(Hold::Unverified("exact M06 current case original"));
                }
                SubjectRevision {
                    subject: member.case.subject.clone(),
                    revision: expected.revision.to_string(),
                }
            }
            [] if read.owner.issuer == basis.origin.request.case_owner => member.case.clone(),
            _ => return Err(Hold::Unverified("M12 exact case owner read")),
        };
        if case.attempted != expected
            || read.issued != basis.issued
            || read.observed.subject != member.case.subject
            || read.observed.validate().is_err()
            || !read.owner.valid()
        {
            return Err(Hold::Unverified("M12 exact attempted case revision"));
        }
        let owner = handoff::CaseOwnerProof {
            original: read.owner.clone(),
            fence: ingress::require(j, "Case", &(op, read, &member.declarations.task_kind))?,
        };
        let observed = read.observed.clone();
        if observed != expected {
            let refusal = handoff::AdoptionRefusal {
                occurred_at: crate::factory::model::Timestamp::from_millis(
                    crate::work_scope::now_ms(),
                )
                .map_err(|_| Hold::Stale)?,
                offer: basis.origin.request.offer.clone(),
                issued: basis.issued.clone(),
                adoption: op.clone(),
                attempted: expected,
                observed,
                case_owner: owner,
            };
            let event = journal::key("M12-AdoptionCompareRefused", &refusal)?;
            commit(j, &event, Movement::AdoptionRefused(Box::new(refusal)))?;
            return Err(Hold::Refused("M12 adoption case revision moved"));
        }
        self.adopt_with_case(
            j,
            native,
            Some(AdoptionCommit {
                operation: op.clone(),
                case: observed,
                owner,
                relay,
            }),
        )?;
        Ok(())
    }

    #[implements("FR-1572-AC-3", "FR-1584-AC-4")]
    fn withdraw_offer(
        mut self,
        j: &mut Journal<'_>,
        op: &Original,
        withdrawal: &OfferWithdrawal,
    ) -> Result<(), Hold> {
        if op.issuer != "M49"
            || !op.valid()
            || current(&j.rows, &self.proposal.id) != Some(&self)
            || !matches!(
                self.phase,
                Phase::Committed
                    | Phase::DispatchPending
                    | Phase::Delivered
                    | Phase::Adopted
                    | Phase::Active
            )
        {
            return Err(Hold::Stale);
        }
        let (origin, issued) = handoff::withdrawable(&j.rows, &withdrawal.offer)?;
        let id = &withdrawal.case.subject.issued_id;
        let mut members = self
            .proposal
            .members
            .iter()
            .filter(|member| &member.case.subject.issued_id == id);
        let member = members
            .next()
            .filter(|member| {
                member.case.subject == withdrawal.case.subject && member.epoch == withdrawal.epoch
            })
            .ok_or(Hold::Unverified("M12 withdrawal case member"))?;
        if members.next().is_some() {
            return Err(Hold::Unverified("M12 unambiguous withdrawal case member"));
        }
        let case_revision = match &member.change {
            Some((case, _)) => {
                let request = self
                    .issue
                    .iter()
                    .chain(&self.appends)
                    .flat_map(|i| &i.changes)
                    .find(|request| request.ticket() == case.ticket)
                    .ok_or(Hold::Stale)?;
                let (expected, _) = change::assignment::historical(j, request)?;
                change::assignment::current_case(j, &expected)?
                    .0
                    .revision
                    .to_string()
            }
            None => member.case.revision.clone(),
        };
        let matches_binding = if let Some(issued) = issued {
            issued.assignment == withdrawal.assignment
                && issued.order == withdrawal.order
                && issued.epoch == withdrawal.epoch
                && issued.member.subject == withdrawal.case.subject
        } else {
            is_offer_predecessor(&self, origin)
                && origin.request.epoch == withdrawal.epoch
                && origin.request.member == withdrawal.case
        };
        if origin.operation != withdrawal.transfer
            || !matches_binding
            || self.proposal.id != withdrawal.assignment
            || self.order != withdrawal.order
            || case_revision != withdrawal.case.revision
            || self.fenced.contains(id)
            || self.transferred.contains(id)
            || self.returned.contains(id)
        {
            return Err(Hold::Unverified("M12 exact offered withdrawal"));
        }
        if protection::busy(
            &j.rows,
            &self.proposal.id,
            Some(&BTreeSet::from([id.clone()])),
        ) {
            return Err(Hold::Unverified("M31 member custody"));
        }
        self.active.remove(id);
        self.returned.insert(id.clone());
        if self.proposal.members.iter().all(|member| {
            let id = &member.case.subject.issued_id;
            self.returned.contains(id) || self.transferred.contains(id)
        }) {
            self.phase = Phase::Cancelled;
        }
        self.offer_withdrawal = Some(Box::new(withdrawal.clone()));
        self.save(j, op, Some(journal::key("E078", &(op, withdrawal))?))?;
        Ok(())
    }

    #[implements("FR-1572-AC-1", "FR-1572-AC-3", "FR-1572-AC-5")]
    fn transfer(
        self,
        j: &mut Journal<'_>,
        op: &Original,
        settled: &Original,
        proposal: &Proposal,
        offer: &Option<Original>,
    ) -> Result<Self, Hold> {
        self.transfer_with_basis(j, op, settled, proposal, offer, None)
    }

    #[implements("FR-1584-AC-6", "FR-1584-AC-8")]
    fn transfer_with_basis(
        mut self,
        j: &mut Journal<'_>,
        op: &Original,
        settled: &Original,
        proposal: &Proposal,
        offer: &Option<Original>,
        basis: Option<handoff::Basis>,
    ) -> Result<Self, Hold> {
        let expected = digest(proposal)?;
        if self.phase != Phase::TransferPending
            || self.previous.is_none()
            || self.fenced.is_empty()
            || (op.issuer != "E106" && current(&j.rows, &self.proposal.id) != Some(&self))
            || current(&j.rows, &proposal.id).is_some()
            || protection::busy(&j.rows, &self.proposal.id, Some(&self.fenced))
            || !matches!(op.issuer.as_str(), "M21" | "E106")
            || settled.issuer != "M49"
            || !settled.valid()
            || basis.is_none() && self.offered != offer.clone().map(|id| (id, expected))
            || offer
                .as_ref()
                .is_some_and(|o| o.issuer != "E105" || !o.valid())
            || proposal.members.len() != self.fenced.len()
            || proposal.lane == self.proposal.lane
            || proposal.members.iter().any(|next| {
                !self.fenced.contains(&next.case.subject.issued_id)
                    || !self.proposal.members.iter().any(|old| {
                        old.case.subject == next.case.subject
                            && old.declarations == next.declarations
                            && next.epoch > old.epoch
                            && old.change.as_ref().map(|(c, _)| &c.ticket)
                                == next.change.as_ref().map(|(c, _)| &c.ticket)
                    })
            })
        {
            return Err(Hold::Unverified("M12 transfer successor, grant or custody"));
        }
        proposal.validate_basis(j, Some(&self), basis.is_some())?;
        let mut issue = Issue {
            proposal: proposal.clone(),
            spends: vec![],
            changes: vec![],
            offered: basis.clone().map(Box::new),
        };
        for member in &proposal.members {
            if let Some((case, claim)) = &member.change {
                if let Some(basis) = &basis {
                    let spend = self
                        .assignment_spend(&case.ticket)
                        .ok_or(Hold::Unverified("original assignment settlement"))?;
                    if &spend.claim != claim {
                        return Err(Hold::Conflict);
                    }
                    issue.changes.push(change::assignment::Request::offered(
                        case,
                        &proposal.lane,
                        spend,
                        member,
                        &basis.issued.event,
                    )?);
                    continue;
                }
                if spends(&j.rows).any(|s| {
                    s.claim.ticket == case.ticket && s.claim.grant.approval == claim.grant.approval
                }) {
                    return Err(Hold::Conflict);
                }
                let spend = claim.spend(&proposal.id, member.epoch)?;
                issue.changes.push(change::assignment::Request::new(
                    case,
                    &proposal.lane,
                    &spend,
                    member,
                )?);
                issue.spends.push(spend);
            }
        }
        let successor = Self {
            proposal: proposal.clone(),
            revision: 1,
            order: 1,
            phase: Phase::Committed,
            previous: None,
            issue: Some(issue),
            appends: vec![],
            returned: BTreeSet::new(),
            message: None,
            delivery: None,
            consumption: None,
            uptake: None,
            adopted: None,
            active: BTreeSet::new(),
            fenced: BTreeSet::new(),
            transferred: BTreeSet::new(),
            offered: None,
            event: proposal.projection("E073")?,
            uncertain: None,
            transfer_request: None,
            offer_withdrawal: None,
        };
        self.active.retain(|id| !self.fenced.contains(id));
        self.transferred.append(&mut self.fenced);
        self.offered = None;
        let previous = self.previous.take().ok_or(Hold::Stale)?;
        self.phase = if self.transferred.len() + self.returned.len() == self.proposal.members.len()
        {
            Phase::Superseded
        } else {
            previous
        };
        self.revision = self.revision.checked_add(1).ok_or(Hold::Stale)?;
        self.event = Some(if let Some(basis) = &basis {
            basis.issued.event.clone()
        } else {
            journal::key(
                "E077",
                &(op, &self.proposal.id, &self.transferred, proposal, settled),
            )?
        });
        commit(
            j,
            op,
            Movement::Transfer {
                source: Box::new(self.clone()),
                successor: Box::new(successor.clone()),
                offer: offer.clone(),
                settlement: settled.clone(),
            },
        )?;
        successor.deliver_changes(j)?;
        Ok(self)
    }

    fn assignment_spend(&self, ticket: &str) -> Option<&grant::Spend> {
        self.issue
            .iter()
            .chain(&self.appends)
            .flat_map(|issue| &issue.changes)
            .find(|request| request.ticket() == ticket)
            .map(change::assignment::Request::retained_spend)
    }
    #[implements("FR-1572-AC-3", "FR-1572-AC-4")]
    fn update(
        mut self,
        j: &mut Journal<'_>,
        op: &Original,
        action: Disposition,
    ) -> Result<Self, Hold> {
        if current(&j.rows, &self.proposal.id) != Some(&self)
            || !op.valid()
            || self.phase.terminal()
        {
            return Err(Hold::Stale);
        }
        match &action {
            Disposition::Transfer { .. } | Disposition::Rollback(_)
                if protection::busy(&j.rows, &self.proposal.id, Some(&self.fenced)) =>
            {
                return Err(Hold::Unverified("M31 transfer custody"));
            }
            Disposition::Release | Disposition::Withdraw | Disposition::Elapsed(_)
                if protection::busy(&j.rows, &self.proposal.id, None) =>
            {
                return Err(Hold::Unverified("M31 release custody"));
            }
            _ => {}
        }
        if matches!(action, Disposition::Replace(_) | Disposition::Fence(_))
            && protection::writing(&j.rows, &self.proposal.id)
        {
            return Err(Hold::Unverified("M29 case intent"));
        }
        let mut emit = None;
        match action {
            Disposition::Deny if self.phase == Phase::Proposed && op.issuer == "Board" => {
                self.phase = Phase::Refused
            }
            Disposition::Uncertain(reservation)
                if op.issuer == "E008"
                    && self.phase == Phase::Reserved
                    && self.proposal.reservation == reservation
                    && self.uncertain.is_none() =>
            {
                self.uncertain = Some(op.clone());
            }
            // M12-ReservationElapsed is a local candidate. Neither M49
            // nor the resource port authorizes its clock, issuer or causal
            // binding. The uptake deadline is a different clock.
            Disposition::Elapsed(_) => {
                return Err(Hold::Unverified("M12 reservation_hold elapsed authority"));
            }
            Disposition::Activate(case)
                if matches!(self.phase, Phase::Adopted | Phase::Active)
                    && !self.fenced.contains(&case)
                    && !self.transferred.contains(&case)
                    && !self.returned.contains(&case)
                    && self
                        .proposal
                        .members
                        .iter()
                        .any(|m| m.case.subject.issued_id == case)
                    && self.adopted.is_some()
                    && op.issuer == "E040" =>
            {
                if !self.active.insert(case) {
                    return Err(Hold::Conflict);
                }
                self.phase = Phase::Active;
            }
            Disposition::Return(id, settlement)
                if self.phase == Phase::Active
                    && op.issuer == "M49"
                    && settlement.valid()
                    && !self.fenced.contains(&id)
                    && self.active.contains(&id) =>
            {
                if protection::busy(&j.rows, &self.proposal.id, Some(&[id.clone()].into())) {
                    return Err(Hold::Unverified("M31 member custody"));
                }
                self.active.remove(&id);
                self.returned.insert(id);
            }
            Disposition::Fence(cases)
                if op.issuer == "E076"
                    && !cases.is_empty()
                    && matches!(
                        self.phase,
                        Phase::Committed
                            | Phase::DispatchPending
                            | Phase::Delivered
                            | Phase::Adopted
                            | Phase::Active
                    )
                    && self.fenced.is_empty()
                    && cases.is_disjoint(&self.transferred)
                    && cases.iter().all(|id| {
                        self.proposal
                            .members
                            .iter()
                            .any(|m| m.case.subject.issued_id == *id)
                    }) =>
            {
                self.previous = Some(self.phase);
                self.phase = Phase::TransferPending;
                self.fenced.extend(cases);
            }
            Disposition::Replace(generation)
                if matches!(op.issuer.as_str(), "M26" | "E116")
                    && self
                        .adopted
                        .as_ref()
                        .is_some_and(|a| a.native.generation != generation)
                    && generation.validate().is_ok() =>
            {
                self.fenced.extend(
                    self.proposal
                        .members
                        .iter()
                        .map(|m| m.case.subject.issued_id.clone()),
                );
            }
            Disposition::Rollback(no_successor)
                if self.phase == Phase::TransferPending
                    && op.issuer == "M21"
                    && no_successor.issuer == "M49"
                    && no_successor.valid() =>
            {
                emit = Some(journal::key(
                    "E341",
                    &(op, &self.proposal.id, &self.fenced, &no_successor),
                )?);
                self.phase = self.previous.take().ok_or(Hold::Conflict)?;
                self.fenced.clear();
                self.offered = None;
                self.transfer_request = None;
            }
            Disposition::Offer(proposal)
                if op.issuer == "E105"
                    && self.phase == Phase::TransferPending
                    && self.offered.is_none() =>
            {
                self.offered = Some((op.clone(), digest(&proposal)?));
            }
            Disposition::Transfer {
                settled,
                successor,
                offer,
            } => return self.transfer(j, op, &settled, &successor, &offer),
            Disposition::Release
                if self.phase == Phase::Active
                    && op.issuer == "M49"
                    && self.fenced.is_empty()
                    && self.active.is_empty()
                    && self.returned.len() + self.transferred.len()
                        == self.proposal.members.len() =>
            {
                self.phase = Phase::Released
            }
            Disposition::Withdraw
                if op.issuer == "M49"
                    && !matches!(self.phase, Phase::TransferPending | Phase::Proposed) =>
            {
                self.phase = Phase::Cancelled;
                self.offer_withdrawal = None;
                emit = Some(journal::key("E078", op)?);
            }
            _ => return Err(Hold::Unverified("M12 case, fence or custody settlement")),
        }
        self.save(j, op, emit)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Disposition {
    Deny,
    Uncertain(Original),
    Elapsed(Original),
    Activate(String),
    Return(String, Original),
    Fence(BTreeSet<String>),
    FenceOffer(Box<handoff::TransferRequest>),
    Replace(QualifiedRef),
    Rollback(Original),
    Offer(Box<Proposal>),
    Transfer {
        settled: Original,
        successor: Box<Proposal>,
        offer: Option<Original>,
    },
    Release,
    Withdraw,
    WithdrawOffer(Box<OfferWithdrawal>),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OfferWithdrawal {
    pub(super) offer: handoff::Binding,
    pub(super) transfer: Original,
    pub(super) case: SubjectRevision,
    pub(super) epoch: u64,
    pub(super) assignment: Original,
    pub(super) order: u64,
}

/// Admission by exact original joins precedes the separate current claim.
/// Historical inspection intentionally survives an M12 fence.
#[implements("FR-1572-AC-1", "FR-1572-AC-2", "FR-1572-AC-5")]
pub(super) fn qualify<'a>(
    rows: &'a [journal::Record],
    scope: &CaseAuthorityCut,
    fresh: bool,
) -> Result<&'a Move, Hold> {
    scope.validate().map_err(|_| Hold::Conflict)?;
    let id = Original {
        issuer: "M12".into(),
        id: scope.assignment.subject.issued_id.clone(),
    };
    let head = current(rows, &id).ok_or(Hold::Unverified("M12 assignment"))?;
    let m = if fresh {
        head
    } else {
        moves(rows)
            .rev()
            .find(|m| {
                m.proposal.id == id
                    && m.adopted
                        .as_ref()
                        .is_some_and(|a| a.receipt == scope.adoption)
            })
            .ok_or(Hold::Stale)?
    };
    let issue = m
        .issue
        .iter()
        .chain(&m.appends)
        .find(|i| {
            i.proposal
                .members
                .iter()
                .any(|v| v.case.subject == scope.case)
        })
        .ok_or(Hold::Unverified("M12 issuance"))?;
    let p = &issue.proposal;
    let adoption = m.adopted.as_ref().ok_or(Hold::Unverified("E075"))?;
    let native = &adoption.native;
    let member = p
        .members
        .iter()
        .find(|v| v.case.subject == scope.case)
        .ok_or(Hold::Stale)?;
    let revision = if let Some((case, _)) = &member.change {
        let next = case.revision.checked_add(1).ok_or(Hold::Stale)?;
        if case.revision.to_string() != member.case.revision
            || adoption.successors.get(&case.ticket) != Some(&next)
        {
            return Err(Hold::Conflict);
        }
        next.to_string()
    } else {
        member.case.revision.clone()
    };
    if scope.pre_revision != revision
        || native.order != id
        || native.revision != m.order
        || native.epochs != m.proposal.epochs()
        || p.program != scope.program
        || scope.assignment.subject.issuer != "Board"
        || scope.assignment.subject.kind != "assignment"
        || scope.assignment.revision != native.revision.to_string()
        || member.epoch.to_string() != scope.assignment_epoch
        || member.declarations != scope.declarations
        || scope.adoption != adoption.receipt
        || native.holder != scope.holder
        || native.session != scope.native_session
        || native.generation != scope.native_generation
        || native.grant != scope.grant
        || native.role_assignment != scope.role_assignment
    {
        return Err(Hold::Conflict);
    }
    if fresh
        && (m.phase.terminal()
            || m.fenced.contains(&scope.case.issued_id)
            || m.transferred.contains(&scope.case.issued_id)
            || m.returned.contains(&scope.case.issued_id)
            || !m.active.contains(&scope.case.issued_id))
    {
        return Err(Hold::Refused("M12 current custody"));
    }
    Ok(m)
}

/// Read the current M12 owner cut for one case from Board's retained owner
/// journal. The caller supplies only the stable case identity; assignment,
/// epoch, adoption, native coordinates and declarations are reconstructed from
/// authenticated M12 records and then passed through the same current-custody
/// qualification used by protected decisions.
pub(crate) fn read_current(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    case: &QualifiedRef,
) -> Result<CaseAuthorityCut, Hold> {
    let journal = Journal::open(store, program)?;
    let mut matches = moves(&journal.rows).rev().filter(|movement| {
        current(&journal.rows, &movement.proposal.id) == Some(*movement)
            && movement.active.contains(&case.issued_id)
            && !movement.phase.terminal()
            && movement
                .proposal
                .members
                .iter()
                .any(|member| &member.case.subject == case)
    });
    let movement = matches
        .next()
        .ok_or(Hold::Unverified("M12 current assignment"))?;
    if matches.next().is_some() {
        return Err(Hold::Conflict);
    }
    let member = movement
        .proposal
        .members
        .iter()
        .find(|member| &member.case.subject == case)
        .ok_or(Hold::Stale)?;
    let (pre_revision, state) = if let Some((issued, _)) = &member.change {
        let assigned = movement.assigned(&journal, &issued.ticket)?;
        let current = journal
            .program
            .scope()
            .plan
            .change(&issued.ticket)
            .ok_or(Hold::Stale)?;
        let expected_revision = member
            .case
            .revision
            .parse::<u64>()
            .map_err(|_| Hold::Conflict)?
            .checked_add(1)
            .ok_or(Hold::Stale)?;
        if assigned.program != journal.program.name()
            || assigned.ticket != issued.ticket
            || assigned.revision != expected_revision
            || assigned.epoch != member.epoch
            || current.status.ended
            || current.status.state != "Assigned"
            || current.status.lane.as_deref() != Some(movement.proposal.lane.as_str())
        {
            return Err(Hold::Stale);
        }
        (assigned.revision.to_string(), current.status.state.clone())
    } else {
        return Err(Hold::Unverified("M12 current case owner read"));
    };
    let adoption = movement.adopted.as_ref().ok_or(Hold::Unverified("E075"))?;
    let native = &adoption.native;
    let cut = CaseAuthorityCut {
        program: movement.proposal.program.clone(),
        case: member.case.subject.clone(),
        pre_revision,
        state,
        assignment: SubjectRevision {
            subject: QualifiedRef {
                kind: "assignment".into(),
                issuer: "Board".into(),
                issued_id: movement.proposal.id.id.clone(),
            },
            revision: native.revision.to_string(),
        },
        assignment_epoch: member.epoch.to_string(),
        role_assignment: native.role_assignment.clone(),
        holder: native.holder.clone(),
        native_session: native.session.clone(),
        native_generation: native.generation.clone(),
        grant: native.grant.clone(),
        adoption: adoption.receipt.clone(),
        declarations: member.declarations.clone(),
    };
    qualify(&journal.rows, &cut, true)?;
    Ok(cut)
}

/// Recover one already issued M12 original and its exact M05 spends for the
/// production retry path. No proposal, reservation, spend, or publication is
/// written here; a missing or ambiguous original leaves the normal assign
/// route to decide whether it can start new work.
pub(crate) fn read_committed(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    actor: &str,
    tickets: &[String],
    lane: &str,
) -> Result<Option<crate::plan::assign::ProtectedAssignmentReadback>, Hold> {
    let journal = Journal::open(store, program)?;
    let mut matches = moves(&journal.rows).filter(|movement| {
        current(&journal.rows, &movement.proposal.id) == Some(*movement)
            && matches!(
                movement.phase,
                Phase::Committed
                    | Phase::DispatchPending
                    | Phase::Delivered
                    | Phase::Adopted
                    | Phase::Active
            )
            && movement.proposal.lane == lane
            && movement.proposal.actor == actor
            && movement.proposal.members.len() == tickets.len()
            && movement
                .proposal
                .members
                .iter()
                .filter_map(|member| member.change.as_ref().map(|(case, _)| &case.ticket))
                .eq(tickets)
    });
    let Some(movement) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(Hold::Conflict);
    }
    let issue = movement.issue.as_ref().ok_or(Hold::Stale)?;
    if issue.proposal != movement.proposal || issue.changes.len() != tickets.len() {
        return Err(Hold::Conflict);
    }
    for member in &movement.proposal.members {
        let Some((issued, _)) = &member.change else {
            continue;
        };
        let assigned = movement.assigned(&journal, &issued.ticket)?;
        let current = journal
            .program
            .scope()
            .plan
            .change(&issued.ticket)
            .ok_or(Hold::Stale)?;
        if assigned.program != journal.program.name()
            || assigned.ticket != issued.ticket
            || assigned.epoch != member.epoch
            || current.status.ended
            || current.status.state != "Assigned"
            || current.status.lane.as_deref() != Some(lane)
        {
            return Err(Hold::Stale);
        }
    }
    let assignment = movement.proposal.id.clone();
    let spends = issue
        .spends
        .iter()
        .map(|spend| {
            let member = movement
                .proposal
                .members
                .iter()
                .find(|member| {
                    member
                        .change
                        .as_ref()
                        .is_some_and(|(case, _)| case.ticket == spend.claim.ticket)
                })
                .ok_or(Hold::Conflict)?;
            let change = member.change.as_ref().ok_or(Hold::Conflict)?;
            if spend.assignment != assignment
                || spend.claim.ticket != change.0.ticket
                || spend.claim.lane != lane
                || spend.epoch != member.epoch
                || !grant::spent(
                    &journal.rows,
                    &spend.claim.ticket,
                    spend.epoch,
                    &assignment,
                    &spend.e036,
                    &spend.claim.grant.plan,
                    &spend.claim.grant.predecessor,
                    lane,
                )
            {
                return Err(Hold::Unverified("M12 exact E036 grant spend"));
            }
            let qualified = |kind: &str, original: &Original| QualifiedRef {
                kind: kind.into(),
                issuer: original.issuer.clone(),
                issued_id: original.id.clone(),
            };
            Ok(crate::plan::assign::ProtectedGrantSpendReadback {
                ticket: spend.claim.ticket.clone(),
                lane: spend.claim.lane.clone(),
                approval: qualified("grant_approval", &spend.claim.grant.approval),
                reservation: qualified("grant_reservation", &spend.claim.reservation),
                assignment: qualified("assignment", &spend.assignment),
                epoch: spend.epoch,
                spend: qualified("grant_spend", &spend.e036),
            })
        })
        .collect::<Result<Vec<_>, Hold>>()?;
    if spends.len() != tickets.len() {
        return Err(Hold::Unverified("M12 complete exact grant spend set"));
    }
    let qualified_assignment = QualifiedRef {
        kind: "assignment".into(),
        issuer: "Board".into(),
        issued_id: assignment.id.clone(),
    };
    Ok(Some(crate::plan::assign::ProtectedAssignmentReadback {
        assignment: SubjectRevision {
            subject: qualified_assignment,
            revision: movement.order.to_string(),
        },
        phase: format!("{:?}", movement.phase),
        publication: crate::plan::assign::ProtectedPublicationState::Unknown,
        lane: movement.proposal.lane.clone(),
        tickets: tickets.to_vec(),
        epochs: movement.proposal.epochs(),
        grant_spends: spends,
    }))
}

#[implements("FR-1572-AC-2")]
fn verify_opening(j: &mut Journal<'_>, n: &Native) -> Result<(), Hold> {
    let raw = j
        .pin()?
        .sources
        .get("Opening")
        .ok_or(Hold::Unverified("M26 retained invocation"))?;
    let original: Native =
        serde_json::from_str(raw).map_err(|_| Hold::Unverified("M26 opening"))?;
    if &original != n || n.dispatch.issuer != "E067" || n.attempt == n.invocation {
        return Err(Hold::Conflict);
    }
    Ok(())
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use ix_trace_rs::trace;
    fn reference(s: &str) -> QualifiedRef {
        QualifiedRef {
            kind: "fixture".into(),
            issuer: "test".into(),
            issued_id: s.into(),
        }
    }
    fn version(s: &str) -> SubjectRevision {
        SubjectRevision {
            subject: reference(s),
            revision: "1".into(),
        }
    }
    fn key(s: &str) -> Original {
        journal::key(s, &s).unwrap()
    }
    fn setup(j: &mut Journal<'_>, route: Route) -> Proposal {
        pass::start_fixture(j).unwrap();
        let actor = j.program.scope().coordinator.clone().unwrap();
        let lane = "host:work:lane".to_owned();
        let control = control::enabled(j, &lane).unwrap();
        let plan = Original {
            issuer: "M04".into(),
            id: j
                .program
                .scope()
                .originals
                .as_ref()
                .unwrap()
                .governing_id()
                .into(),
        };
        let mut members = vec![];
        for ticket in ["T-2", "T-3"] {
            let (case, verification) = j
                .rows
                .iter()
                .find_map(|r| match &r.fact {
                    Fact::Plan(record) => record.member(&plan, ticket),
                    _ => None,
                })
                .unwrap();
            let grant = grant::Grant {
                program: j.program.name().into(),
                revision: j.program.revision(),
                plan: plan.clone(),
                approval: key("M05"),
                predecessor: verification.clone(),
                members: ["T-2".into(), "T-3".into()].into(),
                lanes: [lane.clone()].into(),
            };
            let claim = grant::Claim {
                grant,
                ticket: ticket.into(),
                lane: lane.clone(),
                reservation: journal::key("M12", &ticket).unwrap(),
            };
            members.push(Member {
                case: SubjectRevision {
                    subject: reference(ticket),
                    revision: case.revision.to_string(),
                },
                declarations: DeclarationBinding {
                    role: version("role"),
                    task_kind: version("task"),
                    case_kind: version("Change"),
                    lifecycle: version("lifecycle"),
                    model: version("model"),
                },
                epoch: case.epoch + 1,
                change: Some((case.clone(), claim)),
                eligibility: journal::key("E038", &ticket).unwrap(),
            });
        }
        let kind = digest(&(
            &version("role"),
            members
                .iter()
                .map(|m| &m.declarations.task_kind)
                .collect::<Vec<_>>(),
        ))
        .unwrap();
        let capacity = capacity::Capacity {
            lane: lane.clone(),
            control,
            policy: key("Board"),
            kind,
            limit: 1,
            allocated: BTreeSet::new(),
            pending: BTreeSet::new(),
            observed: 1,
            expires: i64::MAX,
            measurement: key("E080"),
            inventory: key("E130"),
            status: capacity::Status::Available,
            retired: false,
            complete: true,
            overload: Some(false),
            recovered: false,
        };
        Proposal {
            capacity,
            id: key("M12"),
            program: SubjectRevision {
                subject: reference(j.program.name()),
                revision: activation(&j.program).unwrap(),
            },
            pass: pass::working(j, &actor).unwrap(),
            actor,
            lane,
            control,
            plan,
            role: version("role"),
            route,
            members,
            slots: ["host:work:lane:1".into()].into(),
            reservation: key("M13"),
            deadline: None,
        }
    }
    #[test]
    #[trace("FR-1573-AC-1", "FR-1573-AC-2")]
    fn overload_survives_another_resource_and_pause_until_exact_clearance() {
        use capacity::Status::*;
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let base = setup(&mut j, Route::Native).capacity;
        drop(j);
        for (i, (revision, other, control, status, overload, recovered, accepted)) in [
            (1, false, 1, Available, false, false, true),
            (2, false, 1, Overloaded, true, false, true),
            (1, true, 1, Available, false, false, true),
            (1, true, 1, Available, false, false, true),
            (3, false, 1, Available, false, false, false),
            (3, false, 2, Unavailable, false, false, true),
            (4, false, 3, Available, false, false, false),
            (4, false, 3, Overloaded, false, false, true),
            (5, false, 3, Unmeasured, false, true, true),
            (6, false, 3, Available, false, false, true),
        ]
        .into_iter()
        .enumerate()
        {
            if matches!(i, 5 | 6) {
                control::pause_fixture(&mut db, p.name(), &base.lane, control - 1, i == 5);
            }
            let mut sample = base.clone();
            sample.control = control;
            sample.status = status;
            sample.recovered = recovered;
            sample.overload = Some(overload);
            sample.observed = i as i64 + 1;
            sample.measurement = journal::key("E080", &i).unwrap();
            if other && i == 2 {
                sample.kind = "other".into();
            } else if other {
                sample.policy = key("other-policy");
            }
            let a = capacity::Assessment { revision, sample };
            let op = journal::key("E081", &a).unwrap();
            ingress::stage(&mut db, &op, ingress::Command::Assess(a.clone()));
            ingress::witness(&mut db, p.name(), &["Resource"], &(&op, &a));
            ingress::witness(&mut db, p.name(), &["Custody"], &a.sample);
            let current = crate::program_registry::fetch(&mut db, p.name()).unwrap();
            let mut j = Journal::recover(&mut db, &current).unwrap();
            let result = ingress::apply(&mut j, &op.id);
            assert_eq!(result.is_ok(), accepted, "assessment {i} {result:?}");
            if other {
                let measurement = journal::key("E080", &1).unwrap();
                let prior = capacity::by_measurement(&j.rows, &base.lane, &measurement.id).unwrap();
                assert_eq!(prior.status, Overloaded);
                assert_eq!(prior.kind, base.kind);
                assert_eq!(prior.policy, base.policy);
                assert!(capacity::latest(&j.rows, &base.lane).is_none());
            }
            if accepted {
                assert_eq!(capacity::exact(&j.rows, &a.sample), Some(&a.sample));
            }
        }
    }
    fn native(m: &Move) -> Native {
        Native {
            invocation: reference("invocation"),
            attempt: reference("attempt"),
            holder: reference(&m.proposal.lane),
            session: reference("seat"),
            generation: reference("generation"),
            seat: version("M27"),
            role_assignment: reference("assigned"),
            turn: reference("turn"),
            grant: version("active"),
            dispatch: key("E067"),
            receipt: key("E333"),
            order: m.proposal.id.clone(),
            revision: m.order,
            epochs: m.proposal.epochs(),
        }
    }
    fn scope(m: &Move, n: &Native) -> CaseAuthorityCut {
        member_scope(m, n, &m.proposal.members[0])
    }

    fn member_scope(m: &Move, n: &Native, member: &Member) -> CaseAuthorityCut {
        CaseAuthorityCut {
            program: m.proposal.program.clone(),
            case: member.case.subject.clone(),
            pre_revision: m.adopted.as_ref().unwrap().successors
                [&member.change.as_ref().unwrap().0.ticket]
                .to_string(),
            state: "Assigned".into(),
            assignment: SubjectRevision {
                subject: QualifiedRef {
                    kind: "assignment".into(),
                    issuer: "Board".into(),
                    issued_id: m.proposal.id.id.clone(),
                },
                revision: "1".into(),
            },
            assignment_epoch: member.epoch.to_string(),
            role_assignment: n.role_assignment.clone(),
            holder: n.holder.clone(),
            native_session: n.session.clone(),
            native_generation: n.generation.clone(),
            grant: n.grant.clone(),
            adoption: m.adopted.as_ref().unwrap().receipt.clone(),
            declarations: member.declarations.clone(),
        }
    }

    #[test]
    #[trace(
        "FR-1572-AC-1",
        "FR-1572-AC-2",
        "FR-1572-AC-3",
        "FR-1572-AC-5",
        "FR-061-AC-2"
    )]
    fn issue_batch_then_exact_change_successors_and_separate_native_or_relay_uptake() {
        for route in [Route::Relay, Route::Native] {
            let (mut db, p) = governing::Record::ready_fixture();
            enroll(&mut db, &p);
            let mut j = Journal::open(&mut db, &p).unwrap();
            let proposal = setup(&mut j, route.clone());
            let proposed = Move::propose(&mut j, proposal.clone()).unwrap();
            assert_eq!(proposed.phase, Phase::Proposed);
            let reserved = proposed.reserve(&mut j).unwrap();
            assert_eq!(spends(&j.rows).count(), 0);
            let op = journal::key("M12-T05", &reserved.proposal.id).unwrap();
            let command = ingress::Command::Assignment(Box::new(Request {
                assignment: reserved.proposal.id.clone(),
                revision: reserved.revision,
                input: Input::Issue,
            }));
            j.command = Some((op.clone(), ingress::fingerprint(&op, command.clone())));
            let issued = reserved.issue(&mut j).unwrap();
            j.command = None;
            assert_eq!(spends(&j.rows).count(), 2);
            let n = native(&issued);
            assert!(
                issued
                    .clone()
                    .acknowledge(&mut j, n.clone(), &key("foreign"))
                    .is_err()
            );
            let mut order = issued.acknowledge(&mut j, n.clone(), &n.dispatch).unwrap();
            assert!(order.clone().adopt(&mut j, &n).is_err());
            let p = j.program.clone();
            drop(j);
            ingress::stage(&mut db, &op, command);
            db.lose_owner_reply = true;
            let mut j = Journal::open(&mut db, &p).unwrap();
            ingress::apply(&mut j, &op.id).unwrap();
            assert_eq!(spends(&j.rows).count(), 2);
            let length = j.length;
            ingress::apply(&mut j, &op.id).unwrap();
            assert_eq!(spends(&j.rows).count(), 2);
            assert_eq!(length, j.length);
            assert_eq!(change_outcomes(&j.rows).count(), 2);
            if route == Route::Relay {
                for event in ["E094", "E098", "E101"] {
                    assert!(order.clone().adopt(&mut j, &n).is_err());
                    let receipt = Receipt {
                        message: key("message"),
                        proof: key(event),
                        generation: n.generation.clone(),
                        assignment: proposal.id.clone(),
                        order: 1,
                        epochs: proposal.epochs(),
                        delivery_scope: None,
                    };
                    order = order.relay(&mut j, receipt).unwrap();
                }
            }
            let adopted = order.adopt(&mut j, &n).unwrap();
            let cut = scope(&adopted, &n);
            assert_eq!(adopted.phase, Phase::Adopted);
            assert!(qualify(&j.rows, &cut, true).is_err());
            let active = adopted
                .update(
                    &mut j,
                    &key("E040"),
                    Disposition::Activate(cut.case.issued_id.clone()),
                )
                .unwrap();
            assert_eq!(qualify(&j.rows, &cut, true), Ok(&active));
            let mut foreign = cut.clone();
            foreign.declarations.role.revision = "other".into();
            assert!(qualify(&j.rows, &foreign, false).is_err());
            let replaced = active
                .update(
                    &mut j,
                    &key("M26"),
                    Disposition::Replace(reference("new-generation")),
                )
                .unwrap();
            assert!(qualify(&j.rows, &cut, true).is_err());
            assert_eq!(qualify(&j.rows, &cut, false), Ok(&replaced));
            assert_eq!(spends(&j.rows).count(), 2);
        }
    }

    pub(crate) fn issued_fixture() -> (crate::program_store::MemoryStore, CaseAuthorityCut) {
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let proposal = setup(&mut j, Route::Native);
        let proposed = Move::propose(&mut j, proposal).unwrap();
        let issued = proposed.reserve(&mut j).unwrap().issue(&mut j).unwrap();
        issued.deliver_changes(&mut j).unwrap();
        let n = native(&issued);
        let adopted = issued
            .acknowledge(&mut j, n.clone(), &n.dispatch)
            .unwrap()
            .adopt(&mut j, &n)
            .unwrap();
        let cut = scope(&adopted, &n);
        adopted
            .update(
                &mut j,
                &key("E040"),
                Disposition::Activate(cut.case.issued_id.clone()),
            )
            .unwrap();
        (db, cut)
    }

    #[test]
    #[trace("FR-1572-AC-2", "FR-1592-AC-6")]
    fn e163_v2_binding_readback_selects_exact_committed_member_from_m12_owner() {
        let (mut db, cut) = issued_fixture();
        let program =
            crate::program_registry::fetch(&mut db, &cut.program.subject.issued_id).unwrap();
        let journal = Journal::open(&mut db, &program).unwrap();
        let id = Original {
            issuer: "M12".into(),
            id: cut.assignment.subject.issued_id.clone(),
        };
        let movement = current(&journal.rows, &id).expect("committed assignment is retained");
        let member = movement
            .issue
            .iter()
            .chain(&movement.appends)
            .flat_map(|issue| &issue.proposal.members)
            .find(|member| member.case.subject == cut.case)
            .expect("exact committed member is retained");
        let case = member.case.clone();
        let binding = case_binding_readback_v2_for_caller(
            &journal,
            &cut.assignment.subject,
            &case,
            &movement.proposal.lane,
        )
        .expect("exact committed M12 member should read back");
        assert_eq!(binding.assignment, cut.assignment.subject);
        assert_eq!(binding.assignment_revision, cut.assignment.revision);
        assert_eq!(binding.case, case.subject);
        assert_eq!(binding.case_revision, case.revision);
        assert_eq!(binding.role_definition, cut.declarations.role.subject);
        assert_eq!(
            binding.role_definition_revision,
            cut.declarations.role.revision
        );
        assert_eq!(
            binding.task_kind_definition,
            cut.declarations.task_kind.subject
        );
        assert_eq!(
            binding.task_kind_definition_revision,
            cut.declarations.task_kind.revision
        );
        assert_eq!(binding.assignment_epoch.assignment, cut.assignment.subject);
        assert_eq!(
            binding.assignment_epoch.epoch.to_string(),
            cut.assignment_epoch
        );
        let mut stale_case = case;
        stale_case.revision = "uncommitted-revision".into();
        assert!(
            case_binding_readback_v2_for_caller(
                &journal,
                &cut.assignment.subject,
                &stale_case,
                &movement.proposal.lane,
            )
            .is_err()
        );
        assert!(
            case_binding_readback_v2_for_caller(
                &journal,
                &cut.assignment.subject,
                &member.case,
                "unassigned:lane:tab",
            )
            .is_err()
        );
        let caller = movement.proposal.lane.clone();
        let case = member.case.clone();
        drop(journal);
        let mut journal = Journal::open(&mut db, &program).unwrap();
        let movement = current(
            &journal.rows,
            &Original {
                issuer: "M12".into(),
                id: cut.assignment.subject.issued_id.clone(),
            },
        )
        .unwrap()
        .clone();
        let fenced = movement
            .update(
                &mut journal,
                &key("E076"),
                Disposition::Fence([case.subject.issued_id.clone()].into()),
            )
            .unwrap();
        let id = Original {
            issuer: "M12".into(),
            id: cut.assignment.subject.issued_id.clone(),
        };
        assert_eq!(current(&journal.rows, &id), Some(&fenced));
        assert!(
            case_binding_readback_v2_for_caller(&journal, &cut.assignment.subject, &case, &caller,)
                .is_err()
        );
    }

    #[test]
    #[trace("FR-1572-AC-2", "FR-1572-AC-5")]
    fn protected_readback_derives_and_rechecks_the_current_m12_cut() {
        let (mut db, expected) = issued_fixture();
        let program =
            crate::program_registry::fetch(&mut db, &expected.program.subject.issued_id).unwrap();
        let observed =
            crate::plan::assign::protected_readback(&mut db, &program, &expected.case).unwrap();
        assert_eq!(observed, expected);

        let mut journal = Journal::open(&mut db, &program).unwrap();
        let current = qualify(&journal.rows, &expected, true).unwrap().clone();
        current
            .update(
                &mut journal,
                &key("E076"),
                Disposition::Fence([expected.case.issued_id.clone()].into()),
            )
            .unwrap();
        drop(journal);
        assert!(
            crate::plan::assign::protected_readback(&mut db, &program, &expected.case,).is_err()
        );
    }

    #[test]
    #[trace("FR-1572-AC-2", "FR-1572-AC-5")]
    fn protected_readback_refuses_standalone_members_without_current_case_owner_evidence() {
        let (mut db, program) = governing::Record::ready_fixture();
        enroll(&mut db, &program);
        let mut journal = Journal::open(&mut db, &program).unwrap();
        let mut proposal = setup(&mut journal, Route::Native);
        proposal.members.truncate(1);
        proposal.members[0].case = version("standalone");
        proposal.members[0].declarations.case_kind = version("incident");
        proposal.members[0].change = None;
        set_kind(&mut proposal);
        let active = reach(&mut journal, proposal, "Active");
        let current_program = journal.program.clone();
        let case = active.proposal.members[0].case.subject.clone();
        drop(journal);

        assert_eq!(
            read_current(&mut db, &current_program, &case),
            Err(Hold::Unverified("M12 current case owner read"))
        );
    }

    #[test]
    #[trace("FR-1572-AC-1", "FR-1572-AC-3", "FR-061-AC-2")]
    fn unconfirmed_publication_retry_reads_the_exact_committed_order_and_spends_without_reissue() {
        let (mut db, program) = governing::Record::ready_fixture();
        let program_name = program.name().to_owned();
        enroll(&mut db, &program);
        let mut journal = Journal::open(&mut db, &program).unwrap();
        let proposal = setup(&mut journal, Route::Relay);
        let actor = proposal.actor.clone();
        let lane = proposal.lane.clone();
        let tickets = proposal
            .members
            .iter()
            .filter_map(|member| member.change.as_ref().map(|(case, _)| case.ticket.clone()))
            .collect::<Vec<_>>();
        let mut competing_proposal = proposal.clone();
        competing_proposal.id = key("competing-order");
        let proposed = Move::propose(&mut journal, proposal).unwrap();
        assert!(Move::propose(&mut journal, competing_proposal).is_err());
        let reserved = proposed.reserve(&mut journal).unwrap();
        let order = reserved.issue(&mut journal).unwrap();
        order.deliver_changes(&mut journal).unwrap();
        let assignment = order.proposal.id.clone();
        let original_spends = spends(&journal.rows).count();
        assert_eq!(original_spends, tickets.len());
        drop(journal);
        let program = crate::program_registry::fetch(&mut db, &program_name).unwrap();

        let readback = match crate::plan::assign::protected_with_store(
            &mut db, &program, &actor, &tickets, &lane,
        )
        .unwrap()
        {
            crate::plan::assign::ProtectedAssignmentOutcome::Readback(readback) => readback,
            crate::plan::assign::ProtectedAssignmentOutcome::Report(_) => {
                panic!("committed M12 original must take the readback path")
            }
        };
        assert_eq!(readback.assignment.subject.issued_id, assignment.id);
        assert_eq!(readback.lane, lane);
        assert_eq!(readback.tickets, tickets);
        assert_eq!(readback.phase, "Committed");
        assert_eq!(
            readback.publication,
            crate::plan::assign::ProtectedPublicationState::Unknown
        );
        assert_eq!(readback.grant_spends.len(), original_spends);
        assert!(
            readback
                .grant_spends
                .iter()
                .all(|spend| spend.assignment.issued_id == assignment.id)
        );

        let replay = match crate::plan::assign::protected_with_store(
            &mut db,
            &program,
            &actor,
            &readback.tickets,
            &lane,
        )
        .unwrap()
        {
            crate::plan::assign::ProtectedAssignmentOutcome::Readback(readback) => readback,
            crate::plan::assign::ProtectedAssignmentOutcome::Report(_) => {
                panic!("replayed M12 original must not enter the assignment write path")
            }
        };
        assert_eq!(replay, readback);
        let journal = Journal::open(&mut db, &program).unwrap();
        assert_eq!(spends(&journal.rows).count(), original_spends);
        assert!(
            !current(&journal.rows, &assignment)
                .unwrap()
                .message
                .is_some()
        );
    }

    #[test]
    #[trace("FR-1572-AC-4", "FR-055-AC-29")]
    fn closed_intake_accepts_original_returns_and_release_only() {
        for action in ["pause", "complete"] {
            let (mut db, cut) = issued_fixture();
            let name = &cut.program.subject.issued_id;
            let p = crate::program_registry::fetch(&mut db, name).unwrap();
            let mut j = Journal::open(&mut db, &p).unwrap();
            let mut m = qualify(&j.rows, &cut, true).unwrap().clone();
            for member in m.proposal.members.clone() {
                let id = member.case.subject.issued_id;
                if !m.active.contains(&id) {
                    m = m
                        .update(
                            &mut j,
                            &journal::key("E040", &id).unwrap(),
                            Disposition::Activate(id),
                        )
                        .unwrap();
                }
            }
            let p = j.program.clone();
            drop(j);
            let request = ProgramControl {
                revision: p.revision(),
                source: "Active".into(),
                action: action.into(),
                owner: "operator".into(),
                reason: "hold".into(),
                custody: None,
                dispositions: BTreeMap::new(),
            };
            let op = request.event().unwrap();
            ingress::stage(&mut db, &op, ingress::Command::Program(request.clone()));
            ingress::witness(&mut db, name, &["Operator"], &(&op, &request));
            ingress::apply(&mut Journal::recover(&mut db, &p).unwrap(), &op.id).unwrap();
            let returns = m
                .active
                .clone()
                .into_iter()
                .map(|id| Input::Update(Disposition::Return(id, key("settlement"))));
            for input in std::iter::once(Input::Issue)
                .chain(returns)
                .chain([Input::Update(Disposition::Release)])
            {
                let p = crate::program_registry::fetch(&mut db, name).unwrap();
                let op = journal::key("M49", &input).unwrap();
                let request = Request {
                    assignment: m.proposal.id.clone(),
                    revision: m.revision,
                    input,
                };
                ingress::stage(
                    &mut db,
                    &op,
                    ingress::Command::Assignment(Box::new(request.clone())),
                );
                ingress::witness(&mut db, name, &["Case", "Custody"], &(&op, &request));
                let mut j = Journal::recover(&mut db, &p).unwrap();
                let outcome = ingress::apply(&mut j, &op.id);
                if matches!(request.input, Input::Issue) {
                    assert_eq!(outcome, Err(Hold::Refused("M03 intake closed")))
                } else {
                    outcome.unwrap()
                }
                m = current(&j.rows, &m.proposal.id).unwrap().clone();
                assert_eq!(spends(&j.rows).count(), 2);
            }
            assert_eq!(m.phase, Phase::Released);
        }
    }

    pub(crate) fn fence_fixture(
        db: &mut crate::program_store::MemoryStore,
        cut: &CaseAuthorityCut,
        replace: bool,
    ) {
        let p = crate::program_registry::fetch(db, &cut.program.subject.issued_id).unwrap();
        let mut j = Journal::open(db, &p).unwrap();
        let m = qualify(&j.rows, cut, true).unwrap().clone();
        let (op, action) = if replace {
            (key("M26"), Disposition::Replace(reference("later")))
        } else {
            (
                key("E076"),
                Disposition::Fence([cut.case.issued_id.clone()].into()),
            )
        };
        let fenced = m.update(&mut j, &op, action).unwrap();
        assert!(qualify(&j.rows, cut, true).is_err());
        assert!(qualify(&j.rows, cut, false).is_ok());
        if !replace {
            assert!(
                fenced
                    .update(&mut j, &key("M21"), Disposition::Rollback(key("M49")))
                    .is_err()
            );
        }
    }

    #[test]
    #[trace("FR-1572-AC-3", "FR-1572-AC-4", "FR-1572-AC-6")]
    fn disposition_rows_and_missed_uptake_leave_exact_original_custody() {
        for outcome in [
            "denied", "unused", "transfer", "rollback", "partial", "release",
        ] {
            let (mut db, p) = governing::Record::ready_fixture();
            enroll(&mut db, &p);
            let mut j = Journal::open(&mut db, &p).unwrap();
            let mut proposal = setup(&mut j, Route::Native);
            proposal.deadline = Some(i64::MAX);
            let proposed = Move::propose(&mut j, proposal).unwrap();
            if outcome == "denied" {
                assert_eq!(
                    proposed
                        .update(&mut j, &key("Board"), Disposition::Deny)
                        .unwrap()
                        .phase,
                    Phase::Refused
                );
                continue;
            }
            let reserved = proposed.reserve(&mut j).unwrap();
            if outcome == "unused" {
                assert_eq!(
                    reserved
                        .update(&mut j, &key("M49"), Disposition::Withdraw)
                        .unwrap()
                        .phase,
                    Phase::Cancelled
                );
                assert_eq!(spends(&j.rows).count(), 0);
                continue;
            }
            let issued = reserved.issue(&mut j).unwrap();
            assert!(issued.missed(i64::MAX - 1).is_err());
            assert_eq!(issued.missed(i64::MAX), Ok(i64::MAX));
            let first = issued.proposal.members[0].case.subject.issued_id.clone();
            if outcome == "release" {
                issued.deliver_changes(&mut j).unwrap();
                let n = native(&issued);
                let adopted = issued
                    .acknowledge(&mut j, n.clone(), &n.dispatch)
                    .unwrap()
                    .adopt(&mut j, &n)
                    .unwrap();
                assert!(adopted.missed(i64::MAX).is_err());
                let active = adopted
                    .update(&mut j, &key("E040"), Disposition::Activate(first))
                    .unwrap();
                assert!(
                    active
                        .clone()
                        .update(&mut j, &key("M49"), Disposition::Release)
                        .is_err()
                );
                let mut active = active;
                for member in active.proposal.members.clone() {
                    let name = member.case.subject.issued_id;
                    if !active.active.contains(&name) {
                        active = active
                            .update(
                                &mut j,
                                &journal::key("E040", &name).unwrap(),
                                Disposition::Activate(name.clone()),
                            )
                            .unwrap();
                    }
                    active = active
                        .update(
                            &mut j,
                            &journal::key("M49", &name).unwrap(),
                            Disposition::Return(name, key("settlement")),
                        )
                        .unwrap();
                }
                assert_eq!(
                    active
                        .update(&mut j, &key("M49"), Disposition::Release)
                        .unwrap()
                        .phase,
                    Phase::Released
                );
                continue;
            }
            issued.deliver_changes(&mut j).unwrap();
            let successors: BTreeMap<_, _> = issued
                .proposal
                .members
                .iter()
                .filter(|m| outcome != "partial" || m.case.subject.issued_id == first)
                .map(|m| (m.case.subject.issued_id.clone(), m.epoch + 1))
                .collect();
            let prior = issued.clone();
            let pending = issued
                .update(
                    &mut j,
                    &key("E076"),
                    Disposition::Fence(successors.keys().cloned().collect()),
                )
                .unwrap();
            assert_eq!(pending.phase, Phase::TransferPending);
            let action = if outcome == "rollback" {
                Disposition::Rollback(key("M49"))
            } else {
                let target = transfer_target(&mut j, &prior, outcome != "partial");
                Disposition::Transfer {
                    settled: key("M49"),
                    successor: Box::new(target),
                    offer: None,
                }
            };
            let next = pending.update(&mut j, &key("M21"), action).unwrap();
            assert_eq!(
                next.phase,
                if outcome == "transfer" {
                    Phase::Superseded
                } else {
                    Phase::Committed
                }
            );
            assert_eq!(next.issue, prior.issue);
            if outcome != "rollback" {
                let target = current(&j.rows, &journal::key("M12", &"target").unwrap()).unwrap();
                for member in &target.proposal.members {
                    let (case, _) = member.change.as_ref().unwrap();
                    let successor = target.assigned(&j, &case.ticket).unwrap();
                    assert_eq!(successor.revision, case.revision + 1);
                    assert_eq!(successor.epoch, member.epoch);
                    assert_eq!(
                        j.program
                            .scope()
                            .plan
                            .change(&case.ticket)
                            .unwrap()
                            .status
                            .lane
                            .as_ref(),
                        Some(&target.proposal.lane)
                    );
                }
            }
            assert_eq!(
                next.transferred.len(),
                match outcome {
                    "rollback" => 0,
                    "partial" => 1,
                    _ => 2,
                }
            );
            assert_eq!(spends(&j.rows).count(), 2 + next.transferred.len());
        }
    }

    // The model supplies the configured clock and authenticated receipt
    // explicitly. There is no production constructor for these premises.
    struct ReservationClock {
        commit: Original,
        revision: u64,
        deadline: Original,
        at: i64,
    }

    impl ReservationClock {
        fn anchored(m: &Move, at: i64) -> Self {
            let commit = journal::key("M12-T02", &m.proposal.id).unwrap();
            let deadline = journal::key(
                "reservation_hold",
                &(&commit, &m.proposal.reservation, m.revision, at),
            )
            .unwrap();
            Self {
                commit,
                revision: m.revision,
                deadline,
                at,
            }
        }

        fn elapsed(
            &self,
            m: &Move,
            clock: &str,
            deadline: &Original,
            occurred_at: i64,
        ) -> Original {
            journal::key(
                "M12-ReservationElapsed",
                &(
                    clock,
                    &self.commit,
                    self.revision,
                    &m.proposal.reservation,
                    deadline,
                    occurred_at,
                ),
            )
            .unwrap()
        }

        fn qualified(
            &self,
            j: &Journal<'_>,
            m: &Move,
            receipt: &Original,
            occurred_at: i64,
            unused: &Original,
        ) -> Result<Disposition, Hold> {
            if !matches!(j.get(&self.commit,"coordination.v1"),Some(Fact::Coordination(r)) if matches!(&r.movement,Movement::Assignment(original) if original.as_ref()==m))
                || m.phase != Phase::Reserved
                || m.revision != self.revision
                || m.issue.is_some()
                || self.deadline != Self::anchored(m, self.at).deadline
                || occurred_at < self.at
                || *receipt != self.elapsed(m, "reservation_hold", &self.deadline, occurred_at)
                || unused.issuer != "M49"
                || !unused.valid()
            {
                return Err(Hold::Unverified(
                    "M12 original deadline or final nonapplication",
                ));
            }
            Ok(Disposition::Withdraw)
        }
    }

    #[test]
    #[trace("FR-1572-AC-3")]
    fn elapsed_candidate_cannot_release_an_unset_reservation_even_with_both_receipts() {
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let mut proposal = setup(&mut j, Route::Native);
        // Even a past uptake deadline cannot start reservation_hold.
        proposal.deadline = Some(1);
        let m = reach(&mut j, proposal, "Reserved");
        let claims = m.claims().unwrap();
        assert!(!claims.is_empty());
        let clock = ReservationClock::anchored(&m, 100);
        let early = clock.elapsed(&m, "reservation_hold", &clock.deadline, 99);
        let foreign = clock.elapsed(&m, "uptake", &clock.deadline, 100);
        let wrong = clock.elapsed(&m, "reservation_hold", &key("other-deadline"), 100);
        let exact = clock.elapsed(&m, "reservation_hold", &clock.deadline, 100);
        for (receipt, at) in [(&early, 99), (&foreign, 100), (&wrong, 100)] {
            assert!(clock.qualified(&j, &m, receipt, at, &key("M49")).is_err());
        }
        assert!(
            clock
                .qualified(&j, &m, &exact, 100, &key("Resource"))
                .is_err()
        );
        let initial = j.length;
        let p = j.program.clone();
        drop(j);
        for original in [m.proposal.reservation.clone(), early, foreign, wrong, exact] {
            let request = Request {
                assignment: m.proposal.id.clone(),
                revision: m.revision,
                input: Input::Update(Disposition::Elapsed(original)),
            };
            let op = journal::key("M49", &request).unwrap();
            ingress::stage(
                &mut db,
                &op,
                ingress::Command::Assignment(Box::new(request.clone())),
            );
            ingress::witness(
                &mut db,
                p.name(),
                &["Resource", "Custody"],
                &(&op, &request),
            );
            let mut j = Journal::open(&mut db, &p).unwrap();
            assert_eq!(
                ingress::apply(&mut j, &op.id),
                Err(Hold::Unverified("M12 reservation_hold elapsed authority"))
            );
            assert_eq!(j.length, initial);
            assert_eq!(current(&j.rows, &m.proposal.id), Some(&m));
            assert_eq!(m.claims().unwrap(), claims);
            assert_eq!(spends(&j.rows).count(), 0);
            assert!(!moves(&j.rows).any(|v| v.event.as_ref().is_some_and(|o| o.issuer == "E078")));
        }
        let request = Request {
            assignment: m.proposal.id.clone(),
            revision: m.revision,
            input: Input::Update(Disposition::Withdraw),
        };
        let op = journal::key("M49", &request).unwrap();
        ingress::stage(
            &mut db,
            &op,
            ingress::Command::Assignment(Box::new(request.clone())),
        );
        ingress::witness(&mut db, p.name(), &["Custody"], &(&op, &request));
        ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
        let p = crate::program_registry::fetch(&mut db, p.name()).unwrap();
        let mut j = Journal::open(&mut db, &p).unwrap();
        ingress::apply(&mut j, &op.id).unwrap();
        assert_eq!(j.length, initial + 1);
        let withdrawn = current(&j.rows, &m.proposal.id).unwrap();
        assert_eq!(withdrawn.phase, Phase::Cancelled);
        assert!(withdrawn.claims().unwrap().is_empty());
        assert_eq!(withdrawn.event, Some(journal::key("E078", &op).unwrap()));
        assert_eq!(spends(&j.rows).count(), 0);
    }

    fn set_kind(p: &mut Proposal) {
        p.capacity.kind = digest(&(
            &p.role,
            p.members
                .iter()
                .map(|m| &m.declarations.task_kind)
                .collect::<Vec<_>>(),
        ))
        .unwrap();
    }

    fn transfer_target(j: &mut Journal<'_>, source: &Move, whole: bool) -> Proposal {
        let mut target = source.proposal.clone();
        target.id = journal::key("M12", &"target").unwrap();
        target.lane = "host:work:second".into();
        target.control = control::enabled(j, &target.lane).unwrap();
        target.capacity.lane = target.lane.clone();
        target.capacity.control = target.control;
        target.slots = ["host:work:second:1".into()].into();
        target.reservation = journal::key("M13", &"other-slot").unwrap();
        if !whole {
            target.members.truncate(1);
        }
        for member in &mut target.members {
            member.epoch += 1;
            if let Some((case, claim)) = &mut member.change {
                *case = source.assigned(j, &case.ticket).unwrap();
                member.case.revision = case.revision.to_string();
                claim.lane = target.lane.clone();
                claim.grant.lanes = [target.lane.clone()].into();
                claim.grant.approval = journal::key("M05", &"successor-grant").unwrap();
                claim.reservation = journal::key("M12", &(&target.id, &claim.ticket)).unwrap();
            }
        }
        set_kind(&mut target);
        target
    }

    struct HandoffFixture {
        db: crate::program_store::MemoryStore,
        name: String,
        source: Move,
        target: Proposal,
        request: handoff::TransferRequest,
        original: Original,
    }

    impl HandoffFixture {
        fn new(standalone: bool, route: Route) -> Self {
            Self::with_source(standalone, route, 1, "Committed")
        }

        fn with_source(standalone: bool, route: Route, members: usize, phase: &str) -> Self {
            let (mut db, p) = governing::Record::ready_fixture();
            enroll(&mut db, &p);
            let name = p.name().to_owned();
            let mut j = Journal::open(&mut db, &p).unwrap();
            let source_route = if matches!(phase, "DispatchPending" | "Delivered") {
                Route::Relay
            } else {
                Route::Native
            };
            let mut proposal = setup(&mut j, source_route);
            proposal.members.truncate(members);
            if standalone {
                proposal.members[0].case = version("standalone");
                proposal.members[0].change = None;
            }
            set_kind(&mut proposal);
            let source = reach(&mut j, proposal, phase);
            let mut target = transfer_target(&mut j, &source, false);
            target.route = route;
            if let Some((_, claim)) = &mut target.members[0].change {
                *claim = source
                    .assignment_spend(&claim.ticket)
                    .unwrap()
                    .claim
                    .clone();
            }
            let assessment = capacity::Assessment {
                revision: 1,
                sample: target.capacity.clone(),
            };
            commit(
                &mut j,
                &key("E081"),
                Movement::Assessment(Box::new(assessment)),
            )
            .unwrap();
            let request = handoff::TransferRequest {
                offer: handoff::Binding {
                    id: key("M21"),
                    revision: "1".into(),
                },
                sender: source.proposal.actor.clone(),
                coordinator: source.proposal.actor.clone(),
                recipient: handoff::Recipient {
                    lane: target.lane.clone(),
                    session: reference("offer-session"),
                    generation: reference("offer-generation"),
                    registration: SubjectRevision {
                        subject: QualifiedRef {
                            issuer: "M16".into(),
                            ..reference("registration")
                        },
                        revision: "1".into(),
                    },
                    declarations: target.members[0].declarations.clone(),
                },
                successor: target.id.clone(),
                route: target.route.clone(),
                member: target.members[0].case.clone(),
                epoch: source.proposal.members[0].epoch,
                case_owner: if standalone {
                    "standalone-owner"
                } else {
                    "M06"
                }
                .into(),
                send: key("M17"),
                approval: handoff::ApprovalRule::NoSeparateApproval,
            };
            let original =
                journal::key("E076", &(&source.proposal.id, source.order, &request)).unwrap();
            Self {
                db,
                name,
                source,
                target,
                request,
                original,
            }
        }

        fn fetch(&mut self) -> ProgramDefinition {
            crate::program_registry::fetch(&mut self.db, &self.name).unwrap()
        }

        fn run(&mut self, original: &Original) -> Result<(), Hold> {
            let p = self.fetch();
            let mut j = Journal::recover(&mut self.db, &p).unwrap();
            ingress::apply_selector(&mut j, &format!("{}:{}", original.issuer, original.id))
        }

        fn upgrade(&mut self) {
            let raw = self.db.enrollments.get_mut(&self.name).unwrap();
            let mut deployment: Deployment = serde_json::from_str(raw).unwrap();
            deployment.revision += 1;
            deployment.operator = journal::key("Operator", &deployment.revision).unwrap();
            for reader in deployment.confirmed.values_mut() {
                reader.codecs.insert(HANDOFF_CODEC.into());
            }
            let candidate = serde_json::to_string(&deployment).unwrap();
            assert!(verify_enrollment(
                &self.name,
                &deployment.activation,
                &deployment.operator.id,
                Some(raw),
                &candidate
            ));
            *raw = candidate;
        }

        fn stage_assignment(&mut self, op: &Original, request: Request, owners: &[&str]) {
            ingress::stage(
                &mut self.db,
                op,
                ingress::Command::Assignment(Box::new(request.clone())),
            );
            ingress::witness(&mut self.db, &self.name, owners, &(op, &request));
        }

        fn stage_fence(&mut self) {
            let op = self.original.clone();
            let request = Request {
                assignment: self.source.proposal.id.clone(),
                revision: self.source.revision,
                input: Input::Update(Disposition::FenceOffer(Box::new(self.request.clone()))),
            };
            self.stage_assignment(&op, request, &["Operator", "Case", "Declaration", "Seat"]);
        }

        fn fence_and_open(&mut self) {
            self.stage_fence();
            let original = self.original.clone();
            self.run(&original).unwrap();
            self.run(&original).unwrap();
        }

        fn observe(
            &mut self,
            op: &Original,
            observation: handoff::Observation,
        ) -> Result<(), Hold> {
            let binding = self.request.offer.clone();
            let owners = match observation {
                handoff::Observation::WaitRequested { .. }
                | handoff::Observation::WaitEnded { .. } => "Runtime",
                _ => "Relay",
            };
            ingress::witness(
                &mut self.db,
                &self.name,
                &[owners],
                &(op, &binding, &observation),
            );
            match &observation {
                handoff::Observation::Consumed {
                    delivery,
                    delivered,
                    managed,
                } => {
                    ingress::witness(
                        &mut self.db,
                        &self.name,
                        &["Runtime"],
                        &(op, &binding, delivery, delivered, managed),
                    );
                    ingress::witness(
                        &mut self.db,
                        &self.name,
                        &["Seat"],
                        &(&binding, &delivery.recipient),
                    );
                }
                handoff::Observation::Acted { registration, .. }
                | handoff::Observation::Declined { registration, .. } => {
                    ingress::witness(
                        &mut self.db,
                        &self.name,
                        &["Seat"],
                        &(&binding, registration),
                    );
                }
                handoff::Observation::Rebound {
                    delivery,
                    next,
                    successor,
                } => {
                    ingress::witness(
                        &mut self.db,
                        &self.name,
                        &["Seat"],
                        &(&binding, &delivery.recipient, next, successor),
                    );
                }
                _ => {}
            }
            ingress::stage(
                &mut self.db,
                op,
                ingress::Command::Handoff(Box::new(handoff::Request::Observe {
                    offer: binding,
                    observation: Box::new(observation),
                })),
            );
            self.run(op)
        }

        fn delivery(&self) -> handoff::DeliveryScope {
            handoff::DeliveryScope {
                send: self.request.send.clone(),
                message: key("offer-message"),
                attempt: key("offer-attempt"),
                recipient: self.request.recipient.clone(),
            }
        }

        fn send_link(&mut self) -> handoff::SendLink {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            handoff::send_link(offer_origin(&j.rows, &self.original).unwrap()).unwrap()
        }

        fn accept_offer(&mut self) -> Original {
            self.reach_offer("Accepted").unwrap()
        }

        fn reach_offer(&mut self, phase: &str) -> Option<Original> {
            if phase == "Offered" {
                return None;
            }
            let delivery = self.delivery();
            let occurrence = |kind| journal::key(kind, &delivery.send).unwrap();
            let send = self.send_link();
            self.observe(
                &occurrence("E094"),
                handoff::Observation::Queued {
                    send,
                    message: delivery.message.clone(),
                    recipient: delivery.recipient.lane.clone(),
                },
            )
            .unwrap();
            if phase == "DeliveryPending" {
                return None;
            }
            self.observe(
                &occurrence("E098"),
                handoff::Observation::Delivered(delivery.clone()),
            )
            .unwrap();
            if phase == "Delivered" {
                return None;
            }
            let read = occurrence("E101");
            self.observe(
                &read,
                handoff::Observation::Consumed {
                    delivery: delivery.clone(),
                    delivered: occurrence("E098"),
                    managed: key("M20"),
                },
            )
            .unwrap();
            if phase == "Read" {
                return None;
            }
            assert_eq!(phase, "Accepted");
            let acted = occurrence("E105");
            self.observe(
                &acted,
                handoff::Observation::Acted {
                    registration: delivery.recipient.clone(),
                    delivery,
                    read,
                },
            )
            .unwrap();
            Some(acted)
        }

        fn stage_issue(&mut self, acted: &Original) -> Original {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            let source = current(&j.rows, &self.source.proposal.id).unwrap();
            let origin = offer_origin(&j.rows, &self.original).unwrap().clone();
            let op = journal::key("M21", &(&self.request.offer, &self.request.successor)).unwrap();
            let request = Request {
                assignment: source.proposal.id.clone(),
                revision: source.revision,
                input: Input::Update(Disposition::Transfer {
                    settled: key("M49"),
                    successor: Box::new(self.target.clone()),
                    offer: Some(acted.clone()),
                }),
            };
            self.stage_assignment(
                &op,
                request,
                &["Resource", "Declaration", "Case", "Custody"],
            );
            ingress::witness(
                &mut self.db,
                &self.name,
                &["Seat"],
                &(&origin, &self.request.recipient),
            );
            handoff::witness_relay_issue(&mut self.db, &self.name, &op, &self.request.offer);
            op
        }

        fn issued(&mut self) -> Move {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            current(&j.rows, &self.target.id).unwrap().clone()
        }

        fn take_up(&mut self, mut movement: Move, through_relay: bool) -> (Move, Native) {
            if movement.proposal.route == Route::Relay {
                for event in
                    ["E094", "E098", "E101"]
                        .into_iter()
                        .take(if through_relay { 3 } else { 2 })
                {
                    let mut native_receipt = receipt(&movement, event);
                    native_receipt.proof = journal::key(event, &movement.proposal.id).unwrap();
                    native_receipt.delivery_scope = Some(SuccessorDelivery {
                        attempt: key("successor-relay-attempt"),
                        session: native(&movement).session,
                    });
                    let request = Request {
                        assignment: movement.proposal.id.clone(),
                        revision: movement.revision,
                        input: Input::Relay(native_receipt.clone()),
                    };
                    self.stage_assignment(&native_receipt.proof, request, &["Relay"]);
                    self.run(&native_receipt.proof).unwrap();
                    movement = self.issued();
                }
            }
            let n = native(&movement);
            self.db
                .owner_sources
                .insert("Opening".into(), serde_json::to_string(&n).unwrap());
            let request = Request {
                assignment: movement.proposal.id.clone(),
                revision: movement.revision,
                input: Input::Uptake(Box::new(n.clone()), n.dispatch.clone()),
            };
            self.stage_assignment(&n.receipt, request, &["Dispatch", "Seat"]);
            self.run(&n.receipt).unwrap();
            (self.issued(), n)
        }

        fn stage_adopt(&mut self, movement: &Move, n: &Native, moved: bool) -> Original {
            self.stage_attempt(movement, n, moved, |_| {})
        }

        fn stage_attempt(
            &mut self,
            movement: &Move,
            n: &Native,
            moved: bool,
            edit: impl FnOnce(&mut CaseAttempt),
        ) -> Original {
            let issue = movement.issue.as_ref().unwrap();
            let binding = &issue.offered.as_ref().unwrap().issued;
            let member = &movement.proposal.members[0];
            let (attempted, mut observed, owner) = if let Some(request) = issue.changes.first() {
                let p = self.fetch();
                let j = Journal::open(&mut self.db, &p).unwrap();
                let (assigned, _) = change::assignment::historical(&j, request).unwrap();
                let (current, owner) = change::assignment::current_case(&j, &assigned).unwrap();
                let at = |revision: u64| SubjectRevision {
                    subject: member.case.subject.clone(),
                    revision: revision.to_string(),
                };
                (at(assigned.revision), at(current.revision), owner)
            } else {
                (
                    member.case.clone(),
                    member.case.clone(),
                    key(&self.request.case_owner),
                )
            };
            let op = journal::key("M12-AdoptionRequested", &(binding, n, &attempted)).unwrap();
            if moved {
                observed.revision = observed
                    .revision
                    .parse::<u64>()
                    .map_or_else(|_| "new-revision".into(), |r| (r + 1).to_string());
            }
            let mut attempt = CaseAttempt {
                attempted,
                recipient: member.declarations.clone(),
                current: CaseRead {
                    observed,
                    owner,
                    issued: binding.clone(),
                    declarations: member.declarations.clone(),
                },
            };
            edit(&mut attempt);
            let read = attempt.current.clone();
            let request = Request {
                assignment: movement.proposal.id.clone(),
                revision: movement.revision,
                input: Input::AdoptOffered {
                    native: Box::new(n.clone()),
                    case: Box::new(attempt),
                },
            };
            self.stage_assignment(&op, request, &["Dispatch", "Seat", "Declaration", "Relay"]);
            if let Ok(lineage) = movement.successor_lineage(&op, binding, n) {
                ingress::witness(&mut self.db, &self.name, &["Relay", "Dispatch"], &lineage);
            }
            ingress::witness(&mut self.db, &self.name, &["Runtime"], n);
            ingress::witness(
                &mut self.db,
                &self.name,
                &["Case"],
                &(&op, &read, &member.declarations.task_kind),
            );
            op
        }

        fn projection(&mut self) -> Vec<(&'static str, Original)> {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            handoff::witness_rows(&j.rows, &self.request.offer)
        }

        fn projected(&mut self) -> handoff::ProjectedWitness {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            handoff::projected_witness(&j.rows, &self.request.offer)
        }

        fn clocked_offer(&mut self) -> Original {
            self.stage_fence();
            let original = self.original.clone();
            self.run(&original).unwrap();
            let p = self.fetch();
            let mut j = Journal::open(&mut self.db, &p).unwrap();
            handoff::open_with_test_deadline(&mut j, &original)
        }

        fn expire(&mut self, clock: &Original, instance: Original) -> Result<(), Hold> {
            let request = handoff::Request::Expire {
                offer: self.request.offer.clone(),
                instance,
            };
            ingress::stage(
                &mut self.db,
                clock,
                ingress::Command::Handoff(Box::new(request)),
            );
            self.run(clock)
        }

        fn withdraw_predecessor(&mut self) -> Original {
            self.rollback_offer();
            let (op, binding) = self.stage_predecessor_withdrawal();
            self.run(&op).unwrap();
            let event = journal::key("E078", &(&op, &binding)).unwrap();
            self.run(&event).unwrap();
            event
        }

        fn rollback_offer(&mut self) {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            let fenced = current(&j.rows, &self.source.proposal.id).unwrap().clone();
            let roll_back = journal::key("M21", &("cancel-fence", &self.original)).unwrap();
            let request = Request {
                assignment: fenced.proposal.id.clone(),
                revision: fenced.revision,
                input: Input::Update(Disposition::Rollback(key("M49"))),
            };
            self.stage_assignment(&roll_back, request, &["Custody", "Relay"]);
            self.run(&roll_back).unwrap();
        }

        fn stage_predecessor_withdrawal(&mut self) -> (Original, OfferWithdrawal) {
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            let current = current(&j.rows, &self.source.proposal.id).unwrap().clone();
            let op = journal::key("M49", &("withdraw", &self.original)).unwrap();
            let binding = OfferWithdrawal {
                offer: self.request.offer.clone(),
                transfer: self.original.clone(),
                case: self.request.member.clone(),
                epoch: self.request.epoch,
                assignment: current.proposal.id.clone(),
                order: current.order,
            };
            let request = Request {
                assignment: current.proposal.id,
                revision: current.revision,
                input: Input::Update(Disposition::WithdrawOffer(Box::new(binding.clone()))),
            };
            self.stage_assignment(&op, request, &["Custody", "Case"]);
            (op, binding)
        }

        fn issue_competitor(&mut self) -> Original {
            let before = self.request.clone();
            let original = self.original.clone();
            let p = self.fetch();
            let j = Journal::open(&mut self.db, &p).unwrap();
            self.source = current(&j.rows, &self.source.proposal.id).unwrap().clone();
            self.request.offer.id = journal::key("M21", &"second-offer").unwrap();
            self.request.send = journal::key("M17", &"second-send").unwrap();
            self.target.id = journal::key("M12", &"second-successor").unwrap();
            self.request.successor = self.target.id.clone();
            self.original = journal::key(
                "E076",
                &(&self.source.proposal.id, self.source.order, &self.request),
            )
            .unwrap();
            self.fence_and_open();
            let acted = self.accept_offer();
            let issue = self.stage_issue(&acted);
            self.run(&issue).unwrap();
            let event = self.issued().issue.unwrap().offered.unwrap().issued.event;
            self.request = before;
            self.original = original;
            event
        }
    }

    fn handoff_case_mismatch(standalone: bool, route: Route) {
        let mut f = HandoffFixture::new(standalone, route);
        f.upgrade();
        f.fence_and_open();
        let acted = f.accept_offer();
        let issue = f.stage_issue(&acted);
        f.run(&issue).unwrap();
        let issued = f.issued();
        let (uptake, native) = f.take_up(issued, true);
        if !standalone {
            let forged = f.stage_adopt(&uptake, &native, true);
            assert_eq!(
                f.run(&forged),
                Err(Hold::Unverified("exact M06 current case original"))
            );
            let req = &uptake.issue.as_ref().unwrap().changes[0];
            let p = f.fetch();
            let j = Journal::open(&mut f.db, &p).unwrap();
            let (current, prior) = change::assignment::historical(&j, req).unwrap();
            let successor = Case {
                revision: current.revision + 1,
                ..current.clone()
            };
            let tracker_receipt = key("Linear");
            let investigation = divergence::tests::closure_fixture(&successor, &tracker_receipt);
            let request = change::assignment::PrematureClosure {
                current,
                prior,
                tracker_receipt,
                investigation: Some(Box::new(investigation)),
            };
            let e205 = key("E205");
            ingress::witness(&mut f.db, &f.name, &["Case", "Seat"], &(&e205, &request));
            ingress::witness(
                &mut f.db,
                &f.name,
                &["Reconciliation"],
                &("M06-T31-03.incomplete_delivery", &e205, &request),
            );
            ingress::stage(
                &mut f.db,
                &e205,
                ingress::Command::ChangeRevision(Box::new(request.clone())),
            );
            f.run(&e205).unwrap();
            let p = f.fetch();
            let mut j = Journal::recover(&mut f.db, &p).unwrap();
            change::assignment::retain_closure(&mut j, &e205, request.clone()).unwrap();
            assert_eq!(j.program.revision(), p.revision());
            let mut conflicting = request;
            conflicting.tracker_receipt.id.push_str("-different");
            assert_eq!(
                change::assignment::retain_closure(&mut j, &e205, conflicting),
                Err(Hold::Conflict)
            );
        }
        let op = f.stage_adopt(&uptake, &native, standalone);
        let case = f.db.owner_sources.remove("Case").unwrap();
        assert_eq!(f.run(&op), Err(Hold::Unverified("Case")));
        f.db.owner_sources.insert("Case".into(), case);
        f.db.conflicts = 1;
        assert_eq!(f.run(&op), Err(Hold::Stale));
        assert_eq!(f.run(&op), Err(Hold::Unverified("Runtime")));
        assert_eq!(f.stage_adopt(&uptake, &native, standalone), op);
        assert_eq!(
            f.run(&op),
            Err(Hold::Refused("M12 adoption case revision moved"))
        );
        assert_eq!(
            f.run(&op),
            Err(Hold::Refused("M12 adoption case revision moved"))
        );
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        let refusals: Vec<_> = records(&j.rows)
            .filter_map(|(id, row)| match &row.movement {
                Movement::AdoptionRefused(refusal) => Some((id, refusal)),
                _ => None,
            })
            .collect();
        let [(refused, refusal)] = refusals.as_slice() else {
            panic!("one exact durable compare refusal")
        };
        assert_eq!(refusal.adoption, op);
        assert_ne!(refusal.observed.revision, refusal.attempted.revision);
        assert_eq!(refusal.observed.subject, refusal.attempted.subject);
        assert_eq!(current(&j.rows, &f.target.id), Some(&uptake));
        let refused = (*refused).clone();
        drop(j);
        for _ in 0..2 {
            assert_eq!(
                f.run(&refused),
                Err(Hold::Refused("M12 adoption case revision moved"))
            );
        }
        assert_eq!(f.projection().last(), Some(&("T10", refused)));
    }

    #[test]
    #[trace("FR-1584-AC-3", "FR-1584-AC-4", "FR-1593-AC-1", "FR-1593-AC-3")]
    fn m21_exact_case_mismatch_is_one_owner_refusal_for_ticket_and_standalone() {
        handoff_case_mismatch(false, Route::Relay);
        handoff_case_mismatch(true, Route::Native);
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-6", "FR-1584-AC-7", "FR-1584-AC-8")]
    fn m21_ticket_offer_retains_grant_and_replays_adoption_with_no_controller_slot() {
        let mut f = HandoffFixture::new(false, Route::Native);
        let raw = f.db.enrollments.get_mut(&f.name).unwrap();
        let mut enrollment: Deployment = serde_json::from_str(raw).unwrap();
        let mut upgraded = enrollment.confirmed["board"].clone();
        upgraded.release = "r2".into();
        upgraded.codecs.insert(HANDOFF_CODEC.into());
        enrollment
            .installed
            .insert("second-board".into(), upgraded.release.clone());
        enrollment.confirmed.insert("second-board".into(), upgraded);
        *raw = serde_json::to_string(&enrollment).unwrap();
        f.stage_fence();
        let original = f.original.clone();
        assert_eq!(
            f.run(&original),
            Err(Hold::Unverified("installed coordination readers"))
        );
        f.upgrade();
        f.fence_and_open();
        assert_eq!(f.projection(), vec![("T01", original)]);
        let acted = f.accept_offer();
        let issue = f.stage_issue(&acted);
        let relay = f.db.owner_sources.remove("Relay").unwrap();
        assert_eq!(f.run(&issue), Err(Hold::Unverified("Relay")));
        ingress::witness(&mut f.db, &f.name, &["Relay"], &"unrelated acceptance");
        assert_eq!(f.run(&issue), Err(Hold::Unverified("Relay")));
        f.db.owner_sources.insert("Relay".into(), relay);
        let seat = f.db.owner_sources.remove("Seat").unwrap();
        assert_eq!(f.run(&issue), Err(Hold::Unverified("Seat")));
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        let origin = offer_origin(&j.rows, &f.original).unwrap().clone();
        let mut stale = f.request.recipient.clone();
        stale.registration.revision = "other-revision".into();
        ingress::witness(&mut f.db, &f.name, &["Seat"], &(&origin, &stale));
        assert_eq!(f.run(&issue), Err(Hold::Unverified("Seat")));
        f.db.owner_sources.insert("Seat".into(), seat);
        let p = f.fetch();
        let mut lost_reply_store = ConcurrentOwnerWrite {
            store: f.db,
            winner: None,
            lose_change_reply: true,
            lost_change_replies: 0,
        };
        let mut j = Journal::open(&mut lost_reply_store, &p).unwrap();
        ingress::apply(&mut j, &issue.id).unwrap();
        assert_eq!(lost_reply_store.lost_change_replies, 1);
        f.db = lost_reply_store.store;
        f.run(&issue).unwrap();
        let issued = f.issued();
        let issued_event = issued
            .issue
            .as_ref()
            .unwrap()
            .offered
            .as_ref()
            .unwrap()
            .issued
            .event
            .clone();
        assert!(f.projection().iter().all(|(row, _)| *row != "T11a"));
        let (uptake, native) = f.take_up(issued, false);
        let adoption = f.stage_adopt(&uptake, &native, false);
        f.run(&adoption).unwrap();
        let adopted = f.issued();
        let e075 = adopted.event.unwrap();
        f.db.owner_sources.clear();
        f.run(&e075).unwrap();
        let mut recipient = f.request.recipient.clone();
        recipient.session = native.session;
        recipient.generation = native.generation;
        let wait = key("E127");
        f.observe(
            &wait,
            handoff::Observation::WaitEnded {
                adoption: e075.clone(),
                binding: adopted.issue.unwrap().offered.unwrap().issued,
                recipient,
            },
        )
        .unwrap();
        assert_eq!(f.projection().last(), Some(&("T16", wait.clone())));
        let after = f.fetch().revision();
        f.db.owner_sources.clear();
        f.run(&e075).unwrap();
        f.run(&wait).unwrap();
        f.run(&issued_event).unwrap();
        f.run(&acted).unwrap();
        assert_eq!(f.fetch().revision(), after);
        ingress::stage(
            &mut f.db,
            &key("replacement"),
            ingress::Command::Approve(vec![]),
        );
        f.run(&e075).unwrap();
        assert_eq!(
            f.run(&Original {
                issuer: "foreign".into(),
                id: e075.id.clone()
            }),
            Err(Hold::Conflict)
        );
        let changed = journal::key("E075-content", &"changed-case").unwrap();
        let conflict = journal::key("M21-AdoptionConflict", &(&e075, &changed)).unwrap();
        let request = handoff::Request::AdoptionConflict {
            original: e075.clone(),
            content: changed,
            observation: key("Board"),
        };
        ingress::stage(
            &mut f.db,
            &conflict,
            ingress::Command::Handoff(Box::new(request.clone())),
        );
        assert_eq!(f.run(&conflict), Err(Hold::Unverified("Case")));
        ingress::witness(&mut f.db, &f.name, &["Case"], &(&conflict, &request));
        assert_eq!(f.run(&conflict), Err(Hold::Conflict));
        f.db.owner_sources.clear();
        assert_eq!(f.run(&conflict), Err(Hold::Conflict));
        f.run(&e075).unwrap();
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        assert_eq!(spends(&j.rows).count(), 1);
        assert_eq!(change_outcomes(&j.rows).count(), 2);
        assert!(f.projection().contains(&("T09", e075)));
        assert_eq!(f.projection().last(), Some(&("T17", conflict)));
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-6")]
    fn m21_distinct_approval_is_qualified_and_settled_once_at_issue() {
        let mut f = HandoffFixture::new(false, Route::Relay);
        let mut approval = version("distinct-transfer-approval");
        approval.subject.issuer = "M05".into();
        f.request.approval = handoff::ApprovalRule::Separate(approval.clone());
        f.original =
            journal::key("E076", &(&f.source.proposal.id, f.source.order, &f.request)).unwrap();
        f.upgrade();
        f.fence_and_open();
        let acted = f.accept_offer();
        let issue = f.stage_issue(&acted);
        let custody = key("M49");
        let wrong = version("another-approval");
        handoff::witness_approval(
            &mut f.db,
            &f.name,
            (&issue, &custody, &f.request.offer),
            &f.target,
            &wrong,
        );
        assert_eq!(f.run(&issue), Err(Hold::Unverified("Planner")));
        handoff::witness_approval(
            &mut f.db,
            &f.name,
            (&issue, &custody, &f.request.offer),
            &f.target,
            &approval,
        );
        f.run(&issue).unwrap();
        f.run(&issue).unwrap();
        let issued = f.issued();
        let basis = issued.issue.as_ref().unwrap().offered.as_ref().unwrap();
        assert_eq!(basis.approval.as_ref().unwrap().approval, approval);
        f.run(&basis.issued.event).unwrap();
        let (uptake, native) = f.take_up(issued, true);
        let adoption = f.stage_adopt(&uptake, &native, false);
        f.run(&adoption).unwrap();
        let event = f.issued().event.unwrap();
        for _ in 0..2 {
            f.run(&event).unwrap();
        }
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        assert!(approval_already_settled(&j.rows, &approval.subject));
        assert_eq!(spends(&j.rows).count(), 1);
        assert_eq!(
            records(&j.rows)
                .filter(|(_, r)| matches!(&r.movement, Movement::Transfer { .. }))
                .count(),
            1
        );
        assert_eq!(change_outcomes(&j.rows).count(), 2);

        let mut reused = HandoffFixture::new(false, Route::Native);
        let ticket = &reused.source.proposal.members[0]
            .change
            .as_ref()
            .unwrap()
            .0
            .ticket;
        let settled = &reused
            .source
            .assignment_spend(ticket)
            .unwrap()
            .claim
            .grant
            .approval;
        let approval = SubjectRevision {
            subject: QualifiedRef {
                kind: "approval".into(),
                issuer: settled.issuer.clone(),
                issued_id: settled.id.clone(),
            },
            revision: "1".into(),
        };
        reused.request.approval = handoff::ApprovalRule::Separate(approval.clone());
        reused.original = journal::key(
            "E076",
            &(
                &reused.source.proposal.id,
                reused.source.order,
                &reused.request,
            ),
        )
        .unwrap();
        reused.upgrade();
        reused.fence_and_open();
        let acted = reused.accept_offer();
        let issue = reused.stage_issue(&acted);
        handoff::witness_approval(
            &mut reused.db,
            &reused.name,
            (&issue, &key("M49"), &reused.request.offer),
            &reused.target,
            &approval,
        );
        assert_eq!(reused.run(&issue), Err(Hold::Conflict));
        let p = reused.fetch();
        let j = Journal::open(&mut reused.db, &p).unwrap();
        assert_eq!(spends(&j.rows).count(), 1);
        assert!(current(&j.rows, &reused.target.id).is_none());
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-7")]
    fn m21_m17_reads_and_recovers_the_canonical_request_until_exact_settlement() {
        use crate::factory::model::Timestamp;
        use ix_factory_contracts::event::{MessageRequestedEnvelope, MessageRequestedKind};

        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Readback<'a> {
            #[serde(borrow)]
            request: &'a serde_json::value::RawValue,
            settlement: Option<Original>,
            pending: bool,
        }

        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        let original = f.original.clone();
        f.stage_fence();
        f.run(&original).unwrap();
        let decision_revision = f.fetch().revision().to_string();
        f.run(&original).unwrap();
        let caller = "host:work:m17";
        let read = |f: &mut HandoffFixture, caller| {
            let p = f.fetch();
            let mut j = Journal::open(&mut f.db, &p).unwrap();
            handoff::read_send_original(&mut j, &original, caller)
        };
        assert_eq!(read(&mut f, caller), Err(Hold::Unverified("Relay")));
        ingress::witness(
            &mut f.db,
            &f.name,
            &["Relay"],
            &("M17.read_e093", &original, caller),
        );
        assert_eq!(
            read(&mut f, "host:work:other"),
            Err(Hold::Unverified("Relay"))
        );
        let first = read(&mut f, caller).unwrap();
        f.db.owner_sources.remove("Controller");
        assert_eq!(read(&mut f, caller), Ok(first.clone()));
        let first: Readback<'_> = serde_json::from_str(&first).unwrap();
        let event =
            MessageRequestedEnvelope::<Timestamp>::decode(first.request.get().as_bytes()).unwrap();
        let send = f.send_link();
        assert_eq!(event.event_kind, MessageRequestedKind::E093);
        assert_eq!(event.event_id.kind, "event");
        assert_eq!(event.event_id.issuer, "M21");
        assert_eq!(event.event_id.issued_id, send.operation.id);
        assert_eq!(event.subject_id.kind, "message_request");
        assert_eq!(event.subject_id.issuer, send.request.issuer);
        assert_eq!(event.subject_id.issued_id, send.request.id);
        assert_eq!(event.subject_revision.revision, f.request.offer.revision);
        assert_eq!(event.producer_identity.issuer, "Relay");
        assert_eq!(event.producer_identity.issued_id, f.request.sender);
        assert_eq!(event.occurred_at.clock_domain, "Board.utc");
        assert_eq!(event.occurred_at.timestamp, event.observed_at);
        assert_eq!(event.causation_event_id.issuer, "M12");
        assert_eq!(event.causation_event_id.issued_id, original.id);
        assert_eq!(
            event.authority_reference.reference,
            event.causation_event_id
        );
        assert_eq!(event.authority_reference.scope, event.subject_revision);
        assert_eq!(
            event.model_revision.issuer,
            "ix://agent-ix/ix-board/machine_m21"
        );
        assert_eq!(event.correlation_id, f.request.offer.id.id);
        let program = event.program_revision.as_ref().unwrap();
        assert_eq!(program.subject.issued_id, f.name);
        assert_eq!(program.revision, decision_revision);
        assert_eq!(event.case_revision, Some(f.request.member.clone()));
        let epoch = event.assignment_epoch.as_ref().unwrap();
        assert_eq!(epoch.assignment.issued_id, f.source.proposal.id.id);
        assert_eq!(epoch.epoch, f.request.epoch);
        assert_eq!(event.payload.occurred_at, event.occurred_at.timestamp);
        assert_eq!(event.payload.destination.tab, "second");
        assert_eq!(event.payload.deduplication_key, send.deduplication_key);
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        let origin = offer_origin(&j.rows, &original).unwrap();
        assert_eq!(
            serde_json::Value::Object(event.payload.message.clone()),
            serde_json::to_value(origin).unwrap()
        );
        assert_eq!(
            event
                .evidence_references
                .iter()
                .map(|e| (&e.reference.issuer, &e.reference.issued_id))
                .collect::<Vec<_>>(),
            [
                &origin.authorization.coordinator,
                &origin.authorization.declaration,
                &origin.authorization.case,
                &origin.authorization.registration
            ]
            .map(|e| (&e.issuer, &e.id)),
        );
        drop(j);
        let mut wire: serde_json::Value = serde_json::from_str(first.request.get()).unwrap();
        assert_eq!(wire["schema_version"], "1");
        assert_eq!(wire["payload"].as_object().unwrap().len(), 5);
        assert_eq!(wire["payload"]["intent"]["kind"], "assignment_offer");
        wire["schema_version"] = serde_json::json!(1);
        assert!(
            MessageRequestedEnvelope::<Timestamp>::decode(&serde_json::to_vec(&wire).unwrap())
                .is_err()
        );
        wire["schema_version"] = serde_json::json!("1");
        wire["authority_reference"]["scope"]["revision"] = serde_json::json!("other-revision");
        assert!(
            MessageRequestedEnvelope::<Timestamp>::decode(&serde_json::to_vec(&wire).unwrap())
                .is_err()
        );
        assert!(first.pending);
        assert_eq!(first.settlement, None);
        let response = key("E094");
        let mut wrong = send.clone();
        wrong.operation = key("E093");
        let observe = |send| handoff::Observation::Queued {
            send,
            message: key("relay-message"),
            recipient: "host:work:second".into(),
        };
        assert!(f.observe(&response, observe(wrong)).is_err());
        f.db.lose_owner_reply = true;
        f.observe(&response, observe(send.clone())).unwrap();
        f.observe(&response, observe(send)).unwrap();
        ingress::witness(
            &mut f.db,
            &f.name,
            &["Relay"],
            &("M17.read_e093", &original, caller),
        );
        let recovered = read(&mut f, caller).unwrap();
        let recovered: Readback<'_> = serde_json::from_str(&recovered).unwrap();
        assert_eq!(recovered.request.get(), first.request.get());
        assert_eq!(
            MessageRequestedEnvelope::<Timestamp>::decode(recovered.request.get().as_bytes())
                .unwrap(),
            event
        );
        assert_eq!(recovered.settlement, Some(response));
        assert!(!recovered.pending);
        assert_eq!(
            f.projection()
                .iter()
                .filter(|(row, _)| *row == "T02")
                .count(),
            1
        );
    }

    #[test]
    #[trace("FR-1584-AC-5", "FR-1584-AC-6", "FR-1572-AC-2")]
    fn m21_successor_compares_every_declared_role_task_and_relay_lineage() {
        let mut f = HandoffFixture::new(false, Route::Relay);
        f.upgrade();
        f.fence_and_open();
        let acted = f.accept_offer();
        let declarations = f.target.members[0].declarations.clone();
        f.target.members[0].declarations.role.revision = "foreign-role-revision".into();
        let issue = f.stage_issue(&acted);
        assert_eq!(
            f.run(&issue),
            Err(Hold::Unverified("M21 exact offered issuance cut"))
        );
        f.target.members[0].declarations = declarations.clone();
        f.target.members[0].declarations.task_kind.subject.issuer = "foreign-task-owner".into();
        f.stage_issue(&acted);
        assert_eq!(
            f.run(&issue),
            Err(Hold::Unverified("M21 exact offered issuance cut"))
        );
        f.target.members[0].declarations = declarations;
        f.stage_issue(&acted);
        f.run(&issue).unwrap();
        let issued = f.issued();
        let (uptake, native) = f.take_up(issued, false);
        let good_scope = uptake
            .delivery
            .as_ref()
            .unwrap()
            .delivery_scope
            .clone()
            .unwrap();
        let mut e101 = receipt(&uptake, "E101");
        e101.proof = journal::key("E101", &uptake.proposal.id).unwrap();
        for scope in [
            SuccessorDelivery {
                attempt: key("wrong-attempt"),
                ..good_scope.clone()
            },
            SuccessorDelivery {
                session: reference("wrong-session"),
                ..good_scope.clone()
            },
        ] {
            e101.delivery_scope = Some(scope);
            let request = Request {
                assignment: uptake.proposal.id.clone(),
                revision: uptake.revision,
                input: Input::Relay(e101.clone()),
            };
            f.stage_assignment(&e101.proof, request, &["Relay"]);
            assert_eq!(
                f.run(&e101.proof),
                Err(Hold::Unverified(
                    "M12 exact successor Relay attempt and session"
                ))
            );
        }
        e101.delivery_scope = Some(good_scope);
        let request = Request {
            assignment: uptake.proposal.id.clone(),
            revision: uptake.revision,
            input: Input::Relay(e101.clone()),
        };
        f.stage_assignment(&e101.proof, request, &["Relay"]);
        f.run(&e101.proof).unwrap();
        let successor = f.issued();
        let op = f.stage_attempt(&successor, &native, false, |attempt| {
            attempt.recipient.role.subject.issuer = "different-role-owner".into();
        });
        assert_eq!(
            f.run(&op),
            Err(Hold::Unverified(
                "M12 exact offered role and task-kind declarations"
            ))
        );
        let op = f.stage_attempt(&successor, &native, false, |attempt| {
            attempt.current.declarations.task_kind.revision = "different-case-task".into();
        });
        assert_eq!(
            f.run(&op),
            Err(Hold::Unverified(
                "M12 exact offered role and task-kind declarations"
            ))
        );
        let op = f.stage_adopt(&successor, &native, false);
        let relay = f.db.owner_sources.remove("Relay").unwrap();
        assert_eq!(f.run(&op), Err(Hold::Unverified("Relay")));
        f.db.owner_sources.insert("Relay".into(), relay);
        let dispatch = f.db.owner_sources.remove("Dispatch").unwrap();
        assert_eq!(f.run(&op), Err(Hold::Unverified("Dispatch")));
        f.db.owner_sources.insert("Dispatch".into(), dispatch);
        f.run(&op).unwrap();
        assert_eq!(f.issued().event.unwrap().issuer, "E075");
    }

    #[test]
    #[trace("FR-1584-AC-7")]
    fn m21_direct_orders_require_overdue_authoritative_uptake_absence() {
        for standalone in [false, true] {
            for deadline in [None, Some(i64::MAX), Some(1)] {
                let (mut db, p) = governing::Record::ready_fixture();
                enroll(&mut db, &p);
                let name = p.name().to_owned();
                let mut j = Journal::open(&mut db, &p).unwrap();
                let mut proposal = setup(&mut j, Route::Native);
                proposal.members.truncate(1);
                if standalone {
                    proposal.members[0].case = version("standalone");
                    proposal.members[0].change = None;
                }
                set_kind(&mut proposal);
                proposal.deadline = deadline;
                let issued = reach(&mut j, proposal, "Committed");
                let id = &issued.proposal.id;
                let deadline_ms = deadline.unwrap_or(1);
                let (template, _) = intervention::tests::uptake_duty(
                    id,
                    &key("E084"),
                    &issued.proposal.actor,
                    deadline_ms,
                );
                let absence = (
                    "E333.complete_absence",
                    id,
                    issued.order,
                    issued.proposal.epochs(),
                    &issued.proposal.lane,
                    template.uptake_seat(),
                    template.uptake_generation(),
                    deadline_ms,
                );
                let op = journal::key("E084", &absence).unwrap();
                let (duty, observation) =
                    intervention::tests::uptake_duty(id, &op, &issued.proposal.actor, deadline_ms);
                let request = Request {
                    assignment: id.clone(),
                    revision: issued.revision,
                    input: Input::MissedUptake(Box::new(duty)),
                };
                drop(j);
                ingress::stage(
                    &mut db,
                    &op,
                    ingress::Command::Assignment(Box::new(request)),
                );
                ingress::witness(&mut db, &name, &["Case", "Seat"], &(&op, &observation));
                let apply = |db: &mut crate::program_store::MemoryStore| {
                    let p = crate::program_registry::fetch(db, &name).unwrap();
                    let mut j = Journal::open(db, &p).unwrap();
                    ingress::apply(&mut j, &op.id)
                };
                assert!(apply(&mut db).is_err());
                ingress::witness(&mut db, &name, &["Runtime"], &native(&issued));
                assert!(
                    apply(&mut db).is_err(),
                    "owner-retained E333 precedes uptake projection"
                );
                ingress::witness(&mut db, &name, &["Runtime"], &absence);
                assert_eq!(apply(&mut db).is_ok(), deadline == Some(1));
                assert_eq!(apply(&mut db).is_ok(), deadline == Some(1));
                let p = crate::program_registry::fetch(&mut db, &name).unwrap();
                let j = Journal::open(&mut db, &p).unwrap();
                assert_eq!(
                    records(&j.rows)
                        .filter(|(_, r)| matches!(&r.movement, Movement::Intervention(_)))
                        .count(),
                    usize::from(deadline == Some(1))
                );
                assert!(records(&j.rows).all(|(_, r)| !r.movement.handoff_codec()));
                assert_eq!(current(&j.rows, id), Some(&issued));
            }
        }
    }

    struct ConcurrentOwnerWrite {
        store: crate::program_store::MemoryStore,
        winner: Option<crate::program_store::MemoryStore>,
        lose_change_reply: bool,
        lost_change_replies: usize,
    }

    impl ProgramStore for ConcurrentOwnerWrite {
        fn get(
            &mut self,
            name: &str,
        ) -> Result<Option<crate::program_store::ProgramRecord>, crate::program_store::StoreError>
        {
            self.store.get(name)
        }

        fn list(
            &mut self,
        ) -> Result<crate::program_store::Listing, crate::program_store::StoreError> {
            self.store.list()
        }

        fn put(
            &mut self,
            name: &str,
            expected: Option<u64>,
            body: &serde_json::Value,
            by: &str,
        ) -> Result<crate::program_store::ProgramRecord, crate::program_store::StoreError> {
            self.store.put(name, expected, body, by)
        }

        fn put_with_events(
            &mut self,
            name: &str,
            expected: Option<u64>,
            body: &serde_json::Value,
            by: &str,
            batch: &crate::factory::stream::EventBatch,
        ) -> Result<crate::program_store::ProgramRecord, crate::program_store::StoreError> {
            self.store.put_with_events(name, expected, body, by, batch)
        }

        fn event_lines(
            &mut self,
            name: &str,
        ) -> Result<Vec<String>, crate::program_store::StoreError> {
            self.store.event_lines(name)
        }

        fn coordination_snapshot(
            &mut self,
            name: &str,
        ) -> Result<crate::program_store::CoordinationSnapshot, crate::program_store::StoreError>
        {
            self.store.coordination_snapshot(name)
        }

        fn put_coordination(
            &mut self,
            write: &crate::program_store::CoordinationWrite<'_>,
        ) -> Result<crate::program_store::ProgramRecord, crate::program_store::StoreError> {
            use crate::factory::event::{Event, OwnerOriginal, Payload};
            if let Some(winner) = self.winner.take() {
                self.store = winner;
            }
            if self.lose_change_reply && write.batch.events.iter().any(|candidate| {
                Event::parse(&candidate.line).is_ok_and(|event| {
                    matches!(&event.payload, Payload::PlanOwnerRecorded(owner)
                        if matches!(&owner.original, OwnerOriginal::Board(row) if row.stage == "E039"))
                })
            }) {
                self.lose_change_reply = false;
                self.lost_change_replies += 1;
                self.store.lose_owner_reply = true;
            }
            self.store.put_coordination(write)
        }

        fn put_flow_round(
            &mut self,
            program: &str,
            number: u64,
            at: &str,
            body: &str,
        ) -> Result<(), crate::program_store::StoreError> {
            self.store.put_flow_round(program, number, at, body)
        }

        fn get_flow_round(
            &mut self,
            program: &str,
            number: u64,
            at: &str,
        ) -> Result<Option<String>, crate::program_store::StoreError> {
            self.store.get_flow_round(program, number, at)
        }

        fn append_events(
            &mut self,
            program: &str,
            events: &[crate::factory::stream::Candidate],
            read_len: Option<usize>,
        ) -> Result<Vec<crate::factory::stream::Answer>, crate::program_store::StoreError> {
            self.store.append_events(program, events, read_len)
        }

        fn delete(
            &mut self,
            name: &str,
            expected: u64,
        ) -> Result<bool, crate::program_store::StoreError> {
            self.store.delete(name, expected)
        }

        fn delete_undecodable(
            &mut self,
            name: &str,
        ) -> Result<bool, crate::program_store::StoreError> {
            self.store.delete_undecodable(name)
        }
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-7")]
    fn m21_first_handoff_write_watches_reader_enrollment() {
        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        f.stage_fence();
        let p = f.fetch();
        let mut changed = f.db.clone();
        let raw = changed.enrollments.get_mut(&f.name).unwrap();
        let mut enrollment: Deployment = serde_json::from_str(raw).unwrap();
        enrollment.revision += 1;
        enrollment.operator = journal::key("Operator", &enrollment.revision).unwrap();
        enrollment
            .confirmed
            .get_mut("board")
            .unwrap()
            .codecs
            .remove(HANDOFF_CODEC);
        let next = serde_json::to_string(&enrollment).unwrap();
        assert!(verify_enrollment(
            &f.name,
            &enrollment.activation,
            &enrollment.operator.id,
            Some(raw),
            &next
        ));
        *raw = next;
        let mut store = ConcurrentOwnerWrite {
            store: f.db,
            winner: Some(changed),
            lose_change_reply: false,
            lost_change_replies: 0,
        };
        let mut j = Journal::open(&mut store, &p).unwrap();
        assert_eq!(ingress::apply(&mut j, &f.original.id), Err(Hold::Stale));
        assert!(store.winner.is_none());
        f.db = store.store;
        assert_eq!(f.fetch().revision(), p.revision());
        let original = f.original.clone();
        assert_eq!(
            f.run(&original),
            Err(Hold::Unverified("installed coordination readers"))
        );
        f.upgrade();
        f.fence_and_open();
        assert_eq!(f.projection(), [("T01", original)]);
        let p = f.fetch();
        f.db.enrollments.remove(&f.name);
        assert!(matches!(
            Journal::open(&mut f.db, &p),
            Err(Hold::Unverified("custody readback"))
        ));
        let (rows, _) = journal::retained_prefix(&mut f.db, &p).unwrap();
        assert!(requires_handoff_codec(&rows));
    }

    #[test]
    #[trace("FR-1584-AC-2", "FR-1584-AC-9")]
    fn m21_board_compare_excludes_issuance_and_expiry_in_both_orders() {
        for issue_first in [true, false] {
            let mut f = HandoffFixture::new(true, Route::Native);
            f.upgrade();
            f.stage_fence();
            let original = f.original.clone();
            f.run(&original).unwrap();
            let p = f.fetch();
            let mut j = Journal::open(&mut f.db, &p).unwrap();
            let clock = handoff::open_with_test_deadline(&mut j, &original);
            let acted = f.accept_offer();
            let issue = f.stage_issue(&acted);
            let p = f.fetch();
            let mut winner = f.db.clone();
            let mut winning_journal = Journal::open(&mut winner, &p).unwrap();
            let due = handoff::Request::Expire {
                offer: f.request.offer.clone(),
                instance: clock.clone(),
            };
            if issue_first {
                ingress::apply(&mut winning_journal, &issue.id).unwrap();
            } else {
                handoff::accept(&mut winning_journal, &clock, due.clone()).unwrap();
            }
            let mut store = ConcurrentOwnerWrite {
                store: f.db,
                winner: Some(winner),
                lose_change_reply: false,
                lost_change_replies: 0,
            };
            let mut stale = Journal::open(&mut store, &p).unwrap();
            let result = if issue_first {
                handoff::accept(&mut stale, &clock, due.clone())
            } else {
                ingress::apply(&mut stale, &issue.id)
            };
            assert_eq!(
                result,
                Err(Hold::Stale),
                "losing action qualified on the original cut and reached CAS"
            );
            assert!(store.winner.is_none());
            f.db = store.store;
            if issue_first {
                assert!(f.projection().iter().all(|(row, _)| *row != "T11a"));
                let p = f.fetch();
                let mut fresh = Journal::open(&mut f.db, &p).unwrap();
                assert_eq!(
                    handoff::accept(&mut fresh, &clock, due),
                    Err(Hold::Unverified("M12 exact issuance absence"))
                );
                let binding = f.issued().issue.unwrap().offered.unwrap().issued;
                f.run(&binding.event).unwrap();
                assert_eq!(f.projection().last(), Some(&("T11a", binding.event)));
            } else {
                assert!(
                    f.run(&issue).is_err(),
                    "stale E105 cannot issue after expiry"
                );
                let steps = f.projection();
                let (row, expiry) = steps.last().unwrap();
                assert_eq!((*row, expiry.issuer.as_str()), ("T13", "E373"));
                let revision = f.fetch().revision();
                f.run(expiry).unwrap();
                f.run(&clock).unwrap();
                assert_eq!(f.fetch().revision(), revision);
            }
        }
    }

    #[test]
    #[trace("FR-1584-AC-3", "FR-1584-AC-4", "FR-1584-AC-8")]
    fn m21_transport_receipts_progress_independently_and_decline_refuses_late_action() {
        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        f.fence_and_open();
        let delivery = f.delivery();
        let read = key("E101");
        let consumed = handoff::Observation::Consumed {
            delivery: delivery.clone(),
            delivered: key("E098"),
            managed: key("M20"),
        };
        assert!(f.observe(&read, consumed.clone()).is_err());
        let send = f.send_link();
        let mut other_send = send.clone();
        other_send.request = key("other-request");
        assert!(
            f.observe(
                &key("E095"),
                handoff::Observation::SendRefused { send: other_send }
            )
            .is_err()
        );
        assert!(
            f.observe(
                &key("E094"),
                handoff::Observation::Queued {
                    send,
                    message: delivery.message.clone(),
                    recipient: delivery.recipient.lane.clone(),
                }
            )
            .is_ok()
        );
        let dead = key("E104");
        f.observe(&dead, handoff::Observation::DeadLetter(delivery.clone()))
            .unwrap();
        assert_eq!(f.projection().last(), Some(&("T06", dead)));
        f.observe(
            &key("E098"),
            handoff::Observation::Delivered(delivery.clone()),
        )
        .unwrap();
        f.observe(&read, consumed).unwrap();
        assert_eq!(
            f.observe(
                &key("E121"),
                handoff::Observation::WaitRequested {
                    recipient: delivery.recipient.clone(),
                }
            ),
            Err(Hold::Refused("M21 wait needs an adopted case"))
        );
        let mut other = delivery.clone();
        other.recipient.lane = "other-lane".into();
        assert!(
            f.observe(
                &key("E105"),
                handoff::Observation::Acted {
                    delivery: other,
                    registration: delivery.recipient.clone(),
                    read: read.clone(),
                }
            )
            .is_err()
        );
        f.observe(
            &key("E372"),
            handoff::Observation::Declined {
                delivery: delivery.clone(),
                registration: delivery.recipient.clone(),
                reason: "cannot take the case".into(),
            },
        )
        .unwrap();
        let late = key("E105");
        let acted = handoff::Observation::Acted {
            registration: delivery.recipient.clone(),
            delivery,
            read,
        };
        assert_eq!(
            f.observe(&late, acted.clone()),
            Err(Hold::Refused("M21 offer declined"))
        );
        let revision = f.fetch().revision();
        assert_eq!(
            f.observe(&late, acted),
            Err(Hold::Refused("M21 offer declined"))
        );
        assert_eq!(f.fetch().revision(), revision);
        assert_eq!(
            f.projection()
                .iter()
                .map(|(row, _)| *row)
                .collect::<Vec<_>>(),
            ["T01", "T02", "T06", "T04", "T05", "T15", "T08", "T18"]
        );

        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        f.fence_and_open();
        let refused = key("E095");
        let send = f.send_link();
        f.observe(&refused, handoff::Observation::SendRefused { send })
            .unwrap();
        assert_eq!(f.projection().last(), Some(&("T03", refused)));
    }

    #[test]
    #[trace("FR-1584-AC-2", "FR-1584-AC-3", "FR-1584-AC-4")]
    fn m21_state_specific_transport_clock_and_late_receipts_follow_the_typed_rows() {
        const MODEL: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/spec/machines/machine_m21.md"
        ));
        const REQUIREMENT: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/spec/machines/FR-1584.md"
        ));
        let unqualified = Err(Hold::Refused(
            "M21 occurrence outside its qualified state or scope",
        ));
        let missing_m12 = Err(Hold::Unverified("M12 original issuance or withdrawal"));
        let mut covered = 0;
        for line in MODEL
            .lines()
            .filter(|line| line.starts_with("| ") && line.contains("| m21_step_"))
        {
            let cells: Vec<_> = line.split('|').map(str::trim).collect();
            let (from, to, operation) = (cells[1], cells[2], cells[3]);
            let heading = format!("\n### {operation}\n");
            let (_, details) = MODEL.split_once(&heading).unwrap();
            let source = details
                .lines()
                .find_map(|line| line.strip_prefix("Source `M21-"))
                .and_then(|line| line.split('`').next())
                .unwrap();
            let (_, binding) = MODEL
                .split_once(&format!("\n    - id: {operation}\n"))
                .unwrap();
            let issuer = binding
                .lines()
                .find_map(|line| line.trim().strip_prefix("event: "))
                .and_then(|uri| uri.rsplit('/').next())
                .unwrap();
            if !matches!(
                source,
                "T05" | "T06" | "T11b" | "T12" | "T13" | "T14" | "T18"
            ) && !(source == "T17" && issuer == "E105")
            {
                continue;
            }
            let requirement = REQUIREMENT
                .lines()
                .find_map(|line| line.strip_prefix(&format!("| M21-{source} | ")))
                .unwrap();
            let mut columns = requirement.split(" | ");
            let trigger = columns.nth(1).unwrap();
            let expected_effect = columns.nth(3).unwrap();
            assert!(trigger.contains(issuer), "{operation}: {trigger}");
            covered += 1;
            let mut f = HandoffFixture::new(true, Route::Native);
            f.upgrade();
            let clock = f.clocked_offer();
            let delivery = f.delivery();
            if source == "T18" {
                f.reach_offer(if from == "Declined" {
                    "Read"
                } else {
                    "Accepted"
                });
                match from {
                    "Declined" => {
                        f.observe(
                            &key("E372"),
                            handoff::Observation::Declined {
                                delivery: delivery.clone(),
                                registration: delivery.recipient.clone(),
                                reason: "unavailable".into(),
                            },
                        )
                        .unwrap();
                    }
                    "Withdrawn" => {
                        f.withdraw_predecessor();
                    }
                    "Expired" => {
                        f.expire(&clock, clock.clone()).unwrap();
                    }
                    "Superseded" => {
                        let competing = f.issue_competitor();
                        f.run(&competing).unwrap();
                    }
                    _ => panic!("unknown terminal source in {operation}"),
                }
            } else {
                f.reach_offer(from);
            }
            let before = f.projected();
            assert_eq!(before.phase, from, "{operation}");
            let mut foreign = delivery.clone();
            foreign.message = key("foreign-message");
            let read = journal::key("E101", &delivery.send).unwrap();
            let delivered = journal::key("E098", &delivery.send).unwrap();
            let receipt = match source {
                "T05" => {
                    let op = journal::key(issuer, &operation).unwrap();
                    let consumed = |delivery| handoff::Observation::Consumed {
                        delivery,
                        delivered: delivered.clone(),
                        managed: key("M20"),
                    };
                    assert_eq!(
                        f.observe(&op, consumed(foreign)),
                        unqualified,
                        "{operation}"
                    );
                    assert_eq!(f.projected(), before, "{operation}");
                    f.observe(&op, consumed(delivery)).unwrap();
                    op
                }
                "T06" => {
                    let op = journal::key(issuer, &operation).unwrap();
                    assert_eq!(
                        f.observe(&op, handoff::Observation::DeadLetter(foreign)),
                        unqualified,
                        "{operation}"
                    );
                    assert_eq!(f.projected(), before, "{operation}");
                    f.observe(&op, handoff::Observation::DeadLetter(delivery))
                        .unwrap();
                    op
                }
                "T13" => {
                    assert_eq!(
                        f.expire(&clock, key("unrelated-instance")),
                        Err(Hold::Stale),
                        "{operation}"
                    );
                    assert_eq!(f.projected(), before, "{operation}");
                    f.expire(&clock, clock.clone()).unwrap();
                    let expired = f.projected();
                    assert_eq!(expired.original.issuer, issuer, "{operation}");
                    expired.original
                }
                "T11b" => {
                    let unproved = key("E077");
                    if issuer == "E077" {
                        assert_eq!(f.run(&unproved), missing_m12, "{operation}");
                    } else {
                        assert_eq!(
                            f.observe(
                                &key("E106"),
                                handoff::Observation::Competing { issue: unproved }
                            ),
                            Err(Hold::Unverified("M12 independently competing issue")),
                            "{operation}"
                        );
                    }
                    assert_eq!(f.projected(), before, "{operation}");
                    let issue = f.issue_competitor();
                    if issuer == "E077" {
                        f.run(&issue).unwrap();
                        issue
                    } else {
                        let op = journal::key(issuer, &operation).unwrap();
                        f.observe(&op, handoff::Observation::Competing { issue })
                            .unwrap();
                        op
                    }
                }
                "T12" => {
                    assert_eq!(f.run(&key(issuer)), missing_m12, "{operation}");
                    assert_eq!(f.projected(), before, "{operation}");
                    f.withdraw_predecessor()
                }
                "T14" => {
                    let mut next = delivery.recipient.clone();
                    next.generation = reference("forward-generation");
                    next.registration.revision = "2".into();
                    let op = journal::key(issuer, &operation).unwrap();
                    let forward = |prior| handoff::Observation::Rebound {
                        delivery: delivery.clone(),
                        next: next.clone(),
                        successor: handoff::RegistrationSuccessor {
                            prior,
                            next: next.registration.clone(),
                            original: key("M16"),
                        },
                    };
                    assert_eq!(
                        f.observe(&op, forward(version("foreign-registration"))),
                        unqualified,
                        "{operation}"
                    );
                    assert_eq!(f.projected(), before, "{operation}");
                    f.observe(&op, forward(delivery.recipient.registration.clone()))
                        .unwrap();
                    op
                }
                "T17" => {
                    let mut registration = delivery.recipient.clone();
                    registration.generation = reference("now-current");
                    registration.registration.revision = "2".into();
                    let op = journal::key(issuer, &operation).unwrap();
                    let acted = |read| handoff::Observation::Acted {
                        delivery: delivery.clone(),
                        read,
                        registration: registration.clone(),
                    };
                    assert_eq!(
                        f.observe(&op, acted(key("foreign-read"))),
                        unqualified,
                        "{operation}"
                    );
                    assert_eq!(f.projected(), before, "{operation}");
                    assert_eq!(
                        f.observe(&op, acted(read)),
                        Err(Hold::Conflict),
                        "{operation}"
                    );
                    op
                }
                "T18" => {
                    let op = journal::key(issuer, &operation).unwrap();
                    let acted = |delivery: handoff::DeliveryScope| handoff::Observation::Acted {
                        registration: delivery.recipient.clone(),
                        delivery,
                        read: read.clone(),
                    };
                    assert_eq!(f.observe(&op, acted(foreign)), unqualified, "{operation}");
                    assert_eq!(f.projected(), before, "{operation}");
                    let reason = match from {
                        "Declined" => "M21 offer declined",
                        "Withdrawn" => "M21 offer withdrawn",
                        "Expired" => "M21 offer expired",
                        "Superseded" => "M21 offer superseded",
                        _ => unreachable!(),
                    };
                    assert_eq!(
                        f.observe(&op, acted(delivery)),
                        Err(Hold::Refused(reason)),
                        "{operation}"
                    );
                    op
                }
                _ => unreachable!(),
            };
            let after = f.projected();
            assert_eq!(after.phase, to, "{operation}");
            assert_eq!(after.original, receipt, "{operation}");
            let effect_owner = if expected_effect.contains("M14") {
                Some("M14")
            } else if expected_effect.contains("notify Relay")
                || expected_effect.contains("recipient is told")
            {
                Some("M17")
            } else if expected_effect.contains("M32") {
                Some("M32")
            } else {
                None
            };
            assert_eq!(
                after.effect,
                effect_owner.map(|owner| (journal::key(owner, &receipt).unwrap(), receipt)),
                "{operation}"
            );
            assert_eq!(
                after.clock,
                if matches!(source, "T05" | "T06" | "T14" | "T17") {
                    Some(clock)
                } else {
                    None
                },
                "{operation}"
            );
        }
        assert_eq!(
            covered, 33,
            "pinned transport, competition and clock state variants"
        );
    }

    #[test]
    #[trace("FR-1584-AC-3", "FR-1584-AC-8")]
    fn m21_only_an_independent_committed_competitor_supersedes_the_other_offer() {
        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        f.fence_and_open();
        f.accept_offer();
        let first = f.request.offer.clone();
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        f.source = current(&j.rows, &f.source.proposal.id).unwrap().clone();
        f.request.offer.id = journal::key("M21", &"second-offer").unwrap();
        f.request.send = journal::key("M17", &"second-send").unwrap();
        f.target.id = journal::key("M12", &"second-successor").unwrap();
        f.request.successor = f.target.id.clone();
        f.original =
            journal::key("E076", &(&f.source.proposal.id, f.source.order, &f.request)).unwrap();
        f.fence_and_open();
        let acted = f.accept_offer();
        let issue = f.stage_issue(&acted);
        f.run(&issue).unwrap();
        let issued = f.issued().issue.unwrap().offered.unwrap().issued;
        let fake = key("E077");
        assert_eq!(
            f.observe(
                &key("E106"),
                handoff::Observation::Competing { issue: fake }
            ),
            Err(Hold::Unverified("M12 independently competing issue"))
        );
        f.run(&issued.event).unwrap();
        assert_eq!(f.projection().last(), Some(&("T11a", issued.event.clone())));
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        assert_eq!(
            handoff::witness_rows(&j.rows, &first).last(),
            Some(&("T11b", issued.event))
        );
    }

    #[test]
    #[trace("FR-1584-AC-8", "FR-1584-AC-9")]
    fn m21_rebind_and_issue_race_against_the_same_owner_prefix() {
        for issue_first in [true, false] {
            let mut f = HandoffFixture::new(true, Route::Native);
            f.upgrade();
            f.fence_and_open();
            let acted = f.accept_offer();
            let issue = f.stage_issue(&acted);
            let issue_store = f.db.clone();
            let delivery = f.delivery();
            let mut next = delivery.recipient.clone();
            next.registration.revision = "2".into();
            next.session = reference("successor-session");
            next.generation = reference("successor-generation");
            let op = key("E107");
            let successor = handoff::RegistrationSuccessor {
                prior: delivery.recipient.registration.clone(),
                next: next.registration.clone(),
                original: key("M16"),
            };
            let inbound = handoff::Observation::Rebound {
                delivery: delivery.clone(),
                next: next.clone(),
                successor: successor.clone(),
            };
            let binding = f.request.offer.clone();
            let rebind = handoff::Request::Observe {
                offer: binding.clone(),
                observation: Box::new(inbound.clone()),
            };
            ingress::witness(&mut f.db, &f.name, &["Relay"], &(&op, &binding, &inbound));
            ingress::witness(
                &mut f.db,
                &f.name,
                &["Seat"],
                &(&binding, &delivery.recipient, &next, &successor),
            );
            let p = f.fetch();
            let (mut winner, loser) = if issue_first {
                (issue_store, f.db)
            } else {
                (f.db, issue_store)
            };
            let mut winning = Journal::open(&mut winner, &p).unwrap();
            if issue_first {
                ingress::apply(&mut winning, &issue.id).unwrap();
            } else {
                handoff::accept(&mut winning, &op, rebind.clone()).unwrap();
            }
            let mut store = ConcurrentOwnerWrite {
                store: loser,
                winner: Some(winner),
                lose_change_reply: false,
                lost_change_replies: 0,
            };
            let mut stale = Journal::open(&mut store, &p).unwrap();
            let outcome = if issue_first {
                handoff::accept(&mut stale, &op, rebind.clone())
            } else {
                ingress::apply(&mut stale, &issue.id)
            };
            assert_eq!(outcome, Err(Hold::Stale));
            assert!(store.winner.is_none());
            f.db = store.store;
            if issue_first {
                let issued = f.issued().issue.unwrap().offered.unwrap().issued;
                assert!(
                    f.projection()
                        .iter()
                        .all(|(row, _)| *row != "T11a" && *row != "T14")
                );
                let p = f.fetch();
                ingress::witness(&mut f.db, &f.name, &["Relay"], &(&op, &binding, &inbound));
                ingress::witness(
                    &mut f.db,
                    &f.name,
                    &["Seat"],
                    &(&binding, &delivery.recipient, &next, &successor),
                );
                let mut j = Journal::open(&mut f.db, &p).unwrap();
                assert_eq!(
                    handoff::accept(&mut j, &op, rebind),
                    Err(Hold::Unverified("M12 exact issuance absence"))
                );
                f.run(&issued.event).unwrap();
                assert_eq!(f.projection().last(), Some(&("T11a", issued.event)));
            } else {
                assert_eq!(f.projection().last(), Some(&("T14", op)));
                f.stage_issue(&acted);
                assert_eq!(
                    f.run(&issue),
                    Err(Hold::Unverified("M21 current acceptance"))
                );
            }
        }
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-9")]
    fn m21_rebind_requires_a_forward_registration_edge_and_rejects_a_historical_generation() {
        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        let clock = f.clocked_offer();
        f.reach_offer("Delivered");
        let delivery = f.delivery();
        let mut next = delivery.recipient.clone();
        next.generation = reference("generation-two");
        next.registration.revision = "2".into();
        let edge = handoff::RegistrationSuccessor {
            prior: delivery.recipient.registration.clone(),
            next: next.registration.clone(),
            original: key("M16"),
        };
        let forward = key("E107");
        let mut foreign = edge.clone();
        foreign.prior = version("unrelated prior");
        assert!(
            f.observe(
                &forward,
                handoff::Observation::Rebound {
                    delivery: delivery.clone(),
                    next: next.clone(),
                    successor: foreign,
                }
            )
            .is_err()
        );
        f.observe(
            &forward,
            handoff::Observation::Rebound {
                delivery: delivery.clone(),
                next: next.clone(),
                successor: edge,
            },
        )
        .unwrap();
        let current = handoff::DeliveryScope {
            recipient: next.clone(),
            attempt: key("second-attempt"),
            ..delivery.clone()
        };
        f.observe(
            &journal::key("E098", &next.generation).unwrap(),
            handoff::Observation::Delivered(current.clone()),
        )
        .unwrap();
        let old = delivery.recipient;
        let before = f.projected();
        assert!(
            f.observe(
                &journal::key("E107", &"backward").unwrap(),
                handoff::Observation::Rebound {
                    delivery: current,
                    next: old.clone(),
                    successor: handoff::RegistrationSuccessor {
                        prior: next.registration,
                        next: old.registration,
                        original: key("M16"),
                    },
                }
            )
            .is_err()
        );
        assert_eq!(f.projected(), before);
        assert_eq!(before.clock, Some(clock));
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-7")]
    fn m21_legacy_fence_has_no_opening_authority_and_exact_withdrawal_closes() {
        let mut legacy = HandoffFixture::new(true, Route::Native);
        let original = key("E076");
        let member = legacy.source.proposal.members[0]
            .case
            .subject
            .issued_id
            .clone();
        let request = Request {
            assignment: legacy.source.proposal.id.clone(),
            revision: legacy.source.revision,
            input: Input::Update(Disposition::Fence([member].into())),
        };
        legacy.stage_assignment(&original, request, &["Operator"]);
        let p = legacy.fetch();
        let mut j = Journal::open(&mut legacy.db, &p).unwrap();
        ingress::apply(&mut j, &original.id).unwrap();
        assert_eq!(
            legacy.run(&original),
            Err(Hold::Unverified("M12 authenticated E076"))
        );
        assert!(legacy.projection().is_empty());

        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        f.fence_and_open();
        f.accept_offer();
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        let fenced = current(&j.rows, &f.source.proposal.id).unwrap().clone();
        let roll_back = key("M21");
        let request = Request {
            assignment: fenced.proposal.id.clone(),
            revision: fenced.revision,
            input: Input::Update(Disposition::Rollback(key("M49"))),
        };
        f.stage_assignment(&roll_back, request, &["Custody", "Relay"]);
        f.run(&roll_back).unwrap();
        let withdraw = journal::key("M49", &"withdraw").unwrap();
        let binding = OfferWithdrawal {
            offer: f.request.offer.clone(),
            transfer: f.original.clone(),
            case: f.request.member.clone(),
            epoch: f.request.epoch,
            assignment: fenced.proposal.id.clone(),
            order: fenced.order,
        };
        let request = Request {
            assignment: fenced.proposal.id.clone(),
            revision: fenced.revision + 1,
            input: Input::Update(Disposition::WithdrawOffer(Box::new(binding.clone()))),
        };
        f.stage_assignment(&withdraw, request, &["Custody", "Case"]);
        f.run(&withdraw).unwrap();
        assert_eq!(
            f.run(&key("E078")),
            Err(Hold::Unverified("M12 original issuance or withdrawal"))
        );
        let event = journal::key("E078", &(&withdraw, &binding)).unwrap();
        f.run(&event).unwrap();
        assert_eq!(f.projection().last(), Some(&("T12", event)));
    }

    #[test]
    #[trace("FR-1584-AC-4", "FR-1584-AC-8")]
    fn m21_withdrawal_selects_one_offer_and_recovers_its_queued_issuance() {
        let mut f = HandoffFixture::new(true, Route::Native);
        f.upgrade();
        f.fence_and_open();
        let acted = f.accept_offer();
        let own_offer = f.request.clone();
        let own_original = f.original.clone();
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        f.source = current(&j.rows, &f.source.proposal.id).unwrap().clone();
        f.request.offer.id = journal::key("M21", &"unrelated-offer").unwrap();
        f.request.send = journal::key("M17", &"unrelated-send").unwrap();
        f.original =
            journal::key("E076", &(&f.source.proposal.id, f.source.order, &f.request)).unwrap();
        f.fence_and_open();
        let unrelated = f.request.offer.clone();
        let unrelated_original = f.original.clone();
        f.request = own_offer;
        f.original = own_original;
        let issue = f.stage_issue(&acted);
        f.run(&issue).unwrap();
        let owned = f.issued();
        let issued = owned
            .issue
            .as_ref()
            .unwrap()
            .offered
            .as_ref()
            .unwrap()
            .issued
            .clone();
        let withdrawal = OfferWithdrawal {
            offer: f.request.offer.clone(),
            transfer: f.original.clone(),
            case: issued.member,
            epoch: issued.epoch,
            assignment: issued.assignment.clone(),
            order: issued.order,
        };
        let op = key("M49");
        let mut wrong = withdrawal.clone();
        wrong.offer = unrelated.clone();
        let request = |binding| Request {
            assignment: issued.assignment.clone(),
            revision: owned.revision,
            input: Input::Update(Disposition::WithdrawOffer(Box::new(binding))),
        };
        f.stage_assignment(&op, request(wrong), &["Custody", "Case"]);
        assert!(f.run(&op).is_err());
        f.stage_assignment(&op, request(withdrawal.clone()), &["Custody", "Case"]);
        f.run(&op).unwrap();
        let event = journal::key("E078", &(&op, &withdrawal)).unwrap();
        f.run(&event).unwrap();
        assert_eq!(f.projection().last(), Some(&("T12", event)));
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        assert_eq!(
            handoff::witness_rows(&j.rows, &unrelated),
            [("T01", unrelated_original)]
        );
        assert!(
            !handoff::witness_rows(&j.rows, &f.request.offer)
                .iter()
                .any(|(row, _)| *row == "T11a")
        );
    }

    fn witness_partial_offer_withdrawal(from: &str, to: &str) {
        let mut f = HandoffFixture::with_source(false, Route::Native, 2, from);
        f.upgrade();
        let assignment = f.source.proposal.id.clone();
        let removed = f.source.proposal.members[0].clone();
        let retained = f.source.proposal.members[1].clone();
        let mut custody = None;
        if from == "Active" {
            let id = retained.case.subject.issued_id.clone();
            let op = journal::key("E040", &id).unwrap();
            let request = Request {
                assignment: assignment.clone(),
                revision: f.source.revision,
                input: Input::Update(Disposition::Activate(id)),
            };
            f.stage_assignment(&op, request, &["Case"]);
            f.run(&op).unwrap();
        }

        let first = f.request.clone();
        let first_original = f.original.clone();
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        f.request.member = retained.case.clone();
        let retained_case = &retained.change.as_ref().unwrap().0;
        f.request.member.revision = f
            .source
            .assigned(&j, &retained_case.ticket)
            .unwrap()
            .revision
            .to_string();
        f.request.epoch = retained.epoch;
        f.request.offer.id = journal::key("M21", &"other-member-offer").unwrap();
        f.request.send = journal::key("M17", &"other-member-send").unwrap();
        f.original = journal::key("E076", &(&assignment, f.source.order, &f.request)).unwrap();
        f.source = current(&j.rows, &assignment).unwrap().clone();
        let second = f.request.clone();
        let unrelated = second.offer.clone();
        let unrelated_original = f.original.clone();
        f.fence_and_open();
        f.rollback_offer();

        f.request = first;
        f.original = first_original;
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        f.source = current(&j.rows, &assignment).unwrap().clone();
        f.fence_and_open();
        f.rollback_offer();
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        let before = current(&j.rows, &assignment).unwrap().clone();
        assert_eq!(format!("{:?}", before.phase), from);
        if let Some(adopted) = &before.adopted
            && from == "Active"
        {
            let kept = member_scope(&before, &adopted.native, &retained);
            let removed = member_scope(&before, &adopted.native, &removed);
            let action = "qualify only the second member's pending local write";
            ingress::witness(
                &mut f.db,
                &f.name,
                &["Seat", "Dispatch", "Declaration", "Case", "Custody"],
                &(&kept, action),
            );
            let attempt = protection::Owner::open(&mut f.db, &kept)
                .unwrap()
                .reserve_write(&kept, &action)
                .unwrap();
            custody = Some((kept, removed, attempt));
        }
        let before_index: Index =
            serde_json::from_str(f.db.custody_index.as_deref().unwrap()).unwrap();
        let (op, binding) = f.stage_predecessor_withdrawal();
        f.run(&op).unwrap();
        let event = journal::key("E078", &(&op, &binding)).unwrap();
        f.run(&event).unwrap();

        let after_revision = f.fetch().revision();
        f.run(&op).unwrap();
        f.run(&event).unwrap();
        assert_eq!(f.fetch().revision(), after_revision);
        let after_index: Index =
            serde_json::from_str(f.db.custody_index.as_deref().unwrap()).unwrap();
        let (removed_case, claim) = removed.change.as_ref().unwrap();
        let removed_claims = [
            digest(&("case", &removed.case.subject)).unwrap(),
            digest(&("ticket", &removed_case.ticket)).unwrap(),
            digest(&("reservation", &claim.reservation)).unwrap(),
            digest(&("grant", &claim.grant.approval, &removed_case.ticket)).unwrap(),
        ];
        let mut expected = before_index.claims;
        for claim in removed_claims {
            assert_eq!(expected.remove(&claim), Some(assignment.clone()));
        }
        assert_eq!(after_index.claims, expected);
        assert_eq!(after_index.epochs, before_index.epochs);
        let p = f.fetch();
        let j = Journal::open(&mut f.db, &p).unwrap();
        let after = current(&j.rows, &assignment).unwrap();
        assert_eq!(format!("{:?}", after.phase), to);
        assert_eq!(after.order, before.order);
        assert_eq!(after.proposal, before.proposal);
        assert_eq!(
            after.returned,
            BTreeSet::from([removed.case.subject.issued_id.clone()])
        );
        assert_eq!(spends(&j.rows).count(), 2);
        if let Some((kept, removed, _)) = &custody {
            assert_eq!(qualify(&j.rows, kept, true), Ok(after));
            assert_eq!(
                qualify(&j.rows, removed, true),
                Err(Hold::Refused("M12 current custody"))
            );
            assert!(protection::busy(
                &j.rows,
                &assignment,
                Some(&BTreeSet::from([kept.case.issued_id.clone()]))
            ));
        }
        assert_eq!(
            handoff::witness_rows(&j.rows, &unrelated),
            [("T01", unrelated_original.clone())]
        );
        assert_eq!(
            handoff::witness_rows(&j.rows, &f.request.offer).last(),
            Some(&("T12", event))
        );
        if let Some((kept, _, attempt)) = custody {
            drop(j);
            f.request = second;
            f.original = unrelated_original;
            let (op, _) = f.stage_predecessor_withdrawal();
            assert_eq!(f.run(&op), Err(Hold::Unverified("M31 member custody")));
            assert_eq!(f.fetch().revision(), after_revision);
            protection::Owner::open(&mut f.db, &kept)
                .unwrap()
                .finish_write(&kept, &attempt, b"fixture case write receipt")
                .unwrap();
            let (op, binding) = f.stage_predecessor_withdrawal();
            f.run(&op).unwrap();
            let final_event = journal::key("E078", &(&op, &binding)).unwrap();
            f.run(&final_event).unwrap();
            let index: Index =
                serde_json::from_str(f.db.custody_index.as_deref().unwrap()).unwrap();
            assert!(!index.claims.values().any(|owner| owner == &assignment));
            let p = f.fetch();
            let j = Journal::open(&mut f.db, &p).unwrap();
            let closed = current(&j.rows, &assignment).unwrap();
            assert_eq!(closed.phase, Phase::Cancelled);
            assert_eq!(closed.returned.len(), 2);
            assert_eq!(spends(&j.rows).count(), 2);
            assert_eq!(
                handoff::witness_rows(&j.rows, &unrelated).last(),
                Some(&("T12", final_event))
            );
        }
    }

    fn receipt(m: &Move, event: &str) -> Receipt {
        Receipt {
            message: key("message"),
            proof: key(event),
            generation: native(m).generation,
            assignment: m.proposal.id.clone(),
            order: m.order,
            epochs: m.proposal.epochs(),
            delivery_scope: None,
        }
    }

    fn reach(j: &mut Journal<'_>, proposal: Proposal, state: &str) -> Move {
        let m = Move::propose(j, proposal).unwrap();
        if state == "Proposed" {
            return m;
        }
        let m = m.reserve(j).unwrap();
        if state == "Reserved" {
            return m;
        }
        let mut m = m.issue(j).unwrap();
        m.deliver_changes(j).unwrap();
        if state == "Committed" {
            return m;
        }
        if m.proposal.route == Route::Relay {
            for (event, phase) in [
                ("E094", "DispatchPending"),
                ("E098", "Delivered"),
                ("E101", "Consumed"),
            ] {
                let r = receipt(&m, event);
                m = m.relay(j, r).unwrap();
                if state == phase {
                    return m;
                }
            }
        }
        let n = native(&m);
        m = m
            .acknowledge(j, n.clone(), &n.dispatch)
            .unwrap()
            .adopt(j, &n)
            .unwrap();
        if state == "Adopted" {
            return m;
        }
        assert_eq!(state, "Active");
        let id = m.proposal.members[0].case.subject.issued_id.clone();
        m.update(j, &key("E040"), Disposition::Activate(id))
            .unwrap()
    }

    /// Drive the transition named by the pinned table against a fresh owner
    /// journal. Phase names are expectations, never written into the fixture.
    fn witness_row(from: &str, to: &str, trigger: &str) {
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let id = trigger.strip_prefix("m12_t").unwrap();
        let step = &id[..2];
        let projection = !id.ends_with("_no_projection") && step != "28";
        let mut proposal = setup(
            &mut j,
            if id == "15n" {
                Route::Native
            } else {
                Route::Relay
            },
        );
        if !projection {
            for (i, m) in proposal.members.iter_mut().enumerate() {
                m.case = version(&format!("standalone-{i}"));
                m.declarations.case_kind = version("incident");
                m.change = None;
            }
        }
        let mut delta = proposal.clone();
        if step == "19" {
            proposal.members.truncate(1);
            delta.members.remove(0);
            delta.slots = ["host:work:lane:2".into()].into();
            delta.reservation = journal::key("M13", &"append").unwrap();
            set_kind(&mut proposal);
            set_kind(&mut delta);
        }
        let start = match (from, step) {
            ("TransferPending", "24" | "27") => to,
            ("TransferPending", _) => "Committed",
            _ => from,
        };
        let mut m = reach(&mut j, proposal, start);
        let first = m.proposal.members[0].case.subject.issued_id.clone();
        if from == "TransferPending" {
            let ids = m
                .proposal
                .members
                .iter()
                .take(if step == "24" { 1 } else { 2 })
                .map(|m| m.case.subject.issued_id.clone())
                .collect();
            m = m
                .update(&mut j, &key("E076"), Disposition::Fence(ids))
                .unwrap();
        }
        if matches!(step, "30" | "32") {
            for member in m.proposal.members.clone() {
                let name = member.case.subject.issued_id;
                if !m.active.contains(&name) {
                    m = m
                        .update(
                            &mut j,
                            &journal::key("E040", &name).unwrap(),
                            Disposition::Activate(name.clone()),
                        )
                        .unwrap();
                }
                m = m
                    .update(
                        &mut j,
                        &journal::key("M49", &name).unwrap(),
                        Disposition::Return(name, key("settled")),
                    )
                    .unwrap();
            }
        }
        if step == "15" {
            let n = native(&m);
            assert!(m.clone().adopt(&mut j, &n).is_err());
            m = m.acknowledge(&mut j, n.clone(), &n.dispatch).unwrap();
            if id == "15r" {
                assert!(m.clone().adopt(&mut j, &n).is_err());
                let consume = receipt(&m, "E101");
                m = m.relay(&mut j, consume).unwrap();
            }
        }
        if step == "21" {
            m = m
                .update(
                    &mut j,
                    &key("M49"),
                    Disposition::Return(first.clone(), key("settled")),
                )
                .unwrap();
        }
        assert_eq!(format!("{:?}", m.phase), from, "{trigger}");
        let before = spends(&j.rows).count();
        let prior = m.clone();
        let n = native(&m);
        let mut event = None;
        let mut additional = 0;
        let next = match step {
            "02" => {
                event = projection.then_some("E072");
                m.reserve(&mut j).unwrap()
            }
            "03" => m.update(&mut j, &key("Board"), Disposition::Deny).unwrap(),
            "05" => {
                event = projection.then_some("E073");
                additional = if projection { 2 } else { 0 };
                m.issue(&mut j).unwrap()
            }
            "06" => {
                let reservation = m.proposal.reservation.clone();
                assert!(
                    m.clone()
                        .update(&mut j, &key("E008"), Disposition::Uncertain(key("foreign")))
                        .is_err()
                );
                let next = m
                    .update(&mut j, &key("E008"), Disposition::Uncertain(reservation))
                    .unwrap();
                assert_eq!(next.uncertain, Some(key("E008")));
                assert!(next.clone().issue(&mut j).is_err());
                next
            }
            "07" | "29" | "30" => {
                event = Some("E078");
                let d = if id == "07e" {
                    // Conditioned T07E model only. Actual ingress holds the
                    // candidate until its issuer and clock are approved.
                    let clock = ReservationClock::anchored(&m, 100);
                    let receipt = clock.elapsed(&m, "reservation_hold", &clock.deadline, 100);
                    clock.qualified(&j, &m, &receipt, 100, &key("M49")).unwrap()
                } else {
                    Disposition::Withdraw
                };
                m.update(&mut j, &key("M49"), d).unwrap()
            }
            "08" | "09" | "10" | "11" | "12" | "13" => {
                let kind = match step {
                    "08" => "E094",
                    "09" => "E095",
                    "10" => "E098",
                    "11" => "E101",
                    "12" => "E107",
                    _ => "E342",
                };
                let mut r = receipt(&m, kind);
                if step == "12" {
                    r.generation = reference("replacement");
                }
                let mut wrong = r.clone();
                wrong.order += 1;
                assert!(m.clone().relay(&mut j, wrong).is_err());
                let next = m.relay(&mut j, r.clone()).unwrap();
                match step {
                    "08" | "12" => {
                        assert_eq!(next.message, Some(r));
                        assert!(next.delivery.is_none() && next.consumption.is_none());
                    }
                    "10" => assert_eq!(next.delivery, Some(r)),
                    "11" => assert_eq!(next.consumption, Some(r)),
                    "09" | "13" => assert!(
                        next.message.is_none()
                            && next.delivery.is_none()
                            && next.consumption.is_none()
                    ),
                    _ => unreachable!(),
                }
                next
            }
            "14" if id == "14h" => {
                let target = transfer_target(&mut j, &m, true);
                let expected = digest(&target).unwrap();
                let next = m
                    .update(&mut j, &key("E105"), Disposition::Offer(Box::new(target)))
                    .unwrap();
                assert_eq!(next.offered, Some((key("E105"), expected)));
                assert!(next.uptake.is_none());
                next
            }
            "14" => {
                let next = m.acknowledge(&mut j, n.clone(), &n.dispatch).unwrap();
                assert_eq!(next.uptake, Some(n));
                assert!(next.adopted.is_none());
                next
            }
            "15" => {
                event = Some("E075");
                let next = m.adopt(&mut j, &n).unwrap();
                let adoption = next.adopted.as_ref().unwrap();
                assert_eq!(adoption.native, n);
                let original = journal::key(
                    "E075",
                    &(
                        next.issue.as_ref().unwrap(),
                        &next.appends,
                        &n,
                        &next.delivery,
                        &next.consumption,
                        &adoption.successors,
                    ),
                )
                .unwrap();
                assert_eq!(adoption.receipt.source.subject.issued_id, original.id);
                assert_eq!(
                    adoption.receipt.bytes,
                    serde_json::to_vec(&(&original, &n, &adoption.successors)).unwrap()
                );
                next
            }
            "17" | "21" => {
                let member = m.proposal.members[usize::from(step == "21")]
                    .case
                    .subject
                    .issued_id
                    .clone();
                let next = m
                    .update(
                        &mut j,
                        &journal::key("E040", &member).unwrap(),
                        Disposition::Activate(member.clone()),
                    )
                    .unwrap();
                assert!(next.active.contains(&member));
                assert_eq!(next.active.len(), prior.active.len() + 1);
                next
            }
            "19" => {
                event = projection.then_some("E074");
                additional = usize::from(projection);
                let op = journal::key("M12-T19", &(m.order, &delta)).unwrap();
                let next = m.append(&mut j, &op, delta).unwrap();
                assert_eq!(next.order, prior.order + 1);
                assert_eq!(next.issue, prior.issue);
                assert_eq!(next.appends.len(), 1);
                assert!(next.adopted.is_none() && next.uptake.is_none());
                next
            }
            "22" => {
                let next = m
                    .update(
                        &mut j,
                        &key("M49"),
                        Disposition::Return(first.clone(), key("settled")),
                    )
                    .unwrap();
                assert!(next.returned.contains(&first) && !next.active.contains(&first));
                next
            }
            "23" => {
                let next = m
                    .update(
                        &mut j,
                        &key("E076"),
                        Disposition::Fence([first.clone()].into()),
                    )
                    .unwrap();
                assert_eq!(next.previous, Some(prior.phase));
                assert_eq!(next.fenced, [first].into());
                next
            }
            "24" | "25" | "28" => {
                event = Some("E077");
                let target = transfer_target(&mut j, &m, step != "24");
                additional = if projection { target.members.len() } else { 0 };
                let next = if step == "28" {
                    let a = capacity::Assessment {
                        revision: 1,
                        sample: target.capacity.clone(),
                    };
                    let op = journal::key("E081", &a).unwrap();
                    let read = j.program.clone();
                    drop(j);
                    ingress::witness(&mut db, p.name(), &["Resource"], &(&op, &a));
                    ingress::witness(&mut db, p.name(), &["Custody"], &a.sample);
                    j = Journal::open(&mut db, &read).unwrap();
                    capacity::assess(&mut j, &op, a).unwrap();
                    let read = j.program.clone();
                    drop(j);
                    let op = key("E106");
                    let request = Request {
                        assignment: m.proposal.id.clone(),
                        revision: m.revision,
                        input: Input::Supersede(
                            receipt(&m, "E106"),
                            Box::new(target.clone()),
                            key("M49"),
                        ),
                    };
                    ingress::stage(
                        &mut db,
                        &op,
                        ingress::Command::Assignment(Box::new(request.clone())),
                    );
                    ingress::witness(&mut db, p.name(), &["Relay"], &(&op, &request));
                    assert!(
                        ingress::apply(&mut Journal::open(&mut db, &read).unwrap(), &op.id)
                            .is_err()
                    );
                    ingress::witness(
                        &mut db,
                        p.name(),
                        &[
                            "Custody",
                            "Seat",
                            "Resource",
                            "Case",
                            "Declaration",
                            "Planner",
                        ],
                        &(&op, &request),
                    );
                    j = Journal::open(&mut db, &read).unwrap();
                    ingress::apply(&mut j, &op.id).unwrap();
                    current(&j.rows, &m.proposal.id).unwrap().clone()
                } else {
                    m.update(
                        &mut j,
                        &key("M21"),
                        Disposition::Transfer {
                            successor: Box::new(target.clone()),
                            settled: key("M49"),
                            offer: None,
                        },
                    )
                    .unwrap()
                };
                let successor = current(&j.rows, &target.id).unwrap();
                assert_eq!(successor.proposal, target);
                assert_eq!(successor.phase, Phase::Committed);
                assert_eq!(successor.event, target.projection("E073").unwrap());
                assert_eq!(next.transferred.len(), target.members.len());
                next
            }
            "27" => {
                event = Some("E341");
                let next = m
                    .update(&mut j, &key("M21"), Disposition::Rollback(key("M49")))
                    .unwrap();
                assert!(next.fenced.is_empty() && next.previous.is_none());
                assert_eq!(next.issue, prior.issue);
                next
            }
            "32" => m.update(&mut j, &key("M49"), Disposition::Release).unwrap(),
            "34" => {
                let next = m
                    .update(
                        &mut j,
                        &key("E116"),
                        Disposition::Replace(reference("replacement")),
                    )
                    .unwrap();
                assert_eq!(next.adopted, prior.adopted);
                assert_eq!(next.fenced.len(), prior.proposal.members.len());
                next
            }
            _ => panic!("missing production transition for {trigger}"),
        };
        assert_eq!(format!("{:?}", next.phase), to, "{trigger}");
        assert_eq!(
            next.event.as_ref().map(|o| o.issuer.as_str()),
            event,
            "{trigger}"
        );
        assert_eq!(next.revision, prior.revision + 1, "{trigger}");
        assert_eq!(spends(&j.rows).count(), before + additional, "{trigger}");
        assert_eq!(
            current(&j.rows, &prior.proposal.id),
            Some(&next),
            "{trigger}"
        );
        if next.phase.terminal() {
            assert!(next.claims().unwrap().is_empty());
        }
    }

    #[test]
    #[trace(
        "FR-1572-AC-1",
        "FR-1572-AC-2",
        "FR-1572-AC-3",
        "FR-1572-AC-4",
        "FR-1572-AC-5",
        "FR-1584-AC-4"
    )]
    fn every_accepted_state_is_reachable_and_has_an_exit_or_is_terminal() {
        const MACHINE: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/spec/machines/assignment-ownership-epoch/machine.md"
        ));
        let phases = [
            Phase::Proposed,
            Phase::Reserved,
            Phase::Committed,
            Phase::DispatchPending,
            Phase::Delivered,
            Phase::Adopted,
            Phase::Active,
            Phase::TransferPending,
            Phase::Released,
            Phase::Superseded,
            Phase::Refused,
            Phase::Cancelled,
        ];
        let names = phases.map(|p| format!("{p:?}"));
        let states: Vec<_> = MACHINE
            .split_once("| State | Description |")
            .unwrap()
            .1
            .lines()
            .skip(2)
            .take_while(|l| l.starts_with("| "))
            .map(|l| l.split('|').nth(1).unwrap().trim())
            .collect();
        assert_eq!(states, names);
        let mut reachable = BTreeSet::from(["Proposed"]);
        let mut exits = BTreeSet::new();
        let mut triggers = BTreeSet::new();
        let mut edges = Vec::new();
        for line in MACHINE
            .lines()
            .filter(|l| l.starts_with("| ") && l.contains("| m12_t"))
        {
            let row: Vec<_> = line.split('|').map(str::trim).collect();
            assert!(states.contains(&row[1]) && states.contains(&row[2]));
            assert!(triggers.insert(row[3]));
            eprintln!("checking {}", row[3]);
            match row[3] {
                "m12_t15r_refused" => handoff_case_mismatch(false, Route::Relay),
                "m12_t15n_refused" => handoff_case_mismatch(true, Route::Native),
                operation if operation.ends_with("_partial_offer") => {
                    witness_partial_offer_withdrawal(row[1], row[2]);
                }
                _ => witness_row(row[1], row[2], row[3]),
            }
            assert!(!row[4].is_empty());
            if row[1] != row[2] {
                exits.insert(row[1]);
            }
            edges.push((row[1], row[2]));
        }
        assert_eq!(triggers.len(), 76);
        for _ in 0..phases.len() {
            for &(from, to) in &edges {
                if reachable.contains(from) {
                    reachable.insert(to);
                }
            }
        }
        for (name, phase) in states.iter().zip(phases) {
            assert!(reachable.contains(name));
            assert_eq!(exits.contains(name), !phase.terminal());
        }
    }

    #[test]
    #[trace("FR-1572-AC-1", "FR-1572-AC-3", "FR-1572-AC-5")]
    fn append_admits_one_fresh_member_without_reissuing_the_prior_members() {
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let mut proposal = setup(&mut j, Route::Native);
        let mut delta = proposal.clone();
        proposal.members.truncate(1);
        delta.members.remove(0);
        for p in [&mut proposal, &mut delta] {
            p.capacity.kind = digest(&(
                &p.role,
                p.members
                    .iter()
                    .map(|m| &m.declarations.task_kind)
                    .collect::<Vec<_>>(),
            ))
            .unwrap();
        }
        delta.slots = ["host:work:lane:2".into()].into();
        delta.reservation = journal::key("M13", &"second-slot").unwrap();
        let issued = Move::propose(&mut j, proposal)
            .unwrap()
            .reserve(&mut j)
            .unwrap()
            .issue(&mut j)
            .unwrap();
        let initial = issued.issue.clone();
        let stale = native(&issued);
        let issued = issued
            .acknowledge(&mut j, stale.clone(), &stale.dispatch)
            .unwrap();
        let op = journal::key("M12-T19", &(issued.order, &delta)).unwrap();
        issued.deliver_changes(&mut j).unwrap();
        let command = ingress::Command::Assignment(Box::new(Request {
            assignment: issued.proposal.id.clone(),
            revision: issued.revision,
            input: Input::Append(Box::new(delta.clone())),
        }));
        j.command = Some((op.clone(), ingress::fingerprint(&op, command.clone())));
        let appended = issued.clone().append(&mut j, &op, delta.clone()).unwrap();
        assert_eq!(appended.order, 2);
        assert_eq!(appended.issue, initial);
        assert_eq!(appended.proposal.members[0], issued.proposal.members[0]);
        assert_eq!(appended.proposal.members[1], delta.members[0]);
        assert_eq!(appended.event.as_ref().unwrap().issuer, "E074");
        assert!(issued.append(&mut j, &op, delta).is_err());
        assert!(appended.clone().adopt(&mut j, &stale).is_err());
        assert_eq!(change_outcomes(&j.rows).count(), 1);
        let p = j.program.clone();
        drop(j);
        ingress::stage(&mut db, &op, command);
        let mut j = Journal::recover(&mut db, &p).unwrap();
        ingress::apply(&mut j, &op.id).unwrap();
        let length = j.length;
        ingress::apply(&mut j, &op.id).unwrap();
        assert_eq!(j.length, length);
        j.command = None;
        let mut n = native(&appended);
        n.receipt = journal::key("E333", &n.revision).unwrap();
        let adopted = appended
            .acknowledge(&mut j, n.clone(), &n.dispatch)
            .unwrap()
            .adopt(&mut j, &n)
            .unwrap();
        let mut cut = scope(&adopted, &n);
        let added = &adopted.proposal.members[1];
        cut.case = added.case.subject.clone();
        cut.assignment.revision = "2".into();
        cut.assignment_epoch = added.epoch.to_string();
        cut.pre_revision = adopted.adopted.as_ref().unwrap().successors
            [&added.change.as_ref().unwrap().0.ticket]
            .to_string();
        assert!(qualify(&j.rows, &cut, false).is_ok());
        cut.pre_revision = "foreign".into();
        assert!(qualify(&j.rows, &cut, false).is_err());
        assert_eq!(spends(&j.rows).count(), 2);
        assert_eq!(change_outcomes(&j.rows).count(), 2);
    }

    #[test]
    #[trace(
        "FR-1572-AC-1",
        "FR-1572-AC-5",
        "FR-1573-AC-1",
        "FR-1573-AC-2",
        "FR-055-AC-29"
    )]
    fn standalone_controller_issues_with_exact_published_capacity_and_no_ticket_projection() {
        use crate::program_registry::fetch;
        use ingress::{Command, stage, witness};
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let mut proposal = setup(&mut j, Route::Native);
        let name = p.name();
        proposal.members.truncate(1);
        let m = &mut proposal.members[0];
        m.case = version("standalone");
        m.declarations.case_kind = version("incident");
        m.change = None;
        proposal.capacity.kind =
            digest(&(&proposal.role, vec![&m.declarations.task_kind])).unwrap();
        let a = capacity::Assessment {
            revision: 1,
            sample: proposal.capacity.clone(),
        };
        let operation = journal::key("E081", &a).unwrap();
        let mut p = j.program.clone();
        drop(j);
        witness(&mut db, name, &["Resource"], &(&operation, &a));
        witness(&mut db, name, &["Custody"], &a.sample);
        stage(&mut db, &operation, Command::Assess(a));
        ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &operation.id).unwrap();
        for (revision, issuer, input) in [
            (0, "M12-T01", Input::Propose(Box::new(proposal.clone()))),
            (1, "M12-T02", Input::Reserve),
            (2, "M12-T05", Input::Issue),
        ] {
            p = fetch(&mut db, name).unwrap();
            let op = journal::key(issuer, &proposal.id).unwrap();
            let request = Request {
                assignment: proposal.id.clone(),
                revision,
                input,
            };
            stage(&mut db, &op, Command::Assignment(Box::new(request.clone())));
            assert!(ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).is_err());
            witness(&mut db, name, &["Seat"], &(&proposal, &proposal.pass));
            witness(
                &mut db,
                name,
                &["Declaration"],
                &(&proposal.role, &proposal.members),
            );
            witness(
                &mut db,
                name,
                &["Resource"],
                &(&proposal.capacity, &proposal.reservation, &proposal.slots),
            );
            witness(
                &mut db,
                name,
                &["Custody"],
                &(&proposal.lane, &proposal.members, &proposal.slots),
            );
            witness(
                &mut db,
                name,
                &["Case"],
                &(&proposal.plan, &proposal.members),
            );
            ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
            let next = fetch(&mut db, name).unwrap();
            assert_eq!(next.revision(), p.revision() + 1);
            ingress::apply(&mut Journal::open(&mut db, &next).unwrap(), &op.id).unwrap();
            stage(
                &mut db,
                &op,
                Command::Assignment(Box::new(Request {
                    revision: revision + 1,
                    ..request
                })),
            );
            assert_eq!(
                ingress::apply(&mut Journal::open(&mut db, &next).unwrap(), &op.id),
                Err(Hold::Conflict)
            );
        }
        let p = fetch(&mut db, name).unwrap();
        let j = Journal::open(&mut db, &p).unwrap();
        let issued = current(&j.rows, &proposal.id).unwrap();
        assert_eq!(issued.phase, Phase::Committed);
        assert!(issued.event.is_none());
        assert_eq!(spends(&j.rows).count(), 0);
        assert!(!lane_free(&j.rows, &proposal.lane));
        let n = native(issued);
        db.owner_sources
            .insert("Opening".into(), serde_json::to_string(&n).unwrap());
        let mut j = Journal::open(&mut db, &p).unwrap();
        verify_opening(&mut j, &n).unwrap();
        let mut other = n;
        other.attempt = reference("other");
        assert!(verify_opening(&mut j, &other).is_err());
    }

    #[test]
    #[trace("FR-1572-AC-1", "FR-061-AC-2", "FR-1572-AC-5")]
    fn planner_approval_is_a_separate_pinned_original_and_claims_are_per_member() {
        let (mut db, p) = governing::Record::ready_fixture();
        enroll(&mut db, &p);
        let mut j = Journal::open(&mut db, &p).unwrap();
        let mut proposal = setup(&mut j, Route::Native);
        assert!(approved(&j.rows, &proposal).is_err());
        let grants: Vec<_> = proposal
            .members
            .iter()
            .map(|m| m.change.as_ref().unwrap().1.grant.clone())
            .collect();
        let op = grants[0].approval.clone();
        let p = j.program.clone();
        let planner = p.scope().planner.clone().unwrap();
        let name = p.name();
        ingress::stage(&mut db, &op, ingress::Command::Approve(grants.clone()));
        ingress::witness(&mut db, name, &["Planner"], &(&planner, &op, &grants));
        ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
        let p = crate::program_registry::fetch(&mut db, name).unwrap();
        let mut j = Journal::open(&mut db, &p).unwrap();
        approved(&j.rows, &proposal).unwrap();
        let shared = proposal.members[0]
            .change
            .as_ref()
            .unwrap()
            .1
            .reservation
            .clone();
        proposal.members[1].change.as_mut().unwrap().1.reservation = shared;
        assert!(proposal.validate(&mut j).is_err());
        proposal.members[1]
            .change
            .as_mut()
            .unwrap()
            .1
            .grant
            .revision += 1;
        assert!(approved(&j.rows, &proposal).is_err());
    }
    pub(crate) fn release_fixture(
        db: &mut crate::program_store::MemoryStore,
        cut: &CaseAuthorityCut,
    ) {
        let p = crate::program_registry::fetch(db, &cut.program.subject.issued_id).unwrap();
        let mut j = Journal::open(db, &p).unwrap();
        let mut m = qualify(&j.rows, cut, true).unwrap().clone();
        for member in m.proposal.members.clone() {
            let name = member.case.subject.issued_id;
            if !m.active.contains(&name) {
                m = m
                    .update(
                        &mut j,
                        &journal::key("E040", &name).unwrap(),
                        Disposition::Activate(name.clone()),
                    )
                    .unwrap();
            }
            m = m
                .update(
                    &mut j,
                    &journal::key("M49", &name).unwrap(),
                    Disposition::Return(name, key("settlement")),
                )
                .unwrap();
        }
        m.update(&mut j, &key("M49"), Disposition::Release).unwrap();
    }
}
#[implements("FR-1572-AC-1", "FR-061-AC-2")]
pub(super) fn approve(
    j: &mut Journal<'_>,
    op: &Original,
    grants: Vec<grant::Grant>,
) -> Result<(), Hold> {
    let planner = j
        .program
        .scope()
        .planner
        .clone()
        .ok_or(Hold::Unverified("M05 named planner"))?;
    if op.issuer!="M05" || grants.is_empty() || grants.iter().any(|grant|{
        grant.approval!=*op || grant.revision!=j.program.revision() || grant.program!=j.program.name() || grant.plan.issuer!="M04" || grant.predecessor.issuer!="M04" || !grant.predecessor.valid()
        || grant.members.is_empty() || grant.lanes.is_empty() || grant.lanes.iter().any(|lane|!j.program.scope().lanes.iter().any(|l|l.address==*lane))
        || j.program.scope().originals.as_ref().is_none_or(|v|v.finished() || v.governing_id()!=grant.plan.id)
        || !grant.members.iter().all(|ticket|j.program.scope().plan.change(ticket).is_some_and(|c|!c.status.ended))
        || !grant.members.iter().any(|ticket|j.rows.iter().any(|r|matches!(&r.fact,Fact::Plan(record) if r.stage=="E029" && record.member(&grant.plan,ticket).is_some_and(|(_,v)|v==&grant.predecessor))))
    }){return Err(Hold::Stale)}
    ingress::require(j, "Planner", &(&planner, op, &grants))?;
    commit(j, op, Movement::Approval(grants))
}
fn approved(rows: &[journal::Record], p: &Proposal) -> Result<(), Hold> {
    for (_, claim) in p.members.iter().filter_map(|m| m.change.as_ref()) {
        if !records(rows).any(|(op, r)| {
            op == &claim.grant.approval
                && matches!(&r.movement,Movement::Approval(grants) if grants.contains(&claim.grant))
        }) {
            return Err(Hold::Unverified("M05 original member approval"));
        }
    }
    Ok(())
}

#[implements("FR-1572-AC-2", "FR-1572-AC-3")]
pub(in crate::plan::authority) fn transfer_predecessor(
    j: &Journal<'_>,
    req: &change::assignment::Request,
    case: &Case,
) -> Result<bool, Hold> {
    for (_, r) in records(&j.rows).rev() {
        if let Movement::Transfer {
            source, successor, ..
        } = &r.movement
            && successor
                .issue
                .as_ref()
                .is_some_and(|i| i.changes.contains(req))
        {
            if let Some(event) = req.offered_issue()
                && (source.event.as_ref() != Some(event)
                    || offered_issue(&j.rows, event).is_none_or(|basis| {
                        basis.issued.assignment != successor.proposal.id
                            || !is_offer_predecessor(source, &basis.origin)
                    }))
            {
                return Err(Hold::Conflict);
            }
            if source.assigned(j, &case.ticket)? != *case {
                return Err(Hold::Stale);
            }
            return Ok(true);
        }
    }
    Ok(false)
}
pub(super) fn settlement(request: &Request) -> bool {
    matches!(
        request.input,
        Input::Update(
            Disposition::Return(..)
                | Disposition::Release
                | Disposition::Withdraw
                | Disposition::WithdrawOffer(_)
                | Disposition::Elapsed(_)
                | Disposition::Rollback(_)
        )
    )
}
pub(super) fn recover_delivery(
    j: &mut Journal<'_>,
    op: &Original,
    request: &Request,
) -> Result<(), Hold> {
    if matches!(request.input, Input::AdoptOffered { .. }) && retained_adoption_refusal(&j.rows, op)
    {
        return Err(Hold::Refused("M12 adoption case revision moved"));
    }
    if !matches!(
        request.input,
        Input::Issue
            | Input::Append(_)
            | Input::Supersede(..)
            | Input::Update(Disposition::Transfer { .. })
    ) {
        return Ok(());
    }
    let issued = records(&j.rows)
        .find_map(|(id, r)| {
            if id == op {
                match &r.movement {
                    Movement::Assignment(m) => Some(m.clone()),
                    Movement::Transfer { successor, .. } => Some(successor.clone()),
                    _ => None,
                }
            } else {
                None
            }
        })
        .ok_or(Hold::Stale)?;
    issued.deliver_changes(j)
}

/// The original qualified compare result is independent of the Controller slot.
pub(super) fn retained_adoption_refusal(rows: &[journal::Record], op: &Original) -> bool {
    records(rows).any(|(_, r)| {
        matches!(&r.movement, Movement::AdoptionRefused(refusal) if refusal.adoption == *op)
    })
}

/// Read exactly the authenticated E076 retained by the M12 fence.
pub(super) fn offer_origin<'a>(
    rows: &'a [journal::Record],
    operation: &Original,
) -> Option<&'a handoff::Origin> {
    records(rows).find_map(|(id, record)| {
        let Movement::Assignment(movement) = &record.movement else {
            return None;
        };
        movement
            .transfer_request
            .as_deref()
            .filter(|origin| id == operation && &origin.operation == operation)
    })
}

/// The owner cut has a current fence for the exact source member and order.
#[implements("FR-1584-AC-7", "FR-1584-AC-9")]
pub(super) fn fences_offer(rows: &[journal::Record], origin: &handoff::Origin) -> bool {
    offer_origin(rows, &origin.operation) == Some(origin)
        && current(rows, &origin.predecessor).is_some_and(|movement| {
            movement.phase == Phase::TransferPending
                && movement
                    .transfer_request
                    .as_ref()
                    .is_some_and(|current| current.fence == origin.fence)
                && movement.order == origin.order
                && movement.proposal.lane == origin.predecessor_lane
                && movement.fenced.len() == 1
                && movement
                    .fenced
                    .contains(&origin.request.member.subject.issued_id)
                && movement.proposal.members.iter().any(|member| {
                    member.case.subject == origin.request.member.subject
                        && member.epoch == origin.request.epoch
                })
        })
}

/// Identify the exact source cut to which an issued successor belongs.
pub(super) fn is_offer_predecessor(movement: &Move, origin: &handoff::Origin) -> bool {
    movement.proposal.id == origin.predecessor && movement.order == origin.order
}

/// Read an offered issuance before its E077 projection has arrived.
pub(super) fn offered_issue<'a>(
    rows: &'a [journal::Record],
    event: &Original,
) -> Option<&'a handoff::Basis> {
    records(rows).find_map(|(op, record)| {
        let Movement::Transfer {
            source,
            successor,
            offer,
            ..
        } = &record.movement
        else {
            return None;
        };
        let basis = successor.issue.as_ref()?.offered.as_deref()?;
        (source.event.as_ref() == Some(event)
            && &basis.issued.event == event
            && &basis.issued.operation == op
            && basis.issued.assignment == successor.proposal.id
            && offer.as_ref() == Some(&basis.acceptance.acted))
        .then_some(basis)
    })
}

/// An E077 displaces this exact predecessor only if it was committed after
/// the authenticated fence and transferred the fenced member's epoch.
pub(super) fn displaced(
    rows: &[journal::Record],
    event: &Original,
    origin: &handoff::Origin,
) -> bool {
    records(rows)
        .skip_while(|(id, _)| *id != &origin.operation)
        .any(|(_, record)| {
            let Movement::Transfer {
                source, successor, ..
            } = &record.movement
            else {
                return false;
            };
            source.event.as_ref() == Some(event)
                && is_offer_predecessor(source, origin)
                && source
                    .transferred
                    .contains(&origin.request.member.subject.issued_id)
                && source.proposal.members.iter().any(|member| {
                    member.case.subject == origin.request.member.subject
                        && member.epoch == origin.request.epoch
                })
                && successor.proposal.members.iter().any(|member| {
                    member.case.subject == origin.request.member.subject
                        && member.epoch > origin.request.epoch
                })
        })
}

/// Look up only the original E075, including the independently verified
/// offered basis in the immutable M12 commit.
#[implements("FR-1584-AC-6")]
pub(super) fn original_adoption<'a>(
    rows: &'a [journal::Record],
    original: &Original,
) -> Option<&'a handoff::Basis> {
    records(rows).find_map(|(id, record)| {
        let Movement::Assignment(movement) = &record.movement else {
            return None;
        };
        let adoption = movement.adopted.as_ref()?;
        let basis = movement.issue.as_ref()?.offered.as_deref()?;
        (id == original
            && original.issuer == "E075"
            && movement.event.as_ref() == Some(original)
            && adoption.offered.is_some()
            && offered_issue(rows, &basis.issued.event) == Some(basis))
        .then_some(basis)
    })
}

/// Compare conflicting input to the immutable adoption content on record.
pub(super) fn adoption_content(
    rows: &[journal::Record],
    event: &Original,
) -> Result<Option<Original>, Hold> {
    records(rows)
        .find_map(|(id, record)| {
            if id != event {
                return None;
            }
            match &record.movement {
                Movement::Assignment(movement) => movement.adopted.as_ref(),
                _ => None,
            }
        })
        .map(|adoption| journal::key("E075-content", adoption))
        .transpose()
}

/// E127 belongs to the adopted successor's own recipient and Runtime turn.
pub(super) fn adoption_recipient(
    rows: &[journal::Record],
    event: &Original,
    recipient: &handoff::Recipient,
) -> bool {
    records(rows).any(|(id, record)| {
        id == event && matches!(&record.movement, Movement::Assignment(movement)
            if movement.proposal.lane == recipient.lane
                && movement.proposal.members.iter().any(|m| m.declarations == recipient.declarations)
                && movement.adopted.as_ref().is_some_and(|adoption| {
                    adoption.native.session == recipient.session && adoption.native.generation == recipient.generation
                }))
    })
}

/// Only an actual M12 withdrawal of the exact predecessor or issued
/// successor may retire this offer.
#[implements("FR-1572-AC-3", "FR-1584-AC-4")]
pub(super) fn withdrew(
    rows: &[journal::Record],
    original: &Original,
    origin: &handoff::Origin,
    issued: Option<&handoff::Issued>,
) -> bool {
    records(rows).any(|(operation, record)| {
        let Movement::Assignment(movement) = &record.movement else {
            return false;
        };
        movement.event.as_ref() == Some(original)
            && original.issuer == "E078"
            && movement
                .offer_withdrawal
                .as_deref()
                .is_some_and(|withdrawal| {
                    journal::key("E078", &(operation, withdrawal)).as_ref() == Ok(original)
                        && movement
                            .returned
                            .contains(&withdrawal.case.subject.issued_id)
                        && withdrawal.offer == origin.request.offer
                        && withdrawal.transfer == origin.operation
                        && withdrawal.assignment == movement.proposal.id
                        && withdrawal.order == movement.order
                        && if let Some(issued) = issued {
                            withdrawal.assignment == issued.assignment
                                && withdrawal.order == issued.order
                                && withdrawal.epoch == issued.epoch
                                && withdrawal.case.subject == issued.member.subject
                        } else {
                            withdrawal.assignment == origin.predecessor
                                && withdrawal.order == origin.order
                                && withdrawal.epoch == origin.request.epoch
                                && withdrawal.case == origin.request.member
                        }
                })
    })
}

/// E078 can arrive before the projection of the original E077.
pub(super) fn issued_for_offer<'a>(
    rows: &'a [journal::Record],
    origin: &handoff::Origin,
) -> Option<&'a handoff::Issued> {
    records(rows).find_map(|(_, record)| match &record.movement {
        Movement::Transfer { source, .. } => {
            let basis = offered_issue(rows, source.event.as_ref()?)?;
            (basis.origin == *origin).then_some(&basis.issued)
        }
        _ => None,
    })
}

/// A transfer approval identity is distinct from ordinary assignment
/// authority and may appear in only one committed issue.
pub(super) fn approval_already_settled(rows: &[journal::Record], approval: &QualifiedRef) -> bool {
    moves(rows).any(|movement| {
        movement.issue.iter().chain(&movement.appends).any(|issue| {
            issue.spends.iter().any(|spend| {
                spend.claim.grant.approval.issuer == approval.issuer
                    && spend.claim.grant.approval.id == approval.issued_id
            }) || issue
                .offered
                .as_ref()
                .and_then(|basis| basis.approval.as_ref())
                .is_some_and(|settlement| settlement.approval.subject == *approval)
        })
    })
}

/// Read the exact member's release profile from the retained issuance.
#[implements("FR-1692-AC-1")]
pub(super) fn qualify_release_profile(
    journal: &Journal<'_>,
    cut: &CaseAuthorityCut,
    tracker: Option<&str>,
) -> Result<(), Hold> {
    let movement = qualify(&journal.rows, cut, true)?;
    let member = movement
        .issue
        .iter()
        .chain(&movement.appends)
        .flat_map(|issue| &issue.proposal.members)
        .find(|member| member.case.subject == cut.case)
        .ok_or(Hold::Unverified("M12 issued release profile"))?;
    if member
        .change
        .as_ref()
        .map(|(change, _)| change.ticket.as_str())
        != tracker
    {
        return Err(Hold::Unverified("M12 issued release profile"));
    }
    Ok(())
}

/// Scope the capacity measurement to the actual released member and the current lane.
pub(super) fn release_peers<'a>(
    rows: &'a [journal::Record],
    cut: &CaseAuthorityCut,
) -> Result<(&'a str, BTreeMap<QualifiedRef, String>), Hold> {
    let released = qualify(rows, cut, false)?;
    let order = current(rows, &released.proposal.id).ok_or(Hold::Stale)?;
    if !order.returned.contains(&cut.case.issued_id) {
        return Err(Hold::Unverified("M12 original member release"));
    }
    let lane = order.proposal.lane.as_str();
    let mut seen = BTreeSet::new();
    let mut siblings = BTreeMap::new();
    for movement in moves(rows).rev() {
        if !seen.insert(&movement.proposal.id)
            || movement.proposal.lane != lane
            || movement.phase.terminal()
        {
            continue;
        }
        for member in &movement.proposal.members {
            let id = &member.case.subject;
            if id != &cut.case
                && !movement.returned.contains(&id.issued_id)
                && !movement.transferred.contains(&id.issued_id)
                && siblings
                    .insert(id.clone(), member.epoch.to_string())
                    .is_some()
            {
                return Err(Hold::Conflict);
            }
        }
    }
    Ok((lane, siblings))
}

/// Prepare only this epoch's transition for the joint M49 and M12 owner commit.
#[implements("FR-1692-AC-2", "FR-1572-AC-3")]
pub(super) fn prepare_release(journal: &Journal<'_>, cut: &CaseAuthorityCut) -> Result<Move, Hold> {
    let mut movement = qualify(&journal.rows, cut, true)?.clone();
    let id = &cut.case.issued_id;
    if movement.phase != Phase::Active
        || movement.fenced.contains(id)
        || !movement.active.contains(id)
        || protection::busy(
            &journal.rows,
            &movement.proposal.id,
            Some(&[id.clone()].into()),
        )
        || delivery_route::unsettled(&journal.rows, cut)
    {
        return Err(Hold::Unverified("M12 member release custody"));
    }
    movement.active.remove(id);
    movement.returned.insert(id.clone());
    movement.revision = movement.revision.checked_add(1).ok_or(Hold::Stale)?;
    movement.event = None;
    Ok(movement)
}

#[cfg(test)]
pub(in crate::plan::authority) fn release_inventory(
    db: &mut crate::program_store::MemoryStore,
    cut: &CaseAuthorityCut,
) -> (BTreeMap<QualifiedRef, u64>, BTreeSet<String>) {
    let program = crate::program_registry::fetch(db, &cut.program.subject.issued_id).unwrap();
    let journal = Journal::open(db, &program).unwrap();
    let id = Original {
        issuer: "M12".into(),
        id: cut.assignment.subject.issued_id.clone(),
    };
    let movement = current(&journal.rows, &id).unwrap();
    (
        movement
            .proposal
            .members
            .iter()
            .map(|member| (member.case.subject.clone(), member.epoch))
            .collect(),
        movement.returned.clone(),
    )
}
