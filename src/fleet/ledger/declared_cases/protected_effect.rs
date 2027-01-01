// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! The local M31 owner. M12 custody is checked at the original boundary.

use super::{CaseRecord, CaseStore, adopt};
use crate::lead::declared_policy::operating_source::OperatingSource;
use ix_factory_contracts::{
    Validate, codec,
    error::{ContractError, ErrorCode},
    identity::SubjectRevision,
    protected_effect::*,
    role_turn::SelectionResult,
};
use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

fn error(code: ErrorCode, message: &str) -> ContractError {
    ContractError::new(code, message)
}
fn mismatch() -> ContractError {
    error(
        ErrorCode::MismatchedPins,
        "M31 original scope or state differs",
    )
}
fn conflict() -> ContractError {
    error(
        ErrorCode::ConflictingOriginals,
        "M31 original identity conflicts",
    )
}
fn unavailable() -> ContractError {
    error(ErrorCode::Unavailable, "M31 owner store unavailable")
}
fn unreadable() -> ContractError {
    error(ErrorCode::Unreadable, "M31 original graph unreadable")
}
fn id<T: Serialize>(value: &T) -> Result<String, ContractError> {
    serde_json::to_string(value).map_err(|_| unreadable())
}

pub(super) fn initialize(tx: &Transaction<'_>) -> Result<(), rusqlite::Error> {
    tx.execute_batch("CREATE TABLE m31_current(intent TEXT PRIMARY KEY,attempt TEXT UNIQUE NOT NULL,adapter_attempt TEXT UNIQUE NOT NULL,
        identity BLOB NOT NULL,revision INTEGER NOT NULL,payload BLOB NOT NULL);
        CREATE TABLE m31_history(intent TEXT NOT NULL,revision INTEGER NOT NULL,payload BLOB NOT NULL,
        PRIMARY KEY(intent,revision));
        CREATE TABLE m31_original(event TEXT PRIMARY KEY,intent TEXT NOT NULL,input BLOB NOT NULL,result BLOB NOT NULL);
        CREATE TABLE m31_slot(conflict_key TEXT PRIMARY KEY,intent TEXT UNIQUE NOT NULL);
        CREATE TABLE m31_reference(reference TEXT PRIMARY KEY,intent TEXT NOT NULL,kind TEXT NOT NULL);
        CREATE TABLE m31_commit(intent TEXT PRIMARY KEY,commit_id TEXT UNIQUE NOT NULL,e160 TEXT UNIQUE NOT NULL,
        e161 TEXT UNIQUE NOT NULL,outbox TEXT UNIQUE NOT NULL,payload BLOB NOT NULL);
        CREATE TABLE m31_outbox(outbox TEXT PRIMARY KEY,intent TEXT UNIQUE NOT NULL,e161 TEXT UNIQUE NOT NULL,payload BLOB NOT NULL);
        CREATE TRIGGER m31_history_no_update BEFORE UPDATE ON m31_history BEGIN SELECT RAISE(ABORT,'immutable M31 history');END;
        CREATE TRIGGER m31_history_no_delete BEFORE DELETE ON m31_history BEGIN SELECT RAISE(ABORT,'immutable M31 history');END;
        CREATE TRIGGER m31_original_no_update BEFORE UPDATE ON m31_original BEGIN SELECT RAISE(ABORT,'immutable M31 original');END;
        CREATE TRIGGER m31_original_no_delete BEFORE DELETE ON m31_original BEGIN SELECT RAISE(ABORT,'immutable M31 original');END;
        CREATE TRIGGER m31_commit_no_update BEFORE UPDATE ON m31_commit BEGIN SELECT RAISE(ABORT,'immutable M31 commit');END;
        CREATE TRIGGER m31_commit_no_delete BEFORE DELETE ON m31_commit BEGIN SELECT RAISE(ABORT,'immutable M31 commit');END;
        CREATE TRIGGER m31_outbox_no_update BEFORE UPDATE ON m31_outbox BEGIN SELECT RAISE(ABORT,'immutable M31 outbox');END;
        CREATE TRIGGER m31_outbox_no_delete BEFORE DELETE ON m31_outbox BEGIN SELECT RAISE(ABORT,'immutable M31 outbox');END;")
}

/// Descriptive effects only. No field grants permission to invoke a provider.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reduction {
    pub record: Box<EffectRecord>,
    pub permitted_effects: Vec<String>,
    pub emitted_events: Vec<String>,
}
impl Validate for Reduction {
    fn validate(&self) -> Result<(), ContractError> {
        self.record.validate()
    }
    fn encoded_limit(&self) -> usize {
        codec::MAX_M29_RESPONSE_BYTES
    }
}

