// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! M63 freezes issue history and records one qualified terminal receipt per item.

use std::collections::BTreeSet;

use ix_factory_contracts::{
    Validate,
    identity::{QualifiedRef, SubjectRevision},
    machine::forecast::{ClockInstant, Issue, ItemOutcome, Prediction, TerminalOutcome},
    scope::OriginalEvidence,
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::Hold;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) enum Phase {
    Issued,
    PartlyMatured,
    Matured,
    Voided,
}
impl Phase {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Issued => "Issued",
            Self::PartlyMatured => "PartlyMatured",
            Self::Matured => "Matured",
            Self::Voided => "Voided",
        }
    }
    fn terminal(self) -> bool {
        matches!(self, Self::Matured | Self::Voided)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Forecast {
    pub(super) issue: Issue,
    pub(super) phase: Phase,
    pub(super) outcomes: Vec<ItemOutcome>,
    pub(super) conflicts: Vec<OriginalEvidence>,
    pub(super) void: Option<VoidReason>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum VoidReason {
    AllCancelled,
    Superseded {
        prior: SubjectRevision,
        successor: SubjectRevision,
        rule: SubjectRevision,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Event {
    Issue(Box<Issue>),
    Item(ItemOutcome),
    ItemUnknown,
    Mature,
    ForeignMaturity(QualifiedRef),
    MatureUnknown,
    Void(VoidReason),
    VoidUnknown,
    Horizon(ClockInstant),
    Interrupted(SubjectRevision),
    Replay { folded: Box<Forecast> },
    ReadOriginal(SubjectRevision),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Effect {
    Append,
    Conflict,
    Divergence,
    HorizonMiss,
    Resume(SubjectRevision),
    Late,
    Missing(&'static str),
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Step {
    pub(super) rule: &'static str,
    pub(super) state: Option<Forecast>,
    pub(super) effect: Option<Effect>,
}

fn valid_issue(issue: &Issue) -> bool {
    let mut keys = BTreeSet::new();
    !issue.items.is_empty()
        && issue.items.len() <= 256
        && issue.profile.validate().is_ok()
        && issue.population.validate().is_ok()
        && issue.kind.validate().is_ok()
        && issue.baseline.validate().is_ok()
        && issue
            .plan
            .as_ref()
            .is_none_or(|plan| plan.validate().is_ok())
        && issue.horizon.domain.validate().is_ok()
        && issue.items.iter().all(|item| {
            keys.insert(&item.member)
                && item.member.validate().is_ok()
                && item.case.validate().is_ok()
                && item.kind.validate().is_ok()
                && match &item.prediction {
                    Prediction::Range {
                        earliest_ms,
                        latest_ms,
                    } => earliest_ms <= latest_ms,
                    Prediction::Missing { reason } => reason.validate().is_ok(),
                }
        })
}

impl Forecast {
    fn complete(&self) -> bool {
        self.outcomes.len() == self.issue.items.len()
    }

    fn can_mature(&self) -> bool {
        self.complete()
            && self.conflicts.is_empty()
            && self.outcomes.iter().all(|row| match &row.outcome {
                TerminalOutcome::Cancelled => true,
                TerminalOutcome::Delivered(finish) => finish
                    .as_ref()
                    .is_some_and(|finish| finish.domain == self.issue.horizon.domain),
            })
    }

    fn may_void(&self, reason: &VoidReason) -> bool {
        match reason {
            VoidReason::AllCancelled => {
                self.complete()
                    && self.conflicts.is_empty()
                    && self
                        .outcomes
                        .iter()
                        .all(|row| row.outcome == TerminalOutcome::Cancelled)
            }
            VoidReason::Superseded {
                prior,
                successor,
                rule,
            } => {
                prior == self.issue.plan.as_ref().unwrap_or(&self.issue.population)
                    && successor.subject == prior.subject
                    && successor.revision != prior.revision
                    && successor.validate().is_ok()
                    && rule == &self.issue.profile
            }
        }
    }

    fn item(&self, outcome: &ItemOutcome, original: &OriginalEvidence) -> Step {
        let Some(member) = self
            .issue
            .items
            .iter()
            .find(|item| item.member == outcome.member)
        else {
            return unchanged("M63_T09", Some(Effect::Conflict));
        };
        if member.case != outcome.enrolled_case
            || member.case.subject.issuer != outcome.terminal.source.subject.issuer
            || outcome.terminal.validate().is_err()
        {
            return unchanged(
                "M63_T10",
                Some(Effect::Missing("original terminal case receipt")),
            );
        }
        if let Some(held) = self
            .outcomes
            .iter()
            .find(|item| item.member == outcome.member)
        {
            if held == outcome {
                return unchanged("M63_T19", None);
            }
            let mut next = self.clone();
            next.conflicts.push(original.clone());
            return changed("M63_T20", next, Effect::Conflict);
        }
        let row = match (&outcome.outcome, self.phase) {
            (TerminalOutcome::Cancelled, _) => "M63_T17",
            (TerminalOutcome::Delivered(_), Phase::Issued) => "M63_T03",
            (TerminalOutcome::Delivered(_), _) => "M63_T04",
        };
        let mut next = self.clone();
        next.phase = Phase::PartlyMatured;
        next.outcomes.push(outcome.clone());
        changed(row, next, Effect::Append)
    }
}

fn unchanged(rule: &'static str, effect: Option<Effect>) -> Step {
    Step {
        rule,
        state: None,
        effect,
    }
}

fn changed(rule: &'static str, state: Forecast, effect: Effect) -> Step {
    Step {
        rule,
        state: Some(state),
        effect: Some(effect),
    }
}

#[implements("FR-1696-AC-1", "FR-1696-AC-2", "FR-1696-AC-3", "FR-1696-AC-4")]
pub(super) fn transition(
    previous: Option<&Forecast>,
    event: &Event,
    original: &OriginalEvidence,
) -> Result<Step, Hold> {
    let Some(previous) = previous else {
        return match event {
            Event::Issue(issue) if valid_issue(issue) => Ok(changed(
                "M63_T01",
                Forecast {
                    issue: *issue.clone(),
                    phase: Phase::Issued,
                    outcomes: Vec::new(),
                    conflicts: Vec::new(),
                    void: None,
                },
                Effect::Append,
            )),
            Event::Issue(_) => Ok(unchanged(
                "M63_T02",
                Some(Effect::Missing(
                    "immutable population, baseline and horizon",
                )),
            )),
            _ => Err(Hold::Refused("forecast is unissued")),
        };
    };
    if previous.phase.terminal()
        && matches!(
            event,
            Event::Item(_)
                | Event::ItemUnknown
                | Event::Mature
                | Event::ForeignMaturity(_)
                | Event::MatureUnknown
                | Event::Void(_)
                | Event::VoidUnknown
                | Event::Horizon(_)
        )
    {
        return Ok(unchanged("M63_T15", Some(Effect::Late)));
    }
    let step = match event {
        Event::Issue(issue) if previous.issue == **issue => {
            return Err(Hold::Refused("read original forecast issue"));
        }
        Event::Issue(_) if !previous.phase.terminal() => {
            unchanged("M63_T13", Some(Effect::Conflict))
        }
        Event::Issue(_) => return Err(Hold::Conflict),
        Event::Item(outcome) => previous.item(outcome, original),
        Event::ItemUnknown | Event::MatureUnknown => unchanged(
            "M63_T10",
            Some(Effect::Missing("original outcome coverage")),
        ),
        Event::Mature if previous.phase == Phase::PartlyMatured && previous.can_mature() => {
            let mut next = previous.clone();
            next.phase = Phase::Matured;
            changed("M63_T06", next, Effect::Append)
        }
        Event::Mature => unchanged(
            "M63_T10",
            Some(Effect::Missing("complete stored outcome set")),
        ),
        Event::ForeignMaturity(member)
            if member.validate().is_ok()
                && previous
                    .issue
                    .items
                    .iter()
                    .all(|item| &item.member != member) =>
        {
            unchanged("M63_T09", Some(Effect::Conflict))
        }
        Event::ForeignMaturity(_) => return Err(Hold::Unverified("exact out-of-population item")),
        Event::Void(reason) if previous.may_void(reason) => {
            let row = if previous.phase == Phase::Issued {
                "M63_T07"
            } else {
                "M63_T08"
            };
            let mut next = previous.clone();
            next.phase = Phase::Voided;
            next.void = Some(reason.clone());
            changed(row, next, Effect::Append)
        }
        Event::Void(_) | Event::VoidUnknown => unchanged(
            "M63_T11",
            Some(Effect::Missing("declared voiding evidence")),
        ),
        Event::Horizon(when)
            if when.domain == previous.issue.horizon.domain
                && when.milliseconds >= previous.issue.horizon.milliseconds =>
        {
            unchanged("M63_T12", Some(Effect::HorizonMiss))
        }
        Event::Horizon(_) => return Err(Hold::Unverified("original forecast horizon clock")),
        Event::Interrupted(cut) if !previous.phase.terminal() && cut.validate().is_ok() => {
            unchanged("M63_T18", Some(Effect::Resume(cut.clone())))
        }
        Event::Interrupted(_) => return Err(Hold::Unverified("interrupted forecast observer cut")),
        Event::Replay { folded } => unchanged(
            "M63_T16",
            (**folded != *previous).then_some(Effect::Divergence),
        ),
        Event::ReadOriginal(_) => return Err(Hold::Unverified("original forecast receipt lookup")),
    };
    Ok(step)
}
