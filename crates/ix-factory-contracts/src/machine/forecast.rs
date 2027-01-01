// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Original forecast issue and item outcome inputs (M63).

use serde::{Deserialize, Serialize};

use crate::{
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
};

/// A comparison of time is valid only inside the original owner's clock domain.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClockInstant {
    /// Exact owning clock domain.
    pub domain: QualifiedRef,
    /// Original instant, in milliseconds in that domain.
    pub milliseconds: i64,
}

/// Stored prediction from the frozen issue cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum Prediction {
    /// A placement computed from the pinned baseline and applicable edges.
    Range {
        /// Earliest finish.
        earliest_ms: i64,
        /// Latest finish.
        latest_ms: i64,
    },
    /// The original availability or dependency condition prevented placement.
    Missing {
        /// Original evidence identifying the reason and its owner.
        reason: SubjectRevision,
    },
}

/// One exact owner-declared population member.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PopulationItem {
    /// Issuer-qualified population key.
    pub member: QualifiedRef,
    /// Actual owning case and captured revision.
    pub case: SubjectRevision,
    /// Exact declared source or task-kind definition.
    pub kind: SubjectRevision,
    /// The frozen forecast value for this member.
    pub prediction: Prediction,
}

/// An immutable Board issue request resolved from its original evidence.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Issue {
    /// Exact forecast definition and owning policy revision.
    pub profile: SubjectRevision,
    /// Exact source declaration and revision.
    pub population: SubjectRevision,
    /// The declared forecast kind, within the owning profile.
    pub kind: QualifiedRef,
    /// Original M04 revision when the declared profile is plan-backed.
    pub plan: Option<SubjectRevision>,
    /// Original journal interval used for the estimate.
    pub baseline: SubjectRevision,
    /// Captured horizon.
    pub horizon: ClockInstant,
    /// Frozen population in declaration order.
    pub items: Vec<PopulationItem>,
}

/// An independently verified state of an item's owning case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum TerminalOutcome {
    /// Verified delivery with the actual finish when it was evidenced.
    Delivered(Option<ClockInstant>),
    /// Verified cancellation.
    Cancelled,
}

/// Original terminal receipt for the declared population member.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ItemOutcome {
    /// The member from the frozen population.
    pub member: QualifiedRef,
    /// Its frozen case/revision to which the owner applies the terminal move.
    pub enrolled_case: SubjectRevision,
    /// Original owning process move.
    pub terminal: OriginalEvidence,
    /// The exact mapped outcome.
    pub outcome: TerminalOutcome,
}
