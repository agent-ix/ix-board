// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! M64 measurement owner. Public execution shares the durable Board owner protocol.
pub use ix_factory_contracts::operations::measurement::*;
mod transition;
use ix_trace_rs::implements;
pub(crate) use transition::select;
#[cfg(test)]
pub(crate) use transition::rendered_payload;

/// Execute one exact-period command through authenticated owning sources.
#[implements("FR-1695-AC-5")]
pub fn execute(
    store: &mut crate::cadence::owner::store::Store,
    command: &ix_factory_contracts::operations::Command,
    owners: &mut impl crate::cadence::owner::ports::Owners,
) -> Result<ix_factory_contracts::operations::Decision, ix_factory_contracts::error::ContractError>
{
    if !matches!(
        command.action,
        ix_factory_contracts::operations::Action::Measurement(_)
    ) {
        return Err(ix_factory_contracts::error::ContractError::new(
            ix_factory_contracts::error::ErrorCode::InvalidInput,
            "measurement route requires a measurement command",
        ));
    }
    store.execute(command, owners)
}
