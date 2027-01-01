// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Board outcomes committed under the installed reader and original evidence fences.

use ix_factory_contracts::{Validate, identity::QualifiedRef, scope::OriginalEvidence};
use serde::{Deserialize, Serialize};

use super::{Hold, Original, journal};

mod driver;
mod evidence;
mod feature;
mod forecast;
#[cfg(test)]
mod forecast_cases;
mod improvement;
mod model;
mod obligation;
mod one_shot;

pub(in crate::plan::authority) use driver::Record;
pub(crate) use driver::{advance, advance_declared, inspect, list_duties, submit};
pub(in crate::plan::authority) use evidence::{ReadScope, publication};
pub(in crate::plan::authority) use feature::Planned;

pub(super) const CODEC: &str = "board.coordination.outcomes.v1";
pub(super) const METHOD_SCOPE_CODEC: &str = "board.coordination.m70-scope.v1";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Machine {
    Forecast,
    Improvement,
    Obligation,
    Feature,
}

impl Machine {
    const fn label(self) -> &'static str {
        match self {
            Self::Forecast => "M63",
            Self::Improvement => "M66",
            Self::Obligation => "M68",
            Self::Feature => "M69",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum Data {
    Forecast(Box<forecast::Event>),
    Improvement(Box<improvement::Event>),
    Obligation(Box<obligation::Event>),
    Feature(Box<feature::Event>),
}

impl Data {
    fn machine(&self) -> Machine {
        match self {
            Self::Forecast(_) => Machine::Forecast,
            Self::Improvement(_) => Machine::Improvement,
            Self::Obligation(_) => Machine::Obligation,
            Self::Feature(_) => Machine::Feature,
        }
    }

    fn event(&self) -> &'static str {
        use feature::Event as F;
        use forecast::Event as P;
        use improvement::Event as I;
        use obligation::Event as O;
        match self {
            Self::Forecast(event) => match event.as_ref() {
                P::Issue(_) => "E257",
                P::Item(_) | P::ItemUnknown => "E480",
                P::Mature | P::MatureUnknown | P::ForeignMaturity(_) => "E258",
                P::Void(_) | P::VoidUnknown => "E259",
                P::Horizon(_) => "E481",
                P::Interrupted(_) => "E228",
                P::Replay { .. } => "E241",
                P::ReadOriginal(_) => "M63-internal",
            },
            Self::Improvement(event) => match event.as_ref() {
                I::Propose(_) => "E267",
                I::Apply(_) | I::MissingBaseline | I::ApplyRefused => "E268",
                I::Samples(_) => "E269",
                I::Verdict(_) => "E270",
                I::WindowElapsed { .. } => "E488",
                I::IssueJudgement(_) | I::ReadJudgement { .. } | I::ReadOriginal(_) => {
                    "M66-internal"
                }
                I::Interrupted => "E228",
            },
            Self::Obligation(event) => match event.as_ref() {
                O::Declare { .. } | O::StaleDeclaration | O::UnknownMissPolicy => "E243",
                O::Due { .. } => "E244",
                O::Assign { .. } | O::Unstaffed => "E274",
                O::Start { .. } => "E246",
                O::AssessmentStart { .. } => "E271",
                O::Wait { .. } | O::UnregisteredWait => "E493",
                O::Submit(_)
                | O::SubmitMissingArtifact
                | O::Failed { .. }
                | O::Cancelled { .. } => "E247",
                O::SubmitAssessment(_) | O::SubmitAssessmentMissingArtifact => "E272",
                O::Accept(_) | O::UnverifiedAcceptance => "E275",
                O::Return { .. } => "E492",
                O::Close { .. } => "E494",
                O::Overdue { .. } => "E248",
                O::Lapse { .. } => "E495",
                O::Waive(_) => "E276",
                O::Assessment(_) => "E273",
                O::Retire { proof, .. } if proof.subject.kind == "E066" => "E066",
                O::Retire { proof, .. } if proof.subject.kind == "E116" => "E116",
                O::Retire { .. } | O::ReadOriginal(_) | O::Late(_) => "M68-internal",
                O::OneShot(_) => "M68-one-shot-input",
            },
            Self::Feature(event) => match event.as_ref() {
                F::Found(_) => "E026",
                F::Delivered {
                    readback: false, ..
                }
                | F::Cancelled {
                    readback: false, ..
                } => "E205",
                F::Duty(_) => "E274",
                F::Arm(_) => "M69-CheckDutyArmed",
                F::Open(_) => "E271",
                F::Evidence { .. } => "E272",
                F::Check { .. } => "E278",
                F::Waive {
                    readback: false, ..
                } => "E276",
                F::Waive { readback: true, .. } => "M69-CheckWaiverReadback",
                F::Rework {
                    readback: false, ..
                } => "E012",
                F::Due { .. } => "M69-CheckDueReadback",
                F::SettleClock { .. } => "M69-CheckDutySettled",
                _ => "M69-FeatureDecision",
            },
        }
    }
}

/// A retained owner command. Admission still compares independent source records.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Command {
    program: String,
    subject: QualifiedRef,
    expected_revision: u64,
    common_revision: String,
    actor: String,
    original: OriginalEvidence,
    data: Data,
}
impl Command {
    pub(in crate::plan::authority) fn subject_for(&self, machine: Machine) -> Result<String, Hold> {
        if self.data.machine() == machine {
            Ok(self.subject.issued_id.clone())
        } else {
            Err(Hold::Refused("scoped Board outcome machine"))
        }
    }

