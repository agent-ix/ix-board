// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Immutable measurement scope and published observations for M66.

use serde::{Deserialize, Serialize};

use super::forecast::ClockInstant;
use crate::identity::{QualifiedRef, SubjectRevision};

/// The exact approved interpretation and measurement target for an intervention.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Hypothesis {
    /// Declared measure and definition revision.
    pub measure: SubjectRevision,
    /// Exact comparison population.
    pub population: SubjectRevision,
    /// Frozen signed change required by the hypothesis in the declared measure units.
    pub expected_delta: i64,
    /// The Board rule or arrangement whose owner may authorize application.
    pub arrangement: SubjectRevision,
}

/// An original sealed measurement sample.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    /// Issuer-qualified original sample key within the sealed period.
    pub sample: QualifiedRef,
    /// Qualified sealed period and revision.
    pub period: SubjectRevision,
    /// Original series definition/revision.
    pub series: SubjectRevision,
    /// Exact measure and definition revision.
    pub measure: SubjectRevision,
    /// Exact measured population.
    pub population: SubjectRevision,
    /// Original observation interval start.
    pub start: ClockInstant,
    /// Original observation interval end.
    pub end: ClockInstant,
    /// The source's original evidence of complete coverage.
    pub coverage: SubjectRevision,
    /// The measured value in the declared units.
    pub value: i64,
}

/// Captured measurement-window and sample coverage policy.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// Exact approved D105 declaration revision.
    pub reference: SubjectRevision,
    /// Minimum distinct qualified sample count.
    pub minimum_samples: u32,
    /// Exact owner clock/arming-cause identity.
    pub clock: SubjectRevision,
    /// Original window deadline.
    pub window_end: ClockInstant,
}
