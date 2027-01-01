// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Protected effects keep the fresh native callback distinct from claim reconciliation.
use ix_factory_contracts::{
    codec,
    error::{ContractError, ErrorCode},
    permission::{
        OriginalGroupPermissionDisposition, PendSourcePermissionDomain,
        ReadOriginalGroupPermissionDisposition, SourcePermissionDomain,
    },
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
#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::plan::authority) enum Outcome<T> {
    Original(Box<NativeClaimRead>),
    Invoked(T),
}

pub(in crate::plan::authority) trait NativeExecutor {
    fn with_protected_effect<T>(
        &self,
        request: &Dispatch,
        only_fresh: impl FnOnce(&NativeClaimRead) -> Result<T, Refusal>,
    ) -> Result<Outcome<T>, Refusal>;

    /// Invoke the exact conditional operation while the native callback is live.
    fn send(&self, _: &Dispatch, _: u64) -> Result<(), Refusal> {
        Err(Refusal::MissingRuntime)
    }

    /// Read the original native claim after loss. This method grants no send authority.
    fn original_claim(&self, _: &Dispatch) -> Result<NativeClaimRead, Refusal> {
        Err(Refusal::MissingRuntime)
    }

    /// Read the authoritative operation clock, in its own scope.
    fn now(&self, _: &QualifiedRef) -> Result<u64, Refusal> {
        Err(Refusal::MissingRuntime)
    }

    /// Project the exact native spend into the M31 owner. A projected record alone
    /// carries reconciliation rights.
    fn project(&self, request: &Dispatch, claim: &NativeClaimRead) -> Result<(), Refusal> {
        let mut projection = request.claim.clone();
        projection.row_id = "m31_t10_dispatching_1_1".into();
        projection.facts.native_claim = Some(claim.clone());
        let record =
            crate::fleet::ledger::declared_cases::original::boundary::protected_transition(
                &request.identity,
                &projection,
            )
            .map_err(|_| Refusal::Reconcile("M31 original spend projection"))?;
        if record.claim.as_ref() != Some(claim) {
            return Err(Refusal::Conflict);
        }
        Ok(())
    }
}

pub(in crate::plan::authority) struct Unavailable;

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
        self.identity
            .validate_binding(&admission.binding)
            .map_err(|_| Refusal::Scope)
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
        request
            .identity
            .validate_binding(&original.binding)
            .map_err(|_| Refusal::Scope)?;
        account_before_send(original)?;
        provider()
    })
}

/// The installed boundary has no authenticated native claim context or local provider callback.
pub(in crate::plan::authority) fn dispatch(
    journal: &mut journal::Journal<'_>,
    _operation: &Original,
    request: &Dispatch,
    decision: &Record,
    ports: &impl NativeExecutor,
) -> Result<(), Hold> {
    let attempt = decision
        .effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Invoke { attempt } => Some(attempt),
            _ => None,
        })
        .ok_or(Hold::Refused("no original delivery provider admission"))?;
    let argument_bytes =
        serde_json::from_slice::<serde_json::Value>(&request.identity.arguments.bytes)
            .map_err(|_| Hold::Refused("typed delivery provider arguments"))?;
    if decision.provider_arguments().as_ref() != Some(&argument_bytes) {
        return Err(Hold::Refused("original delivery provider arguments"));
    }
    if request.claim.facts.current_case.as_ref() != Some(&request.identity.decision.scope) {
        return Err(Hold::Stale);
    }
    request.validate(attempt).map_err(Refusal::hold)?;
    let admission = request.claim.facts.admission.as_ref().ok_or(Hold::Stale)?;
    if admission.scope != request.identity.decision.scope
        || admission.conflict_key != request.identity.conflict_key
        || admission.policy != request.identity.policy
    {
        return Err(Hold::Conflict);
    }
    let cutoff = admission
        .effective_deadline
        .min(request.identity.authorization_deadline)
        .min(request.identity.reservation_deadline);
    super::super::coordination::ingress::require(journal, "Custody", request)?;
    check_cutoff(ports, request, cutoff).map_err(Refusal::hold)?;
    let handoff = Handoff {
        key: handoff_key(request)?,
        request: request.clone(),
        claim: None,
    };
    super::super::coordination::delivery_route::record_handoff(journal, handoff.clone())?;
    let outcome = execute(
        ports,
        request,
        attempt,
        |claim| {
            check_cutoff(ports, request, cutoff)?;
            record_claim(journal, ports, &handoff, claim)?;
            check_cutoff(ports, request, cutoff)
        },
        || ports.send(request, cutoff),
    )
    .map_err(Refusal::hold)?;
    match outcome {
        Outcome::Invoked(()) => Ok(()),
        Outcome::Original(claim) => {
            record_claim(journal, ports, &handoff, &claim).map_err(Refusal::hold)?;
            Err(Hold::Unverified("reconcile original provider effect"))
        }
    }
}