fn selected(identity: &EffectIdentity) -> &SubjectRevision {
    match &identity.decision.outcome {
        SelectionResult::Move { transition, .. } => transition,
        _ => unreachable!("validated protected intent"),
    }
}
fn binding_matches(i: &EffectIdentity, b: &EffectBinding) -> bool {
    i.validate_binding(b).is_ok()
}
fn authority_matches(i: &EffectIdentity, a: &AuthorityRead) -> bool {
    a.disposition == AuthorityDisposition::Allowed
        && a.scope == i.decision.scope
        && &a.selected_transition == selected(i)
        && a.policy == i.policy
        && a.readback_budget_ms == i.readback_budget_ms
        && i.reservation_deadline <= i.authorization_deadline.min(a.grant_expires_at)
}
fn policy_matches_at(i: &EffectIdentity, a: &AuthorityRead, start: u64) -> bool {
    authority_matches(i, a)
        && start
            .checked_add(a.intent_max_ms)
            .is_some_and(|cutoff| i.authorization_deadline <= cutoff)
}
fn current_matches(i: &EffectIdentity, f: &EffectFacts) -> bool {
    f.current_case.as_ref() == Some(&i.decision.scope)
}
fn current_committed_matches(
    i: &EffectIdentity,
    f: &EffectFacts,
    c: &ix_factory_contracts::role_turn::OriginalMoveCommit,
) -> bool {
    let mut expected = i.decision.scope.clone();
    expected.pre_revision = c.post_revision.clone();
    expected.state = c.post_state.clone();
    f.current_case.as_ref() == Some(&expected)
}
fn native_matches(r: &EffectRecord, n: &NativeClaimRead) -> bool {
    binding_matches(&r.identity, &n.binding)
        && r.reservation == n.reservation
        && r.admission.as_ref().map(|a| &a.original.source) == n.admission.as_ref()
        && n.original.source.subject.issuer == r.identity.native_authority.issuer
        && n.clock == r.identity.clock
}
#[implements("FR-1592-AC-1", "FR-1592-AC-2", "FR-1592-AC-4")]
fn admission_matches(r: &EffectRecord, a: &AdmissionRead, now: u64) -> bool {
    let i = &r.identity;
    binding_matches(i, &a.binding)
        && a.scope == i.decision.scope
        && r.reservation.as_ref() == Some(&a.reservation)
        && r.authorization.as_ref().is_some_and(|v| {
            v.original.source == a.authorization && a.effective_deadline <= v.grant_expires_at
        })
        && a.conflict_key == i.conflict_key
        && a.policy == i.policy
        && a.clock == i.clock
        && a.effective_deadline <= i.reservation_deadline
        && a.effective_deadline <= i.authorization_deadline
        && now < a.effective_deadline
}
fn provider_matches(r: &EffectRecord, p: &ProviderRead) -> bool {
    binding_matches(&r.identity, &p.binding)
        && r.claim.as_ref().map(|c| &c.original.source) == p.claim.as_ref()
        && p.original.source.subject.issuer == r.identity.provider.issuer
}
fn provider_row_matches(r: &EffectRecord, f: &EffectFacts, p: &ProviderRead) -> bool {
    provider_matches(r, p)
        && if r.state == "Reconciling" {
            r.reconciliation.as_ref().is_some_and(|c| {
                f.reconciliation
                    .as_ref()
                    .is_none_or(|supplied| supplied == c)
                    && p.original_reconciliation_claim.as_ref() == Some(&c.claim)
                    && p.original_reconciliation_acceptance.as_ref()
                        == r.reconciliation_acceptance.as_ref()
                    && r.reconciliation_acceptance.is_some()
            })
        } else {
            p.original_reconciliation_claim.is_none()
                && p.original_reconciliation_acceptance.is_none()
        }
}
fn absence(r: &EffectRecord, f: &EffectFacts) -> bool {
    f.native_claim
        .as_ref()
        .is_some_and(|n| native_matches(r, n) && n.disposition == ClaimDisposition::UnclaimedSealed)
}
fn spent(r: &EffectRecord) -> bool {
    r.claim
        .as_ref()
        .is_some_and(|n| n.disposition == ClaimDisposition::Spent)
}
fn provider_outcome(r: &EffectRecord, f: &EffectFacts, outcome: ProviderOutcome) -> bool {
    f.provider
        .as_ref()
        .is_some_and(|p| provider_row_matches(r, f, p) && p.outcome == outcome)
}
fn control(r: &EffectRecord, f: &EffectFacts, kind: ControlKind) -> bool {
    f.control
        .as_ref()
        .is_some_and(|c| binding_matches(&r.identity, &c.binding) && c.kind == kind)
}
fn reconciliation_matches(r: &EffectRecord, f: &EffectFacts) -> bool {
    f.reconciliation.as_ref().is_some_and(|c| {
        valid_custody(r, c) && r.reconciliation.as_ref().is_none_or(|old| old == c)
    })
}
fn valid_custody(r: &EffectRecord, c: &ReconciliationRead) -> bool {
    binding_matches(&r.identity, &c.binding)
        && c.principal != r.identity.decision.scope.holder
        && c.principal != r.identity.provider
        && c.ordinal > 0
        && !c.epoch.is_empty()
        && r.claim.as_ref().map(|n| &n.original.source) == c.native_claim.as_ref()
}
fn reconciliation_due(r: &EffectRecord, f: &EffectFacts) -> bool {
    r.reconciliation.as_ref().is_some_and(|original| {
        f.reconciliation_due.as_ref().is_some_and(|due| {
            due.clock == original.clock
                && due.original.source.subject.issuer == original.clock.issuer
                && due.tick >= original.deadline
                && due.obligation == original.obligation
                && due.claim == original.claim
                && due.epoch == original.epoch
                && due.ordinal == original.ordinal
                && due.budget == original.budget
        })
    })
}
fn commit_matches(
    r: &EffectRecord,
    c: &ix_factory_contracts::role_turn::OriginalMoveCommit,
) -> bool {
    let d = &r.identity.decision;
    c.key == d.key
        && c.decision == d.decision
        && &c.transition == selected(&r.identity)
        && c.protected_effect.as_ref().is_some_and(|p| {
            p.commit.source == c.owning_commit
                && p.first_e160 == d.key.move_attempt
                && p.intent == r.identity.intent.subject
                && r.reservation.as_ref() == Some(&p.reservation.source)
                && r.claim.as_ref().is_some_and(|n| n.original == p.claim)
                && r.provider_result.as_ref().is_some_and(|v| {
                    v.original == p.provider_receipt && v.outcome == ProviderOutcome::Applied
                })
        })
        && c.owning_commit.subject.issuer == d.key.authority.issuer
        && c.e161.subject.issuer == d.key.authority.issuer
        && c.outbox.issuer == d.key.authority.issuer
}
fn correction_matches(r: &EffectRecord, c: &CorrectionRead) -> bool {
    binding_matches(&r.identity, &c.binding)
        && r.provider_result
            .as_ref()
            .is_some_and(|p| p.original.source == c.provider_result)
        && c.original.source.subject.issuer == r.identity.decision.key.authority.issuer
        && c.commit.as_ref().is_some_and(|v| {
            v.key.case == r.identity.decision.key.case
                && v.e161 == c.original.source
                && v.owning_commit.subject.issuer == r.identity.decision.key.authority.issuer
                && v.outbox.issuer == r.identity.decision.key.authority.issuer
        })
}

