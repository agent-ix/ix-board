// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! M68 original-key command partition and exact deadline/custody settlement.

use ix_factory_contracts::{
    Validate,
    identity::SubjectRevision,
    machine::{forecast::ClockInstant, obligation::Principal},
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    Hold,
    obligation::{
        Duty, Effect, Mode, Phase, Request, Step, Submission, Waiver, changed, definition_valid,
        kept,
    },
};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Command {
    Admit {
        observed: ClockInstant,
    },
    Read {
        supplied_admission: Option<SubjectRevision>,
    },
    RetireUnadmitted,
    Outcome(Submission),
    Cancel {
        waiver: Waiver,
        committed_at: ClockInstant,
        clock: SubjectRevision,
    },
    Deadline {
        clock: SubjectRevision,
        elapsed_at: ClockInstant,
    },
    Start {
        actor: Principal,
        claim: SubjectRevision,
    },
    AttemptEnded {
        actor: Principal,
        claim: SubjectRevision,
        custody: SubjectRevision,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::plan::authority) enum FenceAction {
    Admit,
    Retire,
}

/// Owner's admission/retirement compare under the same watched Relay source key.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct MethodFence {
    pub(super) scope: ix_factory_contracts::machine::obligation::AgreedMethod,
    pub(super) original_cut: SubjectRevision,
    pub(super) action: FenceAction,
    pub(super) current_plan: SubjectRevision,
    pub(super) source_compare: SubjectRevision,
    pub(super) retirement: Option<SubjectRevision>,
}