/// Durable scoped request and optional original native spend readback.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Handoff {
    pub(in crate::plan::authority) key: Original,
    pub(in crate::plan::authority) request: Dispatch,
    pub(in crate::plan::authority) claim: Option<NativeClaimRead>,
}

pub(in crate::plan::authority) fn handoff_key(request: &Dispatch) -> Result<Original, Hold> {
    journal::key("M31-delivery-handoff", &request.identity.attempt)
}

fn record_claim(
    journal: &mut journal::Journal<'_>,
    ports: &impl NativeExecutor,
    handoff: &Handoff,
    claim: &NativeClaimRead,
) -> Result<(), Refusal> {
    let request = &handoff.request;
    let admission = request
        .claim
        .facts
        .admission
        .as_ref()
        .ok_or(Refusal::Scope)?;
    request
        .identity
        .validate_binding(&claim.binding)
        .map_err(|_| Refusal::Scope)?;
    if claim.disposition != ClaimDisposition::Spent
        || claim.reservation.as_ref() != Some(&admission.reservation)
        || claim.admission.as_ref() != Some(&admission.original.source)
        || claim.clock != request.identity.clock
    {
        return Err(Refusal::Scope);
    }
    ports.project(request, claim)?;
    let mut record = handoff.clone();
    record.claim = Some(claim.clone());
    super::super::coordination::delivery_route::record_handoff(journal, record)
        .map_err(|_| Refusal::Reconcile("M31 original custody"))
}

fn check_cutoff(
    ports: &impl NativeExecutor,
    request: &Dispatch,
    cutoff: u64,
) -> Result<(), Refusal> {
    if ports.now(&request.identity.clock)? >= cutoff {
        return Err(Refusal::Reconcile("original protected effect cutoff"));
    }
    Ok(())
}

/// Original readback may finish missing Board accounting, but it has no send callback.
pub(in crate::plan::authority) fn reconcile(
    journal: &mut journal::Journal<'_>,
    request: &Dispatch,
    ports: &impl NativeExecutor,
    handoff: &Handoff,
) -> Result<(), Hold> {
    super::super::coordination::ingress::require(journal, "Reconciliation", request)?;
    if handoff.claim.is_none() {
        let claim = ports.original_claim(request).map_err(Refusal::hold)?;
        record_claim(journal, ports, handoff, &claim).map_err(Refusal::hold)?;
    }
    Err(Hold::Unverified("reconcile original provider effect"))
}

pub(in crate::plan::authority) fn decision(request: &Dispatch) -> &Original {
    &request.decision
}

pub(in crate::plan::authority) fn scope(
    request: &Dispatch,
) -> &ix_factory_contracts::scope::CaseAuthorityCut {
    &request.identity.decision.scope
}

pub(in crate::plan::authority) fn attempt(request: &Dispatch) -> &QualifiedRef {
    &request.identity.attempt
}

/// A resolved domain is authenticated by the native owner. Only a positive independent read
/// can supply verified non-enrollment.
#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::plan::authority) enum Domain {
    Enrolled(Box<SourcePermissionDomain>),
    NotEnrolled(OriginalEvidence),
}