/// Every named accepted predicate compares real local state and typed external original facts.
fn guard(r: &EffectRecord, input: &EffectInput, name: &str, competing: bool) -> bool {
    let i = &r.identity;
    let f = &input.facts;
    let authorized = f
        .authority
        .as_ref()
        .is_some_and(|a| policy_matches_at(i, a, r.inputs.first().map_or(input.now, |v| v.now)));
    let live = input.now < i.authorization_deadline;
    let reservation_live = input.now < i.reservation_deadline;
    let due = input.now >= i.reservation_deadline;
    let provider_known = f
        .provider
        .as_ref()
        .is_some_and(|p| provider_row_matches(r, f, p));
    match name {
        "caller_grant_revision_and_guards_all_true" => authorized && current_matches(i, f) && live,
        "false_or_unknown_before_adapter_admission" => {
            (!authorized || !current_matches(i, f) || !live) && r.admission.is_none()
        }
        "unused_intent_and_no_competing_effect" => {
            reservation_live
                && !competing
                && r.reservation.is_none()
                && r.claim.is_none()
                && current_matches(i, f)
                && live
                && f.reservation.is_some()
        }
        "exact_committed_e391_readback" => {
            r.reservation.is_some() && r.reservation == f.reservation
        }
        "reservation_conflict_or_stale_case" => {
            competing
                || f.current_case
                    .as_ref()
                    .is_some_and(|c| c.case == i.decision.scope.case && c != &i.decision.scope)
        }
        "exact_intent_expiry_before_dispatch" => !live && r.claim.is_none(),
        "exact_e391_original_e160_e004_active_grant_and_unused_admission" => {
            r.authorization.is_some()
                && authorized
                && current_matches(i, f)
                && reservation_live
                && r.reservation.is_some()
                && r.reservation == f.reservation
                && r.admission.is_none()
                && f.admission.as_ref().is_some_and(|a| {
                    admission_matches(r, a, input.now)
                        && f.authority
                            .as_ref()
                            .is_some_and(|v| v.original.source == a.authorization)
                })
                && !competing
        }
        "no_dispatch_claim_for_unverified_actor" => !authorized && !spent(r) && absence(r, f),
        "exact_reservation_expiry_with_no_dispatch_claim_and_seal" => {
            due && !spent(r) && absence(r, f)
        }
        "expired_reservation_with_unresolved_claim" => due && !absence(r, f),
        "atomic_current_and_unused_dispatch_claim" => {
            r.claim.is_none()
                && !competing
                && f.native_claim.as_ref().is_some_and(|n| {
                    native_matches(r, n)
                        && n.disposition == ClaimDisposition::Spent
                        && n.claimed_at.is_some_and(|at| {
                            at >= r.inputs.first().map_or(input.now, |v| v.now)
                                && at <= input.now
                                && at < i.reservation_deadline
                                && at < i.authorization_deadline
                                && r.admission
                                    .as_ref()
                                    .is_some_and(|a| at < a.effective_deadline)
                                && n.permission.as_ref().is_some_and(|a| {
                                    policy_matches_at(
                                        i,
                                        a,
                                        r.inputs.first().map_or(input.now, |v| v.now),
                                    ) && at < a.grant_expires_at
                                })
                        })
                })
        }
        "original_attributable_dispatch_readback" => {
            spent(r) && f.native_claim.as_ref() == r.claim.as_ref()
        }
        "provider_proves_not_sent" => provider_outcome(r, f, ProviderOutcome::NotSent),
        "unresolved_outbound_response" => {
            r.admission.is_some()
                && (f.provider.is_none() || provider_outcome(r, f, ProviderOutcome::Unknown))
        }
        "matching_interruption_after_dispatch_possible" => {
            r.admission.is_some() && control(r, f, ControlKind::Interrupted)
        }
        "receipt_matches_review_attempt"
        | "exact_original_provider_merge_for_claim"
        | "exact_original_close_readback_for_claim"
        | "receipt_matches_open_attempt"
        | "receipt_matches_push_attempt"
        | "acknowledgement_matches_exact_attempt" => provider_known && spent(r),
        "provider_proves_nonoccurrence" | "git_hub_refusal_and_verified_unchanged_target" => {
            provider_outcome(r, f, ProviderOutcome::Absent)
                || provider_outcome(r, f, ProviderOutcome::NotSent)
        }
        "provider_readback_missing_or_exhausted" => {
            provider_outcome(r, f, ProviderOutcome::Unknown)
                || (r
                    .readback_deadline
                    .is_some_and(|cutoff| input.now >= cutoff)
                    && f.provider.is_none())
        }
        "readback_matches_exact_intent" | "exact_applied_provider_outcome" => {
            provider_outcome(r, f, ProviderOutcome::Applied)
        }
        "readback_conflicts_with_intent" | "different_verified_outcome_needs_correction" => {
            provider_outcome(r, f, ProviderOutcome::Different)
        }
        "receipt_original_e160_and_reserved_case_still_current" => {
            !competing
                && f.business_commit.as_ref().is_some_and(|c| {
                    commit_matches(r, c)
                        && (current_matches(i, f) || current_committed_matches(i, f, c))
                })
        }
        "commit_compare_failed" => {
            competing
                || f.current_case
                    .as_ref()
                    .is_some_and(|c| c.case == i.decision.scope.case && c != &i.decision.scope)
        }
        "exact_uncertain_intent_and_read_claim" => reconciliation_matches(r, f),
        "verified_absence" => {
            provider_outcome(r, f, ProviderOutcome::Absent)
                || provider_outcome(r, f, ProviderOutcome::RolledBack)
        }
        "provider_outcome_still_unknown" => provider_outcome(r, f, ProviderOutcome::Unknown),
        "exact_reconciliation_obligation_due" => reconciliation_due(r, f),
        "correction_settles_applied_intent" | "correction_proof_settles_absence_or_rollback" => {
            f.correction.as_ref().is_some_and(|c| {
                binding_matches(i, &c.binding)
                    && r.provider_result
                        .as_ref()
                        .is_some_and(|p| p.original.source == c.provider_result)
                    && if name == "correction_settles_applied_intent" {
                        c.outcome == ProviderOutcome::Applied && correction_matches(r, c)
                    } else {
                        matches!(
                            c.outcome,
                            ProviderOutcome::Absent | ProviderOutcome::RolledBack
                        )
                    }
            })
        }
        "new_case_revision" => f.current_case.as_ref().is_some_and(|c| {
            c.case == i.decision.scope.case && c.pre_revision != i.decision.scope.pre_revision
        }),
        "competing_intent_shares_unresolved_key" => competing,
        "authorized_cancel_and_no_dispatch_claim" => {
            control(r, f, ControlKind::Cancel) && !spent(r) && absence(r, f)
        }
        "generation_fenced_and_no_dispatch_claim" => {
            control(r, f, ControlKind::GenerationFenced) && !spent(r) && absence(r, f)
        }
        "interruption_and_no_dispatch_claim" => {
            control(r, f, ControlKind::Interrupted) && !spent(r) && absence(r, f)
        }
        "authorized_cancel_with_possible_dispatch" => {
            control(r, f, ControlKind::Cancel) && !absence(r, f)
        }
        "generation_fenced_with_possible_dispatch" => {
            control(r, f, ControlKind::GenerationFenced) && !absence(r, f)
        }
        "interruption_with_possible_dispatch" => {
            control(r, f, ControlKind::Interrupted) && !absence(r, f)
        }
        _ => false,
    }
}

