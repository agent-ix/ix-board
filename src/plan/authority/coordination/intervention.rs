// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M14 keeps the original ordinal separate from message and recovery facts.
//! A terminal handoff changes who may settle the attempt, never its identity.
use super::*;
use crate::{
    fleet::tick::{Action, ActionKind},
    program_registry,
};
use ix_factory_contracts::{identity::SubjectRevision, protected_effect::ReconciliationRead};
use ix_trace_rs::implements;

/// Investigation scope never invents assignment coordinates for a source duty.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum InvestigationScope {
    Assigned(Box<ix_factory_contracts::scope::CaseAuthorityCut>),
    Change(super::super::Case),
    Source(SubjectRevision),
}

impl InvestigationScope {
    pub(super) fn validate(&self) -> Result<(), Hold> {
        use ix_factory_contracts::Validate;
        match self {
            Self::Assigned(cut) => cut.validate(),
            Self::Change(case) => {
                return if case.valid() {
                    Ok(())
                } else {
                    Err(Hold::Conflict)
                };
            }
            Self::Source(source) => source.validate(),
        }
        .map_err(|_| Hold::Unverified("M14 investigation scope"))
    }
}

/// M14 owns the original clock and continuing investigation independently of inquiry phase.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Investigation {
    pub(super) id: Original,
    pub(super) occurrence: Original,
    pub(super) condition: SubjectRevision,
    pub(super) admission: ix_factory_contracts::scope::OriginalEvidence,
    pub(super) scope: InvestigationScope,
    pub(super) owner: SubjectRevision,
    pub(super) missing: Vec<SubjectRevision>,
    pub(super) policy: SubjectRevision,
    pub(super) clock: ix_factory_contracts::identity::QualifiedRef,
    pub(super) started_at: i64,
    pub(super) duration_ms: i64,
    pub(super) due_at: i64,
    pub(super) revision: u64,
    pub(super) disposition: Option<InvestigationDisposition>,
}

impl Investigation {
    #[implements("FR-1593-AC-4")]
    pub(super) fn validate(&self) -> Result<(), Hold> {
        use ix_factory_contracts::Validate;
        self.scope.validate()?;
        for r in [&self.owner, &self.condition, &self.policy] {
            r.validate().map_err(|_| Hold::Conflict)?;
        }
        self.admission.validate().map_err(|_| Hold::Conflict)?;
        self.clock.validate().map_err(|_| Hold::Conflict)?;
        for r in &self.missing {
            r.validate().map_err(|_| Hold::Conflict)?;
        }
        if self.id.issuer != "M14"
            || !self.id.valid()
            || self.occurrence.issuer != "M32"
            || !self.occurrence.valid()
            || self.admission.source.subject.kind != "E084"
            || self.missing.is_empty()
            || self.duration_ms <= 0
            || self.started_at.checked_add(self.duration_ms) != Some(self.due_at)
            || self.revision == 0
        {
            return Err(Hold::Conflict);
        }
        Ok(())
    }