pub(in crate::plan::authority) trait PermissionOwner {
    fn domain(&mut self, prior: &Record) -> Result<Domain, ContractError>;
    fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError>;
    fn original(
        &mut self,
        request: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError>;

    /// Read only the original handoff acknowledgement by request id from the owning port.
    fn read_handoff(&mut self, _: &OwnerRequest) -> Result<Option<OwnerReceipt>, Refusal> {
        Err(Refusal::Unknown("original delivery handoff owner"))
    }

    /// Submit the immutable original request id. The receiving owner must compare and
    /// deduplicate that id and issue its own acknowledgement.
    fn accept_handoff(&mut self, _: &OwnerRequest) -> Result<(), Refusal> {
        Err(Refusal::Unknown("delivery handoff owner"))
    }
}

impl PermissionOwner for Unavailable {
    fn domain(&mut self, _: &Record) -> Result<Domain, ContractError> {
        Err(unsupported())
    }

    fn pend(&mut self, _: &PendSourcePermissionDomain) -> Result<(), ContractError> {
        Err(unsupported())
    }

    fn original(
        &mut self,
        _: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
        Err(unsupported())
    }
}

fn unsupported() -> ContractError {
    ContractError::new(
        ErrorCode::UnsupportedBoundary,
        "qualified Runtime permission owner unavailable",
    )
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) enum Pending {
    Compare(Box<PendSourcePermissionDomain>),
    NotEnrolled(OriginalEvidence),
}

/// Compare-fence for an in-progress invalidation. Only the exact operation may resume it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct PendingFence {
    pub(in crate::plan::authority) predecessor: Original,
    pub(in crate::plan::authority) operation: Original,
    pub(in crate::plan::authority) proposal: String,
    pub(in crate::plan::authority) request: Pending,
}

pub(in crate::plan::authority) fn pending_with(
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
                operation: QualifiedRef {
                    kind: "merge_source_invalidation".into(),
                    issuer: operation.issuer.clone(),
                    issued_id: operation.id.clone(),
                },
                domain: *domain,
                invalidation: original,
                causal_input: next.input.occurrence.clone(),
                previous_owner_revision: prior.revision()?.to_string(),
                reason: next.row.clone(),
            };
            codec::encode(&request).map_err(|_| Refusal::Scope)?;
            Ok(Pending::Compare(Box::new(request)))
        }
        Domain::NotEnrolled(original) => {
            valid(&original)?;
            if original.source.subject.kind != "source_not_enrolled" {
                return Err(Refusal::Scope);
            }
            Ok(Pending::NotEnrolled(original))
        }
    }
}