#[implements(
    "FR-1592-AC-1",
    "FR-1592-AC-2",
    "FR-1592-AC-3",
    "FR-1592-AC-4",
    "FR-1592-AC-5"
)]
fn reduce(
    model: &OperatingSource,
    current: &EffectRecord,
    input: &EffectInput,
    competing: bool,
) -> Result<Reduction, ContractError> {
    current.validate()?;
    input.validate()?;
    if input.model != current.identity.model
        || input.clock != current.identity.clock
        || input.now < current.last_clock
    {
        return Err(mismatch());
    }
    let (binding, row) = model.transition(&input.row_id, &input.model)?;
    if row.from != current.state || input.event != binding.event || input.actor != binding.actor {
        return Err(mismatch());
    }
    let predicate = row.guard.as_deref().ok_or_else(mismatch)?;
    if !guard(current, input, predicate, competing) {
        return Err(error(
            ErrorCode::Unauthorized,
            "M31 source facts do not establish the declared guard",
        ));
    }
    let mut next = current.clone();
    next.revision = next.revision.checked_add(1).ok_or_else(mismatch)?;
    next.state = row.to.clone();
    next.last_clock = input.now;
    next.inputs.push(input.clone());
    let f = &input.facts;
    match predicate {
        "caller_grant_revision_and_guards_all_true" => next.authorization = f.authority.clone(),
        "unused_intent_and_no_competing_effect" => next.reservation = f.reservation.clone(),
        "exact_e391_original_e160_e004_active_grant_and_unused_admission" => {
            next.admission = f.admission.clone()
        }
        "atomic_current_and_unused_dispatch_claim" => {
            next.claim = f.native_claim.clone();
            next.readback_deadline = Some(
                next.claim
                    .as_ref()
                    .and_then(|n| n.claimed_at)
                    .and_then(|start| start.checked_add(current.identity.readback_budget_ms))
                    .ok_or_else(mismatch)?,
            );
        }
        "exact_uncertain_intent_and_read_claim" => {
            next.reconciliation = f.reconciliation.clone();
            next.reconciliation_acceptance = Some(SubjectRevision {
                subject: next.identity.intent.subject.clone(),
                revision: next.revision.to_string(),
            });
        }
        "receipt_original_e160_and_reserved_case_still_current" => {
            next.commit = f.business_commit.clone()
        }
        "correction_settles_applied_intent" => {
            next.correction = f.correction.clone();
            next.commit = f.correction.as_ref().and_then(|c| c.commit.clone());
        }
        "correction_proof_settles_absence_or_rollback" => next.correction = f.correction.clone(),
        _ => {}
    }
    if let Some(p) = &f.provider {
        if matches!(
            predicate,
            "provider_proves_not_sent"
                | "receipt_matches_review_attempt"
                | "exact_original_provider_merge_for_claim"
                | "exact_original_close_readback_for_claim"
                | "receipt_matches_open_attempt"
                | "receipt_matches_push_attempt"
                | "acknowledgement_matches_exact_attempt"
                | "provider_proves_nonoccurrence"
                | "git_hub_refusal_and_verified_unchanged_target"
                | "provider_readback_missing_or_exhausted"
                | "readback_matches_exact_intent"
                | "readback_conflicts_with_intent"
                | "exact_applied_provider_outcome"
                | "verified_absence"
                | "different_verified_outcome_needs_correction"
                | "provider_outcome_still_unknown"
        ) && provider_row_matches(current, f, p)
        {
            next.provider_result = Some(p.clone());
        }
    }
    // Original reservation/admission/claim and deadlines never disappear, including terminal states.
    next.validate()?;
    Ok(Reduction {
        record: Box::new(next),
        permitted_effects: binding.permitted_effects.clone(),
        emitted_events: binding.emitted_events.clone(),
    })
}

