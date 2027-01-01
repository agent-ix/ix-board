// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Board delivery decisions and their original receipts. Provider actions use the protected
//! adapter boundary, separately from the durable Board decision.
use std::collections::{BTreeMap, BTreeSet};

use ix_factory_contracts::{
    Validate,
    identity::{QualifiedRef, SubjectRevision},
    machine::MachineUnknownDisposition,
    scope::OriginalEvidence,
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Hold, Original, journal};

mod batch;
mod closure;
pub(in crate::plan::authority) mod effect;
mod landing;
pub(in crate::plan::authority) mod merge;
mod model;
pub(in crate::plan::authority) mod release;
#[cfg(test)]
mod row_cases;
#[cfg(test)]
pub(crate) mod tests;

pub(super) const CODEC: &str = "board.coordination.delivery.v1";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Machine {
    Batch,
    Landing,
    Merge,
    MergeClock,
    Closure,
    Release,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Scope {
    machine: Machine,
    subject: SubjectRevision,
    revision: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    scope: Scope,
    event: String,
    actor: String,
    occurrence: OriginalEvidence,
    data: Data,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum Data {
    Batch(Box<batch::Input>),
    Landing(Box<landing::Input>),
    Merge(Box<merge::Input>),
    MergeClock(Box<merge::ClockProjection>),
    Closure(Box<closure::Input>),
    Release(Box<release::Input>),
}

impl Data {
    fn machine(&self) -> Machine {
        match self {
            Self::Batch(_) => Machine::Batch,
            Self::Landing(_) => Machine::Landing,
            Self::Merge(_) => Machine::Merge,
            Self::MergeClock(_) => Machine::MergeClock,
            Self::Closure(_) => Machine::Closure,
            Self::Release(_) => Machine::Release,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Member {
    case: SubjectRevision,
    repository: QualifiedRef,
    pull: QualifiedRef,
    head: String,
}

impl Member {
    fn validate(&self) -> Result<(), Refusal> {
        valid(&self.case)?;
        valid(&self.repository)?;
        valid(&self.pull)?;
        if !git_oid(&self.head) {
            return Err(Refusal::Scope);
        }
        Ok(())
    }
}

fn git_oid(value: &str) -> bool {
    matches!(value.len(), 40 | 64)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn valid(value: &impl Validate) -> Result<(), Refusal> {
    value.validate().map_err(|_| Refusal::Scope)
}

fn members(items: &[Member]) -> Result<(), Refusal> {
    if items.is_empty() || items.len() > 256 {
        return Err(Refusal::Scope);
    }
    let mut seen = BTreeSet::new();
    for member in items {
        member.validate()?;
        if !seen.insert(&member.case.subject) {
            return Err(Refusal::Conflict);
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    intent: SubjectRevision,
    reservation: SubjectRevision,
    lookup: QualifiedRef,
    attempt: QualifiedRef,
}

impl Attempt {
    fn validate(&self) -> Result<(), Refusal> {
        valid(&self.intent)?;
        valid(&self.reservation)?;
        valid(&self.lookup)?;
        valid(&self.attempt)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum TestOutcome {
    Live,
    Passed,
    Failed,
    NoVerdict,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Verification {
    request: QualifiedRef,
    pin: SubjectRevision,
    scope: String,
    commands: QualifiedMap<String>,
    verdict: TestOutcome,
}

impl Verification {
    fn validate(&self, pin: &SubjectRevision, scope: &str) -> Result<(), Refusal> {
        valid(&self.request)?;
        if &self.pin != pin || self.scope != scope || self.commands.is_empty() {
            return Err(Refusal::Scope);
        }
        self.commands.iter().try_for_each(|(id, revision)| {
            valid(id)?;
            if revision.trim().is_empty() {
                Err(Refusal::Scope)
            } else {
                Ok(())
            }
        })
    }

    fn same_request(&self, other: &Self) -> bool {
        self.request == other.request
            && self.pin == other.pin
            && self.scope == other.scope
            && self.commands == other.commands
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct MergeReceipt {
    original: OriginalEvidence,
    candidate: Member,
    target: String,
    base: String,
    commit: String,
    attempt: Option<Attempt>,
}

impl MergeReceipt {
    fn validate(&self) -> Result<(), Refusal> {
        valid(&self.original)?;
        self.candidate.validate()?;
        if self.original.source.subject.kind != "E201"
            || !target(&self.target)
            || !git_oid(&self.base)
            || !git_oid(&self.commit)
        {
            return Err(Refusal::Scope);
        }
        if let Some(attempt) = &self.attempt {
            attempt.validate()?;
        }
        Ok(())
    }
}

fn target(value: &str) -> bool {
    value.starts_with("refs/heads/")
        && value.len() > "refs/heads/".len()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/-._".contains(&byte))
        && !value.contains("..")
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
enum ResourceCustody {
    Owned(OriginalEvidence),
    Transferred(OriginalEvidence),
    Settled(OriginalEvidence),
}

type Inventory = QualifiedMap<ResourceCustody>;

fn inventory_matches(
    expected: &BTreeSet<QualifiedRef>,
    actual: &Inventory,
) -> Result<bool, Refusal> {
    if !actual.keys().eq(expected.iter()) {
        return Err(Refusal::Unknown("complete owner inventory"));
    }
    actual.iter().try_for_each(|(id, disposition)| {
        valid(id)?;
        match disposition {
            ResourceCustody::Owned(original)
            | ResourceCustody::Transferred(original)
            | ResourceCustody::Settled(original) => valid(original),
        }
    })?;
    Ok(actual
        .values()
        .all(|record| !matches!(record, ResourceCustody::Owned(_))))
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RequestKind {
    ApproveMemberDesign,
    ReturnMember,
    CancelOriginalTest,
    ObtainReview,
    CorrectBatch,
    EvaluateNewVerification,
    QualifyChangedMemberRevision,
    RecordJointReview,
    RetainMemberMergeDuty,
    AccountCancelledMember,
    ReconcileBatchHoldRelease,
    RetainChildCustody,
    ReadOriginalChildInventory,
    RetainOwnedResource,
    ReadOriginalArtifactCustody,
    RetainOriginalEffectOrWake,
    ReadQualifiedCapacity,
    ReadOverdueSettlementOwner,
    OpenSuccessorCase,
    CancelOriginalCombinedTest,
    AccountReturnedGroupMember,
    QualifyNextOrderedMerge,
    DissolveFailedGroup,
    QualifyNewCombinedTest,
    ReconcileOriginalMerge,
    ObserveOriginalDelivery,
    RecordExternalMergeDivergence,
    RepinGroupTest,
    RevokeOriginalAuthorization,
    ReadMissingDelivery,
    CompleteClosure,
    ReconcileOriginalClose,
    RecordPrematureTrackerClose,
    ClosureDue,
}

impl RequestKind {
    pub(super) fn settlement(&self) -> bool {
        !matches!(
            self,
            Self::ApproveMemberDesign
                | Self::ObtainReview
                | Self::CorrectBatch
                | Self::EvaluateNewVerification
                | Self::OpenSuccessorCase
                | Self::QualifyNextOrderedMerge
                | Self::QualifyNewCombinedTest
                | Self::RepinGroupTest
        )
    }

    pub(super) fn owner(&self) -> &'static str {
        match self {
            Self::ApproveMemberDesign => "Declaration",
            Self::ReturnMember
            | Self::CorrectBatch
            | Self::QualifyChangedMemberRevision
            | Self::AccountCancelledMember
            | Self::OpenSuccessorCase
            | Self::RecordExternalMergeDivergence => "Case",
            Self::CancelOriginalTest
            | Self::EvaluateNewVerification
            | Self::CancelOriginalCombinedTest
            | Self::QualifyNewCombinedTest => "Build",
            Self::ObtainReview | Self::RecordJointReview => "Review",
            Self::RevokeOriginalAuthorization
            | Self::RetainMemberMergeDuty
            | Self::ReconcileBatchHoldRelease
            | Self::RetainOriginalEffectOrWake
            | Self::ReadOverdueSettlementOwner => "Custody",
            Self::RetainChildCustody | Self::ReadOriginalChildInventory => "Runtime",
            Self::RetainOwnedResource | Self::ReadOriginalArtifactCustody => "Resource",
            Self::ReadQualifiedCapacity => "Capacity",
            Self::AccountReturnedGroupMember => "Batch",
            Self::QualifyNextOrderedMerge => "Merge",
            Self::DissolveFailedGroup | Self::RepinGroupTest => "Landing",
            Self::ReconcileOriginalMerge | Self::ReconcileOriginalClose => "Reconciliation",
            Self::ObserveOriginalDelivery | Self::ReadMissingDelivery | Self::CompleteClosure => {
                "Delivery"
            }
            Self::RecordPrematureTrackerClose => "Tracker",
            Self::ClosureDue => "Obligation",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum Effect {
    Request {
        operation: RequestKind,
        subject: QualifiedRef,
    },
    Publish {
        event: String,
        subject: QualifiedRef,
    },
    Invoke {
        attempt: Box<Attempt>,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
enum State {
    Batch(Box<batch::State>),
    Landing(Box<landing::State>),
    Merge(Box<merge::State>),
    MergeClock(Box<merge::ClockProjection>),
    Closure(Box<closure::State>),
    Release(Box<release::State>),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    input: Input,
    next: State,
    phase: String,
    row: String,
    evidence: Vec<Original>,
    effects: Vec<Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pend: Option<effect::PendingReceipt>,
}

impl Record {
    #[implements("FR-1690-AC-3", "FR-1692-AC-2")]
    pub(super) fn settled_attempt(&self, admission: &Self, without_spend: bool) -> bool {
        if self.input.scope.subject != admission.input.scope.subject
            || !self.same_record_subject(admission)
        {
            return false;
        }
        let Some(attempt) = admission.effects.iter().find_map(|effect| match effect {
            Effect::Invoke { attempt } => Some(attempt.as_ref()),
            _ => None,
        }) else {
            return false;
        };
        match &self.input.data {
            Data::Merge(data) => {
                merge::settled_attempt(data, attempt, without_spend && self.row == "M47-T156")
            }
            Data::Closure(data) => closure::settled_attempt(data, &attempt.attempt),
            _ => false,
        }
    }

    pub(super) fn input(&self) -> &Input {
        &self.input
    }

    pub(super) fn same_subject(&self, input: &Input) -> bool {
        self.input.scope.machine == input.scope.machine
            && self.input.scope.subject.subject == input.scope.subject.subject
            && match (&self.input.data, &input.data) {
                (Data::MergeClock(old), Data::MergeClock(new)) => old.slot() == new.slot(),
                (Data::Release(_), Data::Release(_)) | (Data::Closure(_), Data::Closure(_)) => {
                    self.input.scope.subject.revision == input.scope.subject.revision
                }
                _ => true,
            }
    }

    pub(super) fn same_occurrence(&self, input: &Input) -> bool {
        self.same_subject(input) && self.input.occurrence.source == input.occurrence.source
    }

    fn revision(&self) -> Result<u64, Refusal> {
        self.input
            .scope
            .revision
            .checked_add(1)
            .ok_or(Refusal::Stale)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Model,
    Scope,
    Stale,
    Conflict,
    Unknown(&'static str),
    NoTransition,
    Reconcile(&'static str),
    MissingRuntime,
}

impl Refusal {
    pub(super) fn hold(self) -> Hold {
        match self {
            Refusal::Model => Hold::Unverified("pinned delivery model"),
            Refusal::Stale => Hold::Stale,
            Refusal::Conflict => Hold::Conflict,
            Refusal::Scope => Hold::Refused("delivery input scope"),
            Refusal::Unknown(owner) => Hold::Unverified(owner),
            Refusal::Reconcile(owner) => Hold::Unverified(owner),
            Refusal::MissingRuntime => Hold::Unverified("native protected effect boundary"),
            Refusal::NoTransition => Hold::Refused("delivery transition does not apply"),
        }
    }
}

struct Step {
    next: State,
    effects: Vec<Effect>,
}

fn request(operation: RequestKind, subject: &QualifiedRef) -> Effect {
    Effect::Request {
        operation,
        subject: subject.clone(),
    }
}

fn publish(event: &str, subject: &QualifiedRef) -> Effect {
    Effect::Publish {
        event: event.into(),
        subject: subject.clone(),
    }
}

/// Match only the pinned trigger, actor, state and qualified semantic guard. Unknown and
/// contradictory branches select no action.
#[implements(
    "FR-1688-AC-4",
    "FR-1689-AC-4",
    "FR-1690-AC-1",
    "FR-1691-AC-4",
    "FR-1692-AC-4"
)]
fn transition(
    prior: Option<&Record>,
    input: &Input,
    evidence: Vec<Original>,
) -> Result<Record, Refusal> {
    valid(&input.scope.subject)?;
    valid(&input.occurrence)?;
    if input.scope.machine != input.data.machine() || !input.matches_event() {
        return Err(Refusal::Scope);
    }
    let model = model::get(input.scope.machine)?;
    let (row, phase, step) = match prior {
        None => {
            if input.scope.revision != 0 {
                return Err(Refusal::Stale);
            }
            let step = founding(input)?;
            let (row, phase) = match &input.data {
                Data::Closure(data) => closure::founding_row(data).ok_or(Refusal::Model)?,
                _ => ("admit", model.initial.as_str()),
            };
            (row.to_owned(), phase.to_owned(), step)
        }
        Some(record) => {
            if !record.same_subject(input) || record.revision()? != input.scope.revision {
                return Err(Refusal::Stale);
            }
            if let Some((row, step)) = supplemental(record, input)? {
                (row.to_owned(), record.phase.clone(), step)
            } else {
                select_pinned(model, record, input)?
            }
        }
    };
    Ok(Record {
        input: input.clone(),
        next: step.next,
        phase,
        row,
        evidence,
        effects: step.effects,
        pend: None,
    })
}

fn select_pinned(
    model: &model::Model,
    record: &Record,
    input: &Input,
) -> Result<(String, String, Step), Refusal> {
    let mut selected = None;
    let mut unknown = None;
    for row in model.rows.iter().filter(|row| {
        row.from == record.phase
            && row.binding.event == input.event
            && row.binding.actor == input.actor
    }) {
        match apply(record, input, &row.binding.operation) {
            Ok(Some(step)) if selected.is_none() => selected = Some((row, step)),
            Ok(Some(_)) => return Err(Refusal::Conflict),
            Ok(None) => {}
            Err(Refusal::Unknown(owner)) => {
                unknown = Some(match row.unknown {
                    MachineUnknownDisposition::Reconcile => Refusal::Reconcile(owner),
                    MachineUnknownDisposition::Refuse => Refusal::Scope,
                    MachineUnknownDisposition::WaitForEvidence => Refusal::Unknown(owner),
                });
            }
            Err(error) => return Err(error),
        }
    }
    let (row, step) = selected.ok_or_else(|| unknown.unwrap_or(Refusal::NoTransition))?;
    let invocation_count = step
        .effects
        .iter()
        .filter(|effect| matches!(effect, Effect::Invoke { .. }))
        .count();
    let declared_invocation = match row.binding.permitted_effects.as_slice() {
        [] => 0,
        [effect]
            if (input.scope.machine == Machine::Merge
                && effect == "ix://agent-ix/ix-board/M47-ConditionalMergeEffect")
                || (input.scope.machine == Machine::Closure
                    && effect == "ix://agent-ix/ix-board/M48-LinearClose") =>
        {
            1
        }
        _ => return Err(Refusal::Model),
    };
    if row.guard.is_empty() || invocation_count != declared_invocation {
        return Err(Refusal::Model);
    }
    Ok((row.binding.id.clone(), row.to.clone(), step))
}

fn supplemental(record: &Record, input: &Input) -> Result<Option<(&'static str, Step)>, Refusal> {
    match &input.data {
        Data::Batch(data) => batch::pending_release(record, input, data)
            .map(|step| step.map(|step| ("M43-T42", step))),
        Data::Release(data) => release::reopen_after_release(record, input, data)
            .map(|step| step.map(|step| ("M49-T21", step))),
        _ => Ok(None),
    }
}

fn founding(input: &Input) -> Result<Step, Refusal> {
    match &input.data {
        Data::Batch(data) => batch::found(input, data),
        Data::Landing(data) => landing::found(input, data),
        Data::Merge(data) => merge::found(input, data),
        Data::MergeClock(data) => merge::found_clock(input, data),
        Data::Closure(data) => closure::found(input, data),
        Data::Release(data) => release::found(input, data),
    }
}

fn apply(prior: &Record, input: &Input, operation: &str) -> Result<Option<Step>, Refusal> {
    match (&prior.next, &input.data) {
        (State::Batch(state), Data::Batch(data)) => {
            batch::apply(prior, state, input, data, operation)
        }
        (State::Landing(state), Data::Landing(data)) => {
            landing::apply(state, input, data, operation)
        }
        (State::Merge(state), Data::Merge(data)) => merge::apply(state, input, data, operation),
        (State::MergeClock(state), Data::MergeClock(data)) => {
            merge::apply_clock(state, input, data, operation)
        }
        (State::Closure(state), Data::Closure(data)) => {
            closure::apply(state, input, data, operation)
        }
        (State::Release(state), Data::Release(data)) => {
            release::apply(state, input, data, operation)
        }
        _ => Err(Refusal::Scope),
    }
}

impl Input {
    /// Classify original custody dispositions that M03 permits during intake closure.
    pub(super) fn settlement(&self) -> bool {
        match &self.data {
            Data::Batch(data) => matches!(
                data.as_ref(),
                batch::Input::Merge { .. }
                    | batch::Input::Terminal { .. }
                    | batch::Input::Cancel { .. }
            ),
            Data::Landing(data) => matches!(
                data.as_ref(),
                landing::Input::Merged(_)
                    | landing::Input::Account { .. }
                    | landing::Input::NotApplied { .. }
                    | landing::Input::Uncertain(_)
                    | landing::Input::ProjectDissolution(_)
                    | landing::Input::ProjectTerminal(_)
            ),
            Data::Merge(data) => matches!(
                data.as_ref(),
                merge::Input::Dispatched(_)
                    | merge::Input::Merged(_)
                    | merge::Input::Outside { .. }
                    | merge::Input::Refused { .. }
                    | merge::Input::Recovered { .. }
                    | merge::Input::Uncertain(_)
                    | merge::Input::RefMoved { .. }
                    | merge::Input::Withdraw { .. }
                    | merge::Input::Fence { .. }
                    | merge::Input::Lapse { .. }
            ),
            Data::MergeClock(_) => false,
            Data::Closure(data) => matches!(
                data.as_ref(),
                closure::Input::Dispatched(_)
                    | closure::Input::ProviderClosed(_)
                    | closure::Input::Uncertain { .. }
                    | closure::Input::NoEffect { .. }
                    | closure::Input::Recovered { .. }
                    | closure::Input::EarlyClosed(_)
                    | closure::Input::AcceptEarly(_)
                    | closure::Input::Deadline { .. }
            ),
            Data::Release(data) => !matches!(
                data.as_ref(),
                release::Input::Adopt(_) | release::Input::Proposed(_)
            ),
        }
    }

    pub(in crate::plan::authority) fn scope_machine(&self) -> Machine {
        self.scope.machine
    }

    pub(in crate::plan::authority) fn case_matches(&self, case: &str, ticket: &str) -> bool {
        self.scope.subject.subject.issued_id == case
            && match &self.data {
                Data::Closure(data) => closure::ticket(data, ticket),
                _ => false,
            }
    }
    pub(super) fn owners(&self) -> Vec<&'static str> {
        match &self.data {
            Data::Batch(data) => batch::owners(data),
            Data::Landing(data) => landing::owners(data),
            Data::Merge(data) => merge::owners(data),
            Data::MergeClock(data) => merge::clock_owners(data),
            Data::Closure(data) => closure::owners(data),
            Data::Release(data) => release::owners(data),
        }
    }
}

pub(super) fn prepare(
    journal: &mut journal::Journal<'_>,
    operation: &Original,
    records: &[Record],
    input: Input,
) -> Result<Option<Record>, Hold> {
    if replay(records, &input)?.is_some() {
        return Ok(None);
    }
    if journal.phase != "Active"
        && !(matches!(journal.phase, "Paused" | "Completing") && input.settlement())
    {
        return Err(Hold::Refused("M03 delivery intake closed"));
    }
    let evidence = current_owners(journal, operation, &input)?;
    let prior = records
        .iter()
        .rev()
        .find(|record| record.same_subject(&input));
    check_governing_membership(journal, operation, &input)?;
    if let Data::Batch(data) = &input.data {
        batch::verify_landing_admission(journal, operation, &input, data)?;
    }
    if let Data::Merge(data) = &input.data {
        if let Some(cut) = merge::input_cut(data) {
            merge::qualify_cut(
                journal,
                &(operation, &input),
                cut,
                merge::input_attempt(data),
            )?;
        }
        if let Some(Record {
            next: State::Merge(state),
            ..
        }) = prior
        {
            merge::qualify_reservation(journal, &(operation, &input), state, data)?;
        }
    }
    if let Data::Release(data) = &input.data {
        release::qualify_current(journal, operation, &input, data, prior)?;
    }
    batch::exclusive(records, &input, prior)?;
    landing::exclusive(records, &input, prior)?;
    merge::exclusive(records, &input, prior)?;
    let record = transition(prior, &input, evidence).map_err(Refusal::hold)?;
    Ok(Some(record))
}

fn replay<'a>(records: &'a [Record], input: &Input) -> Result<Option<&'a Record>, Hold> {
    records
        .iter()
        .find(|record| record.same_occurrence(input))
        .map(|record| {
            if &record.input != input {
                return Err(Hold::Conflict);
            }
            Ok(record)
        })
        .transpose()
}

/// Collect the exact independently compared owner originals for the next durable movement.
pub(super) fn current_owners(
    journal: &mut journal::Journal<'_>,
    operation: &Original,
    input: &Input,
) -> Result<Vec<Original>, Hold> {
    input
        .owners()
        .into_iter()
        .map(|owner| {
            super::coordination::ingress::require_delivery(journal, owner, &(operation, input))
        })
        .collect()
}

/// Original Board event emitted in the same compare as its delivery decision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Publication {
    event: String,
    occurrence: String,
    subject: QualifiedRef,
    source_operation: Original,
    source_input: OriginalEvidence,
    owner_revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    request: Option<OwnerRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    capacity: Option<release::CapacityProjection>,
}

/// Recoverable owner input. Its predecessor identifies the exact earlier custody and pins.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OwnerRequest {
    pub(super) id: Original,
    pub(super) kind: RequestKind,
    pub(super) subject: QualifiedRef,
    pub(super) decision: Original,
    pub(super) predecessor: Option<Original>,
    pub(super) input: Input,
}

/// Original acknowledgement from the independently addressed owner.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OwnerReceipt {
    pub(super) request: OwnerRequest,
    pub(super) original: OriginalEvidence,
}

impl crate::factory::event::Fields for Publication {
    const FIELDS: &'static [&'static str] = &[
        "event",
        "occurrence",
        "subject",
        "source_operation",
        "source_input",
        "owner_revision",
        "request",
        "capacity",
    ];
}

impl Publication {
    pub(super) fn candidate(
        mut self,
        program: &str,
        revision: u64,
    ) -> Result<crate::factory::stream::Candidate, Hold> {
        use crate::factory::{
            event::{NewEvent, Payload},
            log::candidate,
            model::{ProgramId, Subject, Timestamp},
        };
        self.owner_revision = revision;
        let now = Timestamp::from_millis(crate::work_scope::now_ms()).map_err(|_| Hold::Stale)?;
        let subject = ProgramId::new(program).map_err(|_| Hold::Stale)?;
        let occurrence = self.occurrence.clone();
        let input = NewEvent::exact(
            &occurrence,
            now,
            Subject::Program(subject),
            Payload::PlanDeliveryRecorded(Box::new(self)),
        )
        .map_err(|_| Hold::Conflict)?;
        candidate(&input, now).map_err(|_| Hold::Conflict)
    }
}

impl Record {
    pub(super) fn qualify_dispatch_cut(
        &self,
        journal: &mut journal::Journal<'_>,
        request: &effect::Dispatch,
    ) -> Result<(), Hold> {
        if let Data::Merge(data) = &self.input.data
            && let Some(cut) = merge::input_cut(data)
        {
            merge::qualify_cut(journal, request, cut, merge::input_attempt(data))?;
        }
        Ok(())
    }

    pub(super) fn replace_evidence(&mut self, evidence: Vec<Original>) {
        self.evidence = evidence;
    }

    pub(super) fn attach_pend(&mut self, receipt: effect::PendingReceipt) {
        self.pend = Some(receipt);
    }

    pub(super) fn publications(&self, operation: &Original) -> Result<Vec<Publication>, Hold> {
        self.publications_with_custody(operation, None)
    }

    /// Publish the durable owner request next to the Board transition under the same compare.
    pub(super) fn publications_with_custody(
        &self,
        operation: &Original,
        predecessor: Option<&Original>,
    ) -> Result<Vec<Publication>, Hold> {
        self.effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Publish { event, subject } => Some((event.as_str(), subject, None)),
                Effect::Request {
                    operation: kind,
                    subject,
                } => Some(("owner_request", subject, Some(kind))),
                Effect::Invoke { .. } => None,
            })
            .map(|(event, subject, kind)| {
                let key = if let Some(kind) = kind {
                    journal::digest(&(operation, kind, subject))?
                } else {
                    journal::digest(&(operation, event, subject))?
                };
                Ok(Publication {
                    event: event.to_owned(),
                    occurrence: format!("delivery:{key}"),
                    subject: subject.clone(),
                    source_operation: operation.clone(),
                    source_input: self.input.occurrence.clone(),
                    owner_revision: 0,
                    request: kind.map(|kind| OwnerRequest {
                        id: Original {
                            issuer: "Board-delivery-request".into(),
                            id: key,
                        },
                        kind: kind.clone(),
                        subject: subject.clone(),
                        decision: operation.clone(),
                        predecessor: predecessor.cloned(),
                        input: self.input.clone(),
                    }),
                    capacity: match (&self.next, event) {
                        (State::Release(state), "E208") => release::capacity_projection(state),
                        _ => None,
                    },
                })
            })
            .collect()
    }

    pub(super) fn owner_request(
        &self,
        operation: &Original,
        predecessor: Option<&Original>,
        id: &Original,
    ) -> Result<Option<OwnerRequest>, Hold> {
        Ok(self
            .publications_with_custody(operation, predecessor)?
            .into_iter()
            .filter_map(|publication| publication.request)
            .find(|request| &request.id == id))
    }
}

impl Record {
    pub(super) fn matches_tracker_case(&self, case: &str, ticket: &str) -> bool {
        self.input.scope.subject.subject.issued_id == case
            && matches!(&self.next, State::Closure(state) if closure::state_ticket(state, ticket))
    }
}

#[implements(
    "FR-1688-AC-4",
    "FR-1689-AC-4",
    "FR-1690-AC-2",
    "FR-1691-AC-2",
    "FR-1692-AC-2"
)]
pub(crate) fn advance(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &crate::program_registry::ProgramDefinition,
    revision: Option<u64>,
    original: &str,
    machines: &[Machine],
    tracker_case: Option<(&str, &str)>,
) -> Result<u64, Hold> {
    advance_with_ports(
        store,
        program,
        revision,
        original,
        machines,
        tracker_case,
        &mut effect::Unavailable,
    )
}

/// Drive a Board delivery command over its compared store and scoped native ports.
pub(super) fn advance_with_ports(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &crate::program_registry::ProgramDefinition,
    revision: Option<u64>,
    original: &str,
    machines: &[Machine],
    tracker_case: Option<(&str, &str)>,
    ports: &mut (impl effect::PermissionOwner + effect::NativeExecutor),
) -> Result<u64, Hold> {
    if revision.is_some_and(|expected| expected != program.revision()) {
        return Err(Hold::Stale);
    }
    let mut journal = journal::Journal::recover(store, program)?;
    super::coordination::ingress::delivery_with(
        &mut journal,
        original,
        machines,
        tracker_case,
        ports,
    )?;
    Ok(journal.program.revision())
}

/// An ordered map with issuer-qualified keys. Encode pairs so JSON never flattens authority
/// coordinates into an unchecked string key.
#[derive(Clone, Debug, Eq, PartialEq)]
struct QualifiedMap<V>(BTreeMap<QualifiedRef, V>);

impl<V> Default for QualifiedMap<V> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<V> std::ops::Deref for QualifiedMap<V> {
    type Target = BTreeMap<QualifiedRef, V>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<V> std::ops::DerefMut for QualifiedMap<V> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<'a, V> IntoIterator for &'a QualifiedMap<V> {
    type Item = (&'a QualifiedRef, &'a V);
    type IntoIter = std::collections::btree_map::Iter<'a, QualifiedRef, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<V, const N: usize> From<[(QualifiedRef, V); N]> for QualifiedMap<V> {
    fn from(items: [(QualifiedRef, V); N]) -> Self {
        Self(items.into())
    }
}

impl<V: Serialize> Serialize for QualifiedMap<V> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(&self.0)
    }
}

impl<'de, V: Deserialize<'de>> Deserialize<'de> for QualifiedMap<V> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pairs = Vec::<(QualifiedRef, V)>::deserialize(deserializer)?;
        let mut entries = BTreeMap::new();
        for (key, value) in pairs {
            if entries.insert(key, value).is_some() {
                return Err(serde::de::Error::custom("duplicate qualified coordinate"));
            }
        }
        Ok(Self(entries))
    }
}

impl Record {
    pub(super) fn same_record_subject(&self, other: &Self) -> bool {
        self.same_subject(other.input())
    }

    pub(super) fn verify_effect_owner(&self, latest: &[&Record]) -> Result<(), Hold> {
        if let State::Merge(state) = &self.next
            && let Some((group, member, target, attempt)) = merge::group_custody(state)
        {
            let current =
                current_landing(latest, &group.membership.subject).map(|record| &record.next);
            if !matches!(current, Some(State::Landing(state)) if landing::holds_member(state, group, member, target, attempt, true))
            {
                return Err(Hold::Unverified("M44 original landing slot"));
            }
        }
        Ok(())
    }

    /// Bind reservation and first admission to the current tested M44 pin.
    #[implements("FR-1689-AC-2", "FR-1690-AC-2")]
    pub(super) fn qualify_group(&self, latest: &[&Record]) -> Result<Option<Record>, Hold> {
        if !matches!(self.row.as_str(), "M47-T013" | "M47-T016") {
            return Ok(None);
        }
        let State::Merge(state) = &self.next else {
            return Ok(None);
        };
        let Some((group, member, target, attempt)) = merge::group_custody(state) else {
            return Ok(None);
        };
        let current = current_landing(latest, &group.membership.subject)
            .ok_or(Hold::Unverified("M44 tested landing pin"))?;
        if !matches!(&current.next, State::Landing(state) if landing::holds_member(state, group, member, target, attempt, false))
        {
            return Err(Hold::Unverified("M44 tested landing pin"));
        }
        if self.row == "M47-T016" {
            return landing::admit_merge(current, &self.input, attempt).map_err(Refusal::hold);
        }
        Ok(None)
    }

    fn provider_arguments(&self, decision: &Original) -> Option<serde_json::Value> {
        let arguments = match &self.next {
            State::Merge(state) => merge::provider_arguments(state, decision),
            State::Closure(state) => closure::provider_arguments(state),
            _ => None,
        }?;
        Some(serde_json::json!({
            "original": self.input.occurrence,
            "decision": self.input.scope,
            "row": self.row,
            "arguments": arguments,
        }))
    }

    fn provider(&self) -> Option<&QualifiedRef> {
        match &self.next {
            State::Merge(state) => Some(merge::provider(state)),
            State::Closure(state) => Some(closure::provider(state)),
            _ => None,
        }
    }

    fn effect_scope(&self) -> Option<(&SubjectRevision, u64)> {
        match &self.next {
            State::Merge(state) => merge::effect_scope(state),
            State::Closure(state) => closure::effect_scope(state),
            _ => None,
        }
    }
}

fn current_landing<'a>(latest: &[&'a Record], subject: &QualifiedRef) -> Option<&'a Record> {
    latest.iter().rev().copied().find(|record| {
        &record.input.scope.subject.subject == subject
            && record.input.scope.machine == Machine::Landing
    })
}

pub(super) fn verify_current_closure(
    input: &Input,
    originals: &[(&Original, &Record)],
) -> Result<(), Hold> {
    let Data::Release(data) = &input.data else {
        return Ok(());
    };
    let Some(State::Release(prior)) = originals
        .iter()
        .rev()
        .find(|(_, record)| record.same_subject(input))
        .map(|(_, record)| &record.next)
    else {
        return Ok(());
    };
    let Some((member, ticket, tracker, closed)) = release::tracker_basis(prior, data) else {
        return Ok(());
    };
    let candidate = originals.iter().rev().find(|(_, record)| {
        record.input.scope.machine == Machine::Closure
            && record.input.scope.subject.subject == member.case
    });
    let Some((
        operation,
        record @ Record {
            next: State::Closure(closure),
            ..
        },
    )) = candidate
    else {
        return Err(Hold::Unverified("M48 current tracker disposition"));
    };
    if record.phase != "Closed" || !closure::matches_closed(closure, ticket, tracker) {
        return Err(Hold::Unverified("M48 current tracker disposition"));
    }
    let exact = record.publications(operation)?.iter().any(|publication| {
        publication.event == "M48-ClosureFinalized"
            && closed.source.subject.issued_id == format!("plan:{}", publication.occurrence)
    });
    if !exact {
        return Err(Hold::Unverified("M48 original closure publication"));
    }
    Ok(())
}

impl Input {
    fn matches_event(&self) -> bool {
        match &self.data {
            Data::Release(data) if matches!(data.as_ref(), release::Input::Adopt(_)) => {
                self.event == "ix://agent-ix/ix-board/E075"
                    && release::adoption_issued(&self.occurrence)
            }
            _ => {
                self.event.rsplit('/').next() == Some(self.occurrence.source.subject.kind.as_str())
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct MembershipRead {
    plan: SubjectRevision,
    declaration: String,
    ordered: Vec<(SubjectRevision, u64, Original)>,
}

#[implements("FR-1688-AC-1", "FR-1689-AC-1")]
fn check_governing_membership(
    journal: &mut journal::Journal<'_>,
    operation: &Original,
    input: &Input,
) -> Result<(), Hold> {
    let Some(expected) = membership_read(journal, input)? else {
        return Ok(());
    };
    let subject = &(operation, input);
    let selection: MembershipRead =
        super::coordination::ingress::attestation(journal, "Planner", subject)?;
    let owner = if input.scope.machine == Machine::Batch {
        "Declaration"
    } else {
        "Batch"
    };
    let governing: MembershipRead =
        super::coordination::ingress::attestation(journal, owner, subject)?;
    if selection != expected || governing != expected {
        return Err(Hold::Unverified("complete ordered delivery membership"));
    }
    Ok(())
}

fn membership_read(
    journal: &journal::Journal<'_>,
    input: &Input,
) -> Result<Option<MembershipRead>, Hold> {
    let formation = match &input.data {
        Data::Batch(data) => batch::formation(data),
        Data::Landing(data) => landing::formation(data),
        _ => None,
    };
    let Some((pin, members, declaration)) = formation else {
        return Ok(None);
    };
    let id = journal
        .program
        .scope()
        .originals
        .as_ref()
        .ok_or(Hold::Unverified("current M04 E029"))?;
    if pin.subject.issuer != "M04" || pin.subject.issued_id != id.governing_id() {
        return Err(Hold::Stale);
    }
    let commit = Original {
        issuer: "M04".into(),
        id: id.governing_id().into(),
    };
    let mut ordered = Vec::with_capacity(members.len());
    for member in members {
        let ticket = &member.case.subject.issued_id;
        let revision = member
            .case
            .revision
            .parse::<u64>()
            .map_err(|_| Hold::Stale)?;
        let qualified = journal.rows.iter().find_map(|row| match &row.fact {
            journal::Fact::Plan(record) if row.stage == "E029" => {
                record.member(&commit, ticket).filter(|(case, _)| {
                    case.program == journal.program.name() && case.revision == revision
                })
            }
            _ => None,
        });
        let (case, verification) =
            qualified.ok_or(Hold::Unverified("current M04 case membership"))?;
        ordered.push((member.case.clone(), case.epoch, verification.clone()));
    }
    Ok(Some(MembershipRead {
        plan: pin.clone(),
        declaration,
        ordered,
    }))
}
