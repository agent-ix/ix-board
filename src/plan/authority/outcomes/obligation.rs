// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! M68 recurring instances and common obligation transitions.

use ix_factory_contracts::{
    Validate,
    identity::SubjectRevision,
    machine::{
        forecast::ClockInstant,
        obligation::{DutyDefinition, Principal},
    },
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Hold, feature, one_shot};
pub(super) use ix_factory_contracts::machine::obligation::Request;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Phase {
    Scheduled,
    Due,
    Assigned,
    InProgress,
    Waiting,
    Submitted,
    Accepted,
    Closed,
    Overdue,
    Waived,
}
impl Phase {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Scheduled => "Scheduled",
            Self::Due => "Due",
            Self::Assigned => "Assigned",
            Self::InProgress => "InProgress",
            Self::Waiting => "Waiting",
            Self::Submitted => "Submitted",
            Self::Accepted => "Accepted",
            Self::Closed => "Closed",
            Self::Overdue => "Overdue",
            Self::Waived => "Waived",
        }
    }
    pub(super) fn terminal(self) -> bool {
        matches!(self, Self::Closed | Self::Waived)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Timing {
    Interval {
        milliseconds: u64,
    },
    At {
        minutes: Vec<u16>,
        offset_minutes: i16,
        window_ms: u64,
    },
}
impl Timing {
    fn valid(&self) -> bool {
        match self {
            Self::Interval { milliseconds } => {
                *milliseconds != 0 && i64::try_from(*milliseconds).is_ok()
            }
            Self::At {
                minutes,
                offset_minutes,
                window_ms,
            } => {
                *window_ms != 0
                    && *window_ms <= 86_400_000
                    && (-720..=840).contains(offset_minutes)
                    && !minutes.is_empty()
                    && minutes.iter().all(|minute| *minute < 1440)
                    && minutes.windows(2).all(|pair| pair[0] < pair[1])
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Missed {
    Carry,
    Lapse,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Declaration {
    pub(super) original: SubjectRevision,
    pub(super) definition: DutyDefinition,
    pub(super) timing: Timing,
    pub(super) missed: Missed,
    pub(super) enabled: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Period {
    pub(super) identity: SubjectRevision,
    pub(super) job: SubjectRevision,
    pub(super) start: ClockInstant,
    pub(super) deadline: ClockInstant,
    pub(super) clock: SubjectRevision,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) feature_check: Option<Box<FeatureCheck>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FeatureCheck {
    pub(super) request: SubjectRevision,
    pub(super) delivered: SubjectRevision,
    pub(super) criteria: Vec<SubjectRevision>,
    pub(super) policy: SubjectRevision,
}

/// The declaration owner names the exact current successor or proves retirement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Recurrence {
    Next {
        declaration: SubjectRevision,
        period: Box<Period>,
    },
    Disabled {
        original: SubjectRevision,
        replacement: Box<Declaration>,
    },
}
impl FeatureCheck {
    pub(super) fn matches(&self, timer: &feature::Timer) -> bool {
        self.request == timer.binding.request
            && self.delivered == timer.binding.delivered
            && self.policy == timer.policy
            && self.criteria == timer.criteria
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Mode {
    Recurring {
        declaration: Declaration,
        period: Period,
    },
    OneShot(Box<Request>),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Submission {
    pub(super) by: Principal,
    pub(super) artifact: SubjectRevision,
    pub(super) owner_outcome: SubjectRevision,
    pub(super) done: ClockInstant,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Acceptance {
    pub(super) receiver: SubjectRevision,
    pub(super) submission: SubjectRevision,
    pub(super) receipt: SubjectRevision,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Waiver {
    pub(super) authority: SubjectRevision,
    pub(super) original: SubjectRevision,
    pub(super) custody: Option<SubjectRevision>,
    pub(super) reason: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Duty {
    pub(super) mode: Mode,
    pub(super) phase: Phase,
    pub(super) admission: Option<SubjectRevision>,
    pub(super) principal: Option<Principal>,
    pub(super) assignment: Option<SubjectRevision>,
    pub(super) wait: Option<SubjectRevision>,
    pub(super) submission: Option<Submission>,
    pub(super) acceptance: Option<Acceptance>,
    pub(super) waiver: Option<Waiver>,
    pub(super) miss: Option<SubjectRevision>,
    pub(super) dispatch: Option<SubjectRevision>,
    pub(super) terminal: Option<SubjectRevision>,
    pub(super) assessment: Option<SubjectRevision>,
}
impl Duty {
    pub(super) fn new(mode: Mode, phase: Phase) -> Self {
        Self {
            mode,
            phase,
            admission: None,
            principal: None,
            assignment: None,
            wait: None,
            submission: None,
            acceptance: None,
            waiver: None,
            miss: None,
            dispatch: None,
            terminal: None,
            assessment: None,
        }
    }

    pub(super) fn definition(&self) -> &DutyDefinition {
        match &self.mode {
            Mode::Recurring { declaration, .. } => &declaration.definition,
            Mode::OneShot(request) => &request.definition,
        }
    }

    pub(super) fn deadline(&self) -> &ClockInstant {
        match &self.mode {
            Mode::Recurring { period, .. } => &period.deadline,
            Mode::OneShot(request) => &request.deadline,
        }
    }

    fn owner(&self, actor: &Principal) -> bool {
        self.principal.as_ref() == Some(actor)
    }

    pub(super) fn original_request(&self) -> Option<&Request> {
        match &self.mode {
            Mode::OneShot(request) => Some(request),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Event {
    Declare {
        declaration: Box<Declaration>,
        period: Period,
    },
    StaleDeclaration,
    UnknownMissPolicy,
    Due {
        period: Period,
        at: ClockInstant,
    },
    Assign {
        principal: Principal,
        dispatch: Option<SubjectRevision>,
    },
    Unstaffed,
    Start {
        actor: Principal,
    },
    AssessmentStart {
        actor: Principal,
    },
    Wait {
        actor: Principal,
        wait: SubjectRevision,
        registered: SubjectRevision,
        entering: bool,
    },
    UnregisteredWait,
    Submit(Submission),
    SubmitAssessment(Submission),
    SubmitMissingArtifact,
    SubmitAssessmentMissingArtifact,
    Failed {
        actor: Principal,
        attempt: SubjectRevision,
    },
    Accept(Acceptance),
    UnverifiedAcceptance,
    Return {
        receiver: SubjectRevision,
        reason: String,
    },
    Close {
        custody: Option<SubjectRevision>,
        terminal: SubjectRevision,
    },
    Overdue {
        period: Period,
        at: ClockInstant,
        miss: SubjectRevision,
    },
    Lapse {
        successor: Period,
        terminal: SubjectRevision,
    },
    Waive(Waiver),
    Assessment(SubjectRevision),
    Retire {
        binding: Principal,
        proof: SubjectRevision,
        custody: SubjectRevision,
    },
    Cancelled {
        actor: Principal,
        attempt: SubjectRevision,
    },
    ReadOriginal(SubjectRevision),
    Late(SubjectRevision),
    OneShot(Box<one_shot::Event>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Effect {
    Assign(Principal),
    Miss(SubjectRevision),
    WithdrawMiss(SubjectRevision),
    Successor(SubjectRevision),
    BindExistingSuccessor(SubjectRevision),
    RetireClock(SubjectRevision),
    Settle(SubjectRevision),
    FinalNonAdmission(Box<Request>),
    Refused(&'static str),
    Late,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Step {
    pub(super) rule: &'static str,
    pub(super) state: Option<Duty>,
    pub(super) effects: Vec<Effect>,
}
pub(super) fn kept(rule: &'static str, effects: Vec<Effect>) -> Step {
    Step {
        rule,
        state: None,
        effects,
    }
}
pub(super) fn changed(rule: &'static str, state: Duty, effects: Vec<Effect>) -> Step {
    Step {
        rule,
        state: Some(state),
        effects,
    }
}

pub(super) fn declared(declaration: &Declaration, period: &Period) -> bool {
    declaration.enabled
        && declaration.original.validate().is_ok()
        && declaration.timing.valid()
        && definition_valid(&declaration.definition)
        && period.identity.validate().is_ok()
        && period.job.validate().is_ok()
        && period.clock.validate().is_ok()
        && period.start.domain == period.deadline.domain
        && period.start.domain.validate().is_ok()
        && period.start.milliseconds <= period.deadline.milliseconds
        && period.feature_check.as_ref().is_none_or(|check| {
            check.request.validate().is_ok()
                && check.delivered.validate().is_ok()
                && check.policy.validate().is_ok()
                && feature::unique(&check.criteria)
        })
}
pub(super) fn definition_valid(definition: &DutyDefinition) -> bool {
    [
        &definition.role,
        &definition.task,
        &definition.case,
        &definition.principal_profile,
        &definition.receiver,
        &definition.artifact,
    ]
    .into_iter()
    .all(|value| value.validate().is_ok())
}
fn timing_matches(period: &Period, requested: &Period, at: &ClockInstant, deadline: bool) -> bool {
    period == requested
        && at.domain == period.deadline.domain
        && at.milliseconds
            >= if deadline {
                period.deadline.milliseconds
            } else {
                period.start.milliseconds
            }
}

fn profile_valid(duty: &Duty, principal: &Principal) -> bool {
    let owner = &duty.definition().principal_profile.subject.issuer;
    match principal {
        Principal::Runtime {
            holder,
            session,
            assignment,
            binding,
        } => {
            duty.definition().principal_profile.subject.kind == "runtime_session"
                && holder.validate().is_ok()
                && owner == &session.subject.issuer
                && session.validate().is_ok()
                && assignment.validate().is_ok()
                && binding.validate().is_ok()
        }
        Principal::Service {
            holder,
            instance,
            autonomy,
        } => {
            duty.definition().principal_profile.subject.kind == "service_instance"
                && holder.validate().is_ok()
                && owner == &instance.subject.issuer
                && instance.validate().is_ok()
                && autonomy.validate().is_ok()
                && owner == &autonomy.subject.issuer
        }
    }
}

impl Duty {
    fn submit(&self, submission: &Submission) -> Result<Step, Hold> {
        let (row, missing, outside) = match self.phase {
            Phase::Assigned => ("M68_T11", "M68_T12", "M68_T13"),
            Phase::InProgress => ("M68_T10", "M68_T12", "M68_T13"),
            Phase::Overdue => ("M68_T20", "M68_T12", "M68_T13"),
            _ => return Err(Hold::Refused("duty cannot be submitted in this phase")),
        };
        if !self.owner(&submission.by) || !profile_valid(self, &submission.by) {
            return Err(Hold::Unverified("original duty principal"));
        }
        if submission.artifact.validate().is_err()
            || submission.owner_outcome.validate().is_err()
            || submission.artifact.subject.kind != self.definition().artifact.subject.kind
            || submission.artifact.subject.issuer != self.definition().artifact.subject.issuer
        {
            return Ok(kept(
                missing,
                vec![Effect::Refused("required declared artifact")],
            ));
        }
        if submission.done.domain != self.deadline().domain {
            return Err(Hold::Unverified("original submission time domain"));
        }
        if self.phase != Phase::Overdue
            && let Mode::Recurring {
                declaration,
                period,
            } = &self.mode
            && matches!(declaration.timing, Timing::At { .. })
            && !(period.start.milliseconds..=period.deadline.milliseconds)
                .contains(&submission.done.milliseconds)
        {
            return Ok(kept(
                outside,
                vec![Effect::Refused("original clock window")],
            ));
        }
        let mut next = self.clone();
        next.submission = Some(submission.clone());
        next.phase = Phase::Submitted;
        let effects = self
            .miss
            .iter()
            .cloned()
            .map(Effect::WithdrawMiss)
            .collect();
        Ok(changed(row, next, effects))
    }

    fn settlement(&self, terminal: &SubjectRevision) -> Vec<Effect> {
        let mut effects = Vec::new();
        match &self.mode {
            Mode::Recurring {
                declaration,
                period,
            } if declaration.enabled => effects.push(Effect::Successor(period.identity.clone())),
            Mode::OneShot(request) => {
                effects.push(Effect::Settle(terminal.clone()));
                effects.push(Effect::RetireClock(request.clock.clone()));
            }
            Mode::Recurring { .. } => {}
        }
        effects
    }
}

#[implements("FR-1700-AC-1", "FR-1700-AC-2", "FR-1700-AC-4")]
pub(super) fn transition(
    previous: Option<&Duty>,
    event: &Event,
    original: &SubjectRevision,
) -> Result<Step, Hold> {
    use Event::*;
    if let OneShot(event) = event {
        return one_shot::transition(previous, event, original);
    }
    let Some(duty) = previous else {
        return match event {
            Declare {
                declaration,
                period,
            } if declared(declaration, period) => Ok(changed(
                "M68_T01",
                Duty::new(
                    Mode::Recurring {
                        declaration: *declaration.clone(),
                        period: period.clone(),
                    },
                    Phase::Scheduled,
                ),
                Vec::new(),
            )),
            Declare { .. } => Ok(kept(
                "M68_T02",
                vec![Effect::Refused("owned recurring declaration")],
            )),
            _ => Err(Hold::Refused("original duty has not been established")),
        };
    };
    if duty.phase.terminal() && matches!(event, Late(original) if original.validate().is_ok()) {
        return Ok(kept("M68_T28", vec![Effect::Late]));
    }
    if duty.phase.terminal() && !matches!(event, StaleDeclaration | Assessment(_)) {
        return Err(Hold::Refused("original terminal duty is immutable"));
    }
    let mut next = duty.clone();
    let (row, effects) = match event {
        Declare {
            declaration,
            period,
        } if duty.phase == Phase::Scheduled
            && matches!(duty.mode, Mode::Recurring { .. })
            && declared(declaration, period) =>
        {
            next.mode = Mode::Recurring {
                declaration: *declaration.clone(),
                period: period.clone(),
            };
            ("M68_T30", Vec::new())
        }
        StaleDeclaration => return Ok(kept("M68_T31", vec![Effect::Refused("stale declaration")])),
        UnknownMissPolicy if duty.phase == Phase::Scheduled => {
            return Ok(kept(
                "M68_T32",
                vec![Effect::Refused("bound missed-instance policy")],
            ));
        }
        Due { period, at }
            if duty.phase == Phase::Scheduled
                && matches!(&duty.mode, Mode::Recurring { period: stored, .. } if timing_matches(stored, period, at, false)) =>
        {
            next.phase = Phase::Due;
            ("M68_T03", Vec::new())
        }
        Assign {
            principal,
            dispatch,
        } if matches!(duty.phase, Phase::Due | Phase::Overdue)
            && profile_valid(duty, principal) =>
        {
            if duty.original_request().is_some()
                && (duty.dispatch.is_some()
                    || !dispatch
                        .as_ref()
                        .is_some_and(|value| value.validate().is_ok()))
            {
                return Err(Hold::Unverified("sole original duty dispatch claim"));
            }
            next.principal = Some(principal.clone());
            next.assignment = Some(original.clone());
            next.dispatch = dispatch.clone();
            if duty.phase == Phase::Due {
                next.phase = Phase::Assigned;
            }
            (
                if duty.phase == Phase::Due {
                    "M68_T04"
                } else {
                    "M68_T21"
                },
                vec![Effect::Assign(principal.clone())],
            )
        }
        Unstaffed if duty.phase == Phase::Due => {
            return Ok(kept(
                "M68_T05",
                vec![Effect::Refused("qualified current duty principal")],
            ));
        }
        Start { actor } | AssessmentStart { actor }
            if duty.phase == Phase::Assigned
                && duty.owner(actor)
                && duty.original_request().is_none() =>
        {
            next.phase = Phase::InProgress;
            ("M68_T06", Vec::new())
        }
        Wait {
            actor,
            wait,
            registered,
            entering,
        } if matches!(actor, Principal::Runtime { .. })
            && duty.owner(actor)
            && wait.validate().is_ok()
            && registered == wait =>
        {
            if *entering && duty.phase == Phase::InProgress {
                next.phase = Phase::Waiting;
                next.wait = Some(wait.clone());
                ("M68_T07", Vec::new())
            } else if !entering && duty.phase == Phase::Waiting && duty.wait.as_ref() == Some(wait)
            {
                next.phase = Phase::InProgress;
                next.wait = None;
                ("M68_T08", Vec::new())
            } else {
                return Err(Hold::Refused("original registered wait phase"));
            }
        }
        UnregisteredWait if duty.phase == Phase::InProgress => {
            return Ok(kept(
                "M68_T09",
                vec![Effect::Refused("original Runtime wait")],
            ));
        }
        Submit(value) | SubmitAssessment(value) => return duty.submit(value),
        SubmitMissingArtifact | SubmitAssessmentMissingArtifact
            if matches!(duty.phase, Phase::Assigned | Phase::InProgress) =>
        {
            return Ok(kept(
                "M68_T12",
                vec![Effect::Refused("required declared artifact")],
            ));
        }
        Failed { actor, attempt }
            if duty.phase == Phase::InProgress
                && duty.owner(actor)
                && attempt.validate().is_ok()
                && duty.original_request().is_none() =>
        {
            next.phase = Phase::Assigned;
            ("M68_T14", Vec::new())
        }
        Accept(value) if duty.phase == Phase::Submitted => {
            if value.receiver != duty.definition().receiver
                || value.receipt.validate().is_err()
                || duty
                    .principal
                    .as_ref()
                    .is_some_and(|owner| owner.holder() == &value.receiver.subject)
                || duty
                    .submission
                    .as_ref()
                    .is_none_or(|submission| submission.owner_outcome != value.submission)
            {
                return Ok(kept(
                    "M68_T17",
                    vec![Effect::Refused("independent original receiver acceptance")],
                ));
            }
            next.phase = Phase::Accepted;
            next.acceptance = Some(value.clone());
            ("M68_T15", Vec::new())
        }
        UnverifiedAcceptance if duty.phase == Phase::Submitted => {
            return Ok(kept(
                "M68_T17",
                vec![Effect::Refused("independent original receiver acceptance")],
            ));
        }
        Return { receiver, reason }
            if duty.phase == Phase::Submitted
                && receiver == &duty.definition().receiver
                && !reason.trim().is_empty() =>
        {
            next.phase = Phase::InProgress;
            next.submission = None;
            ("M68_T16", Vec::new())
        }
        Close { custody, terminal }
            if duty.phase == Phase::Accepted
                && duty.acceptance.is_some()
                && terminal.validate().is_ok()
                && (duty.original_request().is_none()
                    || custody
                        .as_ref()
                        .is_some_and(|proof| proof.validate().is_ok())) =>
        {
            next.phase = Phase::Closed;
            next.terminal = Some(terminal.clone());
            ("M68_T18", duty.settlement(terminal))
        }
        Overdue { period, at, miss }
            if matches!(&duty.mode, Mode::Recurring { period: stored, .. }
            if timing_matches(stored, period, at, true))
                && miss.validate().is_ok() =>
        {
            if matches!(duty.phase, Phase::Submitted | Phase::Accepted) {
                return Ok(kept("M68_T25", Vec::new()));
            }
            if !matches!(
                duty.phase,
                Phase::Due | Phase::Assigned | Phase::InProgress | Phase::Waiting
            ) {
                return Err(Hold::Refused("recurring deadline phase"));
            }
            next.phase = Phase::Overdue;
            next.miss = Some(miss.clone());
            ("M68_T19", vec![Effect::Miss(miss.clone())])
        }
        Lapse {
            successor,
            terminal,
        } if duty.phase == Phase::Overdue
            && matches!(&duty.mode, Mode::Recurring { declaration, period } if declaration.missed == Missed::Lapse
                && successor.deadline.domain == period.deadline.domain
                && successor.deadline.milliseconds > period.deadline.milliseconds && successor.identity != period.identity)
            && terminal.validate().is_ok() =>
        {
            next.phase = Phase::Closed;
            next.terminal = Some(terminal.clone());
            (
                "M68_T22",
                vec![Effect::BindExistingSuccessor(successor.identity.clone())],
            )
        }
        Waive(_) if matches!(duty.phase, Phase::Submitted | Phase::Accepted) => {
            return Ok(kept(
                "M68_T24",
                vec![Effect::Refused("accept or return submitted work")],
            ));
        }
        Waive(value)
            if !value.reason.trim().is_empty()
                && value.authority.validate().is_ok()
                && value.original.validate().is_ok()
                && (duty.original_request().is_none()
                    || value
                        .custody
                        .as_ref()
                        .is_some_and(|proof| proof.validate().is_ok())) =>
        {
            next.phase = Phase::Waived;
            next.waiver = Some(value.clone());
            next.terminal = Some(value.original.clone());
            let mut effects = duty.settlement(&value.original);
            effects.extend(duty.miss.iter().cloned().map(Effect::WithdrawMiss));
            ("M68_T23", effects)
        }
        Assessment(candidate) if candidate.validate().is_ok() => {
            next.assessment = Some(candidate.clone());
            ("M68_T26", Vec::new())
        }
        Retire {
            binding,
            proof,
            custody,
        } if matches!(
            duty.phase,
            Phase::Assigned | Phase::InProgress | Phase::Waiting
        ) && duty.owner(binding)
            && proof.validate().is_ok()
            && match binding {
                Principal::Runtime { .. } => matches!(proof.subject.kind.as_str(), "E066" | "E116"),
                Principal::Service { .. } => proof.subject.kind == "M68-internal",
            }
            && custody.validate().is_ok() =>
        {
            next.phase = Phase::Due;
            next.principal = None;
            next.assignment = None;
            next.wait = None;
            ("M68_T29", Vec::new())
        }
        Cancelled { actor, attempt }
            if matches!(duty.phase, Phase::InProgress | Phase::Waiting)
                && duty.owner(actor)
                && attempt.validate().is_ok()
                && duty.original_request().is_none() =>
        {
            next.phase = Phase::Assigned;
            next.wait = None;
            ("M68_T33", Vec::new())
        }
        _ => return Err(Hold::Refused("unqualified duty operation")),
    };
    Ok(changed(row, next, effects))
}