fn current_on(
    connection: &Connection,
    intent: &SubjectRevision,
) -> Result<Box<EffectRecord>, ContractError> {
    let bytes: Option<(Vec<u8>,Option<Vec<u8>>)> = connection
        .query_row(
            "SELECT c.payload,h.payload FROM m31_current c LEFT JOIN m31_history h ON c.intent=h.intent AND c.revision=h.revision WHERE c.intent=?1",
            params![id(&intent.subject)?],
            |r| Ok((r.get(0)?,r.get(1)?)),
        )
        .optional()
        .map_err(|_| unavailable())?;
    let (current, original) =
        bytes.ok_or_else(|| error(ErrorCode::NoRecord, "original M31 intent not recorded"))?;
    if original.as_ref() != Some(&current) {
        return Err(unreadable());
    }
    codec::decode(&current).map(Box::new)
}
fn competing_on(connection: &Connection, i: &EffectIdentity) -> Result<bool, ContractError> {
    let held: Option<String> = connection
        .query_row(
            "SELECT intent FROM m31_slot WHERE conflict_key=?1",
            params![id(&i.conflict_key)?],
            |r| r.get(0),
        )
        .optional()
        .map_err(|_| unavailable())?;
    Ok(held.is_some_and(|intent| id(&i.intent.subject).is_ok_and(|own| own != intent)))
}
fn replay(
    connection: &Connection,
    input: &EffectInput,
    request: &[u8],
) -> Result<Option<Reduction>, ContractError> {
    let prior: Option<(Vec<u8>, Vec<u8>)> = connection
        .query_row(
            "SELECT input,result FROM m31_original WHERE event=?1",
            params![id(&input.original.source.subject)?],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| unavailable())?;
    prior
        .map(|(original, result)| {
            if original == request {
                codec::decode(&result)
            } else {
                Err(conflict())
            }
        })
        .transpose()
}
fn persist_record(
    tx: &Transaction<'_>,
    before: Option<u64>,
    r: &EffectRecord,
) -> Result<(), ContractError> {
    let intent = id(&r.identity.intent.subject)?;
    let bytes = codec::encode(r)?;
    for (kind, reference) in [
        ("reservation", r.reservation.as_ref()),
        (
            "admission",
            r.admission.as_ref().map(|a| &a.original.source),
        ),
        ("claim", r.claim.as_ref().map(|v| &v.original.source)),
        ("m14_claim", r.reconciliation.as_ref().map(|v| &v.claim)),
    ] {
        if let Some(reference) = reference {
            let key = id(&reference.subject)?;
            let prior: Option<(String, String)> = tx
                .query_row(
                    "SELECT intent,kind FROM m31_reference WHERE reference=?1",
                    params![key],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|_| unavailable())?;
            match prior {
                Some((owner, role)) if owner != intent || role != kind => return Err(conflict()),
                Some(_) => {}
                None => {
                    tx.execute(
                        "INSERT INTO m31_reference(reference,intent,kind) VALUES(?1,?2,?3)",
                        params![key, intent, kind],
                    )
                    .map_err(|_| conflict())?;
                }
            }
        }
    }
    if let Some(revision) = before {
        if tx
            .execute(
                "UPDATE m31_current SET revision=?1,payload=?2 WHERE intent=?3 AND revision=?4",
                params![r.revision, bytes, intent, revision],
            )
            .map_err(|_| unavailable())?
            != 1
        {
            return Err(conflict());
        }
    } else {
        tx.execute("INSERT INTO m31_current(intent,attempt,adapter_attempt,identity,revision,payload) VALUES(?1,?2,?3,?4,?5,?6)",params![intent,id(&r.identity.decision.key.move_attempt)?,id(&r.identity.attempt)?,codec::encode(&r.identity)?,r.revision,bytes]).map_err(|_|conflict())?;
    }
    tx.execute(
        "INSERT INTO m31_history(intent,revision,payload) VALUES(?1,?2,?3)",
        params![intent, r.revision, bytes],
    )
    .map_err(|_| conflict())?;
    Ok(())
}
fn persist(
    tx: &Transaction<'_>,
    before: Option<u64>,
    input: &EffectInput,
    result: &Reduction,
    request: &[u8],
) -> Result<(), ContractError> {
    persist_record(tx, before, &result.record)?;
    let intent = id(&result.record.identity.intent.subject)?;
    tx.execute(
        "INSERT INTO m31_original(event,intent,input,result) VALUES(?1,?2,?3,?4)",
        params![
            id(&input.original.source.subject)?,
            intent,
            request,
            codec::encode(result)?
        ],
    )
    .map_err(|_| conflict())?;
    Ok(())
}

