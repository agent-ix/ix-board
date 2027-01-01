// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Protected effects keep the fresh native callback distinct from claim reconciliation.
use ix_factory_contracts::{
    codec,
    error::{ContractError, ErrorCode},
    permission::{OriginalGroupPermissionDisposition, PendSourcePermissionDomain, ReadOriginalGroupPermissionDisposition, SourcePermissionDomain},
    protected_effect::{ClaimDisposition, EffectIdentity, EffectInput, NativeClaimRead},
};

use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Dispatch {
    decision: Original,
    identity: EffectIdentity,
    claim: EffectInput,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Outcome<T> {
    Original(NativeClaimRead),
    Invoked(T),
}

trait NativeExecutor {
    fn with_protected_effect<T>(
        &self,
        request: &Dispatch,
        only_fresh: impl FnOnce(&NativeClaimRead) -> Result<T, Refusal>,
    ) -> Result<Outcome<T>, Refusal>;
}

struct Unavailable;

impl NativeExecutor for Unavailable {
    fn with_protected_effect<T>(
        &self,
        _: &Dispatch,
        _: impl FnOnce(&NativeClaimRead) -> Result<T, Refusal>,
    ) -> Result<Outcome<T>, Refusal> {
        Err(Refusal::MissingRuntime)
    }
}

impl Dispatch {
    fn validate(&self, attempt: &Attempt) -> Result<(), Refusal> {
        valid(&self.identity)?;
        valid(&self.claim)?;
        if self.identity.intent != attempt.intent
            || self.identity.attempt != attempt.attempt
            || self.identity.recovery_lookup != attempt.lookup
            || self.claim.facts.reservation.as_ref() != Some(&attempt.reservation)
            || self.claim.event != "ix://agent-ix/ix-board/m31_dispatch_claim_request"
            || self.claim.row_id != "M31-T10"
            || self.claim.actor != "provider_adapter"
            || self.claim.model != self.identity.model
            || self.claim.clock != self.identity.clock
            || self.claim.facts.native_claim.is_some()
            || self.claim.facts.provider.is_some()
        {
            return Err(Refusal::Scope);
        }
        let admission = self.claim.facts.admission.as_ref().ok_or(Refusal::Scope)?;
        self.identity.validate_binding(&admission.binding).map_err(|_| Refusal::Scope)
    }
}

#[implements("FR-1690-AC-2", "FR-1691-AC-2", "FR-1592-AC-2")]
fn execute<T>(
    native: &impl NativeExecutor,
    request: &Dispatch,
    attempt: &Attempt,
    account_before_send: impl FnOnce(&NativeClaimRead) -> Result<(), Refusal>,
    provider: impl FnOnce() -> Result<T, Refusal>,
) -> Result<Outcome<T>, Refusal> {
    request.validate(attempt)?;
    native.with_protected_effect(request, |original| {
        if original.disposition != ClaimDisposition::Spent {
            return Err(Refusal::Scope);
        }
        request.identity.validate_binding(&original.binding).map_err(|_| Refusal::Scope)?;
        account_before_send(original)?;
        provider()
    })
}

/// The installed boundary has no authenticated native claim context or local provider callback.
pub(in crate::plan::authority) fn dispatch(
    journal: &mut journal::Journal<'_>,
    request: &Dispatch,
    decision: &Record,
) -> Result<(), Hold> {
    let attempt = decision.effects.iter().find_map(|effect| match effect {
        Effect::Invoke { attempt } => Some(attempt),
        _ => None,
    }).ok_or(Hold::Refused("no original delivery provider admission"))?;
    if request.claim.facts.current_case.as_ref() != Some(&request.identity.decision.scope) {
        return Err(Hold::Stale);
    }
    let action = |claim: &NativeClaimRead| {
        let mut projection = request.claim.clone();
        projection.row_id = "m31_t10_dispatching_1_1".into();
        projection.facts.native_claim = Some(claim.clone());
        let record = crate::fleet::ledger::declared_cases::original::boundary::protected_transition(
            &request.identity,
            &projection,
        ).map_err(|_| Refusal::Reconcile("M31 original spend projection".into()))?;
        if record.claim.as_ref() != Some(claim) {
            return Err(Refusal::Conflict);
        }
        Ok(())
    };
    super::super::coordination::ingress::require(journal, "Custody", request)?;
    execute(&Unavailable, request, attempt, action, || Err::<(), _>(Refusal::MissingRuntime))?;
    Ok(())
}

pub(in crate::plan::authority) fn decision(request: &Dispatch) -> &Original {
    &request.decision
}

/// A resolved domain is authenticated by the native owner. Only a positive independent read
/// can supply verified non-enrollment.
pub(super) enum Domain {
    Enrolled(Box<SourcePermissionDomain>),
    NotEnrolled(OriginalEvidence),
}

pub(super) trait PermissionOwner {
    fn domain(&mut self, prior: &Record) -> Result<Domain, ContractError>;
    fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError>;
    fn original(
        &mut self,
        request: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError>;
}

impl PermissionOwner for Unavailable {
    fn domain(&mut self, _: &Record) -> Result<Domain, ContractError> {
        Err(unsupported())
    }

    fn pend(&mut self, _: &PendSourcePermissionDomain) -> Result<(), ContractError> {
        Err(unsupported())
    }

    fn original(&mut self, _: &ReadOriginalGroupPermissionDisposition) -> Result<OriginalGroupPermissionDisposition, ContractError> {
        Err(unsupported())
    }
}

fn unsupported() -> ContractError {
    ContractError::new(ErrorCode::UnsupportedBoundary, "qualified Runtime permission owner unavailable")
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) enum Pending {
    Compare(PendSourcePermissionDomain),
    NotEnrolled(OriginalEvidence),
}

pub(super) fn pending_with(
    native: &mut impl PermissionOwner,
    prior: &Record,
    next: &Record,
    operation: &Original,
) -> Result<Pending, Refusal> {
    match native.domain(prior).map_err(|_| Refusal::MissingRuntime)? {
        Domain::Enrolled(domain) => {
            if domain.source != prior.input.scope.subject {
                return Err(Refusal::Scope);
            }
            let mut original = next.input.occurrence.clone();
            original.bytes = serde_json::to_vec(&next.input).map_err(|_| Refusal::Scope)?;
            let request = PendSourcePermissionDomain {
                operation: QualifiedRef { kind: "merge_source_invalidation".into(), issuer: operation.issuer.clone(), issued_id: operation.id.clone() },
                domain: *domain,
                invalidation: original,
                causal_input: next.input.occurrence.clone(),
                previous_owner_revision: prior.revision()?.to_string(),
                reason: next.row.clone(),
            };
            codec::encode(&request).map_err(|_| Refusal::Scope)?;
            Ok(Pending::Compare(request))
        }
        Domain::NotEnrolled(original) => {
            valid(&original)?;
            if original.source.subject.kind != "source_not_enrolled" { return Err(Refusal::Scope); }
            Ok(Pending::NotEnrolled(original))
        }
    }
}

#[implements("FR-1690-AC-4")]
pub(super) fn pend_with(native: &mut impl PermissionOwner, expected: &Pending) -> Result<PendingReceipt, Refusal> {
    let Pending::Compare(request) = expected else {
        let Pending::NotEnrolled(original) = expected else { return Err(Refusal::Scope); };
        return Ok(PendingReceipt::NotEnrolled(original.clone()));
    };
    let query = ReadOriginalGroupPermissionDisposition { operation: request.operation.clone(), domain: request.domain.clone() };
    let receipt = match native.original(&query) {
        Ok(receipt) => receipt,
        Err(error) if error.code == ErrorCode::NoRecord => {
            native.pend(request).map_err(|_| Refusal::Reconcile("original native source pend".into()))?;
            native.original(&query).map_err(|_| Refusal::Reconcile("original native source pend".into()))?
        }
        Err(_) => return Err(Refusal::Reconcile("original native source pend".into())),
    };
    valid(&receipt)?;
    let bytes = codec::encode(request).map_err(|_| Refusal::Scope)?;
    if receipt.operation != request.operation || receipt.domain != request.domain || receipt.request_bytes != bytes {
        return Err(Refusal::Conflict);
    }
    Ok(PendingReceipt::Pended(Box::new(receipt)))
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) enum PendingReceipt {
    Pended(Box<OriginalGroupPermissionDisposition>),
    NotEnrolled(OriginalEvidence),
}

pub(in crate::plan::authority) fn pending(prior: &Record, next: &Record, operation: &Original) -> Result<Pending, Hold> {
    pending_with(&mut Unavailable, prior, next, operation).map_err(Into::into)
}

pub(in crate::plan::authority) fn pend(expected: &Pending) -> Result<PendingReceipt, Hold> {
    pend_with(&mut Unavailable, expected).map_err(Into::into)
}
