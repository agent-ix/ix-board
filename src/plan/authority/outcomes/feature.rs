// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! M69 decisions retain the original intake, delivered revision and checker proof.

use std::collections::BTreeSet;

use ix_factory_contracts::{
    Validate,
    identity::{QualifiedRef, SubjectRevision},
    machine::{
        feature::{CriterionResult, RequestBinding},
        forecast::ClockInstant,
    },
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::Hold;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Phase {
    Planned,
    Implemented,
    ReadyForCheck,
    Checking,
    AcceptedByRequester,
    Returned,
    Declined,
    Closed,
}
impl Phase {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Planned => "Planned",
            Self::Implemented => "Implemented",
            Self::ReadyForCheck => "ReadyForCheck",
            Self::Checking => "Checking",
            Self::AcceptedByRequester => "AcceptedByRequester",
            Self::Returned => "Returned",
            Self::Declined => "Declined",
            Self::Closed => "Closed",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Planned {
    pub(in crate::plan::authority) binding: RequestBinding,
    pub(in crate::plan::authority) planned: SubjectRevision,
    pub(in crate::plan::authority) accepted: SubjectRevision,
    pub(in crate::plan::authority) e026: SubjectRevision,
    pub(in crate::plan::authority) governing: SubjectRevision,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Delivery {
    pub(super) case: SubjectRevision,
    pub(super) ticket: QualifiedRef,
    pub(super) project: QualifiedRef,
    pub(super) tracker: SubjectRevision,
    pub(super) closed: SubjectRevision,
    pub(super) target: SubjectRevision,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CheckerDuty {
    pub(super) request: SubjectRevision,
    pub(super) delivered: SubjectRevision,
    pub(super) duty: SubjectRevision,
    pub(super) assignment: SubjectRevision,
    pub(super) checker: QualifiedRef,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Timer {
    pub(super) binding: CheckerDuty,
    pub(super) job: SubjectRevision,
    pub(super) period: SubjectRevision,
    pub(super) clock: SubjectRevision,
    pub(super) policy: SubjectRevision,
    pub(super) criteria: Vec<SubjectRevision>,
    pub(super) start: ClockInstant,
    pub(super) deadline: ClockInstant,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assessment {
    pub(super) request: SubjectRevision,
    pub(super) delivered: SubjectRevision,
    pub(super) original: SubjectRevision,
    pub(super) checker: QualifiedRef,
    pub(super) criteria: Vec<SubjectRevision>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Waived {
    pub(super) duty: CheckerDuty,
    pub(super) original_waiver: SubjectRevision,
    pub(super) original_commit: SubjectRevision,
    pub(super) reason: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Verdict {
    Accepted,
    Rejected,
    Incomplete,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Feature {
    pub(super) planned: Planned,
    pub(super) phase: Phase,
    pub(super) delivered: Option<Delivery>,
    pub(super) requester: Option<QualifiedRef>,
    pub(super) criteria: Vec<SubjectRevision>,
    pub(super) assessment: Option<Assessment>,
    pub(super) results: Vec<CriterionResult>,
    pub(super) verdict: Option<(Verdict, SubjectRevision)>,
    pub(super) past_verdicts: Vec<(Delivery, Verdict, SubjectRevision)>,
    pub(super) duty_history: Vec<CheckerDuty>,
    pub(super) duty: Option<CheckerDuty>,
    pub(super) timer: Option<Timer>,
    pub(super) expired: Option<SubjectRevision>,
    pub(super) retired_timers: Vec<Timer>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Event {
    Found(Planned),
    Delivered {
        delivery: Delivery,
        readback: bool,
    },
    Cancelled {
        source: Delivery,
        non_delivery: SubjectRevision,
        readback: bool,
    },
    Prepare {
        target: SubjectRevision,
        requester: QualifiedRef,
        criteria: Vec<SubjectRevision>,
    },
    Duty(CheckerDuty),
    Arm(Timer),
    Open(Assessment),
    Evidence {
        assessment: Assessment,
        results: Vec<CriterionResult>,
    },
    Check {
        assessment: Assessment,
        verdict: Verdict,
        missing: Vec<SubjectRevision>,
    },
    Waive {
        settlement: Waived,
        readback: bool,
    },
    CloseAccepted {
        original_verdict: SubjectRevision,
        duty_settlement: Option<SubjectRevision>,
    },
    Rework {
        planned: Planned,
        prior_verdict: SubjectRevision,
        readback: bool,
    },
    CloseRejected {
        original_verdict: SubjectRevision,
        reason: String,
    },
    Due {
        timer: Timer,
        overdue: SubjectRevision,
        observed: ClockInstant,
    },
    SettleClock {
        timer: Timer,
        settlement: SubjectRevision,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Step {
    pub(super) rule: &'static str,
    pub(super) next: Feature,
}

impl Planned {
    fn valid(&self) -> bool {
        let binding = &self.binding;
        [
            &binding.request,
            &binding.case,
            &binding.item,
            &self.planned,
            &self.accepted,
            &self.e026,
            &self.governing,
        ]
        .into_iter()
        .all(|value| value.validate().is_ok())
            && [&binding.intake, &binding.project, &binding.ticket]
                .into_iter()
                .all(|value| value.validate().is_ok())
            && self.planned.subject.issuer == "M01"
            && self.e026.subject.kind == "E026"
            && self.accepted.subject.kind == "E012"
    }
}

impl Feature {
    fn new(planned: Planned) -> Self {
        Self {
            planned,
            phase: Phase::Planned,
            delivered: None,
            requester: None,
            criteria: Vec::new(),
            assessment: None,
            results: Vec::new(),
            verdict: None,
            past_verdicts: Vec::new(),
            duty_history: Vec::new(),
            duty: None,
            timer: None,
            expired: None,
            retired_timers: Vec::new(),
        }
    }

    fn open_phase(&self) -> bool {
        matches!(self.phase, Phase::ReadyForCheck | Phase::Checking)
    }

    fn delivery_scope(&self, delivery: &Delivery) -> bool {
        let planned = &self.planned.binding;
        delivery.case == planned.case
            && delivery.ticket == planned.ticket
            && delivery.project == planned.project
            && delivery.tracker.validate().is_ok()
            && delivery.closed.validate().is_ok()
            && delivery.target.validate().is_ok()
    }

    fn checker_scope(&self, duty: &CheckerDuty) -> bool {
        self.delivered
            .as_ref()
            .is_some_and(|delivery| duty.delivered == delivery.target)
            && duty.request == self.planned.binding.request
            && duty.duty.validate().is_ok()
            && duty.assignment.subject.kind == "E274"
            && duty.assignment.validate().is_ok()
            && duty.checker.validate().is_ok()
    }

    fn assessment_scope(&self, assessment: &Assessment) -> bool {
        assessment.original.validate().is_ok()
            && assessment.request == self.planned.binding.request
            && self
                .delivered
                .as_ref()
                .is_some_and(|delivery| assessment.delivered == delivery.target)
            && assessment.criteria == self.criteria
            && (self.requester.as_ref() == Some(&assessment.checker)
                || self
                    .duty
                    .as_ref()
                    .is_some_and(|duty| duty.checker == assessment.checker))
    }
}

pub(super) fn unique(values: &[SubjectRevision]) -> bool {
    !values.is_empty()
        && values.len() <= 128
        && values.iter().all(|value| value.validate().is_ok())
        && values
            .iter()
            .map(|criterion| (&criterion.subject, &criterion.revision))
            .collect::<BTreeSet<_>>()
            .len()
            == values.len()
}

#[implements("FR-1701-AC-1", "FR-1701-AC-2", "FR-1701-AC-3", "FR-1701-AC-4")]
pub(super) fn transition(
    previous: Option<&Feature>,
    event: &Event,
    original: &SubjectRevision,
) -> Result<Step, Hold> {
    use Event::*;
    let Some(feature) = previous else {
        return match event {
            Found(planned) if planned.valid() => Ok(Step {
                rule: "found",
                next: Feature::new(planned.clone()),
            }),
            _ => Err(Hold::Unverified(
                "original current M01 Planned and M04 E026",
            )),
        };
    };
    let mut next = feature.clone();
    let ready = feature.phase == Phase::ReadyForCheck;
    let checking = feature.phase == Phase::Checking;
    let rule = match event {
        Delivered { delivery, readback }
            if feature.phase == Phase::Planned
                && feature.delivery_scope(delivery)
                && delivery.closed.subject.issuer == "M48" =>
        {
            next.delivered = Some(delivery.clone());
            next.phase = Phase::Implemented;
            if *readback { "M69-T12-Read" } else { "M69-T12" }
        }
        Cancelled {
            source,
            non_delivery,
            readback,
        } if feature.phase == Phase::Planned
            && feature.delivery_scope(source)
            && source.closed.subject.issuer == "M06"
            && non_delivery.validate().is_ok()
            && non_delivery.subject.issuer == "M48" =>
        {
            next.phase = Phase::Declined;
            if *readback { "M69-T13-Read" } else { "M69-T13" }
        }
        Prepare {
            target,
            requester,
            criteria,
        } if feature.phase == Phase::Implemented
            && feature
                .delivered
                .as_ref()
                .is_some_and(|delivery| &delivery.target == target)
            && requester.validate().is_ok()
            && unique(criteria) =>
        {
            next.requester = Some(requester.clone());
            next.criteria = criteria.clone();
            next.phase = Phase::ReadyForCheck;
            "M69-T14"
        }
        Duty(duty)
            if feature.open_phase() && feature.checker_scope(duty) && feature.duty.is_none() =>
        {
            next.duty = Some(duty.clone());
            if ready {
                "M69-T14-DutyReady"
            } else {
                "M69-T14-DutyChecking"
            }
        }
        Arm(timer)
            if feature.open_phase()
                && feature.timer.is_none()
                && feature.duty.as_ref() == Some(&timer.binding)
                && timer.criteria == feature.criteria
                && timer.start.domain == timer.deadline.domain
                && timer.start.milliseconds < timer.deadline.milliseconds
                && [&timer.job, &timer.period, &timer.clock, &timer.policy]
                    .into_iter()
                    .all(|r| r.validate().is_ok()) =>
        {
            next.timer = Some(timer.clone());
            if ready {
                "M69-T14-Clock-1"
            } else {
                "M69-T14-Clock-2"
            }
        }
        Open(assessment) if ready && feature.assessment_scope(assessment) => {
            next.assessment = Some(assessment.clone());
            next.phase = Phase::Checking;
            "M69-T15"
        }
        Evidence {
            assessment,
            results,
        } if checking
            && feature.assessment.as_ref() == Some(assessment)
            && feature.assessment_scope(assessment)
            && !results.is_empty()
            && results.len() <= 128 =>
        {
            for result in results {
                if !feature.criteria.contains(&result.criterion)
                    || result.evidence.validate().is_err()
                {
                    return Err(Hold::Refused("exact criterion evidence"));
                }
                if let Some(prior) = next
                    .results
                    .iter()
                    .find(|r| r.criterion == result.criterion)
                {
                    if prior != result {
                        return Err(Hold::Conflict);
                    }
                } else {
                    next.results.push(result.clone());
                }
            }
            "M69-T16"
        }
        Check {
            assessment,
            verdict,
            missing,
        } if checking
            && feature.assessment.as_ref() == Some(assessment)
            && feature.assessment_scope(assessment) =>
        {
            let actual_missing: Vec<_> = feature
                .criteria
                .iter()
                .filter(|criterion| {
                    !feature
                        .results
                        .iter()
                        .any(|result| &result.criterion == *criterion)
                })
                .collect();
            if missing.len() != actual_missing.len()
                || actual_missing
                    .iter()
                    .any(|criterion| !missing.contains(criterion))
                || !missing.is_empty() && !unique(missing)
            {
                return Err(Hold::Conflict);
            }
            let actual = if !actual_missing.is_empty() {
                Verdict::Incomplete
            } else if feature.results.iter().all(|result| result.passed) {
                Verdict::Accepted
            } else {
                Verdict::Rejected
            };
            if actual != *verdict {
                return Err(Hold::Conflict);
            }
            next.verdict = Some((actual, original.clone()));
            match actual {
                Verdict::Accepted => {
                    next.phase = Phase::AcceptedByRequester;
                    "M69-T17"
                }
                Verdict::Rejected => {
                    next.phase = Phase::Returned;
                    "M69-T18"
                }
                Verdict::Incomplete => "M69-T19",
            }
        }
        Waive {
            settlement,
            readback,
        } if feature.open_phase()
            && feature.duty.as_ref() == Some(&settlement.duty)
            && settlement.original_waiver.subject.kind == "E276"
            && settlement.original_commit.subject.issuer == "M68"
            && settlement.original_waiver.validate().is_ok()
            && settlement.original_commit.validate().is_ok()
            && !settlement.reason.trim().is_empty() =>
        {
            next.phase = Phase::Closed;
            match (ready, readback) {
                (true, false) => "M69-T20-Ready",
                (false, false) => "M69-T20-Checking",
                (true, true) => "M69-T20-Waived-Read-1",
                (false, true) => "M69-T20-Waived-Read-2",
            }
        }
        CloseAccepted {
            original_verdict,
            duty_settlement,
        } if feature.phase == Phase::AcceptedByRequester
            && feature.verdict.as_ref().is_some_and(|(verdict, source)| {
                *verdict == Verdict::Accepted && source == original_verdict
            })
            && (feature.duty.is_none()
                || duty_settlement.as_ref().is_some_and(|proof| {
                    proof.subject.issuer == "M68" && proof.validate().is_ok()
                })) =>
        {
            next.phase = Phase::Closed;
            "M69-T21"
        }
        Rework {
            planned,
            prior_verdict,
            readback,
        } if feature.phase == Phase::Returned
            && planned.valid()
            && planned.binding.request.subject == feature.planned.binding.request.subject
            && planned.binding.request.revision != feature.planned.binding.request.revision
            && planned.binding.intake == feature.planned.binding.intake
            && planned.binding.project == feature.planned.binding.project
            && feature.timer.is_none() =>
        {
            let (Verdict::Rejected, evidence) = feature.verdict.as_ref().ok_or(Hold::Conflict)?
            else {
                return Err(Hold::Conflict);
            };
            if evidence != prior_verdict {
                return Err(Hold::Conflict);
            }
            let delivered = feature.delivered.clone().ok_or(Hold::Conflict)?;
            next = Feature::new(planned.clone());
            next.past_verdicts = feature.past_verdicts.clone();
            next.past_verdicts
                .push((delivered, Verdict::Rejected, evidence.clone()));
            next.duty_history = feature.duty_history.clone();
            next.duty_history.extend(feature.duty.iter().cloned());
            next.retired_timers = feature.retired_timers.clone();
            if *readback { "M69-T22-Read" } else { "M69-T22" }
        }
        CloseRejected {
            original_verdict,
            reason,
        } if feature.phase == Phase::Returned
            && feature.verdict.as_ref().is_some_and(|(verdict, source)| {
                *verdict == Verdict::Rejected && source == original_verdict
            })
            && !reason.trim().is_empty() =>
        {
            next.phase = Phase::Closed;
            "M69-T23"
        }
        Due {
            timer,
            overdue,
            observed,
        } if feature.open_phase()
            && feature.timer.as_ref() == Some(timer)
            && overdue.subject.kind == "E248"
            && overdue.validate().is_ok()
            && observed.domain == timer.deadline.domain
            && observed.milliseconds >= timer.deadline.milliseconds
            && feature.expired.is_none() =>
        {
            next.expired = Some(overdue.clone());
            if ready {
                "M69-T24-DueReady"
            } else {
                "M69-T24-DueChecking"
            }
        }
        SettleClock { timer, settlement }
            if feature.timer.as_ref() == Some(timer)
                && settlement.subject.issuer == "M68"
                && settlement.validate().is_ok() =>
        {
            next.timer = None;
            next.retired_timers.push(timer.clone());
            "settle-clock"
        }
        _ => return Err(Hold::Refused("unqualified feature decision or phase")),
    };
    Ok(Step { rule, next })
}