#[derive(Serialize)]
struct OwnerRequest<'a> {
    input: &'a EffectInput,
    next_case: Option<&'a CaseRecord>,
}
impl Validate for OwnerRequest<'_> {
    fn validate(&self) -> Result<(), ContractError> {
        self.input.validate()
    }
}
fn request_bytes(input: &EffectInput, next: Option<&CaseRecord>) -> Result<Vec<u8>, ContractError> {
    codec::encode(&OwnerRequest {
        input,
        next_case: next,
    })
}

/// Commit exact M14 custody before the caller may supply a fresh E009 result. No provider reader
/// or callback is accepted here. Direct T18/T32 reconciliation uses this separate durable step.
#[implements("FR-1592-AC-4")]
pub(super) fn accept_m14_custody(
    store: &mut CaseStore,
    identity: &EffectIdentity,
    expected: u64,
    source: &ReconciliationRead,
    clock: &ix_factory_contracts::identity::QualifiedRef,
    now: u64,
) -> Result<SubjectRevision, ContractError> {
    identity.validate()?;
    codec::encode(&EffectFacts {
        reconciliation: Some(source.clone()),
        ..EffectFacts::default()
    })?;
    let tx = store
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| unavailable())?;
    let current = current_on(&tx, &identity.intent)?;
    if current.identity != *identity {
        return Err(mismatch());
    }
    if let Some(original) = &current.reconciliation {
        return if original == source {
            current.reconciliation_acceptance.ok_or_else(unreadable)
        } else {
            Err(conflict())
        };
    }
    if current.state != "Reconciling"
        || current.revision != expected
        || clock != &identity.clock
        || now < current.last_clock
        || !valid_custody(&current, source)
    {
        return Err(mismatch());
    }
    let mut next = current.clone();
    next.revision = next.revision.checked_add(1).ok_or_else(mismatch)?;
    next.last_clock = now;
    next.reconciliation = Some(source.clone());
    let acceptance = SubjectRevision {
        subject: identity.intent.subject.clone(),
        revision: next.revision.to_string(),
    };
    next.reconciliation_acceptance = Some(acceptance.clone());
    codec::encode(next.as_ref())?;
    persist_record(&tx, Some(current.revision), &next)?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(acceptance)
}

/// First original E160; no provider or native claim is created here.
#[implements("FR-1592-AC-1", "FR-1592-AC-4")]
fn ingress(
    store: &mut CaseStore,
    identity: &EffectIdentity,
    input: &EffectInput,
    predecessor: Option<&SubjectRevision>,
) -> Result<Reduction, ContractError> {
    identity.validate()?;
    input.validate()?;
    codec::encode(identity)?;
    codec::encode(input)?;
    let canonical = request_bytes(input, None)?;
    if input.model != identity.model
        || input.clock != identity.clock
        || input.now >= identity.authorization_deadline
        || input.original.source.subject != identity.decision.key.move_attempt
        || input.event != "ix://agent-ix/dev-team/E160"
        || input.actor != "assigned_role"
        || !input
            .facts
            .authority
            .as_ref()
            .is_some_and(|a| policy_matches_at(identity, a, input.now))
        || !current_matches(identity, &input.facts)
    {
        return Err(mismatch());
    }
    if input.row_id
        != if predecessor.is_some() {
            "M31-T30"
        } else {
            "M31-T01"
        }
    {
        return Err(mismatch());
    }
    let tx = store
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| unavailable())?;
    if let Some(result) = replay(&tx, input, &canonical)? {
        if result.record.identity != *identity {
            return Err(conflict());
        }
        return Ok(result);
    }
    if let Some(previous) = predecessor {
        let old = current_on(&tx, previous)?;
        if old.state != "Abandoned"
            || old.identity.intent.subject == identity.intent.subject
            || !old.provider_result.as_ref().is_some_and(|p| {
                matches!(
                    p.outcome,
                    ProviderOutcome::Absent | ProviderOutcome::RolledBack
                )
            }) && !old.correction.as_ref().is_some_and(|c| {
                matches!(
                    c.outcome,
                    ProviderOutcome::Absent | ProviderOutcome::RolledBack
                )
            })
        {
            return Err(mismatch());
        }
    }
    let record = EffectRecord {
        identity: identity.clone(),
        revision: 1,
        state: "Proposed".into(),
        last_clock: input.now,
        authorization: None,
        reservation: None,
        admission: None,
        claim: None,
        readback_deadline: None,
        provider_result: None,
        reconciliation: None,
        reconciliation_acceptance: None,
        correction: None,
        commit: None,
        inputs: vec![input.clone()],
    };
    let result = Reduction {
        record: Box::new(record),
        permitted_effects: vec![],
        emitted_events: vec![],
    };
    codec::encode(result.record.as_ref())?;
    codec::encode(&result)?;
    persist(&tx, None, input, &result, &canonical)?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(result)
}

