// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M03. Compare the actual validated program document, including assignment
//! mode, roster, scope and plan. A matching revision alone cannot attest them.
use super::*;
use crate::{
    program_registry::ProgramDefinition, program_review::ProgramScope, program_store::ProgramRecord,
};

#[implements("FR-055-AC-19", "FR-055-AC-11")]
pub(crate) fn same(expected: &ProgramDefinition, observed: &ProgramDefinition) -> bool {
    expected.revision() == observed.revision()
        && expected.revision() > 0
        && expected
            .scope()
            .to_body()
            .ok()
            .zip(observed.scope().to_body().ok())
            .is_some_and(|(a, b)| a == b)
}

#[implements("FR-055-AC-19")]
pub(crate) fn published(scope: &ProgramScope, revision: u64, record: &ProgramRecord) -> bool {
    record.name == scope.program
        && revision.checked_add(1) == Some(record.revision)
        && scope.to_body().is_ok_and(|body| body == record.body)
}
