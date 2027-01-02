// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Exact release authorization and publication owner; no direct provider writes.
pub use ix_factory_contracts::operations::release::*;
mod transition;
use ix_trace_rs::implements;
pub(crate) use transition::select;

/// Execute an exact release operation through authenticated current owning sources.
#[implements("FR-1628-AC-2", "FR-1628-AC-3")]
pub fn execute(
    store: &mut crate::cadence::owner::store::Store,
    command: &ix_factory_contracts::operations::Command,
    owners: &mut impl crate::cadence::owner::ports::Owners,
) -> Result<ix_factory_contracts::operations::Decision, ix_factory_contracts::error::ContractError>
{
    if !matches!(
        command.action,
        ix_factory_contracts::operations::Action::Release(_)
    ) {
        return Err(ix_factory_contracts::error::ContractError::new(
            ix_factory_contracts::error::ErrorCode::InvalidInput,
            "release route requires a release command",
        ));
    }
    store.execute(command, owners)
}