/// Apply one accepted local row atomically. No callback or invocation permit exists in this API.
#[implements(
    "FR-1592-AC-1",
    "FR-1592-AC-2",
    "FR-1592-AC-3",
    "FR-1592-AC-4",
    "FR-1592-AC-5"
)]
fn apply(
    store: &mut CaseStore,
    model: &OperatingSource,
    identity: &EffectIdentity,
    expected: u64,
    input: &EffectInput,
    next_case: Option<CaseRecord>,
) -> Result<Reduction, ContractError> {
    identity.validate()?;
    input.validate()?;
    codec::encode(identity)?;
    codec::encode(input)?;
    let canonical = request_bytes(input, next_case.as_ref())?;
    let tx = store
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| unavailable())?;
    if let Some(result) = replay(&tx, input, &canonical)? {
        if result.record.identity != *identity {
            return Err(conflict());
        }
        return Ok(result);
    }
    let current = current_on(&tx, &identity.intent)?;
    if current.identity != *identity || current.revision != expected {
        return Err(mismatch());
    }
    let competing = competing_on(&tx, identity)?;
    let result = reduce(model, &current, input, competing)?;
    codec::encode(result.record.as_ref())?;
    codec::encode(&result)?;
    let next = &result.record;
    if current.reservation.is_none() && next.reservation.is_some() {
        tx.execute(
            "INSERT INTO m31_slot(conflict_key,intent) VALUES(?1,?2)",
            params![id(&identity.conflict_key)?, id(&identity.intent.subject)?],
        )
        .map_err(|_| conflict())?;
    }
    if let Some(commit) = &next.commit {
        if current.commit.is_none() {
            if owns_commit(&tx, commit)? {
                if next_case.is_some() {
                    return Err(mismatch());
                }
            } else {
                if current.state == "Reconciling" {
                    return Err(mismatch());
                }
                let supplied = next_case.ok_or_else(mismatch)?;
                let bytes: String = tx
                    .query_row(
                        "SELECT payload FROM declared_case_current WHERE case_id=?1",
                        params![identity.decision.scope.case.issued_id],
                        |r| r.get(0),
                    )
                    .map_err(|_| mismatch())?;
                let prior: CaseRecord = serde_json::from_str(&bytes).map_err(|_| unreadable())?;
                if (current.state != "Reconciling"
                    && prior.revision.to_string() != identity.decision.scope.pre_revision)
                    || commit.key.pre_revision != prior.revision.to_string()
                    || commit.post_revision != supplied.revision.to_string()
                    || commit.post_state != supplied.state
                {
                    return Err(mismatch());
                }
                if current.state != "Reconciling" {
                    super::original::joins_case(&identity.decision, &prior)?;
                    super::original::verify_commit_shape(
                        &identity.decision,
                        commit,
                        &prior,
                        &supplied,
                    )?;
                }
                adopt::write_case_revision(&tx, &prior, supplied).map_err(|_| mismatch())?;
                let payload = codec::encode(commit)?;
                tx.execute("INSERT INTO m31_commit(intent,commit_id,e160,e161,outbox,payload) VALUES(?1,?2,?3,?4,?5,?6)",params![id(&identity.intent.subject)?,id(&commit.owning_commit.subject)?,id(&identity.decision.key.move_attempt)?,id(&commit.e161.subject)?,id(&commit.outbox)?,payload]).map_err(|_|conflict())?;
                tx.execute(
                    "INSERT INTO m31_outbox(outbox,intent,e161,payload) VALUES(?1,?2,?3,?4)",
                    params![
                        id(&commit.outbox)?,
                        id(&identity.intent.subject)?,
                        id(&commit.e161.subject)?,
                        payload
                    ],
                )
                .map_err(|_| conflict())?;
            }
        }
    }
    if matches!(next.state.as_str(), "Committed" | "Abandoned" | "Refused") {
        tx.execute(
            "DELETE FROM m31_slot WHERE conflict_key=?1 AND intent=?2",
            params![id(&identity.conflict_key)?, id(&identity.intent.subject)?],
        )
        .map_err(|_| unavailable())?;
    }
    persist(&tx, Some(expected), input, &result, &canonical)?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(result)
}

fn owns_commit(
    connection: &Connection,
    c: &ix_factory_contracts::role_turn::OriginalMoveCommit,
) -> Result<bool, ContractError> {
    let bytes = codec::encode(c)?;
    let protected:Option<(Vec<u8>,Vec<u8>)>=connection.query_row(
        "SELECT c.payload,o.payload FROM m31_commit c JOIN m31_outbox o ON c.intent=o.intent WHERE c.commit_id=?1 AND c.e161=?2 AND c.outbox=?3 AND o.e161=c.e161 AND o.outbox=c.outbox",
        params![id(&c.owning_commit.subject)?,id(&c.e161.subject)?,id(&c.outbox)?],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|_|unavailable())?;
    if let Some((commit, outbox)) = protected {
        return if commit == bytes && outbox == bytes {
            Ok(true)
        } else {
            Err(conflict())
        };
    }
    let original:Option<(Vec<u8>,Vec<u8>)>=connection.query_row(
        "SELECT c.payload,o.payload FROM original_move_commit c JOIN original_factory_outbox o ON c.original_key=o.original_key WHERE c.owning_identity=?1 AND c.event_identity=?2 AND c.outbox_identity=?3 AND o.event_identity=c.event_identity AND o.outbox_identity=c.outbox_identity",
        params![id(&c.owning_commit.subject)?,id(&c.e161.subject)?,id(&c.outbox)?],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|_|unavailable())?;
    match original {
        Some((commit, outbox)) if commit == bytes && outbox == bytes => Ok(true),
        Some(_) => Err(conflict()),
        None => Ok(false),
    }
}

