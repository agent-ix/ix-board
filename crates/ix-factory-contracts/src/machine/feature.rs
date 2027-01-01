// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Exact Board-owned WorkRequest and checker evidence references (M69).

use serde::{Deserialize, Serialize};

use crate::identity::{QualifiedRef, SubjectRevision};

/// One scoped revision of the same original M01 intake.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RequestBinding {
    /// Stable WorkRequest identity.
    pub request: SubjectRevision,
    /// Stable first intake record.
    pub intake: QualifiedRef,
    /// Exact owned project.
    pub project: QualifiedRef,
    /// Current scoped case.
    pub case: SubjectRevision,
    /// Exact currently linked plan item.
    pub item: SubjectRevision,
    /// Exact tracker issue, qualified by its issuer.
    pub ticket: QualifiedRef,
}

/// One attributable criterion result in an original assessment cut.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CriterionResult {
    /// Immutable named criterion and its revision.
    pub criterion: SubjectRevision,
    /// Original checker evidence attributable to this criterion.
    pub evidence: SubjectRevision,
    /// The original passing or failing result.
    pub passed: bool,
}