impl MethodFence {
    pub(super) fn covers(&self, request: &Request, action: FenceAction) -> bool {
        request.method.as_ref() == Some(&self.scope)
            && self.action == action
            && self.original_cut == request.origin
            && self.current_plan == self.scope.plan
            && self.source_compare.subject.issuer == "M70"
            && self.source_compare.validate().is_ok()
            && match action {
                FenceAction::Admit => self.retirement.is_none(),
                FenceAction::Retire => self
                    .retirement
                    .as_ref()
                    .is_some_and(|cut| cut.subject.issuer == "M70" && cut.validate().is_ok()),
            }
    }
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Event {
    pub(super) request: Request,
    pub(super) command: Command,
}

pub(super) fn validate(request: &Request) -> Result<(), Hold> {
    let valid = request.owner.validate().is_ok()
        && !request.key.trim().is_empty()
        && request.key.len() <= 256
        && request.original.validate().is_ok()
        && request.origin.validate().is_ok()
        && request.purpose.validate().is_ok()
        && definition_valid(&request.definition)
        && request.deadline.domain.validate().is_ok()
        && request.deadline_policy.validate().is_ok()
        && request.clock.validate().is_ok()
        && request.owner.issuer == request.original.subject.issuer;
    if !valid {
        return Err(Hold::Unverified("original duty request terms"));
    }
    let agreed_method =
        request.origin.subject.kind == "M70" || request.origin.subject.kind == "E281";
    match (agreed_method, &request.method) {
        (true, Some(method))
            if method.plan.validate().is_ok()
                && method.agreement.validate().is_ok()
                && method.method.validate().is_ok() =>
        {
            Ok(())
        }
        (false, None) => Ok(()),
        _ => Err(Hold::Unverified("original M70 agreement and method scope")),
    }
}

fn refused(reason: &'static str) -> Step {
    kept("M68_T36", vec![Effect::Refused(reason)])
}

#[implements("FR-1700-AC-3", "FR-1700-AC-4")]
pub(super) fn transition(
    previous: Option<&Duty>,
    event: &Event,
    original: &SubjectRevision,
) -> Result<Step, Hold> {
    if validate(&event.request).is_err() {
        return Ok(refused("complete original duty request terms"));
    }
    let request = &event.request;
    let Some(duty) = previous else {
        return Ok(match &event.command {
            Command::Admit { observed } if observed.domain == request.deadline.domain => {
                let mut enabled = Duty::new(Mode::OneShot(Box::new(request.clone())), Phase::Due);
                enabled.admission = Some(original.clone());
                changed("M68_T34", enabled, Vec::new())
            }
            Command::Read {
                supplied_admission: None,
            } => kept("M68_T35", Vec::new()),
            Command::RetireUnadmitted if request.method.is_some() => kept(
                "M68_T35",
                vec![Effect::FinalNonAdmission(Box::new(request.clone()))],
            ),
            _ => refused("original admission or actual deadline clock"),
        });
    };
    if duty.original_request() != Some(request) {
        return Ok(refused("different original key or terms"));
    }
    let mut next = duty.clone();
    let (row, effects) = match &event.command {
        Command::Read {
            supplied_admission: None,
        }
        | Command::Admit { .. } => return Ok(kept("M68_T35", Vec::new())),
        Command::Read {
            supplied_admission: Some(supplied),
        } => {
            if duty.admission.as_ref() != Some(supplied) {
                return Ok(refused("supplied admission differs from original"));
            }
            return Ok(kept("M68_T35", Vec::new()));
        }
        Command::Outcome(submission)
            if matches!(
                duty.phase,
                Phase::Assigned | Phase::InProgress | Phase::Overdue
            ) && duty.principal.as_ref() == Some(&submission.by)
                && submission.owner_outcome.validate().is_ok()
                && submission.artifact.validate().is_ok()
                && submission.artifact.subject.kind == request.definition.artifact.subject.kind
                && submission.artifact.subject.issuer
                    == request.definition.artifact.subject.issuer
                && submission.done.domain == request.deadline.domain =>
        {
            next.phase = Phase::Submitted;
            next.submission = Some(submission.clone());
            (
                "M68_T37",
                duty.miss
                    .iter()
                    .cloned()
                    .map(Effect::WithdrawMiss)
                    .collect(),
            )
        }
        Command::Cancel {
            waiver,
            clock,
            committed_at,
        } if matches!(
            duty.phase,
            Phase::Due | Phase::Assigned | Phase::InProgress | Phase::Waiting
        ) && duty.terminal.is_none()
            && duty.miss.is_none()
            && clock == &request.clock
            && committed_at.domain == request.deadline.domain
            && committed_at.milliseconds < request.deadline.milliseconds
            && waiver.authority.validate().is_ok()
            && waiver.original.validate().is_ok()
            && waiver
                .custody
                .as_ref()
                .is_some_and(|proof| proof.validate().is_ok())
            && !waiver.reason.trim().is_empty() =>
        {
            next.phase = Phase::Waived;
            next.waiver = Some(waiver.clone());
            next.terminal = Some(waiver.original.clone());
            (
                "M68_T38",
                vec![
                    Effect::Settle(waiver.original.clone()),
                    Effect::RetireClock(clock.clone()),
                ],
            )
        }
        Command::Deadline { clock, elapsed_at }
            if matches!(
                duty.phase,
                Phase::Due | Phase::Assigned | Phase::InProgress | Phase::Waiting
            ) && duty.terminal.is_none()
                && duty.miss.is_none()
                && clock == &request.clock
                && elapsed_at.domain == request.deadline.domain
                && elapsed_at.milliseconds >= request.deadline.milliseconds =>
        {
            next.phase = Phase::Overdue;
            next.miss = Some(original.clone());
            ("M68_T39", vec![Effect::Miss(original.clone())])
        }
        Command::Start { actor, claim }
            if duty.phase == Phase::Assigned
                && duty.dispatch.as_ref() == Some(claim)
                && duty.principal.as_ref() == Some(actor)
                && claim.validate().is_ok() =>
        {
            next.phase = Phase::InProgress;
            ("M68_T40", Vec::new())
        }
        Command::AttemptEnded {
            actor,
            claim,
            custody,
        } if duty.phase == Phase::InProgress
            && duty.dispatch.as_ref() == Some(claim)
            && duty.principal.as_ref() == Some(actor)
            && custody.validate().is_ok() =>
        {
            next.phase = Phase::Assigned;
            next.dispatch = None;
            ("M68_T41", Vec::new())
        }
        _ => {
            return Ok(refused(
                "unqualified original one-shot command or prior winner",
            ));
        }
    };
    Ok(changed(row, next, effects))
}