/// Hold the prior SQLite revision through reduction and compare it again
/// during apply. A Board claim lost between stores stays in custody.
#[implements("FR-1592-AC-4", "FR-1572-AC-2")]
pub(super) fn accept(
    store: &mut CaseStore,
    owner: &mut crate::plan::authority::coordination::protection::Owner<'_>,
    identity: &EffectIdentity,
    input: &EffectInput,
) -> Result<EffectRecord, ContractError> {
    let model = OperatingSource::installed_m31(&identity.model)?;
    if model.source() != &identity.model {
        return Err(mismatch());
    }
    let denied = |_| {
        error(
            ErrorCode::Unauthorized,
            "M12 current custody or independent original reconciliation required",
        )
    };
    if input.row_id == "M31-T01" {
        owner.transition(identity, input).map_err(denied)?;
        return ingress(store, identity, input, None).map(|r| *r.record);
    }
    let prior = current_on(&store.connection, &identity.intent)?;
    if prior.identity != *identity {
        return Err(mismatch());
    }
    let prior_result = replay(&store.connection, input, &request_bytes(input, None)?)?;
    if let Some(existing) = &prior_result {
        if existing.record.identity != *identity {
            return Err(conflict());
        }
        if existing.record.as_ref() != &prior {
            return Err(mismatch());
        }
    } else {
        let competing = competing_on(&store.connection, identity)?;
        reduce(&model, &prior, input, competing)?;
    }
    owner.transition(identity, input).map_err(denied)?;
    if let Some(source) = input.facts.reconciliation.as_ref() {
        owner.verify_claim(source).map_err(denied)?;
    }
    let result = apply(store, &model, identity, prior.revision, input, None)?;
    if let (Some(source), Some(acceptance)) = (
        &result.record.reconciliation,
        &result.record.reconciliation_acceptance,
    ) {
        let spent = match input.row_id.as_str() {
            "m31_t22_reconciling_1_1" => Some(true),
            "m31_t23_reconciling_1_1" => Some(false),
            _ => None,
        };
        owner.handoff(source, acceptance, spent).map_err(denied)?;
    }
    if matches!(result.record.state.as_str(), "Committed" | "Abandoned")
        && result.record.claim.is_some()
    {
        if current_on(&store.connection, &identity.intent)? != *result.record {
            return Err(mismatch());
        }
        owner.settle(identity, input).map_err(denied)?;
    }
    Ok(*result.record)
}

/// Exact read-only graph lookup.
#[implements("FR-1592-AC-2", "FR-1592-AC-3", "FR-1592-AC-4")]
pub(super) fn lookup(
    store: &CaseStore,
    request: &EffectLookup,
) -> Result<EffectReadback, ContractError> {
    request.validate()?;
    codec::encode(request)?;
    let schema: i64 = store
        .connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|_| unavailable())?;
    if schema == 1 || schema == 2 {
        return Err(error(
            ErrorCode::NoRecord,
            "historical owner has no original M31 record",
        ));
    }
    if schema != super::SCHEMA {
        return Err(error(
            ErrorCode::UnsupportedVersion,
            "unsupported M31 owner schema",
        ));
    }
    let tx = store
        .connection
        .unchecked_transaction()
        .map_err(|_| unavailable())?;
    let record = current_on(&tx, &request.identity.intent)?;
    if record.identity != request.identity
        || request
            .reservation
            .as_ref()
            .is_some_and(|v| record.reservation.as_ref() != Some(v))
        || request
            .admission
            .as_ref()
            .is_some_and(|v| record.admission.as_ref().map(|a| &a.original.source) != Some(v))
        || request.claim.as_ref().is_some_and(|v| {
            !record
                .claim
                .as_ref()
                .is_some_and(|c| &c.original.source == v)
        })
        || request.business_commit.as_ref().is_some_and(|v| {
            !record
                .commit
                .as_ref()
                .is_some_and(|c| &c.owning_commit == v)
        })
        || request
            .e161
            .as_ref()
            .is_some_and(|v| !record.commit.as_ref().is_some_and(|c| &c.e161 == v))
        || request
            .outbox
            .as_ref()
            .is_some_and(|v| !record.commit.as_ref().is_some_and(|c| &c.outbox == v))
    {
        return Err(mismatch());
    }
    if let Some(c) = &record.commit {
        if !owns_commit(&tx, c)? {
            return Err(unreadable());
        }
    }
    if let Some(acceptance) = &record.reconciliation_acceptance {
        let revision = acceptance
            .revision
            .parse::<u64>()
            .map_err(|_| unreadable())?;
        let bytes: Vec<u8> = tx
            .query_row(
                "SELECT payload FROM m31_history WHERE intent=?1 AND revision=?2",
                params![id(&record.identity.intent.subject)?, revision],
                |row| row.get(0),
            )
            .map_err(|_| unreadable())?;
        let original: EffectRecord = codec::decode(&bytes)?;
        if original.reconciliation != record.reconciliation
            || original.reconciliation_acceptance != record.reconciliation_acceptance
        {
            return Err(unreadable());
        }
    }
    let original_bytes: Vec<u8> = tx
        .query_row(
            "SELECT payload FROM m31_current WHERE intent=?1",
            params![id(&record.identity.intent.subject)?],
            |row| row.get(0),
        )
        .map_err(|_| unavailable())?;
    let response = EffectReadback {
        record,
        original_bytes,
    };
    codec::encode(&response)?;
    tx.commit().map_err(|_| unavailable())?;
    Ok(response)
}

#[cfg(all(test, unix))]
mod tests;
