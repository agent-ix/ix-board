// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Production entry boundary. Uninstalled source adapters cannot expose storage primitives.

use super::*;
use ix_factory_contracts::scope::CaseAuthorityCut;

/// Exact unverified coordinates supplied to the future original assignment/declaration adapter.
/// There is intentionally no successful production qualifier or test override.
#[implements("FR-1592-AC-8")]
fn require_original_assignment<T>(
    key: &OriginalDecisionKey,
    scope: &CaseAuthorityCut,
) -> Result<T, ContractError> {
    key.validate()?;
    scope.validate()?;
    if key.case != scope.case
        || key.pre_revision != scope.pre_revision
        || key.case_kind != scope.declarations.case_kind.subject
    {
        return Err(mismatch());
    }
    Err(ContractError::new(
        ErrorCode::UnsupportedBoundary,
        "original M12, role/task-kind and current-read owner adapters are not installed",
    ))
}

/// Decode validity cannot authorize an E159 decision or reserve an effect.
#[implements("FR-1592-AC-8")]
pub(crate) fn record_decision(record: &OriginalDecisionRecord) -> Result<Vec<u8>, ContractError> {
    record.validate()?;
    require_original_assignment(&record.key, &record.scope)
}

/// Never reach a business CAS or E161 writer without the actual installed owner adapter.
#[implements("FR-1592-AC-8")]
pub(crate) fn commit_move(
    decision: &OriginalDecisionRecord,
    commit: &OriginalMoveCommit,
) -> Result<Vec<u8>, ContractError> {
    decision.validate()?;
    commit.validate()?;
    require_original_assignment(&decision.key, &decision.scope)
}

/// Do not publish immutable originals from unverified custody or an earlier native read.
#[implements("FR-1592-AC-8")]
pub(crate) fn read_original(request: &M29ReadRequest) -> Result<M29ReadResponse, ContractError> {
    request.validate()?;
    require_original_assignment(&request.key, &request.expected_scope)
}

#[implements("FR-1592-AC-8")]
pub(crate) fn protected_transition(
    identity: &ix_factory_contracts::protected_effect::EffectIdentity,
    input: &ix_factory_contracts::protected_effect::EffectInput,
) -> Result<ix_factory_contracts::protected_effect::EffectRecord, ContractError> {
    identity.validate()?;
    input.validate()?;
    require_original_assignment(&identity.decision.key, &identity.decision.scope)
}

#[implements("FR-1592-AC-8")]
pub(crate) fn protected_lookup(
    request: &ix_factory_contracts::protected_effect::EffectLookup,
) -> Result<ix_factory_contracts::protected_effect::EffectReadback, ContractError> {
    request.validate()?;
    require_original_assignment(
        &request.identity.decision.key,
        &request.identity.decision.scope,
    )
}