#[implements("FR-1690-AC-4")]
pub(in crate::plan::authority) fn pend_with(
    native: &mut impl PermissionOwner,
    expected: &Pending,
) -> Result<PendingReceipt, Refusal> {
    let Pending::Compare(request) = expected else {
        let Pending::NotEnrolled(original) = expected else {
            return Err(Refusal::Scope);
        };
        return Ok(PendingReceipt::NotEnrolled(original.clone()));
    };
    let query = ReadOriginalGroupPermissionDisposition {
        operation: request.operation.clone(),
        domain: request.domain.clone(),
    };
    let receipt = match native.original(&query) {
        Ok(receipt) => receipt,
        Err(error) if error.code == ErrorCode::NoRecord => {
            native
                .pend(request)
                .map_err(|_| Refusal::Reconcile("original native source pend"))?;
            native
                .original(&query)
                .map_err(|_| Refusal::Reconcile("original native source pend"))?
        }
        Err(_) => return Err(Refusal::Reconcile("original native source pend")),
    };
    valid(&receipt)?;
    let bytes = codec::encode(request.as_ref()).map_err(|_| Refusal::Scope)?;
    if receipt.operation != request.operation
        || receipt.domain != request.domain
        || receipt.request_bytes != bytes
    {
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

#[cfg(test)]
mod tests {
    use super::super::tests::{original, reference, revision};
    use super::*;
    use ix_factory_contracts::{
        protected_effect::{AdmissionRead, EffectBinding, EffectFacts},
        role_turn::{OriginalDecisionKey, OriginalDecisionRecord, SelectionResult},
        scope::EvidenceCut,
    };
    use ix_trace_rs::trace;
    use std::sync::{
        Barrier, Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    fn fixture(provider: &str) -> (Dispatch, Attempt, NativeClaimRead) {
        let (_, scope) = crate::plan::authority::coordination::assignment::tests::issued_fixture();
        let selection = revision("transition", provider);
        let decision = OriginalDecisionRecord {
            key: OriginalDecisionKey {
                authority: reference("authority", "Board"),
                causal_fact: reference("cause", provider),
                move_attempt: reference("E160", provider),
                case_kind: scope.declarations.case_kind.subject.clone(),
                case: scope.case.clone(),
                pre_revision: scope.pre_revision.clone(),
            },
            decision: revision("decision", "E159"),
            causal_source: original("cause", provider),
            scope: scope.clone(),
            evidence: EvidenceCut {
                identity: revision("cut", provider),
                inputs: vec![],
                clock: original("clock", "native"),
            },
            outcome: SelectionResult::Move {
                transition: selection.clone(),
                required_receipts: vec![],
                protected: true,
            },
        };
        let attempt = Attempt {
            intent: revision("intent", provider),
            reservation: revision("E391", provider),
            lookup: reference("lookup", provider),
            attempt: reference("attempt", provider),
        };
        let identity = EffectIdentity {
            decision,
            intent: attempt.intent.clone(),
            attempt: attempt.attempt.clone(),
            conflict_key: reference("conflict", provider),
            provider: reference("provider", provider),
            arguments: original("arguments", provider),
            recovery_lookup: attempt.lookup.clone(),
            model: revision("state_machine", "M31"),
            policy: revision("policy", "p"),
            native_authority: reference("authority", "runtime"),
            clock: reference("clock", "native"),
            authorization_deadline: 100,
            reservation_deadline: 90,
            readback_budget_ms: 50,
        };
        let binding = EffectBinding {
            intent: attempt.intent.clone(),
            first_e160: identity.decision.key.move_attempt.clone(),
            attempt: attempt.attempt.clone(),
            case: scope.case.clone(),
            pre_revision: scope.pre_revision.clone(),
            assignment_epoch: scope.assignment_epoch.clone(),
            native_generation: scope.native_generation.clone(),
            provider: identity.provider.clone(),
            arguments: identity.arguments.clone(),
            recovery_lookup: attempt.lookup.clone(),
            selected_transition: selection,
            evidence_cut: identity.decision.evidence.identity.clone(),
        };
        let admission = AdmissionRead {
            original: original("admission", provider),
            binding: binding.clone(),
            scope: scope.clone(),
            reservation: attempt.reservation.clone(),
            authorization: revision("authorization", provider),
            conflict_key: identity.conflict_key.clone(),
            policy: identity.policy.clone(),
            clock: identity.clock.clone(),
            effective_deadline: 90,
        };
        let spend = NativeClaimRead {
            original: original("claim", provider),
            binding,
            disposition: ClaimDisposition::Spent,
            reservation: Some(attempt.reservation.clone()),
            admission: Some(admission.original.source.clone()),
            clock: identity.clock.clone(),
            claimed_at: Some(10),
            permission: None,
        };
        let claim = EffectInput {
            original: original("m31_dispatch_claim_request", provider),
            event: "ix://agent-ix/ix-board/m31_dispatch_claim_request".into(),
            actor: "provider_adapter".into(),
            model: identity.model.clone(),
            row_id: "M31-T10".into(),
            clock: identity.clock.clone(),
            now: 10,
            facts: Box::new(EffectFacts {
                current_case: Some(scope),
                admission: Some(admission),
                reservation: Some(attempt.reservation.clone()),
                ..Default::default()
            }),
        };
        let request = Dispatch {
            decision: Original {
                issuer: "Board".into(),
                id: "owner-commit".into(),
            },
            identity,
            claim,
        };
        (request, attempt, spend)
    }

    struct Native {
        durable: Mutex<Option<NativeClaimRead>>,
        claim: NativeClaimRead,
        lose_local_winner: bool,
    }

    impl NativeExecutor for Native {
        fn with_protected_effect<T>(
            &self,
            _: &Dispatch,
            only_fresh: impl FnOnce(&NativeClaimRead) -> Result<T, Refusal>,
        ) -> Result<Outcome<T>, Refusal> {
            {
                let mut durable = self.durable.lock().unwrap();
                if let Some(original) = &*durable {
                    return Ok(Outcome::Original(Box::new(original.clone())));
                }
                *durable = Some(self.claim.clone());
            }
            if self.lose_local_winner {
                return Err(Refusal::Reconcile("native handoff lost"));
            }
            only_fresh(&self.claim).map(Outcome::Invoked)
        }
    }

    #[test]
    #[trace("FR-1592-AC-2", "FR-1690-AC-2", "FR-1691-AC-2")]
    fn concurrent_original_consumers_send_only_from_fresh_callback() {
        for provider in ["GitHub", "Linear"] {
            let (request, attempt, spend) = fixture(provider);
            request.validate(&attempt).unwrap();
            let native = Native {
                durable: Mutex::new(None),
                claim: spend.clone(),
                lose_local_winner: false,
            };
            let entered = Barrier::new(2);
            let done_reading = Barrier::new(2);
            let writes = AtomicUsize::new(0);
            std::thread::scope(|threads| {
                let fresh = threads.spawn(|| {
                    execute(
                        &native,
                        &request,
                        &attempt,
                        |_| {
                            entered.wait();
                            done_reading.wait();
                            Ok(())
                        },
                        || Ok(writes.fetch_add(1, Ordering::Relaxed)),
                    )
                });
                entered.wait();
                let replay = execute(
                    &native,
                    &request,
                    &attempt,
                    |_| panic!("original entered callback"),
                    || Ok(writes.fetch_add(1, Ordering::Relaxed)),
                );
                done_reading.wait();
                assert_eq!(replay, Ok(Outcome::Original(Box::new(spend.clone()))));
                assert_eq!(fresh.join().unwrap(), Ok(Outcome::Invoked(0)));
            });
            assert_eq!(writes.load(Ordering::Relaxed), 1, "{provider}");
        }
    }

    #[test]
    #[trace(
        "FR-1592-AC-2",
        "FR-1690-AC-2",
        "FR-1690-AC-3",
        "FR-1691-AC-2",
        "FR-1691-AC-3"
    )]
    fn lost_native_handoff_or_failed_projection_keeps_attempt_without_sending() {
        for provider in ["GitHub", "Linear"] {
            let (request, attempt, spend) = fixture(provider);
            request.validate(&attempt).unwrap();
            for before_callback in [true, false] {
                let native = Native {
                    durable: Mutex::new(None),
                    claim: spend.clone(),
                    lose_local_winner: before_callback,
                };
                let first = execute::<()>(
                    &native,
                    &request,
                    &attempt,
                    |_| Err(Refusal::Reconcile("projection not confirmed")),
                    || panic!("provider send had no custody proof"),
                );
                assert!(matches!(first, Err(Refusal::Reconcile(_))));
                let retained = native.durable.into_inner().unwrap();
                assert_eq!(retained.as_ref(), Some(&spend));
                let restart = Native {
                    durable: Mutex::new(retained),
                    claim: spend.clone(),
                    lose_local_winner: false,
                };
                let recovered = execute::<()>(
                    &restart,
                    &request,
                    &attempt,
                    |_| panic!("replay callback"),
                    || panic!("replay write"),
                );
                assert_eq!(recovered, Ok(Outcome::Original(Box::new(spend.clone()))));
            }
            let denied = execute::<()>(
                &Unavailable,
                &request,
                &attempt,
                |_| panic!("unsupported callback"),
                || panic!("unsupported write"),
            );
            assert_eq!(denied, Err(Refusal::MissingRuntime));
        }
    }
}

#[cfg(test)]
mod permission_tests {
    use super::super::tests::{original, reference, revision};
    use super::*;
    use ix_trace_rs::trace;

    struct Participant {
        disposition: Option<OriginalGroupPermissionDisposition>,
        pends: usize,
        lose_reply: bool,
    }

    impl PermissionOwner for Participant {
        fn domain(&mut self, _: &Record) -> Result<Domain, ContractError> {
            Ok(Domain::NotEnrolled(original(
                "source_not_enrolled",
                "verified",
            )))
        }

        fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError> {
            self.pends += 1;
            self.disposition = Some(OriginalGroupPermissionDisposition {
                operation: request.operation.clone(),
                request_bytes: codec::encode(request)?,
                domain: request.domain.clone(),
                members: vec![],
                fence: original("native_fence", "empty domain"),
                native_commit: revision("native_commit", "first pend"),
                audit: original("native_audit", "first pend"),
            });
            if self.lose_reply {
                return Err(ContractError::new(
                    ErrorCode::Unavailable,
                    "fixture dropped reply",
                ));
            }
            Ok(())
        }

        fn original(
            &mut self,
            _: &ReadOriginalGroupPermissionDisposition,
        ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
            self.disposition.clone().ok_or_else(|| {
                ContractError::new(ErrorCode::NoRecord, "verified empty original slot")
            })
        }
    }

    #[test]
    #[trace("FR-1690-AC-4", "FR-1592-AC-6")]
    fn empty_native_domain_is_fenced_and_lost_reply_reads_same_original() {
        let mut participant = Participant {
            disposition: None,
            pends: 0,
            lose_reply: true,
        };
        let expected = Pending::Compare(Box::new(PendSourcePermissionDomain {
            operation: reference("invalidation", "original"),
            domain: SourcePermissionDomain {
                native_authority: reference("authority", "runtime"),
                tenant: reference("tenant", "test"),
                source_authority: revision("owner", "merge"),
                participant: reference("participant", "board"),
                participant_epoch: "7".into(),
                domain: revision("domain", "merge"),
                membership_rule: revision("rule", "whole-source"),
                source: revision("merge", "candidate"),
                scope: original("merge_scope", "candidate"),
            },
            invalidation: original("invalidation", "original"),
            causal_input: original("cause", "withdrawal"),
            previous_owner_revision: "4".into(),
            reason: "review withdrawn".into(),
        }));
        assert!(matches!(
            pend_with(&mut participant, &expected),
            Err(Refusal::Reconcile(_))
        ));
        let PendingReceipt::Pended(receipt) = pend_with(&mut participant, &expected).unwrap()
        else {
            panic!("expected original native fence");
        };
        assert!(receipt.members.is_empty());
        assert_eq!(receipt.fence, original("native_fence", "empty domain"));
        assert_eq!(participant.pends, 1);
        assert!(matches!(
            pend_with(&mut Unavailable, &expected),
            Err(Refusal::Reconcile(_))
        ));
    }

    #[test]
    #[trace("FR-1690-AC-4")]
    fn unknown_domain_never_becomes_positive_non_enrollment() {
        let input = super::super::tests::batch();
        let prior = transition(None, &input, vec![]).unwrap();
        let operation = journal::key("Board", &"test").unwrap();
        assert_eq!(
            pending_with(&mut Unavailable, &prior, &prior, &operation),
            Err(Refusal::MissingRuntime)
        );
        let mut participant = Participant {
            disposition: None,
            pends: 0,
            lose_reply: false,
        };
        assert!(matches!(
            pending_with(&mut participant, &prior, &prior, &operation),
            Ok(Pending::NotEnrolled(_))
        ));
        assert_eq!(participant.pends, 0);
    }
}
