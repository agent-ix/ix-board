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
    if decision.provider() != Some(&request.identity.provider) {
        return Err(Hold::Refused("original delivery provider instance"));
    }
    let argument_bytes =
        serde_json::from_slice::<serde_json::Value>(&request.identity.arguments.bytes)
            .map_err(|_| Hold::Refused("typed delivery provider arguments"))?;
    if decision.provider_arguments(&request.decision).as_ref() != Some(&argument_bytes) {
        return Err(Hold::Refused("original delivery provider arguments"));
    }
    if request.claim.facts.current_case.as_ref() != Some(&request.identity.decision.scope) {
        return Err(Hold::Stale);
    }
    let (case, owner_cutoff) = decision.effect_scope().ok_or(Hold::Stale)?;
    if case.subject != request.identity.decision.scope.case
        || case.revision != request.identity.decision.scope.pre_revision
    {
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
        .min(request.identity.reservation_deadline)
        .min(owner_cutoff);
    super::super::coordination::ingress::require_delivery(journal, "Custody", request)?;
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
    super::super::coordination::ingress::require_delivery(journal, "Reconciliation", request)?;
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
            let scope: SubjectRevision =
                codec::decode(&original.bytes).map_err(|_| Refusal::Scope)?;
            if original.source.subject.kind != "source_not_enrolled"
                || scope != prior.input.scope.subject
            {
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
        fixture_for(provider, scope)
    }

    pub(super) fn fixture_for(
        provider: &str,
        scope: ix_factory_contracts::scope::CaseAuthorityCut,
    ) -> (Dispatch, Attempt, NativeClaimRead) {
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
            provider: if provider == "Linear" {
                reference("workspace", "linear")
            } else {
                reference("provider", provider)
            },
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

    #[derive(Clone, Copy, Debug)]
    pub(super) enum Fault {
        None,
        BeforeClaim,
        BeforeCallback,
        AfterProjection,
        LostReply,
    }

    pub(super) struct BoardPorts {
        native: Native,
        fault: Fault,
        entries: AtomicUsize,
        writes: AtomicUsize,
        reads: AtomicUsize,
        projections: AtomicUsize,
    }

    impl BoardPorts {
        pub(super) fn healthy(claim: NativeClaimRead) -> Self {
            Self::new(claim, Fault::None)
        }

        pub(super) fn new(claim: NativeClaimRead, fault: Fault) -> Self {
            Self {
                native: Native {
                    durable: Mutex::new(None),
                    claim,
                    lose_local_winner: matches!(fault, Fault::BeforeCallback),
                },
                fault,
                entries: AtomicUsize::new(0),
                writes: AtomicUsize::new(0),
                reads: AtomicUsize::new(0),
                projections: AtomicUsize::new(0),
            }
        }

        pub(super) fn custody(&self) -> (Option<NativeClaimRead>, usize) {
            (
                self.native.durable.lock().unwrap().clone(),
                self.writes.load(Ordering::Relaxed),
            )
        }
    }

    pub(super) fn bind_arguments(
        request: &mut Dispatch,
        claim: &mut NativeClaimRead,
        arguments: &serde_json::Value,
    ) {
        request.identity.arguments.bytes = serde_json::to_vec(arguments).unwrap();
        claim.binding.arguments = request.identity.arguments.clone();
        request
            .claim
            .facts
            .admission
            .as_mut()
            .unwrap()
            .binding
            .arguments = request.identity.arguments.clone();
    }

    pub(super) fn qualify_admission_fixture(
        db: &mut crate::program_store::MemoryStore,
        scope: &ix_factory_contracts::scope::CaseAuthorityCut,
        provider: &str,
    ) -> (Dispatch, NativeClaimRead, Vec<Input>) {
        use crate::plan::authority::coordination::ingress;
        use crate::program_registry::fetch;

        let name = &scope.program.subject.issued_id;
        let (mut request, attempt, mut native) = fixture_for(provider, scope.clone());
        let (inputs, arguments) = if provider == "GitHub" {
            let (inputs, arguments) = merge::protected_fixture(scope, &attempt);
            (inputs.to_vec(), arguments)
        } else {
            let (inputs, arguments) = closure::protected_fixture(scope, &attempt);
            (inputs.to_vec(), arguments)
        };
        for input in &inputs {
            let machine = input.scope_machine();
            let case = scope.case.issued_id.as_str();
            let tracker = (machine == Machine::Closure).then_some((case, case));
            let program = fetch(db, name).unwrap();
            let operation = journal::key("Controller", input).unwrap();
            ingress::stage_delivery(db, &operation, input.clone());
            ingress::witness(db, name, &input.owners(), &(&operation, input));
            if let Data::Merge(data) = &input.data {
                merge::witness_cut(db, data, Some(merge::fixture_candidate(&inputs[0])));
            }
            assert_eq!(
                advance(db, &program, None, &operation.id, &[machine], tracker),
                Ok(program.revision() + 1),
                "{provider} {}",
                input.event,
            );
        }
        request.decision = journal::key("Controller", inputs.last().unwrap()).unwrap();
        bind_arguments(&mut request, &mut native, &arguments);
        (request, native, inputs)
    }

    pub(super) fn submit_dispatch_fixture(
        db: &mut crate::program_store::MemoryStore,
        operation: &Original,
        request: &Dispatch,
        admitted: &Input,
        ports: &mut (impl PermissionOwner + NativeExecutor),
    ) -> Result<u64, Hold> {
        use crate::plan::authority::coordination::ingress;
        use crate::program_registry::fetch;

        let scope = scope(request);
        let name = &scope.program.subject.issued_id;
        let case = scope.case.issued_id.as_str();
        let machine = admitted.scope_machine();
        let tracker = (machine == Machine::Closure).then_some((case, case));
        let program = fetch(db, name).unwrap();
        ingress::stage_delivery_dispatch(db, operation, request.clone());
        ingress::witness(db, name, &admitted.owners(), request);
        ingress::witness(db, name, &["Reconciliation"], request);
        if let Data::Merge(data) = &admitted.data {
            merge::witness_cut(db, data, None);
        }
        advance_with_ports(
            db,
            &program,
            None,
            &operation.id,
            &[machine],
            tracker,
            ports,
        )
    }

    impl NativeExecutor for BoardPorts {
        fn with_protected_effect<T>(
            &self,
            request: &Dispatch,
            only_fresh: impl FnOnce(&NativeClaimRead) -> Result<T, Refusal>,
        ) -> Result<Outcome<T>, Refusal> {
            if matches!(self.fault, Fault::BeforeClaim) {
                return Err(Refusal::Reconcile(
                    "fixture interrupted before native claim",
                ));
            }
            self.native.with_protected_effect(request, |read| {
                self.entries.fetch_add(1, Ordering::Relaxed);
                only_fresh(read)
            })
        }

        fn send(&self, _: &Dispatch, cutoff: u64) -> Result<(), Refusal> {
            assert!(cutoff == 80 || cutoff == 81);
            self.writes.fetch_add(1, Ordering::Relaxed);
            if matches!(self.fault, Fault::LostReply) {
                return Err(Refusal::Reconcile("fixture lost reply after send"));
            }
            Ok(())
        }

        fn original_claim(&self, _: &Dispatch) -> Result<NativeClaimRead, Refusal> {
            self.reads.fetch_add(1, Ordering::Relaxed);
            self.native
                .durable
                .lock()
                .unwrap()
                .clone()
                .ok_or(Refusal::MissingRuntime)
        }

        fn now(&self, _: &QualifiedRef) -> Result<u64, Refusal> {
            Ok(
                if matches!(self.fault, Fault::AfterProjection)
                    && self.projections.load(Ordering::Relaxed) != 0
                {
                    90
                } else {
                    10
                },
            )
        }

        fn project(&self, request: &Dispatch, claim: &NativeClaimRead) -> Result<(), Refusal> {
            assert_eq!(&request.identity.arguments, &claim.binding.arguments);
            assert_eq!(claim.disposition, ClaimDisposition::Spent);
            self.projections.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    }

    impl PermissionOwner for BoardPorts {
        fn domain(&mut self, prior: &Record) -> Result<Domain, ContractError> {
            Unavailable.domain(prior)
        }

        fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError> {
            Unavailable.pend(request)
        }

        fn original(
            &mut self,
            request: &ReadOriginalGroupPermissionDisposition,
        ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
            Unavailable.original(request)
        }
    }

    #[test]
    #[trace(
        "FR-1690-AC-2",
        "FR-1690-AC-3",
        "FR-1691-AC-2",
        "FR-1691-AC-3",
        "FR-1592-AC-2"
    )]
    fn authenticated_board_dispatch_retains_native_spend_across_each_provider_failure_cut() {
        use crate::plan::authority::coordination::assignment;
        use crate::program_store::ProgramStore;

        for provider in ["GitHub", "Linear"] {
            for fault in [
                Fault::None,
                Fault::BeforeCallback,
                Fault::AfterProjection,
                Fault::LostReply,
            ] {
                let (mut db, scope) = assignment::tests::issued_fixture();
                let name = scope.program.subject.issued_id.clone();
                let (request, native, inputs) =
                    qualify_admission_fixture(&mut db, &scope, provider);
                let admitted = inputs.last().unwrap();
                let mut ports = BoardPorts::new(native, fault);
                let dispatch = |db: &mut crate::program_store::MemoryStore,
                                request: &Dispatch,
                                ports: &mut BoardPorts| {
                    let operation = journal::key("Controller", request).unwrap();
                    submit_dispatch_fixture(db, &operation, request, admitted, ports)
                };
                if matches!(fault, Fault::None) {
                    let mut foreign = request.clone();
                    foreign
                        .identity
                        .provider
                        .issued_id
                        .push_str("-other-instance");
                    assert_eq!(
                        dispatch(&mut db, &foreign, &mut ports),
                        Err(Hold::Refused("original delivery provider instance")),
                    );
                    assert_eq!(ports.custody(), (None, 0));
                }
                let first_result = dispatch(&mut db, &request, &mut ports);
                assert_eq!(
                    first_result.is_ok(),
                    matches!(fault, Fault::None),
                    "{provider} {fault:?}: {first_result:?}; native callback {}, projections {}, provider writes {}",
                    ports.entries.load(Ordering::Relaxed),
                    ports.projections.load(Ordering::Relaxed),
                    ports.writes.load(Ordering::Relaxed),
                );
                let writes = usize::from(matches!(fault, Fault::None | Fault::LostReply));
                assert_eq!(ports.writes.load(Ordering::Relaxed), writes);
                let before = db.event_lines(&name).unwrap();
                assert!(dispatch(&mut db, &request, &mut ports).is_err());
                assert!(dispatch(&mut db, &request, &mut ports).is_err());
                let after = db.event_lines(&name).unwrap();
                let lost_callback = matches!(fault, Fault::BeforeCallback);
                assert_eq!(after.len(), before.len() + usize::from(lost_callback));
                assert_eq!(
                    ports.reads.load(Ordering::Relaxed),
                    usize::from(lost_callback)
                );
                assert_eq!(
                    ports.entries.load(Ordering::Relaxed),
                    usize::from(!lost_callback)
                );
                assert_eq!(ports.projections.load(Ordering::Relaxed), 1);
                assert_eq!(ports.writes.load(Ordering::Relaxed), writes);
                assert!(after.iter().all(|line| {
                    !line.contains("\"event\":\"E005\"")
                        && !line.contains("\"event\":\"M48-ClosureFinalized\"")
                }));
            }
        }
    }

    #[test]
    #[trace("FR-1690-AC-2", "FR-1691-AC-2")]
    fn controller_original_cannot_dispatch_a_second_qualified_attempt() {
        use crate::plan::authority::coordination::assignment;
        use crate::program_store::ProgramStore;

        let (mut db, scope) = assignment::tests::issued_fixture();
        let (merge, merge_claim, merge_inputs) =
            qualify_admission_fixture(&mut db, &scope, "GitHub");
        let (close, close_claim, close_inputs) =
            qualify_admission_fixture(&mut db, &scope, "Linear");
        let original = journal::key("Controller", &merge).unwrap();
        let mut merge_port = BoardPorts::healthy(merge_claim.clone());
        let mut close_port = BoardPorts::healthy(close_claim.clone());
        let merge_admitted = merge_inputs.last().unwrap();
        let close_admitted = close_inputs.last().unwrap();
        submit_dispatch_fixture(&mut db, &original, &merge, merge_admitted, &mut merge_port)
            .unwrap();
        let name = &scope.program.subject.issued_id;
        let retained = db.event_lines(name).unwrap();
        assert_eq!(
            submit_dispatch_fixture(&mut db, &original, &close, close_admitted, &mut close_port),
            Err(Hold::Conflict),
        );
        assert_eq!(close_port.custody(), (None, 0));
        assert_eq!(close_port.entries.load(Ordering::Relaxed), 0);
        assert_eq!(
            submit_dispatch_fixture(&mut db, &original, &merge, merge_admitted, &mut merge_port),
            Err(Hold::Unverified("reconcile original provider effect")),
        );
        assert_eq!(merge_port.custody(), (Some(merge_claim), 1));
        assert_eq!(db.event_lines(name).unwrap(), retained);
        let separate = journal::key("Controller", &close).unwrap();
        submit_dispatch_fixture(&mut db, &separate, &close, close_admitted, &mut close_port)
            .unwrap();
        assert_eq!(close_port.custody(), (Some(close_claim), 1));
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
pub(super) mod permission_tests {
    use super::super::tests::{original, reference, revision};
    use super::tests::{
        BoardPorts, Fault, bind_arguments, qualify_admission_fixture, submit_dispatch_fixture,
    };
    use super::*;
    use ix_trace_rs::trace;

    struct Participant {
        disposition: Option<OriginalGroupPermissionDisposition>,
        pends: usize,
        lose_reply: bool,
        populated: bool,
        enrolled: bool,
        handoff: Option<OwnerReceipt>,
        handoff_submissions: usize,
        provider: Option<BoardPorts>,
    }

    impl PermissionOwner for Participant {
        fn domain(&mut self, prior: &Record) -> Result<Domain, ContractError> {
            if !self.enrolled {
                let mut proof = original("source_not_enrolled", "verified original cut");
                proof.bytes = codec::encode(&prior.input.scope.subject)?;
                return Ok(Domain::NotEnrolled(proof));
            }
            Ok(Domain::Enrolled(Box::new(SourcePermissionDomain {
                native_authority: reference("authority", "runtime"),
                tenant: reference("tenant", "test"),
                source_authority: revision("owner", "merge"),
                participant: reference("participant", "board"),
                participant_epoch: "7".into(),
                domain: revision("domain", "merge"),
                membership_rule: revision("rule", "whole-source"),
                source: prior.input.scope.subject.clone(),
                scope: original("merge_scope", "candidate"),
            })))
        }

        fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError> {
            use ix_factory_contracts::permission::{PermissionScope, SourcePermissionKey};
            self.pends += 1;
            let members = if self.populated {
                vec![SourcePermissionKey {
                    participant: request.domain.participant.clone(),
                    participant_epoch: request.domain.participant_epoch.clone(),
                    source: request.domain.source.clone(),
                    guard: revision("guard", "repository"),
                    scope: PermissionScope {
                        native_authority: request.domain.native_authority.clone(),
                        tenant: request.domain.tenant.clone(),
                        case: revision("case", "original"),
                        assignment: revision("assignment", "original"),
                        assignment_epoch: "1".into(),
                        native_generation: reference("generation", "original"),
                        first_e160: reference("E160", "original"),
                        intent: reference("intent", "original"),
                        admission: reference("E199", "original"),
                        transition: revision("transition", "original"),
                    },
                }]
            } else {
                Vec::new()
            };
            self.disposition = Some(OriginalGroupPermissionDisposition {
                operation: request.operation.clone(),
                request_bytes: codec::encode(request)?,
                domain: request.domain.clone(),
                members,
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

        fn read_handoff(
            &mut self,
            request: &OwnerRequest,
        ) -> Result<Option<OwnerReceipt>, Refusal> {
            Ok(self
                .handoff
                .as_ref()
                .filter(|accepted| &accepted.request == request)
                .cloned())
        }

        fn accept_handoff(&mut self, request: &OwnerRequest) -> Result<(), Refusal> {
            self.handoff_submissions += 1;
            let mut receipt = original("accepted_owner_request", "original owner acknowledgement");
            receipt.source.subject.issuer = request.kind.owner().to_owned();
            self.handoff = Some(OwnerReceipt {
                request: request.clone(),
                original: receipt,
            });
            Err(Refusal::Reconcile("fixture lost owner acknowledgement"))
        }
    }

    impl NativeExecutor for Participant {
        fn with_protected_effect<T>(
            &self,
            request: &Dispatch,
            callback: impl FnOnce(&NativeClaimRead) -> Result<T, Refusal>,
        ) -> Result<Outcome<T>, Refusal> {
            assert!(
                self.disposition.is_none(),
                "the pending predecessor excludes native entry"
            );
            self.provider
                .as_ref()
                .unwrap()
                .with_protected_effect(request, callback)
        }

        fn now(&self, clock: &QualifiedRef) -> Result<u64, Refusal> {
            self.provider.as_ref().unwrap().now(clock)
        }

        fn send(&self, request: &Dispatch, cutoff: u64) -> Result<(), Refusal> {
            self.provider.as_ref().unwrap().send(request, cutoff)
        }

        fn project(&self, request: &Dispatch, claim: &NativeClaimRead) -> Result<(), Refusal> {
            self.provider.as_ref().unwrap().project(request, claim)
        }
    }

    pub(in crate::plan::authority::delivery) fn interrupt_before_claim(
        db: &mut crate::program_store::MemoryStore,
        scope: &ix_factory_contracts::scope::CaseAuthorityCut,
    ) -> Input {
        use crate::program_store::ProgramStore;

        let (request, claim, inputs) = qualify_admission_fixture(db, scope, "GitHub");
        let operation = journal::key("Controller", &request).unwrap();
        let name = &scope.program.subject.issued_id;
        let before = db.event_lines(name).unwrap().len();
        let mut native = BoardPorts::new(claim.clone(), Fault::BeforeClaim);
        let admitted = inputs.last().unwrap();
        assert_eq!(
            submit_dispatch_fixture(db, &operation, &request, admitted, &mut native),
            Err(Hold::Unverified("fixture interrupted before native claim")),
        );
        assert_eq!(native.custody(), (None, 0));
        let retained = db.event_lines(name).unwrap();
        assert_eq!(retained.len(), before + 1);
        let mut recovered = BoardPorts::healthy(claim);
        assert_eq!(
            submit_dispatch_fixture(db, &operation, &request, admitted, &mut recovered),
            Err(Hold::Unverified("native protected effect boundary")),
        );
        assert_eq!(recovered.custody(), (None, 0));
        assert_eq!(db.event_lines(name).unwrap(), retained);
        merge::unused_expiry_fixture(&inputs)
    }

    pub(in crate::plan::authority::delivery) fn settle_unused(
        db: &mut crate::program_store::MemoryStore,
        name: &str,
        expiry: Input,
    ) {
        use crate::plan::authority::coordination::ingress;
        use crate::program_registry::fetch;
        use crate::program_store::ProgramStore;

        let mut native = Participant {
            disposition: None,
            pends: 0,
            lose_reply: true,
            populated: false,
            enrolled: true,
            handoff: None,
            handoff_submissions: 0,
            provider: None,
        };
        let mut foreign = expiry.clone();
        let Data::Merge(data) = &mut foreign.data else {
            panic!("M47 expiry fixture")
        };
        let merge::Input::Lapse {
            custody: merge::Custody::FinalUnused { attempt, .. },
            ..
        } = data.as_mut()
        else {
            panic!("M47 unused custody fixture");
        };
        attempt.reservation.revision.push_str("-other");
        let submit = |db: &mut crate::program_store::MemoryStore,
                      proposal: &Input,
                      native: &mut Participant| {
            let operation = journal::key("Controller", proposal).unwrap();
            let program = fetch(db, name).unwrap();
            ingress::stage_delivery(db, &operation, proposal.clone());
            ingress::witness(db, name, &["Clock", "Custody"], &(&operation, proposal));
            advance_with_ports(
                db,
                &program,
                None,
                &operation.id,
                &[Machine::Merge],
                None,
                native,
            )
        };
        let before = db.event_lines(name).unwrap();
        assert_eq!(
            submit(db, &foreign, &mut native),
            Err(Hold::Refused("delivery transition does not apply")),
        );
        assert_eq!(db.event_lines(name).unwrap(), before);
        assert_eq!(native.pends, 0);
        assert_eq!(
            submit(db, &expiry, &mut native),
            Err(Hold::Unverified("original native source pend"))
        );
        let revision = submit(db, &expiry, &mut native).unwrap();
        let settled = db.event_lines(name).unwrap();
        let publications = settled
            .iter()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .filter(|line| line["payload"]["event"] == "E423")
            .collect::<Vec<_>>();
        assert_eq!(publications.len(), 1);
        assert_eq!(
            publications[0]["payload"]["source_input"],
            serde_json::to_value(&expiry.occurrence).unwrap()
        );
        assert_eq!(submit(db, &expiry, &mut native), Ok(revision));
        assert_eq!(db.event_lines(name).unwrap(), settled);
        assert_eq!(native.pends, 1);
    }

    pub(in crate::plan::authority::delivery) fn assert_original_handoff(
        db: &mut crate::program_store::MemoryStore,
        name: &str,
        machine: Machine,
        request: &OwnerRequest,
    ) {
        use crate::plan::authority::coordination::ingress;
        use crate::program_registry::fetch;
        use crate::program_store::ProgramStore;

        let mut owner = Participant {
            disposition: None,
            pends: 0,
            lose_reply: false,
            populated: false,
            enrolled: false,
            handoff: None,
            handoff_submissions: 0,
            provider: None,
        };
        let operation = journal::key("Controller", &request.id).unwrap();
        let before = db.event_lines(name).unwrap().len();
        let mut deliver = |owner: &mut Participant| {
            let program = fetch(db, name).unwrap();
            ingress::stage_owner_request(
                db,
                &operation,
                request.decision.clone(),
                request.id.clone(),
            );
            ingress::witness(db, name, &[request.kind.owner()], request);
            advance_with_ports(db, &program, None, &operation.id, &[machine], None, owner)
        };
        assert_eq!(
            deliver(&mut owner),
            Err(Hold::Unverified("fixture lost owner acknowledgement"))
        );
        let accepted = deliver(&mut owner).unwrap();
        assert_eq!(deliver(&mut owner), Ok(accepted));
        assert_eq!(owner.handoff_submissions, 1);
        assert_eq!(db.event_lines(name).unwrap().len(), before + 1);
    }

    #[test]
    #[trace("FR-1690-AC-4")]
    fn empty_native_domain_is_fenced_and_lost_reply_reads_same_original() {
        let mut participant = Participant {
            disposition: None,
            pends: 0,
            lose_reply: true,
            populated: false,
            enrolled: true,
            handoff: None,
            handoff_submissions: 0,
            provider: None,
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
    fn authenticated_pending_fence_excludes_competitors_and_resumes_both_domain_sizes() {
        use crate::plan::authority::coordination::{assignment, ingress};
        use crate::program_registry::fetch;
        use crate::program_store::ProgramStore;

        for (populated, claim_first) in [(false, false), (true, false), (true, true)] {
            let (mut db, case) = assignment::tests::issued_fixture();
            let name = case.program.subject.issued_id.clone();
            let (mut dispatch, attempt, mut claim) =
                super::tests::fixture_for("GitHub", case.clone());
            let (inputs, arguments) = merge::protected_fixture(&case, &attempt);
            let first = &inputs[0];
            let admitted = inputs.last().unwrap();
            for input in &inputs {
                let program = fetch(&mut db, &name).unwrap();
                let operation = journal::key("Controller", input).unwrap();
                ingress::stage_delivery(&mut db, &operation, input.clone());
                ingress::witness(&mut db, &name, &input.owners(), &(&operation, input));
                if let Data::Merge(data) = &input.data {
                    merge::witness_cut(&mut db, data, Some(merge::fixture_candidate(first)));
                }
                advance(
                    &mut db,
                    &program,
                    None,
                    &operation.id,
                    &[Machine::Merge],
                    None,
                )
                .unwrap();
            }
            dispatch.decision = journal::key("Controller", admitted).unwrap();
            bind_arguments(&mut dispatch, &mut claim, &arguments);
            let predecessor = dispatch.decision.clone();
            let expected_lookup = attempt.lookup.clone();
            let invalidation = Input {
                scope: Scope {
                    revision: 5,
                    ..admitted.scope.clone()
                },
                event: "ix://agent-ix/ix-board/E201".into(),
                actor: "github_observer".into(),
                occurrence: original("E201", "original ambiguous merge"),
                data: Data::Merge(Box::new(merge::Input::Uncertain(attempt))),
            };
            let mut native = Participant {
                disposition: None,
                pends: 0,
                lose_reply: true,
                populated,
                enrolled: true,
                handoff: None,
                handoff_submissions: 0,
                provider: claim_first.then(|| BoardPorts::healthy(claim.clone())),
            };
            let submit = |db: &mut crate::program_store::MemoryStore,
                          input: &Input,
                          port: &mut Participant| {
                let program = fetch(db, &name).unwrap();
                let operation = journal::key("Controller", input).unwrap();
                ingress::stage_delivery(db, &operation, input.clone());
                ingress::witness(
                    db,
                    &name,
                    &["Reconciliation", "Custody"],
                    &(&operation, input),
                );
                advance_with_ports(
                    db,
                    &program,
                    None,
                    &operation.id,
                    &[Machine::Merge],
                    None,
                    port,
                )
            };
            let dispatch_operation = journal::key("Controller", &dispatch).unwrap();
            let dispatch_through_board =
                |db: &mut crate::program_store::MemoryStore, port: &mut Participant| {
                    let program = fetch(db, &name).unwrap();
                    ingress::stage_delivery_dispatch(db, &dispatch_operation, dispatch.clone());
                    ingress::witness(db, &name, &admitted.owners(), &dispatch);
                    ingress::witness(db, &name, &["Reconciliation"], &dispatch);
                    if let Data::Merge(data) = &admitted.data {
                        merge::witness_cut(db, data, None);
                    }
                    advance_with_ports(
                        db,
                        &program,
                        None,
                        &dispatch_operation.id,
                        &[Machine::Merge],
                        None,
                        port,
                    )
                };
            if claim_first {
                dispatch_through_board(&mut db, &mut native).unwrap();
                assert_eq!(
                    native.provider.as_ref().unwrap().custody(),
                    (Some(claim.clone()), 1)
                );
            } else {
                let operation = journal::key("Controller", &invalidation).unwrap();
                let program = fetch(&mut db, &name).unwrap();
                ingress::stage_delivery(&mut db, &operation, invalidation.clone());
                ingress::witness(
                    &mut db,
                    &name,
                    &invalidation.owners(),
                    &(&operation, &invalidation),
                );
                assert_eq!(
                    advance(
                        &mut db,
                        &program,
                        None,
                        &operation.id,
                        &[Machine::Merge],
                        None
                    ),
                    Err(Hold::Unverified("native protected effect boundary")),
                );
                assert_eq!(
                    fetch(&mut db, &name).unwrap().revision(),
                    program.revision()
                );
            }
            let before = db.event_lines(&name).unwrap();
            assert_eq!(
                submit(&mut db, &invalidation, &mut native),
                Err(Hold::Unverified("original native source pend"))
            );
            let pending = db.event_lines(&name).unwrap();
            assert_eq!(pending.len(), before.len() + 1);
            let changed = closure::open_fixture(release::tracker_fixture(&case));
            let reused_id = journal::key("Controller", &invalidation).unwrap();
            let program = fetch(&mut db, &name).unwrap();
            ingress::stage_delivery(&mut db, &reused_id, changed.clone());
            ingress::witness(&mut db, &name, &changed.owners(), &(&reused_id, &changed));
            assert_eq!(
                advance_with_ports(
                    &mut db,
                    &program,
                    None,
                    &reused_id.id,
                    &[Machine::Closure],
                    None,
                    &mut native
                ),
                Err(Hold::Conflict),
            );
            assert_eq!(db.event_lines(&name).unwrap(), pending);
            let mut competitor = invalidation.clone();
            competitor.occurrence = original("E201", "other ambiguous merge");
            assert_eq!(
                submit(&mut db, &competitor, &mut native),
                Err(Hold::Unverified("original M47 invalidation pending"))
            );
            assert_eq!(
                dispatch_through_board(&mut db, &mut native),
                Err(Hold::Unverified(if claim_first {
                    "reconcile original provider effect"
                } else {
                    "original M47 invalidation pending"
                }))
            );
            if claim_first {
                assert_eq!(
                    native.provider.as_ref().unwrap().custody(),
                    (Some(claim), 1)
                );
            }
            let resumed = submit(&mut db, &invalidation, &mut native).unwrap();
            assert_eq!(submit(&mut db, &invalidation, &mut native), Ok(resumed));
            assert_eq!(native.pends, 1);
            assert_eq!(
                native.disposition.as_ref().unwrap().members.len(),
                usize::from(populated)
            );
            let lines = db.event_lines(&name).unwrap();
            assert_eq!(
                lines
                    .iter()
                    .filter(|line| line.contains("\"event\":\"owner_request\""))
                    .count(),
                1
            );
            let request: OwnerRequest = lines
                .iter()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
                .find(|line| line["payload"]["event"] == "owner_request")
                .map(|line| serde_json::from_value(line["payload"]["request"].clone()).unwrap())
                .expect("original compared handoff");
            assert_eq!(request.predecessor, Some(predecessor));
            assert_eq!(request.subject, expected_lookup);
            assert_eq!(request.kind, RequestKind::ReconcileOriginalMerge);
            assert_original_handoff(&mut db, &name, Machine::Merge, &request);
        }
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
            populated: false,
            enrolled: false,
            handoff: None,
            handoff_submissions: 0,
            provider: None,
        };
        assert!(matches!(
            pending_with(&mut participant, &prior, &prior, &operation),
            Ok(Pending::NotEnrolled(_))
        ));
        assert_eq!(participant.pends, 0);
    }
}