    pub(in crate::plan::authority) fn selects(&self, machine: Machine, selector: &str) -> bool {
        self.data.machine() == machine && self.subject.issued_id == selector
    }

    fn check(&self) -> Result<(), Hold> {
        self.subject.validate().map_err(|_| Hold::Conflict)?;
        self.original.validate().map_err(|_| Hold::Conflict)?;
        if self.common_revision != model::COMMON_REVISION
            || self.original.source.subject.kind != self.data.event()
            || self.actor.trim().is_empty()
            || self.program.trim().is_empty()
        {
            return Err(Hold::Unverified("original event, model and actor"));
        }
        Ok(())
    }

    fn event(&self) -> String {
        let kind = self.data.event();
        let owner = if matches!(
            kind,
            "E271" | "E272" | "E273" | "E243" | "E244" | "E246" | "E247" | "E248"
        ) {
            "dev-team"
        } else if matches!(kind, "E493" | "E066" | "E116") {
            "ix-runtime"
        } else {
            "ix-board"
        };
        format!("ix://agent-ix/{owner}/{kind}")
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum State {
    Forecast(Box<forecast::Forecast>),
    Improvement(Box<improvement::Improvement>),
    Obligation(Box<obligation::Duty>),
    Feature(Box<feature::Feature>),
}
impl State {
    fn name(&self) -> &'static str {
        match self {
            Self::Forecast(data) => data.phase.name(),
            Self::Improvement(data) => data.phase.name(),
            Self::Obligation(data) => data.phase.name(),
            Self::Feature(data) => data.phase.name(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum Effect {
    Append,
    Conflict,
    Reconcile,
    ObserveMiss,
    Resume(ix_factory_contracts::identity::SubjectRevision),
    Late,
    Held(String),
    Issue(Box<obligation::Request>),
    Assign(ix_factory_contracts::machine::obligation::Principal),
    Miss(ix_factory_contracts::identity::SubjectRevision),
    WithdrawMiss(ix_factory_contracts::identity::SubjectRevision),
    EnsureSuccessor(ix_factory_contracts::identity::SubjectRevision),
    ReuseSuccessor(ix_factory_contracts::identity::SubjectRevision),
    RetireClock(ix_factory_contracts::identity::SubjectRevision),
    Settle(ix_factory_contracts::identity::SubjectRevision),
    FinalNonAdmission(Box<obligation::Request>),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Emission {
    kind: String,
    original: Original,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    row: String,
    next: Option<State>,
    effects: Vec<Effect>,
    emitted: Vec<Emission>,
}

#[cfg(test)]
mod feature_cases;
#[cfg(test)]
mod improvement_cases;
#[cfg(test)]
mod one_shot_cases;
#[cfg(test)]
mod tests;
