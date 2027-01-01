// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! M66 adjudicates one sealed intervention and preserves its original judgement duty.

use ix_factory_contracts::{
    Validate,
    identity::SubjectRevision,
    machine::{
        forecast::ClockInstant,
        improvement::{Hypothesis, Policy, Sample},
    },
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Hold, obligation::Request as DutyRequest};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Phase {
    Proposed,
    Applied,
    Measuring,
    Helped,
    DidNotHelp,
    Inconclusive,
    Withdrawn,
}
impl Phase {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Proposed => "Proposed",
            Self::Applied => "Applied",
            Self::Measuring => "Measuring",
            Self::Helped => "Helped",
            Self::DidNotHelp => "DidNotHelp",
            Self::Inconclusive => "Inconclusive",
            Self::Withdrawn => "Withdrawn",
        }
    }
    fn active(self) -> bool {
        matches!(self, Self::Applied | Self::Measuring)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Applied {
    pub(super) original: SubjectRevision,
    pub(super) at: ClockInstant,
    pub(super) baseline: Vec<Sample>,
    pub(super) policy: Policy,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Intent {
    pub(super) application: SubjectRevision,
    pub(super) window: Policy,
    pub(super) original_expiry: SubjectRevision,
    pub(super) purpose: SubjectRevision,
    pub(super) issued: Option<DutyRequest>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Improvement {
    pub(super) hypothesis: Hypothesis,
    pub(super) phase: Phase,
    pub(super) application: Option<Applied>,
    pub(super) after: Vec<Sample>,
    pub(super) intent: Option<Intent>,
    pub(super) closing_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Verdict {
    Helped { before_total: i64, after_total: i64 },
    DidNotHelp { before_total: i64, after_total: i64 },
    Inconclusive,
    Withdrawn(String),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Event {
    Propose(Hypothesis),
    Apply(Applied),
    MissingBaseline,
    ApplyRefused,
    Samples(Vec<Sample>),
    Verdict(Verdict),
    WindowElapsed {
        clock: SubjectRevision,
        at: ClockInstant,
        application: SubjectRevision,
        purpose: SubjectRevision,
    },
    IssueJudgement(Box<DutyRequest>),
    ReadJudgement {
        expiry: SubjectRevision,
    },
    ReadOriginal(SubjectRevision),
    Interrupted,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Effect {
    Append,
    Issue(Box<DutyRequest>),
    Conflict,
    Refused(&'static str),
    Late,
    Recover,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Step {
    pub(super) rule: &'static str,
    pub(super) state: Option<Improvement>,
    pub(super) effect: Option<Effect>,
}

fn kept(rule: &'static str, effect: Option<Effect>) -> Step {
    Step {
        rule,
        effect,
        state: None,
    }
}

fn changed(rule: &'static str, state: Improvement, effect: Option<Effect>) -> Step {
    Step {
        rule,
        state: Some(state),
        effect,
    }
}

fn valid_sample(sample: &Sample, h: &Hypothesis, domain: &ClockInstant) -> bool {
    sample.measure == h.measure
        && sample.population == h.population
        && sample.start.domain == domain.domain
        && sample.end.domain == domain.domain
        && sample.start.milliseconds <= sample.end.milliseconds
        && sample.coverage.validate().is_ok()
        && sample.period.validate().is_ok()
        && sample.sample.validate().is_ok()
        && sample.series.validate().is_ok()
}

fn sample_key(sample: &Sample) -> impl PartialEq + '_ {
    (&sample.series, &sample.period, &sample.sample)
}
fn same_key(left: &Sample, right: &Sample) -> bool {
    sample_key(left) == sample_key(right)
}

fn qualified_baseline(h: &Hypothesis, input: &Applied) -> bool {
    !input.baseline.is_empty()
        && input.baseline.len() <= 256
        && input.original.validate().is_ok()
        && input.policy.reference.validate().is_ok()
        && input.policy.clock.validate().is_ok()
        && input.policy.minimum_samples > 0
        && input.at.domain == input.policy.window_end.domain
        && input.at.milliseconds < input.policy.window_end.milliseconds
        && input.baseline.iter().enumerate().all(|(index, sample)| {
            valid_sample(sample, h, &input.at)
                && sample.end.milliseconds <= input.at.milliseconds
                && !input.baseline[..index]
                    .iter()
                    .any(|prior| same_key(prior, sample))
        })
}

impl Improvement {
    fn samples(&self, observed: &[Sample]) -> Result<Step, Hold> {
        let application = self.application.as_ref().ok_or(Hold::Conflict)?;
        if observed.is_empty() || observed.len() > 256 {
            return Err(Hold::Refused("measurement evidence bound"));
        }
        let mut next = self.clone();
        for sample in observed {
            if sample.measure != self.hypothesis.measure
                || sample.population != self.hypothesis.population
            {
                return Ok(kept("M66_T09", Some(Effect::Conflict)));
            }
            if !valid_sample(sample, &self.hypothesis, &application.at)
                || sample.start.milliseconds < application.at.milliseconds
                || sample.end.milliseconds > application.policy.window_end.milliseconds
            {
                return Err(Hold::Unverified(
                    "complete comparable post-application interval",
                ));
            }
            if let Some(prior) = next.after.iter().find(|prior| same_key(prior, sample)) {
                if prior != sample {
                    return Err(Hold::Conflict);
                }
            } else if next.after.len() >= 256 {
                return Err(Hold::Refused("qualified after-set bound"));
            } else {
                next.after.push(sample.clone());
            }
        }
        let rule = if self.phase == Phase::Applied {
            "M66_T07"
        } else {
            "M66_T08"
        };
        next.phase = Phase::Measuring;
        Ok(changed(rule, next, None))
    }

    fn verdict(&self, verdict: &Verdict) -> Result<Step, Hold> {
        let mut next = self.clone();
        if let Verdict::Withdrawn(reason) = verdict {
            if reason.trim().is_empty() {
                return Err(Hold::Refused("original withdrawal reason"));
            }
            let rule = if self.phase == Phase::Proposed {
                "M66_T06"
            } else {
                "M66_T16"
            };
            next.phase = Phase::Withdrawn;
            next.closing_reason = Some(reason.clone());
            return Ok(changed(rule, next, Some(Effect::Append)));
        }
        if !self.phase.active() {
            return Err(Hold::Refused("intervention is not applied"));
        }
        if self.intent.is_none() {
            return Ok(kept(
                "M66_T15",
                Some(Effect::Refused("measurement window is open")),
            ));
        }
        let applied = self.application.as_ref().ok_or(Hold::Conflict)?;
        let covered = self.after.len()
            >= usize::try_from(applied.policy.minimum_samples).map_err(|_| Hold::Conflict)?;
        let (rule, phase) = match verdict {
            Verdict::Inconclusive if self.phase == Phase::Applied => {
                ("M66_T13", Phase::Inconclusive)
            }
            Verdict::Inconclusive if !covered => ("M66_T12", Phase::Inconclusive),
            Verdict::Inconclusive => return Err(Hold::Refused("coverage is sufficient")),
            Verdict::Helped { .. } | Verdict::DidNotHelp { .. } if !covered => {
                return Ok(kept(
                    "M66_T14",
                    Some(Effect::Refused("minimum sample coverage")),
                ));
            }
            Verdict::Helped {
                before_total,
                after_total,
            }
            | Verdict::DidNotHelp {
                before_total,
                after_total,
            } => {
                let before = total(&applied.baseline, *before_total);
                let after = total(&self.after, *after_total);
                let (Some(before), Some(after)) = (before, after) else {
                    return Ok(kept(
                        "M66_T22",
                        Some(Effect::Refused("comparable original judgement figures")),
                    ));
                };
                let scaled_change =
                    after * applied.baseline.len() as i128 - before * self.after.len() as i128;
                let target = i128::from(self.hypothesis.expected_delta)
                    * applied.baseline.len() as i128
                    * self.after.len() as i128;
                let helped = if target > 0 {
                    scaled_change >= target
                } else {
                    scaled_change <= target
                };
                match (verdict, helped) {
                    (Verdict::Helped { .. }, true) => ("M66_T10", Phase::Helped),
                    (Verdict::DidNotHelp { .. }, false) => ("M66_T11", Phase::DidNotHelp),
                    _ => return Err(Hold::Conflict),
                }
            }
            Verdict::Withdrawn(_) => return Err(Hold::Conflict),
        };
        next.phase = phase;
        Ok(changed(rule, next, Some(Effect::Append)))
    }
}

fn total(samples: &[Sample], asserted: i64) -> Option<i128> {
    let sum: i128 = samples.iter().map(|sample| i128::from(sample.value)).sum();
    (sum == i128::from(asserted)).then_some(sum)
}

#[implements("FR-1698-AC-1", "FR-1698-AC-2", "FR-1698-AC-3", "FR-1698-AC-4")]
pub(super) fn transition(
    previous: Option<&Improvement>,
    event: &Event,
    original: &SubjectRevision,
) -> Result<Step, Hold> {
    let Some(previous) = previous else {
        return match event {
            Event::Propose(hypothesis)
                if hypothesis.expected_delta != 0
                    && hypothesis.measure.validate().is_ok()
                    && hypothesis.population.validate().is_ok()
                    && hypothesis.arrangement.validate().is_ok() =>
            {
                Ok(changed(
                    "M66_T01",
                    Improvement {
                        hypothesis: hypothesis.clone(),
                        phase: Phase::Proposed,
                        application: None,
                        after: Vec::new(),
                        intent: None,
                        closing_reason: None,
                    },
                    Some(Effect::Append),
                ))
            }
            Event::Propose(_) => Ok(kept(
                "M66_T02",
                Some(Effect::Refused("complete recorded hypothesis")),
            )),
            _ => Err(Hold::Refused("intervention is unproposed")),
        };
    };
    if !previous.phase.active()
        && previous.phase != Phase::Proposed
        && matches!(
            event,
            Event::Apply(_)
                | Event::ApplyRefused
                | Event::MissingBaseline
                | Event::Samples(_)
                | Event::Verdict(_)
                | Event::WindowElapsed { .. }
        )
    {
        return Ok(kept("M66_T20", Some(Effect::Late)));
    }
    let step = match event {
        Event::Apply(application)
            if previous.phase == Phase::Proposed
                && qualified_baseline(&previous.hypothesis, application) =>
        {
            let mut next = previous.clone();
            next.phase = Phase::Applied;
            next.application = Some(application.clone());
            changed("M66_T03", next, Some(Effect::Append))
        }
        Event::Apply(_) if previous.phase == Phase::Proposed => kept(
            "M66_T04",
            Some(Effect::Refused("sealed baseline and exact D105 policy")),
        ),
        Event::MissingBaseline if previous.phase == Phase::Proposed => {
            kept("M66_T04", Some(Effect::Refused("sealed baseline")))
        }
        Event::ApplyRefused if previous.phase == Phase::Proposed => kept(
            "M66_T05",
            Some(Effect::Refused("current application owner")),
        ),
        Event::Apply(_) | Event::MissingBaseline | Event::ApplyRefused => return Err(Hold::Stale),
        Event::Samples(samples) if previous.phase.active() => return previous.samples(samples),
        Event::Samples(_) => kept("M66_T18", Some(Effect::Refused("no applied intervention"))),
        Event::Verdict(verdict) => return previous.verdict(verdict),
        Event::WindowElapsed {
            clock,
            at,
            application,
            purpose,
        } if previous.phase.active() => {
            let applied = previous.application.as_ref().ok_or(Hold::Conflict)?;
            if &applied.original != application
                || &applied.policy.clock != clock
                || applied.policy.window_end.domain != at.domain
                || at.milliseconds < applied.policy.window_end.milliseconds
                || purpose.validate().is_err()
            {
                return Err(Hold::Unverified(
                    "original application, clock and judgement purpose",
                ));
            }
            if let Some(intent) = &previous.intent {
                if intent.original_expiry == *original && intent.purpose == *purpose {
                    return Ok(kept("M66_T19", None));
                }
                return Err(Hold::Conflict);
            }
            let mut next = previous.clone();
            next.intent = Some(Intent {
                application: application.clone(),
                window: applied.policy.clone(),
                original_expiry: original.clone(),
                purpose: purpose.clone(),
                issued: None,
            });
            changed("M66_T17", next, Some(Effect::Append))
        }
        Event::WindowElapsed { .. } => {
            kept("M66_T18", Some(Effect::Refused("no applied intervention")))
        }
        Event::IssueJudgement(duty) if previous.phase.active() => {
            let mut next = previous.clone();
            let intent = next
                .intent
                .as_mut()
                .ok_or(Hold::Unverified("original judgement intent"))?;
            if intent.issued.is_some()
                || duty.origin != intent.application
                || duty.purpose != intent.purpose
                || duty.deadline_policy == intent.window.reference
            {
                return Err(Hold::Refused("independent original judgement-duty terms"));
            }
            super::one_shot::validate(duty)?;
            let rule = if previous.phase == Phase::Applied {
                "M66_T17_issue_judgement_applied"
            } else {
                "M66_T17_issue_judgement_measuring"
            };
            intent.issued = Some(*duty.clone());
            changed(rule, next, Some(Effect::Issue(duty.clone())))
        }
        Event::ReadJudgement { expiry }
            if previous
                .intent
                .as_ref()
                .is_some_and(|intent| &intent.original_expiry == expiry) =>
        {
            kept("M66_T19", None)
        }
        Event::Interrupted if previous.phase.active() || previous.phase == Phase::Proposed => {
            kept("M66_T23", Some(Effect::Recover))
        }
        Event::IssueJudgement(_)
        | Event::ReadJudgement { .. }
        | Event::ReadOriginal(_)
        | Event::Interrupted
        | Event::Propose(_) => return Err(Hold::Refused("intervention decision does not apply")),
    };
    Ok(step)
}