    #[implements("FR-1593-AC-3")]
    pub(super) fn active(&self) -> bool {
        !matches!(
            self.disposition.as_ref().map(|d| &d.outcome),
            Some(InvestigationOutcome::Settled)
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum InvestigationOutcome {
    Settled,
    Adopted(SubjectRevision),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InvestigationDisposition {
    pub(super) investigation: Original,
    pub(super) revision: u64,
    pub(super) receipt: ix_factory_contracts::scope::OriginalEvidence,
    pub(super) outcome: InvestigationOutcome,
}

#[implements("FR-1593-AC-1", "FR-1593-AC-3", "FR-1593-AC-4")]
pub(super) fn prepare_investigation(
    j: &mut Journal<'_>,
    op: &Original,
    request: &divergence::Request,
    investigation: &Investigation,
) -> Result<(), Hold> {
    investigation.validate()?;
    if investigation.revision != 1 || investigation.disposition.is_some() {
        return Err(Hold::Conflict);
    }
    if let InvestigationScope::Assigned(cut) = &investigation.scope {
        assignment::qualify(&j.rows, cut, true)?;
    }
    if let InvestigationScope::Change(case) = &investigation.scope
        && super::super::change::assignment::current_case(j, case)?.0 != *case
    {
        return Err(Hold::Stale);
    }
    fresh_investigation(j, investigation)?;
    for owner in ["Case", "Seat", "Reconciliation"] {
        ingress::require(j, owner, &(op, request))?;
    }
    Ok(())
}

#[implements("FR-1593-AC-1")]
pub(super) fn fresh_investigation(
    j: &Journal<'_>,
    investigation: &Investigation,
) -> Result<(), Hold> {
    investigation.validate()?;
    if divergence::investigations(&j.rows).any(|i| i.id == investigation.id) {
        return Err(Hold::Conflict);
    }
    if current(j, &investigation.id).is_some() {
        return Err(Hold::Unverified(
            "M14 original investigation duration and policy join",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct InvestigationDue {
    pub(super) investigation: Original,
    pub(super) revision: u64,
    pub(super) policy: SubjectRevision,
    pub(super) clock: ix_factory_contracts::identity::QualifiedRef,
    pub(super) due_at: i64,
    pub(super) evaluated_at: i64,
}

#[implements("FR-1593-AC-4")]
pub(super) fn verify_investigation_due(
    i: &Investigation,
    proof: &ix_factory_contracts::scope::OriginalEvidence,
) -> Result<(), Hold> {
    use ix_factory_contracts::Validate;
    proof.validate().map_err(|_| Hold::Conflict)?;
    let due: InvestigationDue = serde_json::from_slice(&proof.bytes)
        .map_err(|_| Hold::Unverified("M14 original due read"))?;
    if proof.source.subject.kind != "E085"
        || due.investigation != i.id
        || due.revision == 0
        || due.revision > i.revision
        || due.policy != i.policy
        || due.clock != i.clock
        || due.due_at != i.due_at
        || due.evaluated_at < i.due_at
        || !i.active()
    {
        return Err(Hold::Conflict);
    }
    Ok(())
}

#[implements("FR-1593-AC-4")]
pub(super) fn record_investigation_deadline(
    j: &mut Journal<'_>,
    op: &Original,
    id: &Original,
) -> Result<(), Hold> {
    record_deadline_at(j, op, id, crate::work_scope::now_ms()).map(drop)
}

#[implements("FR-1593-AC-3", "FR-1593-AC-4")]
pub(super) fn record_deadline_at(
    j: &mut Journal<'_>,
    op: &Original,
    id: &Original,
    now: i64,
) -> Result<ix_factory_contracts::scope::OriginalEvidence, Hold> {
    let i = read_investigation(&j.rows, id)?.clone();
    let expected = journal::key("E085", &(id, &i.policy, &i.clock, i.due_at))?;
    if *op != expected {
        return Err(Hold::Conflict);
    }
    if let Some(proof) = investigation_deadline(&j.rows, id) {
        return Ok(proof.clone());
    }
    if !i.active() || now < i.due_at {
        return Err(Hold::Unverified("M14 original investigation not due"));
    }
    if i.clock.issuer != "Board" || i.clock.kind != "clock" || i.clock.issued_id != "unix-ms" {
        return Err(Hold::Unverified("M14 original deadline clock adapter"));
    }
    for owner in ["Case", "Custody"] {
        ingress::require(j, owner, &(op, id, &i.policy, &i.clock, i.due_at))?;
    }
    let due = InvestigationDue {
        investigation: id.clone(),
        revision: i.revision,
        policy: i.policy,
        clock: i.clock,
        due_at: i.due_at,
        evaluated_at: now,
    };
    let original = ix_factory_contracts::scope::OriginalEvidence {
        source: SubjectRevision {
            subject: ix_factory_contracts::identity::QualifiedRef {
                kind: "E085".into(),
                issuer: "Board".into(),
                issued_id: op.id.clone(),
            },
            revision: "1".into(),
        },
        bytes: serde_json::to_vec(&due).map_err(|_| Hold::Conflict)?,
    };
    commit(
        j,
        op,
        Movement::InvestigationDeadline {
            investigation: id.clone(),
            original: original.clone(),
        },
    )?;
    Ok(original)
}

#[implements("FR-1593-AC-4")]
pub(super) fn investigation_deadline<'a>(
    rows: &'a [journal::Record],
    id: &Original,
) -> Option<&'a ix_factory_contracts::scope::OriginalEvidence> {
    records(rows).find_map(|(_, r)| match &r.movement {
        Movement::InvestigationDeadline {
            investigation,
            original,
        } if investigation == id => Some(original),
        _ => None,
    })
}

#[implements("FR-1593-AC-2")]
pub(super) fn verify_divergence_read(
    j: &Journal<'_>,
    occurrence: &Original,
    read: &divergence::Read,
) -> Result<(), Hold> {
    verify_divergence_read_at(j, occurrence, read, crate::work_scope::now_ms())
}

#[implements("FR-1593-AC-2")]
fn verify_divergence_read_at(
    j: &Journal<'_>,
    occurrence: &Original,
    read: &divergence::Read,
    now: i64,
) -> Result<(), Hold> {
    let ledger = current(j, &read.obligation)
        .ok_or(Hold::Unverified("M14 original independent read obligation"))?;
    let claim = ledger
        .claim
        .as_ref()
        .ok_or(Hold::Unverified("M14 original independent read claim"))?;
    if ledger.duty != Duty::ReconcileOwnership
        || ledger.subject != occurrence.id
        || occurrence.issuer != "M32"
        || ledger.phase != Phase::Claimed
        || ledger.held
        || ledger.valid_until <= now
        || claim.expires <= now
        || claim.attempt != read.attempt
        || claim.executor != read.principal.subject.issued_id
        || claim.ordinal != read.ordinal
        || ledger.maximum != read.maximum
        || read.claim.source.subject.issued_id != claim.attempt.id
        || read.claim.source.subject.issuer != "Board"
        || serde_json::from_slice::<Claim>(&read.claim.bytes)
            .as_ref()
            .ok()
            != Some(claim)
    {
        return Err(Hold::Conflict);
    }
    Ok(())
}

#[implements("FR-1593-AC-3", "FR-1593-AC-4")]
pub(super) fn read_investigation<'a>(
    rows: &'a [journal::Record],
    id: &Original,
) -> Result<&'a Investigation, Hold> {
    // Journal order, rather than a caller's deadline or inquiry state, selects custody.
    for (_, record) in records(rows).rev() {
        let candidate = match &record.movement {
            Movement::Investigation(i) => Some(i.as_ref()),
            Movement::Divergence(t) => Some(&t.state.investigation),
            Movement::DivergentChange { divergence, .. } => Some(&divergence.state.investigation),
            _ => None,
        };
        if let Some(i) = candidate.filter(|i| &i.id == id) {
            i.validate()?;
            return Ok(i);
        }
    }
    Err(Hold::Unverified("M14 original investigation"))
}

#[implements("FR-1593-AC-3")]
pub(super) fn apply_investigation_disposition(
    j: &mut Journal<'_>,
    op: &Original,
    disposition: InvestigationDisposition,
) -> Result<(), Hold> {
    use ix_factory_contracts::Validate;
    let current = read_investigation(&j.rows, &disposition.investigation)?;
    if current.disposition.as_ref() == Some(&disposition) {
        return Ok(());
    }
    if !current.active() || current.revision != disposition.revision {
        return Err(Hold::Stale);
    }
    disposition.receipt.validate().map_err(|_| Hold::Conflict)?;
    if let InvestigationOutcome::Adopted(owner) = &disposition.outcome {
        owner.validate().map_err(|_| Hold::Conflict)?;
    }
    let mut next = current.clone();
    for owner in ["Case", "Custody", "Reconciliation"] {
        ingress::require(j, owner, &(op, &disposition))?;
    }
    next.revision = next.revision.checked_add(1).ok_or(Hold::Stale)?;
    next.disposition = Some(disposition);
    commit(j, op, Movement::Investigation(Box::new(next)))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Duty {
    AssignEligibleWork,
    ResumeAssignedWork,
    AdvanceQueuedAssignment,
    AnswerAuthorizedDialog,
    RouteExternalBlock,
    RouteStuckExecution,
    RouteExecutionLoop,
    RestoreDeadLane,
    InvestigateUnreadLane,
    InvestigateSource,
    RepairWake,
    ReconcileOwnership,
    ReconcileProviderEffect,
    RequestReadyWork,
    RequestCurrentLayerSplit,
    CorrectPlanOrder,
    AdvanceStalledArtifact,
    ObtainReview,
    ResolveFindings,
    CompleteAuthorizedMerge,
    CompleteClosure,
    CompleteCleanup,
    AddEligibleCapacity,
    CompleteDrain,
    IssueReminder,
    RequestOperatorDecision,
    ReconcilePrematureClosure,
    RestoreRoleAuthority,
}
impl Duty {
    #[implements("FR-1574-AC-4")]
    fn uptake(self, source: &str) -> bool {
        use Duty::*;
        match self {
            AssignEligibleWork => source == "E073",
            ResumeAssignedWork => matches!(source, "M06" | "M45" | "M47"),
            AdvanceQueuedAssignment => matches!(source, "E333" | "E075" | "E040"),
            AnswerAuthorizedDialog => source == "E069",
            RouteExternalBlock => source == "BlockerDisposition",
            RouteStuckExecution | RouteExecutionLoop => source == "M10",
            RestoreDeadLane => source == "E113",
            InvestigateUnreadLane => source == "M08",
            InvestigateSource => source == "E239",
            RepairWake => matches!(source, "E122" | "E377"),
            ReconcileOwnership => source == "M32",
            ReconcileProviderEffect => source == "E009",
            RequestReadyWork => matches!(source, "E038" | "E031"),
            RequestCurrentLayerSplit | CorrectPlanOrder => source == "E031",
            AdvanceStalledArtifact => matches!(source, "E187" | "E185" | "E191"),
            ObtainReview => matches!(source, "E190" | "E191"),
            ResolveFindings => matches!(source, "E193" | "E195"),
            CompleteAuthorizedMerge => matches!(source, "E199" | "E201"),
            CompleteClosure => source == "E205",
            CompleteCleanup => source == "E207",
            AddEligibleCapacity => source == "E081",
            CompleteDrain => source == "E063",
            IssueReminder => false,
            RequestOperatorDecision => source == "E110",
            ReconcilePrematureClosure => source == "E202",
            RestoreRoleAuthority => source == "E075",
        }
    }
    #[implements("FR-1574-AC-4")]
    fn permits(self, kind: ActionKind) -> bool {
        use Duty::*;
        match kind {
            ActionKind::PushNextTicket => {
                matches!(self, ResumeAssignedWork | AdvanceQueuedAssignment)
            }
            ActionKind::AnswerDialog => self == AnswerAuthorizedDialog,
            ActionKind::EscalateBlock => self == RouteExternalBlock,
            ActionKind::EscalateStuck => matches!(self, RouteStuckExecution | RouteExecutionLoop),
            ActionKind::AddLane => self == AddEligibleCapacity,
            ActionKind::EscalateStalePr => matches!(
                self,
                AdvanceStalledArtifact | ObtainReview | ResolveFindings | CompleteClosure
            ),
            ActionKind::InvestigateLane => self == InvestigateUnreadLane,
            ActionKind::LadderRung => false,
            ActionKind::EscalateDrain => self == CompleteDrain,
            ActionKind::FixSource => self == InvestigateSource,
            ActionKind::RouteDeadLane => self == RestoreDeadLane,
            ActionKind::RouteIdleLane => matches!(self, AssignEligibleWork | RequestReadyWork),
            ActionKind::NeedReadyTickets => {
                matches!(self, RequestReadyWork | RequestCurrentLayerSplit)
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Phase {
    Observed,
    Due,
    Claimed,
    Sent,
    AwaitingUptake,
    Recovering,
    Cooldown,
    Escalated,
    Resolved,
    Withdrawn,
    Superseded,
}
impl Phase {
    fn terminal(self) -> bool {
        matches!(self, Self::Resolved | Self::Withdrawn | Self::Superseded)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Claim {
    obligation: Original,
    attempt: Original,
    lookup: Original,
    executor: String,
    epoch: u64,
    ordinal: u64,
    budget: u64,
    expires: i64,
    #[serde(default)]
    admission: Option<(u64, String)>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Custodian {
    claim: Claim,
    owner: Original,
    acceptance: Original,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ledger {
    obligation: Original,
    revision: u64,
    duty: Duty,
    subject: String,
    executor: String,
    epoch: u64,
    generation: Original,
    action_digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    choice: Option<obligation::TickChoice>,
    lookup: Original,
    condition: Original,
    valid_until: i64,
    phase: Phase,
    budget: u64,
    maximum: u64,
    next_at: i64,
    ordinal: u64,
    debited: BTreeSet<(u64, u64)>,
    claim: Option<Claim>,
    handoff: Option<Custodian>,
    evidence: Vec<Original>,
    held: bool,
}

impl Ledger {
    pub(super) fn uptake_seat(&self) -> &Original {
        &self.lookup
    }

    pub(super) fn uptake_generation(&self) -> &Original {
        &self.generation
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Input {
    Due,
    Claim {
        executor: String,
        epoch: u64,
        generation: Original,
        attempt: Original,
    },
    Uncertain(Claim),
    Returned(Claim),
    Sent(Claim),
    Refused(Claim),
    Received(Claim),
    Uptake(Claim, Original),
    Cooldown,
    Retry,
    Terminal(Phase, Option<Custodian>),
    Reconciled(Custodian, bool),
    Gap,
}

fn current<'a>(j: &'a Journal<'_>, id: &Original) -> Option<&'a Ledger> {
    records(&j.rows).rev().find_map(|(_, r)| match &r.movement {
        Movement::Intervention(m) if m.obligation == *id => Some(m.as_ref()),
        _ => None,
    })
}
impl Ledger {
    fn count(&self) -> usize {
        self.debited
            .iter()
            .filter(|(b, _)| *b == self.budget)
            .count()
    }
    fn settled(&self) -> bool {
        self.claim
            .as_ref()
            .is_none_or(|c| self.debited.contains(&(c.budget, c.ordinal)))
    }
    #[implements("FR-1574-AC-1", "FR-1574-AC-2", "FR-1574-AC-3")]
    fn apply(
        &self,
        j: &mut Journal<'_>,
        op: &Original,
        input: Input,
        now: i64,
    ) -> Result<Self, Hold> {
        if !op.valid() || now <= 0 || current(j, &self.obligation) != Some(self) {
            return Err(Hold::Stale);
        }
        let mut next = self.clone();
        next.reduce(op, &input, now)?;
        if matches!(input, Input::Claim { .. })
            && let Some(c) = next.claim.as_mut()
        {
            let revision = j.program.revision().checked_add(1).ok_or(Hold::Stale)?;
            c.expires = c.expires.min(j.valid_until.unwrap_or(i64::MAX));
            c.admission = Some((revision, admission(j)?));
        }
        next.revision = next.revision.checked_add(1).ok_or(Hold::Stale)?;
        next.evidence.push(op.clone());
        commit(j, op, Movement::Intervention(Box::new(next.clone())))?;
        Ok(next)
    }

    #[implements("FR-1574-AC-1", "FR-1574-AC-2", "FR-1574-AC-3")]
    fn reduce(&mut self, op: &Original, input: &Input, now: i64) -> Result<(), Hold> {
        use Phase::*;
        if let Input::Reconciled(c, spent) = input {
            if self.handoff.as_ref() != Some(c) || op.issuer != "E009" || !self.phase.terminal() {
                return Err(Hold::Conflict);
            }
            if *spent {
                self.debited.insert((c.claim.budget, c.claim.ordinal));
            } else if self.debited.contains(&(c.claim.budget, c.claim.ordinal)) {
                return Err(Hold::Conflict);
            }
            self.claim = None;
            return Ok(());
        }
        if self.phase.terminal() {
            return Err(Hold::Stale);
        }
        let current = !self.held && now < self.valid_until;
        match input {
            Input::Due
                if self.phase == Observed
                    && current
                    && now >= self.next_at
                    && op.issuer == "E085" =>
            {
                self.phase = Due
            }
            Input::Claim {
                executor,
                epoch,
                generation,
                attempt,
            } if self.phase == Due
                && current
                && now >= self.next_at
                && self.executor == *executor
                && self.epoch == *epoch
                && self.generation == *generation
                && attempt.valid()
                && self.claim.is_none()
                && op.issuer == "E086"
                && u64::try_from(self.count()).is_ok_and(|n| n < self.maximum) =>
            {
                self.ordinal = self.ordinal.checked_add(1).ok_or(Hold::Stale)?;
                self.claim = Some(Claim {
                    obligation: self.obligation.clone(),
                    attempt: attempt.clone(),
                    lookup: self.lookup.clone(),
                    executor: executor.clone(),
                    epoch: *epoch,
                    ordinal: self.ordinal,
                    budget: self.budget,
                    admission: None,
                    expires: now
                        .checked_add(45_000)
                        .ok_or(Hold::Stale)?
                        .min(self.valid_until),
                });
                self.phase = Claimed;
            }
            Input::Uncertain(c)
                if self.phase == Claimed
                    && self.claim.as_ref() == Some(c)
                    && op.issuer == "E008" =>
            {
                self.held = true
            }
            Input::Returned(c)
                if self.phase == Claimed
                    && self.claim.as_ref() == Some(c)
                    && op.issuer == "E344" =>
            {
                self.claim = None;
                self.phase = Due;
                self.held = false;
            }
            Input::Sent(c) | Input::Refused(c)
                if self.phase == Claimed && self.claim.as_ref() == Some(c) =>
            {
                self.phase = match (input, op.issuer.as_str()) {
                    (Input::Sent(_), "E087") => Sent,
                    (Input::Refused(_), "E007" | "E095") => Cooldown,
                    _ => return Err(Hold::Conflict),
                };
                self.debited.insert((c.budget, c.ordinal));
                self.next_at = now.checked_add(900_000).ok_or(Hold::Stale)?;
                self.held = false;
            }
            Input::Received(c) if self.claim.as_ref() == Some(c) => {
                match (self.phase, op.issuer.as_str()) {
                    (Sent, "E094") | (AwaitingUptake, "E101" | "E105") => {}
                    (Sent, "E098" | "E009") => self.phase = AwaitingUptake,
                    (Sent, "E342") => self.phase = Cooldown,
                    _ => return Err(Hold::Stale),
                }
            }
            Input::Uptake(c, proof)
                if self.phase == AwaitingUptake
                    && self.claim.as_ref() == Some(c)
                    && op.issuer == "E088"
                    && proof.valid()
                    && self.duty.uptake(&proof.issuer)
                    && current =>
            {
                self.phase = Recovering;
                self.evidence.push(proof.clone());
            }
            Input::Cooldown
                if matches!(self.phase, AwaitingUptake | Cooldown)
                    && now >= self.next_at
                    && current
                    && op.issuer == "E089"
                    && self.settled() =>
            {
                self.phase = if u64::try_from(self.count()).is_ok_and(|n| n < self.maximum) {
                    Due
                } else {
                    Escalated
                };
                self.claim = None;
            }
            Input::Retry
                if self.phase == Escalated
                    && current
                    && matches!(op.issuer.as_str(), "E091" | "E110") =>
            {
                self.phase = Due;
                self.budget = self.budget.checked_add(1).ok_or(Hold::Stale)?;
            }
            Input::Terminal(phase, handoff) if phase.terminal() && op.issuer == "E092" => {
                if *phase == Resolved && (!current || self.phase != Recovering) {
                    return Err(Hold::Unverified("current recovery evidence"));
                }
                if !self.settled() {
                    let h = handoff
                        .as_ref()
                        .ok_or(Hold::Unverified("M31 original accounting"))?;
                    if self.claim.as_ref() != Some(&h.claim)
                        || !h.owner.valid()
                        || !h.acceptance.valid()
                        || h.acceptance.issuer != "M31"
                    {
                        return Err(Hold::Conflict);
                    }
                    self.handoff = Some(h.clone());
                }
                self.phase = *phase;
            }
            Input::Gap if matches!(op.issuer.as_str(), "E002" | "E003") => self.held = true,
            _ => {
                return Err(Hold::Unverified(
                    "M14 current claim, condition, action or owner",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Request {
    Observe(Box<Ledger>),
    Advance {
        obligation: Original,
        revision: u64,
        input: Box<Input>,
    },
}

#[implements("FR-1572-AC-6", "FR-1584-AC-7")]
pub(super) fn missed_uptake(
    j: &mut Journal<'_>,
    condition: &Original,
    id: &Original,
    executor: &str,
    deadline: i64,
    request: &Ledger,
    runtime_absence: &Original,
) -> Result<(), Hold> {
    let obligation = journal::key("M14", condition)?;
    if request.obligation != obligation
        || request.condition != *condition
        || request.next_at != deadline
        || request.subject != id.id
        || request.executor != executor
        || request.duty != Duty::AdvanceQueuedAssignment
        || runtime_absence.issuer != "Runtime"
        || !runtime_absence.valid()
    {
        return Err(Hold::Conflict);
    }
    if let Some(Fact::Coordination(record)) = j.get(condition, "coordination.v1") {
        let mut expected = request.clone();
        expected.evidence.push(runtime_absence.clone());
        return if matches!(&record.movement,Movement::Intervention(old) if old.as_ref()==&expected)
        {
            Ok(())
        } else {
            Err(Hold::Conflict)
        };
    }
    accept_with_uptake(
        j,
        condition,
        Request::Observe(Box::new(request.clone())),
        Some(runtime_absence),
    )
}

#[implements("FR-1574-AC-1", "FR-1574-AC-2", "FR-1574-AC-3")]
pub(super) fn accept(j: &mut Journal<'_>, op: &Original, request: Request) -> Result<(), Hold> {
    accept_with_uptake(j, op, request, None)
}

fn accept_with_uptake(
    j: &mut Journal<'_>,
    op: &Original,
    request: Request,
    uptake_absence: Option<&Original>,
) -> Result<(), Hold> {
    let now = crate::work_scope::now_ms();
    let subject = (op, &request);
    match &request {
        Request::Observe(m) => {
            if m.duty == Duty::AdvanceQueuedAssignment && uptake_absence.is_none() {
                return Err(Hold::Unverified("M12 overdue uptake absence"));
            }
            ingress::require(j, "Case", &subject)?;
            ingress::require(j, "Seat", &subject)?;
            if let Some(choice) = &m.choice {
                ingress::require(j, "Declaration", &subject)?;
                let action = choice.action(&m.subject, m.next_at, m.valid_until)?;
                if !m.duty.permits(action.kind) || payload(&action)? != m.action_digest {
                    return Err(Hold::Conflict);
                }
            }
            if !m.obligation.valid()
                || m.obligation.issuer != "M14"
                || m.revision != 1
                || m.phase != Phase::Observed
                || current(j, &m.obligation).is_some()
                || m.ordinal != 0
                || !m.debited.is_empty()
                || m.claim.is_some()
                || m.handoff.is_some()
                || m.epoch == 0
                || !m.generation.valid()
                || m.generation.issuer != "M26"
                || m.budget == 0
                || m.maximum == 0
                || m.valid_until <= now
                || m.condition != *op
                || op.issuer != "E084"
                || m.evidence != [op.clone()]
                || m.subject.trim().is_empty()
                || m.executor.trim().is_empty()
                || !m.lookup.valid()
                || m.action_digest.trim().is_empty()
                || m.held
            {
                return Err(Hold::Conflict);
            }
            let mut observation = m.clone();
            observation.evidence.extend(uptake_absence.cloned());
            commit(j, op, Movement::Intervention(observation))
        }
        Request::Advance {
            obligation,
            revision,
            input,
        } => {
            let ledger = current(j, obligation).ok_or(Hold::Stale)?.clone();
            if *revision != ledger.revision {
                return Err(Hold::Stale);
            }
            let owner = match input.as_ref() {
                Input::Claim { .. } => return Err(Hold::Refused("executor claim required")),
                Input::Received(_) | Input::Sent(_) | Input::Refused(_) => "Relay",
                Input::Terminal(_, Some(_)) | Input::Reconciled(..) => {
                    return Err(Hold::Refused(
                        "M31 durable acceptance and original readback required",
                    ));
                }
                Input::Uncertain(_) | Input::Returned(_) => "Custody",
                _ => "Case",
            };
            if let Input::Terminal(phase, None) = input.as_ref() {
                let evidence = match phase {
                    Phase::Resolved => "Resource",
                    Phase::Withdrawn => "Operator",
                    Phase::Superseded => "Custody",
                    _ => return Err(Hold::Conflict),
                };
                ingress::require(
                    j,
                    evidence,
                    &(
                        &ledger.condition,
                        &ledger.generation,
                        &ledger.subject,
                        ledger.epoch,
                        phase,
                        op,
                    ),
                )?;
            }
            ingress::require(j, owner, &subject)?;
            ledger.apply(j, op, *input.clone(), now).map(drop)
        }
    }
}

#[implements("FR-1574-AC-1", "FR-1574-AC-4")]
fn claim(
    name: &str,
    subject: &str,
    payload: &str,
    executor: &str,
    kind: Option<ActionKind>,
    now: i64,
) -> Result<Claim, Hold> {
    let mut db = program_registry::connect().map_err(|_| Hold::Unverified("Board owner"))?;
    let p = program_registry::fetch(&mut db, name).map_err(|_| Hold::Stale)?;
    let mut j = Journal::open(&mut db, &p)?;
    claim_on(&mut j, subject, payload, executor, kind, now)
}
fn claim_on(
    j: &mut Journal<'_>,
    subject: &str,
    payload: &str,
    executor: &str,
    kind: Option<ActionKind>,
    now: i64,
) -> Result<Claim, Hold> {
    let mut candidates = records(&j.rows).filter_map(|(_, r)| match &r.movement {
        Movement::Intervention(m)
            if m.phase == Phase::Due
                && m.subject == subject
                && m.action_digest == payload
                && m.executor == executor
                && kind.is_none_or(|k| m.duty.permits(k))
                && current(j, &m.obligation) == Some(m.as_ref()) =>
        {
            Some(m.as_ref())
        }
        _ => None,
    });
    let item = candidates
        .next()
        .ok_or(Hold::Unverified("M14 current due obligation"))?
        .clone();
    if candidates.next().is_some() {
        return Err(Hold::Conflict);
    }
    drop(candidates);
    ingress::require(j, "Seat", &(&item, executor))?;
    ingress::require(j, "Case", &item)?;
    ingress::require(j, "Custody", &item)?;
    let attempt = journal::key("M14", &(&item.obligation, item.revision, executor))?;
    let op = journal::key("E086", &attempt)?;
    let input = Input::Claim {
        executor: executor.into(),
        epoch: item.epoch,
        generation: item.generation.clone(),
        attempt,
    };
    let now = now.max(crate::work_scope::now_ms());
    j.valid_until = Some(
        j.valid_until
            .unwrap_or(i64::MAX)
            .min(item.valid_until)
            .min(now.saturating_add(45_000)),
    );
    let next = item.apply(j, &op, input, now)?;
    next.claim.ok_or(Hold::Conflict)
}

#[implements("FR-1574-AC-1", "FR-1574-AC-4")]
pub(crate) fn tick(name: &str, executor: &str, now: i64) -> Result<Action, Hold> {
    let mut db = program_registry::connect().map_err(|_| Hold::Unverified("Board owner"))?;
    tick_on(&mut db, name, executor, now)
}

fn payload(action: &Action) -> Result<String, Hold> {
    digest(&(
        action.kind,
        &action.subject,
        &action.target,
        &action.detail,
        &action.evidence,
    ))
}

#[implements("FR-1571-AC-1", "FR-1574-AC-4")]
pub(crate) fn tick_on(
    db: &mut dyn crate::program_store::ProgramStore,
    name: &str,
    executor: &str,
    now: i64,
) -> Result<Action, Hold> {
    let p = program_registry::fetch(db, name).map_err(|_| Hold::Stale)?;
    let mut j = Journal::open(db, &p)?;
    let mut candidates = Vec::new();
    for (_, record) in records(&j.rows) {
        let Movement::Intervention(item) = &record.movement else {
            continue;
        };
        let Some(choice) = &item.choice else { continue };
        if item.executor != executor || current(&j, &item.obligation) != Some(item.as_ref()) {
            continue;
        }
        let role = obligation::Role {
            due: item.phase == Phase::Due && item.next_at <= now,
            shared_gap: item.held || now >= item.valid_until,
            ..Default::default()
        };
        if role.select() != obligation::Label::Continue {
            continue;
        }
        let action = choice.action(&item.subject, item.next_at, item.valid_until)?;
        if !item.duty.permits(action.kind) || payload(&action)? != item.action_digest {
            return Err(Hold::Conflict);
        }
        candidates.push((choice.assignment_order, (item.obligation.clone(), action)));
    }
    // A tick consumes one reserved case. A later tick must reread the
    // remaining choices against the new program revision and owner pins.
    let (id, mut action) = obligation::first_due(candidates)?;
    let payload = payload(&action)?;
    let claim = claim_on(
        &mut j,
        &action.subject,
        &payload,
        executor,
        Some(action.kind),
        now,
    )?;
    if claim.obligation != id {
        return Err(Hold::Conflict);
    }
    drop(j);
    let p = program_registry::fetch(db, name).map_err(|_| Hold::Stale)?;
    check_claim(
        &mut Journal::open(db, &p)?,
        &claim,
        &payload,
        executor,
        crate::work_scope::now_ms(),
    )?;
    action.intervention = Some(serde_json::json!({"program":name,"payload":payload,"claim":claim}));
    Ok(action)
}

#[implements("FR-1574-AC-1", "FR-1574-AC-4")]
pub(crate) fn reminder(
    name: &str,
    subject: &str,
    payload: &str,
    executor: &str,
    now: i64,
) -> Result<String, Hold> {
    let claimed = claim(name, subject, payload, executor, None, now)?;
    let receipt = serde_json::to_string(&claimed).map_err(|_| Hold::Conflict)?;
    recheck(name, &receipt, payload, executor)?;
    Ok(receipt)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use ix_trace_rs::trace;
    fn key(issuer: &str) -> Original {
        journal::key(issuer, &issuer).unwrap()
    }
    fn observed() -> Ledger {
        Ledger {
            obligation: key("M14"),
            revision: 1,
            duty: Duty::CompleteDrain,
            subject: "lane".into(),
            executor: "coord".into(),
            epoch: 1,
            generation: key("M26"),
            action_digest: "original".into(),
            choice: None,
            lookup: key("lookup"),
            condition: key("E084"),
            valid_until: 5_000_000,
            phase: Phase::Observed,
            budget: 1,
            maximum: 3,
            next_at: 100,
            ordinal: 0,
            debited: BTreeSet::new(),
            claim: None,
            handoff: None,
            evidence: vec![key("E084")],
            held: false,
        }
    }

    pub(in crate::plan::authority::coordination) fn divergence_claim_fixture(
        db: &mut crate::program_store::MemoryStore,
        p: &ProgramDefinition,
        occurrence: &Original,
        read: &mut divergence::Read,
    ) {
        let now = crate::work_scope::now_ms();
        let mut j = Journal::recover(db, p).unwrap();
        let mut ledger = observed();
        ledger.obligation = journal::key("M14", &("read", occurrence)).unwrap();
        ledger.condition = journal::key("E084", &("read", occurrence)).unwrap();
        ledger.duty = Duty::ReconcileOwnership;
        ledger.subject = occurrence.id.clone();
        ledger.valid_until = now + 600_000;
        ledger.next_at = now;
        commit(
            &mut j,
            &ledger.condition,
            Movement::Intervention(Box::new(ledger.clone())),
        )
        .unwrap();
        let due = ledger
            .apply(
                &mut j,
                &journal::key("E085", occurrence).unwrap(),
                Input::Due,
                now,
            )
            .unwrap();
        let claimed = due
            .apply(
                &mut j,
                &journal::key("E086", occurrence).unwrap(),
                attempt(),
                now,
            )
            .unwrap();
        let claim = claimed.claim.as_ref().unwrap();
        read.obligation = ledger.obligation;
        read.attempt = claim.attempt.clone();
        read.ordinal = claim.ordinal;
        read.maximum = ledger.maximum;
        read.principal.subject.issued_id = claim.executor.clone();
        read.claim.source.subject.issuer = "Board".into();
        read.claim.source.subject.kind = "E086".into();
        read.claim.source.subject.issued_id = claim.attempt.id.clone();
        read.claim.source.revision = claimed.revision.to_string();
        read.claim.bytes = serde_json::to_vec(claim).unwrap();
    }

    pub(in crate::plan::authority) fn uptake_duty(
        order: &Original,
        condition: &Original,
        executor: &str,
        deadline: i64,
    ) -> (Ledger, Request) {
        let record = Ledger {
            obligation: journal::key("M14", condition).unwrap(),
            duty: Duty::AdvanceQueuedAssignment,
            subject: order.id.clone(),
            executor: executor.into(),
            lookup: key("M27"),
            condition: condition.clone(),
            valid_until: i64::MAX,
            next_at: deadline,
            evidence: vec![condition.clone()],
            ..observed()
        };
        (record.clone(), Request::Observe(Box::new(record)))
    }
    pub(crate) fn tick_fixture() -> (crate::program_store::MemoryStore, String) {
        let (mut db, p) = enrolled();
        let name = p.name().to_owned();
        let mut m = observed();
        m.valid_until = i64::MAX;
        let choice = obligation::TickChoice {
            assignment_order: 1,
            kind: ActionKind::EscalateDrain,
            role: "lead".into(),
            address: "host:work:lead".into(),
            reason: "drain overdue".into(),
            severity: crate::fleet::tick::Severity::High,
            evidence: vec![m.condition.id.clone()],
            detail: serde_json::json!({"lane":m.subject}),
        };
        m.action_digest =
            payload(&choice.action(&m.subject, m.next_at, m.valid_until).unwrap()).unwrap();
        m.choice = Some(choice);
        for (op, request) in [
            (m.condition.clone(), Request::Observe(Box::new(m.clone()))),
            (
                key("E085"),
                Request::Advance {
                    obligation: m.obligation.clone(),
                    revision: 1,
                    input: Box::new(Input::Due),
                },
            ),
        ] {
            let p = program_registry::fetch(&mut db, &name).unwrap();
            ingress::stage(
                &mut db,
                &op,
                ingress::Command::Intervention(Box::new(request.clone())),
            );
            ingress::witness(
                &mut db,
                &name,
                &["Seat", "Case", "Declaration"],
                &(&op, &request),
            );
            ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
        }
        let p = program_registry::fetch(&mut db, &name).unwrap();
        let mut j = Journal::open(&mut db, &p).unwrap();
        let due = current(&j, &m.obligation).unwrap().clone();
        let first = due.apply(&mut j, &key("E086"), attempt(), 110).unwrap();
        let returned = first
            .apply(
                &mut j,
                &key("E344"),
                Input::Returned(first.claim.clone().unwrap()),
                111,
            )
            .unwrap();
        assert_eq!(returned.ordinal, 1);
        ingress::witness(&mut db, &name, &["Case", "Custody"], &returned);
        ingress::witness(&mut db, &name, &["Seat"], &(&returned, "coord"));
        (db, name)
    }
    pub(crate) fn settle_tick(
        db: &mut crate::program_store::MemoryStore,
        name: &str,
        action: &Action,
    ) {
        let original = action.intervention.as_ref().unwrap();
        let claim: Claim = serde_json::from_value(original["claim"].clone()).unwrap();
        assert_eq!(claim.ordinal, 2);
        assert_eq!(claim.lookup, key("lookup"));
        let p = program_registry::fetch(db, name).unwrap();
        let mut j = Journal::open(db, &p).unwrap();
        check_claim(
            &mut j,
            &claim,
            &payload(action).unwrap(),
            "coord",
            crate::work_scope::now_ms(),
        )
        .unwrap();
        let revision = current(&j, &claim.obligation).unwrap().revision;
        let control = ProgramControl {
            revision: p.revision(),
            source: "Active".into(),
            action: "pause".into(),
            owner: "operator".into(),
            reason: "pause".into(),
            custody: None,
            dispositions: BTreeMap::new(),
        };
        let op = control.event().unwrap();
        ingress::stage(db, &op, ingress::Command::Program(control.clone()));
        ingress::witness(db, name, &["Operator"], &(&op, &control));
        ingress::apply(&mut Journal::recover(db, &p).unwrap(), &op.id).unwrap();
        let p = program_registry::fetch(db, name).unwrap();
        let request = Request::Advance {
            obligation: claim.obligation.clone(),
            revision,
            input: Box::new(Input::Sent(claim.clone())),
        };
        let op = key("E087");
        ingress::stage(
            db,
            &op,
            ingress::Command::Intervention(Box::new(request.clone())),
        );
        ingress::witness(db, name, &["Relay"], &(&op, &request));
        let mut j = Journal::recover(db, &p).unwrap();
        ingress::apply(&mut j, &op.id).unwrap();
        let sent = current(&j, &claim.obligation).unwrap();
        assert_eq!(sent.claim.as_ref(), Some(&claim));
        assert_eq!(sent.debited, [(claim.budget, 2)].into());
        assert!(tick_on(db, name, "coord", crate::work_scope::now_ms()).is_err());
    }

    pub(crate) fn reconciliation_fixture(
        db: &mut crate::program_store::MemoryStore,
        name: &str,
        source: &mut ReconciliationRead,
    ) {
        let p = crate::program_registry::fetch(db, name).unwrap();
        let mut j = Journal::open(db, &p).unwrap();
        let mut ledger = observed();
        ledger.duty = Duty::ReconcileProviderEffect;
        ledger.lookup = Original {
            issuer: source.binding.recovery_lookup.issuer.clone(),
            id: source.binding.recovery_lookup.issued_id.clone(),
        };
        commit(
            &mut j,
            &ledger.condition,
            Movement::Intervention(Box::new(ledger.clone())),
        )
        .unwrap();
        let due = ledger.apply(&mut j, &key("E085"), Input::Due, 100).unwrap();
        let claimed = due.apply(&mut j, &key("E086"), attempt(), 101).unwrap();
        let claim = claimed.claim.as_ref().unwrap();
        source.obligation.subject.issuer = "Board".into();
        source.obligation.subject.issued_id = claim.obligation.id.clone();
        source.obligation.revision = claimed.revision.to_string();
        source.claim.subject.issuer = "Board".into();
        source.claim.subject.issued_id = claim.attempt.id.clone();
        source.claim.revision = claimed.revision.to_string();
        source.epoch = claim.epoch.to_string();
        source.ordinal = claim.ordinal;
        source.budget.revision = claim.budget.to_string();
        source.original.source = source.claim.clone();
        source.original.bytes = serde_json::to_vec(claim).unwrap();
    }

    pub(crate) fn assert_debit(
        db: &mut crate::program_store::MemoryStore,
        name: &str,
        source: &ReconciliationRead,
    ) {
        let p = crate::program_registry::fetch(db, name).unwrap();
        let j = Journal::open(db, &p).unwrap();
        let ledger = original_claim(&j, source).unwrap();
        assert_eq!(ledger.phase, Phase::Superseded);
        assert!(ledger.claim.is_none());
        assert_eq!(ledger.count(), 1);
        assert_eq!(ledger.ordinal, 1);
    }

    fn attempt() -> Input {
        Input::Claim {
            executor: "coord".into(),
            epoch: 1,
            generation: key("M26"),
            attempt: key("attempt"),
        }
    }

    #[test]
    #[trace("FR-1593-AC-2")]
    fn divergence_read_joins_the_real_m14_claim_and_preserves_its_budget() {
        use ix_factory_contracts::{identity::QualifiedRef, scope::OriginalEvidence};
        let (mut db, p) = enrolled();
        let mut j = Journal::open(&mut db, &p).unwrap();
        let mut ledger = observed();
        ledger.duty = Duty::ReconcileOwnership;
        let occurrence = Original {
            issuer: "M32".into(),
            id: ledger.subject.clone(),
        };
        commit(
            &mut j,
            &ledger.condition,
            Movement::Intervention(Box::new(ledger.clone())),
        )
        .unwrap();
        let due = ledger.apply(&mut j, &key("E085"), Input::Due, 100).unwrap();
        let claimed = due.apply(&mut j, &key("E086"), attempt(), 101).unwrap();
        let claim = claimed.claim.as_ref().unwrap();
        let reference = |kind: &str, issuer: &str, id: &str| SubjectRevision {
            subject: QualifiedRef {
                kind: kind.into(),
                issuer: issuer.into(),
                issued_id: id.into(),
            },
            revision: "1".into(),
        };
        let read = divergence::Read {
            claim: OriginalEvidence {
                source: reference("E086", "Board", &claim.attempt.id),
                bytes: serde_json::to_vec(claim).unwrap(),
            },
            principal: reference("principal", "Board", &claim.executor),
            source: reference("provider", "GitHub", "exact"),
            obligation: ledger.obligation.clone(),
            attempt: claim.attempt.clone(),
            ordinal: claim.ordinal,
            maximum: ledger.maximum,
            containment: Vec::new(),
            authorization: OriginalEvidence {
                source: reference("read_authorization", "GitHub", "read"),
                bytes: vec![1],
            },
        };
        verify_divergence_read_at(&j, &occurrence, &read, 102).unwrap();
        assert_eq!(
            verify_divergence_read_at(&j, &occurrence, &read, claim.expires),
            Err(Hold::Conflict)
        );
        let mut foreign = read.clone();
        foreign.attempt.id.push_str("-foreign");
        assert_eq!(
            verify_divergence_read_at(&j, &occurrence, &foreign, 102),
            Err(Hold::Conflict)
        );
        let mut foreign = read.clone();
        foreign.claim.bytes.clear();
        assert_eq!(
            verify_divergence_read_at(&j, &occurrence, &foreign, 102),
            Err(Hold::Conflict)
        );
        assert_eq!(
            current(&j, &ledger.obligation).unwrap().debited,
            claimed.debited
        );
    }

    #[test]
    #[trace("FR-1593-AC-1")]
    fn a_legacy_m14_ledger_identity_cannot_be_reallocated_as_an_investigation() {
        let (mut db, p) = enrolled();
        let mut j = Journal::recover(&mut db, &p).unwrap();
        let ledger = observed();
        commit(
            &mut j,
            &ledger.condition,
            Movement::Intervention(Box::new(ledger.clone())),
        )
        .unwrap();
        let request = divergence::tests::admission();
        let divergence::Evidence::Admit {
            mut investigation, ..
        } = request.evidence
        else {
            unreachable!()
        };
        investigation.id = ledger.obligation;
        assert_eq!(
            fresh_investigation(&j, &investigation),
            Err(Hold::Unverified(
                "M14 original investigation duration and policy join"
            ))
        );
    }
    #[test]
    #[trace("FR-1574-AC-1", "FR-1574-AC-2", "FR-1574-AC-3")]
    fn uncertain_original_has_one_owner_and_late_settlement_never_reopens() {
        let (mut db, p) = enrolled();
        let mut j = Journal::open(&mut db, &p).unwrap();
        let original = observed();
        commit(
            &mut j,
            &key("E084"),
            Movement::Intervention(Box::new(original.clone())),
        )
        .unwrap();
        assert!(
            original
                .apply(&mut j, &key("E085"), Input::Due, 99)
                .is_err()
        );
        let due = original
            .apply(&mut j, &key("E085"), Input::Due, 100)
            .unwrap();
        let claimed = due.apply(&mut j, &key("E086"), attempt(), 101).unwrap();
        assert_eq!(
            due.apply(&mut j, &key("race"), attempt(), 102),
            Err(Hold::Stale)
        );
        let c = claimed.claim.clone().unwrap();
        let uncertain = claimed
            .apply(&mut j, &key("E008"), Input::Uncertain(c.clone()), 103)
            .unwrap();
        assert!(
            uncertain
                .apply(&mut j, &key("E086"), attempt(), 46_000)
                .is_err()
        );
        assert!(
            uncertain
                .apply(
                    &mut j,
                    &key("E092"),
                    Input::Terminal(Phase::Resolved, None),
                    46_000
                )
                .is_err()
        );
        let handoff = Custodian {
            claim: c,
            owner: key("custodian"),
            acceptance: key("M31"),
        };
        let closed = uncertain
            .apply(
                &mut j,
                &key("E092"),
                Input::Terminal(Phase::Superseded, Some(handoff.clone())),
                46_000,
            )
            .unwrap();
        let settled = closed
            .apply(
                &mut j,
                &key("E009"),
                Input::Reconciled(handoff.clone(), true),
                46_001,
            )
            .unwrap();
        assert_eq!(settled.count(), 1);
        assert_eq!(settled.phase, Phase::Superseded);
        assert_eq!(settled.ordinal, 1);
        assert!(
            settled
                .apply(&mut j, &key("retry"), attempt(), 46_002)
                .is_err()
        );
    }

    #[test]
    #[trace("FR-1574-AC-1", "FR-1574-AC-2", "FR-1574-AC-3", "FR-1574-AC-4")]
    fn dispatch_rechecks_the_same_ordinal_and_rejects_revoked_or_expired_evidence() {
        let (mut db, mut p) = enrolled();
        let name = p.name().to_owned();
        let mut m = observed();
        m.valid_until = i64::MAX;
        let op = m.condition.clone();
        let request = Request::Observe(Box::new(m.clone()));
        ingress::stage(
            &mut db,
            &op,
            ingress::Command::Intervention(Box::new(request.clone())),
        );
        ingress::witness(&mut db, &name, &["Seat", "Case"], &(&op, &request));
        ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
        p = program_registry::fetch(&mut db, &name).unwrap();
        let request = Request::Advance {
            obligation: m.obligation.clone(),
            revision: 1,
            input: Box::new(Input::Due),
        };
        let op = key("E085");
        ingress::stage(
            &mut db,
            &op,
            ingress::Command::Intervention(Box::new(request.clone())),
        );
        ingress::witness(&mut db, &name, &["Case"], &(&op, &request));
        ingress::apply(&mut Journal::open(&mut db, &p).unwrap(), &op.id).unwrap();
        p = program_registry::fetch(&mut db, &name).unwrap();
        let j = Journal::open(&mut db, &p).unwrap();
        let due = current(&j, &m.obligation).unwrap().clone();
        let now = crate::work_scope::now_ms();
        ingress::witness(&mut db, &name, &["Case", "Custody"], &due);
        ingress::witness(&mut db, &name, &["Seat"], &(&due, "coord"));
        let c = claim_on(
            &mut Journal::open(&mut db, &p).unwrap(),
            "lane",
            "original",
            "coord",
            None,
            now,
        )
        .unwrap();
        p = program_registry::fetch(&mut db, &name).unwrap();
        assert!(
            claim_on(
                &mut Journal::open(&mut db, &p).unwrap(),
                "lane",
                "original",
                "coord",
                None,
                now
            )
            .is_err()
        );
        let mut j = Journal::open(&mut db, &p).unwrap();
        check_claim(&mut j, &c, "original", "coord", now).unwrap();
        assert!(check_claim(&mut j, &c, "original", "coord", c.expires).is_err());
        assert!(check_claim(&mut j, &c, "foreign", "coord", now).is_err());
        db.owner_sources.remove("Seat");
        assert!(
            check_claim(
                &mut Journal::open(&mut db, &p).unwrap(),
                &c,
                "original",
                "coord",
                now
            )
            .is_err()
        );
        let mut late = m;
        late.held = true;
        assert!(
            late.reduce(&key("E092"), &Input::Terminal(Phase::Resolved, None), now)
                .is_err()
        );
    }
    #[test]
    #[trace("FR-1574-AC-4")]
    fn accepted_duties_and_legacy_dispositions_have_independent_uptake() {
        const SOURCE: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/spec/machines/operational-intervention/FR-1574-operational-intervention.md"
        ));
        let events = [
            "E073",
            "M06",
            "E333",
            "E069",
            "BlockerDisposition",
            "M10",
            "M10",
            "E113",
            "M08",
            "E239",
            "E122",
            "M32",
            "E009",
            "E038",
            "E031",
            "E031",
            "E187",
            "E190",
            "E193",
            "E199",
            "E205",
            "E207",
            "E081",
            "E063",
            "",
            "E110",
            "E202",
            "E075",
        ];
        let mut duties = Vec::new();
        for row in SOURCE.lines().filter(|line| line.starts_with("| ")) {
            let Some((ordinal, name)) = row.split('|').nth(1).unwrap().trim().split_once(' ')
            else {
                continue;
            };
            let Ok(n) = ordinal.parse::<usize>() else {
                continue;
            };
            assert_eq!(n, duties.len() + 1);
            let duty: Duty = serde_json::from_value(serde_json::json!(name)).unwrap();
            assert_eq!(duty.uptake(events[n - 1]), duty != Duty::IssueReminder);
            assert!(!duty.uptake("E098"));
            let mut original = observed();
            original.duty = duty;
            original.reduce(&key("E085"), &Input::Due, 100).unwrap();
            original.reduce(&key("E086"), &attempt(), 101).unwrap();
            let claim = original.claim.clone().unwrap();
            original
                .reduce(&key("E087"), &Input::Sent(claim.clone()), 102)
                .unwrap();
            original
                .reduce(&key("E098"), &Input::Received(claim.clone()), 103)
                .unwrap();
            assert_eq!(original.phase, Phase::AwaitingUptake);
            assert_eq!(original.count(), 1);
            let uptake = Input::Uptake(claim, key(events[n - 1]));
            assert_eq!(
                original.reduce(&key("E088"), &uptake, 104).is_ok(),
                duty != Duty::IssueReminder
            );
            duties.push(duty);
        }
        assert_eq!(duties.len(), 28);
        use ActionKind::*;
        let routes: [(ActionKind, &[usize]); 13] = [
            (PushNextTicket, &[2, 3]),
            (AnswerDialog, &[4]),
            (EscalateBlock, &[5]),
            (EscalateStuck, &[6, 7]),
            (AddLane, &[23]),
            (EscalateStalePr, &[17, 18, 19, 21]),
            (InvestigateLane, &[9]),
            (LadderRung, &[]),
            (EscalateDrain, &[24]),
            (FixSource, &[10]),
            (RouteDeadLane, &[8]),
            (RouteIdleLane, &[1, 14]),
            (NeedReadyTickets, &[14, 15]),
        ];
        for (kind, targets) in routes {
            assert!(SOURCE.contains(&format!("| {kind:?} |")));
            for (at, duty) in duties.iter().enumerate() {
                assert_eq!(duty.permits(kind), targets.contains(&(at + 1)));
            }
        }
    }

    #[test]
    #[trace("FR-1572-AC-6", "FR-1574-AC-1")]
    fn missed_deadline_creates_one_coordinator_obligation() {
        let (mut db, p) = enrolled();
        let id = key("M12");
        let deadline = 10;
        let op = journal::key("E084", &(&id, 1, deadline)).unwrap();
        let mut item = observed();
        item.duty = Duty::AdvanceQueuedAssignment;
        item.obligation = journal::key("M14", &op).unwrap();
        item.subject = id.id.clone();
        item.next_at = deadline;
        item.valid_until = i64::MAX;
        item.condition = op.clone();
        item.evidence = vec![op.clone()];
        ingress::witness(
            &mut db,
            p.name(),
            &["Case", "Seat"],
            &(&op, Request::Observe(Box::new(item.clone()))),
        );
        let mut j = Journal::open(&mut db, &p).unwrap();
        let readback = key("Runtime");
        for _ in 0..2 {
            missed_uptake(&mut j, &op, &id, "coord", deadline, &item, &readback).unwrap();
        }
        assert_eq!(records(&j.rows).count(), 1);
        item.evidence.push(readback.clone());
        assert_eq!(current(&j, &item.obligation), Some(&item));
        assert!(missed_uptake(&mut j, &op, &id, "coord", deadline + 1, &item, &readback).is_err());
    }
}

#[implements("FR-1574-AC-3")]
pub(super) fn original_claim(j: &Journal<'_>, source: &ReconciliationRead) -> Result<Ledger, Hold> {
    let id = Original {
        issuer: "M14".into(),
        id: source.obligation.subject.issued_id.clone(),
    };
    let ledger = current(j, &id).ok_or(Hold::Unverified("M14 original obligation"))?;
    let claim = ledger
        .claim
        .as_ref()
        .or_else(|| ledger.handoff.as_ref().map(|h| &h.claim))
        .ok_or(Hold::Unverified("M14 original claim"))?;
    if source.obligation.subject.issuer != "Board"
        || source.claim.subject.issuer != "Board"
        || source.claim.subject.issued_id != claim.attempt.id
        || source.binding.recovery_lookup.issued_id != claim.lookup.id
        || source.binding.recovery_lookup.issuer != claim.lookup.issuer
        || source.epoch != claim.epoch.to_string()
        || source.ordinal != claim.ordinal
        || source.budget.revision != claim.budget.to_string()
        || source.principal.issued_id == claim.executor
        || source.original.source != source.claim
        || serde_json::from_slice::<Claim>(&source.original.bytes)
            .as_ref()
            .ok()
            != Some(claim)
    {
        return Err(Hold::Conflict);
    }
    Ok(ledger.clone())
}

#[implements("FR-1574-AC-3")]
pub(super) fn handoff(
    j: &mut Journal<'_>,
    source: &ReconciliationRead,
    acceptance: &SubjectRevision,
    spent: Option<bool>,
) -> Result<(), Hold> {
    let ledger = original_claim(j, source)?;
    let claim = ledger
        .claim
        .clone()
        .or_else(|| ledger.handoff.as_ref().map(|h| h.claim.clone()))
        .ok_or(Hold::Stale)?;
    let custodian = Custodian {
        claim,
        owner: journal::key("M31", &source.principal)?,
        acceptance: journal::key("M31", &(source, acceptance))?,
    };
    let now = crate::work_scope::now_ms();
    if let Some(spent) = spent {
        let op = journal::key("E009", &(&custodian, spent))?;
        if ledger.evidence.contains(&op) {
            return Ok(());
        }
        ledger.apply(j, &op, Input::Reconciled(custodian, spent), now)?;
    } else if ledger.handoff.as_ref() != Some(&custodian) {
        let op = journal::key("E092", &custodian)?;
        ledger.apply(
            j,
            &op,
            Input::Terminal(Phase::Superseded, Some(custodian)),
            now,
        )?;
    }
    Ok(())
}

/// A serialized action is a proposal. Dispatch requires the exact live claim
/// and original condition. A late executor cannot spend another ordinal.
#[implements("FR-1574-AC-1", "FR-1574-AC-2")]
pub(crate) fn recheck(
    name: &str,
    receipt: &str,
    payload: &str,
    executor: &str,
) -> Result<(), Hold> {
    let c: Claim = serde_json::from_str(receipt).map_err(|_| Hold::Conflict)?;
    let mut db = program_registry::connect().map_err(|_| Hold::Stale)?;
    let p = program_registry::fetch(&mut db, name).map_err(|_| Hold::Stale)?;
    let mut j = Journal::open(&mut db, &p)?;
    check_claim(&mut j, &c, payload, executor, crate::work_scope::now_ms())
}
fn check_claim(
    j: &mut Journal<'_>,
    c: &Claim,
    payload: &str,
    executor: &str,
    now: i64,
) -> Result<(), Hold> {
    let item = current(j, &c.obligation).ok_or(Hold::Stale)?.clone();
    if item.claim.as_ref() != Some(c)
        || item.phase != Phase::Claimed
        || item.held
        || item.action_digest != payload
        || c.executor != executor
        || c.epoch != item.epoch
        || c.lookup != item.lookup
        || c.budget != item.budget
        || c.ordinal != item.ordinal
    {
        return Err(Hold::Stale);
    }
    if now >= item.valid_until || now >= c.expires {
        return Err(Hold::Stale);
    }
    if c.admission != Some((j.program.revision(), admission(j)?)) {
        return Err(Hold::Stale);
    }
    Ok(())
}

fn admission(j: &mut Journal<'_>) -> Result<String, Hold> {
    let snap = j.pin()?;
    digest(&(
        &snap.enrollment,
        snap.sources.get("Seat"),
        snap.sources.get("Case"),
        snap.sources.get("Custody"),
    ))
}

pub(super) fn settlement(request: &Request) -> bool {
    matches!(request,Request::Advance{input,..} if matches!(input.as_ref(),Input::Sent(_)|Input::Refused(_)|Input::Received(_)|Input::Uncertain(_)|Input::Returned(_)|Input::Uptake(..)|Input::Terminal(..)|Input::Reconciled(..)))
}
