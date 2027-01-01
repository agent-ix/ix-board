// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Accessless source stand-ins; all local joins, clocks, contention and writes use owner code.
use super::super::original::{
    boundary,
    tests::{commit, evidence, fixture_store, next_case, original, reference, revision},
};
use super::*;
use crate::lead::declared_policy::operating_source::test_machine_context;
use ix_factory_contracts::identity::QualifiedRef;
use ix_factory_contracts::{role_turn::ProtectedEffectJoin, scope::OriginalEvidence};
use ix_trace_rs::trace;
use quire_rs::semantic::RequiredSections;

fn identity(case: &CaseRecord) -> EffectIdentity {
    let mut d = original(case);
    if let SelectionResult::Move { protected, .. } = &mut d.outcome {
        *protected = true;
    }
    EffectIdentity {
        decision: d,
        intent: revision("intent"),
        attempt: reference("adapter-attempt"),
        conflict_key: reference("conflict-key"),
        provider: reference("provider"),
        arguments: evidence("arguments"),
        recovery_lookup: reference("recovery"),
        model: SubjectRevision {
            subject: QualifiedRef {
                kind: "state_machine".into(),
                issuer: "agent-ix/ix-board".into(),
                issued_id: "M31".into(),
            },
            revision: "approved-m31".into(),
        },
        policy: revision("policy"),
        native_authority: reference("native"),
        clock: reference("native-clock"),
        authorization_deadline: 100,
        reservation_deadline: 90,
        readback_budget_ms: 50,
    }
}
fn model(i: &EffectIdentity) -> OperatingSource {
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/spec/machines/protected-effect/machine_m31.md"
    ));
    let context = test_machine_context("spec/machines/protected-effect/machine_m31.md");
    OperatingSource::parse(&i.model, bytes, &context, &RequiredSections::default())
        .unwrap_or_else(|e| panic!("actual M31 model: {e:?}"))
}
fn authority(i: &EffectIdentity) -> AuthorityRead {
    AuthorityRead {
        original: evidence("E004"),
        scope: i.decision.scope.clone(),
        selected_transition: selected(i).clone(),
        policy: i.policy.clone(),
        disposition: AuthorityDisposition::Allowed,
        intent_max_ms: 1_000,
        grant_expires_at: 10_000,
        readback_budget_ms: i.readback_budget_ms,
    }
}
fn facts(i: &EffectIdentity) -> EffectFacts {
    EffectFacts {
        authority: Some(authority(i)),
        current_case: Some(i.decision.scope.clone()),
        ..EffectFacts::default()
    }
}
fn binding(i: &EffectIdentity) -> EffectBinding {
    EffectBinding {
        intent: i.intent.clone(),
        first_e160: i.decision.key.move_attempt.clone(),
        attempt: i.attempt.clone(),
        case: i.decision.key.case.clone(),
        pre_revision: i.decision.scope.pre_revision.clone(),
        assignment_epoch: i.decision.scope.assignment_epoch.clone(),
        native_generation: i.decision.scope.native_generation.clone(),
        provider: i.provider.clone(),
        arguments: i.arguments.clone(),
        recovery_lookup: i.recovery_lookup.clone(),
        selected_transition: selected(i).clone(),
        evidence_cut: i.decision.evidence.identity.clone(),
    }
}
fn first(i: &EffectIdentity) -> EffectInput {
    EffectInput {
        original: OriginalEvidence {
            source: SubjectRevision {
                subject: i.decision.key.move_attempt.clone(),
                revision: "r1".into(),
            },
            bytes: vec![1, 2, 3],
        },
        event: "ix://agent-ix/dev-team/E160".into(),
        actor: "assigned_role".into(),
        model: i.model.clone(),
        row_id: "M31-T01".into(),
        clock: i.clock.clone(),
        now: 10,
        facts: Box::new(facts(i)),
    }
}
fn input(m: &OperatingSource, i: &EffectIdentity, row: &str, facts: EffectFacts) -> EffectInput {
    let (b, _) = m.transition(row, &i.model).unwrap();
    EffectInput {
        original: evidence(row),
        event: b.event.clone(),
        actor: b.actor.clone(),
        model: i.model.clone(),
        row_id: row.into(),
        clock: i.clock.clone(),
        now: 10,
        facts: Box::new(facts),
    }
}
fn native(r: &EffectRecord, status: ClaimDisposition) -> NativeClaimRead {
    NativeClaimRead {
        original: evidence(if status == ClaimDisposition::UnclaimedSealed {
            "seal"
        } else {
            "native-claim"
        }),
        binding: binding(&r.identity),
        reservation: r.reservation.clone(),
        admission: r.admission.as_ref().map(|a| a.original.source.clone()),
        disposition: status,
        clock: r.identity.clock.clone(),
        claimed_at: (status == ClaimDisposition::Spent).then_some(10),
        permission: (status == ClaimDisposition::Spent).then(|| authority(&r.identity)),
    }
}
fn admission(r: &EffectRecord) -> AdmissionRead {
    AdmissionRead {
        original: evidence("admission"),
        binding: binding(&r.identity),
        scope: r.identity.decision.scope.clone(),
        reservation: r.reservation.clone().unwrap(),
        authorization: r.authorization.as_ref().unwrap().original.source.clone(),
        conflict_key: r.identity.conflict_key.clone(),
        policy: r.identity.policy.clone(),
        clock: r.identity.clock.clone(),
        effective_deadline: r.identity.reservation_deadline,
    }
}
fn provider(r: &EffectRecord, outcome: ProviderOutcome) -> ProviderRead {
    ProviderRead {
        original: evidence(&format!("provider-{outcome:?}")),
        binding: binding(&r.identity),
        claim: r.claim.as_ref().map(|c| c.original.source.clone()),
        original_reconciliation_claim: r.reconciliation.as_ref().map(|c| c.claim.clone()),
        original_reconciliation_acceptance: r.reconciliation_acceptance.clone(),
        outcome,
    }
}
fn business_commit(r: &EffectRecord) -> ix_factory_contracts::role_turn::OriginalMoveCommit {
    let mut c = commit(&r.identity.decision);
    c.protected_effect = Some(ProtectedEffectJoin {
        commit: OriginalEvidence {
            source: c.owning_commit.clone(),
            bytes: vec![7],
        },
        first_e160: r.identity.decision.key.move_attempt.clone(),
        intent: r.identity.intent.subject.clone(),
        reservation: OriginalEvidence {
            source: r.reservation.clone().unwrap(),
            bytes: vec![4],
        },
        claim: r.claim.as_ref().unwrap().original.clone(),
        provider_receipt: r.provider_result.as_ref().unwrap().original.clone(),
    });
    c
}
fn replay_count(s: &CaseStore, table: &str) -> i64 {
    s.connection
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}
fn step(
    s: &mut CaseStore,
    m: &OperatingSource,
    r: &EffectRecord,
    row: &str,
    f: EffectFacts,
) -> Box<EffectRecord> {
    apply(
        s,
        m,
        &r.identity,
        r.revision,
        &input(m, &r.identity, row, f),
        None,
    )
    .unwrap()
    .record
}
fn to_reserved(s: &mut CaseStore, m: &OperatingSource, i: &EffectIdentity) -> Box<EffectRecord> {
    let r = ingress(s, i, &first(i), None).unwrap().record;
    let r = step(s, m, &r, "m31_t02_proposed_1_1", facts(i));
    let mut f = facts(i);
    f.reservation = Some(revision("E391"));
    step(s, m, &r, "m31_t04_authorized_1_1", f)
}
fn to_dispatching(s: &mut CaseStore, m: &OperatingSource, i: &EffectIdentity) -> Box<EffectRecord> {
    let r = to_reserved(s, m, i);
    let mut f = facts(i);
    f.reservation = r.reservation.clone();
    f.admission = Some(admission(&r));
    step(s, m, &r, "m31_t07_reserved_1_1", f)
}
fn to_submitted(s: &mut CaseStore, m: &OperatingSource, i: &EffectIdentity) -> Box<EffectRecord> {
    let r = to_dispatching(s, m, i);
    let mut f = facts(i);
    f.native_claim = Some(native(&r, ClaimDisposition::Spent));
    step(s, m, &r, "m31_t10_dispatching_1_1", f)
}
fn lookup_request(r: &EffectRecord) -> EffectLookup {
    EffectLookup {
        identity: r.identity.clone(),
        reservation: r.reservation.clone(),
        admission: r.admission.as_ref().map(|a| a.original.source.clone()),
        claim: r.claim.as_ref().map(|v| v.original.source.clone()),
        business_commit: r.commit.as_ref().map(|v| v.owning_commit.clone()),
        e161: r.commit.as_ref().map(|v| v.e161.clone()),
        outbox: r.commit.as_ref().map(|v| v.outbox.clone()),
    }
}

#[test]
#[trace(
    "FR-1592-AC-1",
    "FR-1592-AC-2",
    "FR-1592-AC-3",
    "FR-1592-AC-4",
    "FR-1592-AC-5"
)]
fn original_path_commits_business_and_outbox_once_with_exact_graph_lookup_and_replay() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_submitted(&mut s, &m, &i);
    let mut f = facts(&i);
    f.provider = Some(provider(&r, ProviderOutcome::Applied));
    let r = step(&mut s, &m, &r, "m31_t14_submitted_2_1", f.clone());
    let r = step(&mut s, &m, &r, "m31_t17_readingback_1_1", f);
    let mut f = facts(&i);
    f.business_commit = Some(business_commit(&r));
    let event = input(&m, &i, "m31_t19_verified_1_1", f);
    let mut next = next_case(&case);
    next.revision = 2;
    let committed = apply(&mut s, &m, &i, r.revision, &event, Some(next.clone())).unwrap();
    assert_eq!(committed.record.state, "Committed");
    assert_eq!(
        apply(&mut s, &m, &i, r.revision, &event, Some(next)).unwrap(),
        committed
    );
    assert_eq!(replay_count(&s, "m31_commit"), 1);
    assert_eq!(replay_count(&s, "m31_outbox"), 1);
    assert_eq!(replay_count(&s, "declared_case_event"), 2);
    let before = s.connection.total_changes();
    let q = lookup_request(&committed.record);
    let readback = lookup(&s, &q).unwrap();
    assert_eq!(readback.record, committed.record);
    assert_eq!(
        readback.original_bytes,
        codec::encode(committed.record.as_ref()).unwrap()
    );
    assert_eq!(s.connection.total_changes(), before);
    assert_eq!(
        committed.record.claim.as_ref().unwrap().original.bytes,
        vec![1, 2, 3]
    );
    assert_eq!(
        committed
            .record
            .provider_result
            .as_ref()
            .unwrap()
            .original
            .source
            .subject
            .issuer,
        i.provider.issuer
    );
    let mut wrong = q.clone();
    wrong.claim = Some(revision("foreign-claim"));
    assert_eq!(
        lookup(&s, &wrong).unwrap_err().code,
        ErrorCode::MismatchedPins
    );
    let mut wrong = q.clone();
    wrong.identity.decision.scope.pre_revision = "foreign".into();
    assert!(lookup(&s, &wrong).is_err());
    let mut changed = event;
    changed.original.bytes.push(9);
    assert_eq!(
        apply(&mut s, &m, &i, r.revision, &changed, None)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    assert_eq!(
        boundary::protected_lookup(&q).unwrap_err().code,
        ErrorCode::UnsupportedBoundary
    );
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-2", "FR-1592-AC-4")]
fn contention_wrong_original_unknown_and_both_cancellation_branches_preserve_custody() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_dispatching(&mut s, &m, &i);
    let mut wrong = facts(&i);
    wrong.native_claim = Some(native(&r, ClaimDisposition::Spent));
    wrong.native_claim.as_mut().unwrap().binding.attempt = reference("foreign-attempt");
    assert_eq!(
        apply(
            &mut s,
            &m,
            &i,
            r.revision,
            &input(&m, &i, "m31_t10_dispatching_1_1", wrong),
            None
        )
        .unwrap_err()
        .code,
        ErrorCode::Unauthorized
    );
    let mut unknown = facts(&i);
    unknown.authority = None;
    unknown.native_claim = Some(native(&r, ClaimDisposition::Spent));
    assert!(
        reduce(
            &m,
            &r,
            &input(&m, &i, "m31_t10_dispatching_1_1", unknown.clone()),
            competing_on(&s.connection, &i).unwrap(),
        )
        .is_ok(),
        "original native permission remains known when the later independent read is missing"
    );
    unknown.native_claim.as_mut().unwrap().permission = None;
    assert!(
        apply(
            &mut s,
            &m,
            &i,
            r.revision,
            &input(&m, &i, "m31_t10_dispatching_1_1", unknown),
            None
        )
        .is_err()
    );
    let mut second = i.clone();
    second.intent = revision("intent2");
    second.decision.key.move_attempt = reference("E160-2");
    second.attempt = reference("attempt2");
    let q = ingress(&mut s, &second, &first(&second), None)
        .unwrap()
        .record;
    let mut authorize_second = input(&m, &second, "m31_t02_proposed_1_1", facts(&second));
    authorize_second.original = evidence("second-intent-authorization-event");
    let q = apply(&mut s, &m, &second, q.revision, &authorize_second, None)
        .unwrap()
        .record;
    let mut f = facts(&second);
    f.reservation = Some(revision("E391-2"));
    let mut reserve_second = input(&m, &second, "m31_t04_authorized_1_1", f);
    reserve_second.original = evidence("second-intent-reservation-event");
    assert_eq!(
        apply(&mut s, &m, &second, q.revision, &reserve_second, None)
            .unwrap_err()
            .code,
        ErrorCode::Unauthorized,
        "distinct original event reaches the actual contention guard"
    );
    assert_eq!(replay_count(&s, "m31_slot"), 1);
    let control = ControlRead {
        original: evidence("cancel"),
        binding: binding(&i),
        kind: ControlKind::Cancel,
    };
    let mut f = facts(&i);
    f.control = Some(control.clone());
    let reconciled = step(&mut s, &m, &r, "m31_t32_dispatching_1_1", f);
    assert_eq!(reconciled.state, "Reconciling");
    assert_eq!(reconciled.reservation, r.reservation);
    assert_eq!(
        replay_count(&s, "m31_slot"),
        1,
        "possibly dispatched custody must retain contention"
    );
    let (_d2, mut s2, case2) = fixture_store();
    let i2 = identity(&case2);
    let m2 = model(&i2);
    let proposed = ingress(&mut s2, &i2, &first(&i2), None).unwrap().record;
    let mut f = facts(&i2);
    f.control = Some(control);
    f.native_claim = Some(native(&proposed, ClaimDisposition::UnclaimedSealed));
    let refused = step(&mut s2, &m2, &proposed, "m31_t31_proposed_1_1", f);
    assert_eq!(refused.state, "Refused");
    assert_eq!(replay_count(&s2, "m31_slot"), 0);
}

fn row_record(i: &EffectIdentity, state: &str) -> EffectRecord {
    let mut r = EffectRecord {
        identity: i.clone(),
        revision: 1,
        state: state.into(),
        last_clock: 10,
        authorization: Some(authority(i)),
        reservation: None,
        admission: None,
        claim: None,
        readback_deadline: None,
        provider_result: None,
        reconciliation: None,
        reconciliation_acceptance: None,
        correction: None,
        commit: None,
        inputs: vec![first(i)],
    };
    if state == "Proposed" {
        r.authorization = None;
    }
    if !matches!(state, "Proposed" | "Authorized") {
        r.reservation = Some(revision("E391"));
    }
    if !matches!(state, "Proposed" | "Authorized" | "Reserved") {
        r.admission = Some(admission(&r));
    }
    if matches!(
        state,
        "Submitted" | "ReadingBack" | "Verified" | "CommitUnknown" | "Reconciling"
    ) {
        r.claim = Some(native(&r, ClaimDisposition::Spent));
        r.readback_deadline = Some(10 + i.readback_budget_ms);
    }
    if state == "Reconciling" {
        r.reconciliation = Some(reconciliation(&r));
        r.reconciliation_acceptance = Some(SubjectRevision {
            subject: i.intent.subject.clone(),
            revision: r.revision.to_string(),
        });
    }
    if matches!(state, "Verified" | "Reconciling") {
        r.provider_result = Some(provider(&r, ProviderOutcome::Applied));
    }
    r
}
fn reconciliation(r: &EffectRecord) -> ReconciliationRead {
    ReconciliationRead {
        original: evidence("E086"),
        binding: binding(&r.identity),
        obligation: revision("obligation"),
        claim: revision("M14-claim"),
        native_claim: r.claim.as_ref().map(|n| n.original.source.clone()),
        principal: reference("independent-reconciler"),
        epoch: "m14-epoch".into(),
        ordinal: 1,
        budget: revision("budget"),
        clock: reference("M14-clock"),
        deadline: 400,
    }
}
fn row_facts(r: &mut EffectRecord, predicate: &str) -> (EffectFacts, u64, bool) {
    let i = r.identity.clone();
    let mut f = facts(&i);
    let mut now = 10;
    let mut competing = false;
    f.reservation = r.reservation.clone();
    f.admission = r.admission.clone();
    match predicate {
        "caller_grant_revision_and_guards_all_true" => {}
        "false_or_unknown_before_adapter_admission" => {
            f.authority = None;
            r.admission = None;
        }
        "unused_intent_and_no_competing_effect" => {
            r.reservation = None;
            r.claim = None;
            f.reservation = Some(revision("E391"));
        }
        "exact_committed_e391_readback" => {}
        "reservation_conflict_or_stale_case" => competing = true,
        "exact_intent_expiry_before_dispatch" => {
            now = i.authorization_deadline;
            r.claim = None;
        }
        "exact_e391_original_e160_e004_active_grant_and_unused_admission" => {
            r.admission = None;
            f.admission = Some(admission(&r));
        }
        "no_dispatch_claim_for_unverified_actor" => {
            f.authority = None;
            r.claim = None;
            f.native_claim = Some(native(r, ClaimDisposition::UnclaimedSealed));
        }
        "exact_reservation_expiry_with_no_dispatch_claim_and_seal" => {
            now = i.reservation_deadline;
            r.claim = None;
            f.native_claim = Some(native(r, ClaimDisposition::UnclaimedSealed));
        }
        "expired_reservation_with_unresolved_claim" => {
            now = i.reservation_deadline;
            f.native_claim = None;
        }
        "atomic_current_and_unused_dispatch_claim" => {
            r.claim = None;
            f.native_claim = Some(native(r, ClaimDisposition::Spent));
        }
        "original_attributable_dispatch_readback" => f.native_claim = r.claim.clone(),
        "provider_proves_not_sent" => {
            r.claim = None;
            f.provider = Some(provider(r, ProviderOutcome::NotSent));
        }
        "unresolved_outbound_response" => f.provider = None,
        "matching_interruption_after_dispatch_possible" => {
            f.control = Some(ControlRead {
                original: evidence("interrupted"),
                binding: binding(&i),
                kind: ControlKind::Interrupted,
            })
        }
        "receipt_matches_review_attempt"
        | "exact_original_provider_merge_for_claim"
        | "exact_original_close_readback_for_claim"
        | "receipt_matches_open_attempt"
        | "receipt_matches_push_attempt"
        | "acknowledgement_matches_exact_attempt" => {
            f.provider = Some(provider(r, ProviderOutcome::Acknowledged))
        }
        "provider_proves_nonoccurrence" | "git_hub_refusal_and_verified_unchanged_target" => {
            f.provider = Some(provider(r, ProviderOutcome::Absent))
        }
        "provider_readback_missing_or_exhausted" => {
            now = r.readback_deadline.unwrap();
            f.provider = None;
        }
        "readback_matches_exact_intent" | "exact_applied_provider_outcome" => {
            f.provider = Some(provider(r, ProviderOutcome::Applied))
        }
        "readback_conflicts_with_intent" | "different_verified_outcome_needs_correction" => {
            f.provider = Some(provider(r, ProviderOutcome::Different))
        }
        "receipt_original_e160_and_reserved_case_still_current" => {
            f.business_commit = Some(business_commit(r))
        }
        "commit_compare_failed" | "new_case_revision" => {
            f.current_case.as_mut().unwrap().pre_revision = "2".into()
        }
        "exact_uncertain_intent_and_read_claim" => f.reconciliation = Some(reconciliation(r)),
        "verified_absence" => f.provider = Some(provider(r, ProviderOutcome::Absent)),
        "provider_outcome_still_unknown" => {
            f.provider = Some(provider(r, ProviderOutcome::Unknown))
        }
        "exact_reconciliation_obligation_due" => {
            let original = reconciliation(r);
            f.reconciliation_due = Some(ReconciliationClockRead {
                original: evidence("M14-E085"),
                clock: original.clock.clone(),
                tick: original.deadline,
                obligation: original.obligation.clone(),
                claim: original.claim.clone(),
                epoch: original.epoch.clone(),
                ordinal: original.ordinal,
                budget: original.budget.clone(),
            });
            r.reconciliation = Some(original);
        }
        "correction_settles_applied_intent" | "correction_proof_settles_absence_or_rollback" => {
            let committed = predicate == "correction_settles_applied_intent";
            let c = business_commit(r);
            f.correction = Some(CorrectionRead {
                original: OriginalEvidence {
                    source: c.e161.clone(),
                    bytes: vec![8],
                },
                binding: binding(&i),
                provider_result: r.provider_result.as_ref().unwrap().original.source.clone(),
                outcome: if committed {
                    ProviderOutcome::Applied
                } else {
                    ProviderOutcome::RolledBack
                },
                commit: committed.then_some(c),
            });
        }
        "competing_intent_shares_unresolved_key" => competing = true,
        "authorized_cancel_and_no_dispatch_claim"
        | "generation_fenced_and_no_dispatch_claim"
        | "interruption_and_no_dispatch_claim" => {
            r.claim = None;
            f.native_claim = Some(native(r, ClaimDisposition::UnclaimedSealed));
            let kind = if predicate.starts_with("authorized_cancel") {
                ControlKind::Cancel
            } else if predicate.starts_with("generation") {
                ControlKind::GenerationFenced
            } else {
                ControlKind::Interrupted
            };
            f.control = Some(ControlRead {
                original: evidence("control"),
                binding: binding(&i),
                kind,
            });
        }
        "authorized_cancel_with_possible_dispatch"
        | "generation_fenced_with_possible_dispatch"
        | "interruption_with_possible_dispatch" => {
            f.native_claim = None;
            let kind = if predicate.starts_with("authorized_cancel") {
                ControlKind::Cancel
            } else if predicate.starts_with("generation") {
                ControlKind::GenerationFenced
            } else {
                ControlKind::Interrupted
            };
            f.control = Some(ControlRead {
                original: evidence("control"),
                binding: binding(&i),
                kind,
            });
        }
        other => panic!("accepted M31 predicate has no tested owner implementation: {other}"),
    }
    (f, now, competing)
}

#[test]
#[trace(
    "FR-1592-AC-1",
    "FR-1592-AC-2",
    "FR-1592-AC-3",
    "FR-1592-AC-4",
    "FR-1592-AC-5"
)]
fn every_authored_row_executes_owned_predicates_and_rejects_wrong_clock_or_model() {
    let (_d, _s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let mut rows = std::collections::BTreeSet::new();
    for (binding, row) in m.test_rows() {
        assert!(rows.insert(binding.id.clone()));
        let mut r = row_record(&i, &row.from);
        let (f, now, competing) = row_facts(&mut r, row.guard.as_deref().unwrap());
        let mut event = input(&m, &i, &binding.id, f);
        event.now = now;
        let result =
            reduce(&m, &r, &event, competing).unwrap_or_else(|e| panic!("{}: {e:?}", binding.id));
        assert_eq!(result.record.state, row.to, "{}", binding.id);
        assert_eq!(result.permitted_effects, binding.permitted_effects);
        assert_eq!(result.emitted_events, binding.emitted_events);
        assert_eq!(result.record.identity, r.identity);
        assert_eq!(
            result
                .record
                .reservation
                .as_ref()
                .or(r.reservation.as_ref()),
            result.record.reservation.as_ref()
        );
        let mut wrong = event.clone();
        wrong.clock = reference("foreign-clock");
        assert!(reduce(&m, &r, &wrong, competing).is_err(), "{}", binding.id);
        let mut wrong = event;
        wrong.model.revision = "foreign-model".into();
        assert!(reduce(&m, &r, &wrong, competing).is_err(), "{}", binding.id);
    }
    assert!(
        rows.len() > 90,
        "inventory must include the complete expanded accepted table"
    );
}

#[test]
#[trace("FR-1592-AC-2", "FR-1592-AC-4", "FR-1592-AC-5")]
fn expiry_waiting_on_original_clock_and_reconciliation_absence_preserve_then_release_exact_custody()
{
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_dispatching(&mut s, &m, &i);
    let mut expired = input(&m, &i, "m31_t35_dispatching_1_1", facts(&i));
    expired.now = i.reservation_deadline;
    let unknown = apply(&mut s, &m, &i, r.revision, &expired, None)
        .unwrap()
        .record;
    assert_eq!(unknown.state, "CommitUnknown");
    assert_eq!(
        unknown.identity.reservation_deadline,
        i.reservation_deadline
    );
    assert_eq!(replay_count(&s, "m31_slot"), 1);
    let mut f = facts(&i);
    f.reconciliation = Some(reconciliation(&unknown));
    let mut event = input(&m, &i, "m31_t21_commitunknown_1_1", f);
    event.now = 200;
    let reconciling = apply(&mut s, &m, &i, unknown.revision, &event, None)
        .unwrap()
        .record;
    let mut f = facts(&i);
    f.provider = Some(provider(&reconciling, ProviderOutcome::Absent));
    let mut event = input(&m, &i, "m31_t23_reconciling_1_1", f);
    event.now = 201;
    let abandoned = apply(&mut s, &m, &i, reconciling.revision, &event, None)
        .unwrap()
        .record;
    assert_eq!(abandoned.state, "Abandoned");
    assert_eq!(replay_count(&s, "m31_slot"), 0);
    assert_eq!(abandoned.reconciliation, reconciling.reconciliation);
    let mut fresh = i.clone();
    fresh.intent = revision("new-intent");
    fresh.attempt = reference("new-attempt");
    fresh.decision.key.move_attempt = reference("new-E160");
    fresh.authorization_deadline = 500;
    fresh.reservation_deadline = 490;
    let mut event = first(&fresh);
    event.row_id = "M31-T30".into();
    event.now = 202;
    let created = ingress(&mut s, &fresh, &event, Some(&i.intent)).unwrap();
    assert_eq!(created.record.state, "Proposed");
    assert_eq!(
        lookup(&s, &lookup_request(&abandoned)).unwrap().record,
        abandoned
    );
    let mut wrong = expired;
    wrong.clock = reference("wall-clock");
    assert!(apply(&mut s, &m, &i, r.revision, &wrong, None).is_err());
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-3", "FR-1592-AC-4", "FR-1592-AC-8")]
fn missing_vs_recorded_unknown_conflicting_ingress_stale_commit_and_closed_production_are_distinct()
{
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let empty = row_record(&i, "Proposed");
    assert_eq!(
        lookup(&s, &lookup_request(&empty)).unwrap_err().code,
        ErrorCode::NoRecord
    );
    let initial = first(&i);
    let proposed = ingress(&mut s, &i, &initial, None).unwrap();
    assert_eq!(ingress(&mut s, &i, &initial, None).unwrap(), proposed);
    let mut conflicting = initial.clone();
    conflicting.original.bytes.push(9);
    assert_eq!(
        ingress(&mut s, &i, &conflicting, None).unwrap_err().code,
        ErrorCode::ConflictingOriginals
    );
    assert_eq!(
        boundary::protected_transition(&i, &initial)
            .unwrap_err()
            .code,
        ErrorCode::UnsupportedBoundary
    );
    let mut unknown = facts(&i);
    unknown.authority = None;
    assert!(
        apply(
            &mut s,
            &m,
            &i,
            1,
            &input(&m, &i, "m31_t02_proposed_1_1", unknown.clone()),
            None
        )
        .is_err()
    );
    let refused = step(
        &mut s,
        &m,
        &proposed.record,
        "m31_t03_proposed_1_1",
        unknown,
    );
    assert_eq!(refused.state, "Refused");
    assert_eq!(replay_count(&s, "m31_commit"), 0);
    assert_eq!(replay_count(&s, "m31_outbox"), 0);
    assert!(lookup(&s, &lookup_request(&refused)).is_ok());
}

fn to_verified(s: &mut CaseStore, m: &OperatingSource, i: &EffectIdentity) -> Box<EffectRecord> {
    let r = to_submitted(s, m, i);
    let mut f = facts(i);
    f.provider = Some(provider(&r, ProviderOutcome::Applied));
    let r = step(s, m, &r, "m31_t14_submitted_2_1", f.clone());
    step(s, m, &r, "m31_t17_readingback_1_1", f)
}

#[test]
#[trace("FR-1592-AC-3", "FR-1592-AC-4")]
fn stale_business_cas_and_outbox_failure_leave_original_verified_custody_atomic() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_verified(&mut s, &m, &i);
    let mut f = facts(&i);
    f.business_commit = Some(business_commit(&r));
    let event = input(&m, &i, "m31_t19_verified_1_1", f);
    s.connection.execute_batch("CREATE TRIGGER reject_m31_outbox BEFORE INSERT ON m31_outbox BEGIN SELECT RAISE(ABORT,'fixture outbox failure');END;").unwrap();
    let mut next = next_case(&case);
    next.revision = 2;
    assert!(apply(&mut s, &m, &i, r.revision, &event, Some(next.clone())).is_err());
    assert_eq!(lookup(&s, &lookup_request(&r)).unwrap().record, r);
    assert_eq!(replay_count(&s, "declared_case_event"), 1);
    assert_eq!(replay_count(&s, "m31_commit"), 0);
    assert_eq!(replay_count(&s, "m31_outbox"), 0);
    assert_eq!(replay_count(&s, "m31_slot"), 1);
    s.connection
        .execute_batch("DROP TRIGGER reject_m31_outbox;")
        .unwrap();
    let tx = s.connection.transaction().unwrap();
    adopt::write_case_revision(&tx, &case, next).unwrap();
    tx.commit().unwrap();
    assert_eq!(
        apply(&mut s, &m, &i, r.revision, &event, Some(next_case(&case)))
            .unwrap_err()
            .code,
        ErrorCode::MismatchedPins
    );
    let mut current = facts(&i);
    current.current_case.as_mut().unwrap().pre_revision = "2".into();
    let reconciled = step(&mut s, &m, &r, "m31_t20_verified_1_1", current);
    assert_eq!(reconciled.state, "Reconciling");
    assert_eq!(replay_count(&s, "m31_slot"), 1);
}

#[test]
#[trace("FR-1592-AC-2", "FR-1592-AC-3", "FR-1592-AC-4")]
fn wrong_provider_original_and_conflicting_post_payload_cannot_change_original_disposition() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_submitted(&mut s, &m, &i);
    let mut f = facts(&i);
    let mut p = provider(&r, ProviderOutcome::Applied);
    p.original.source.subject.issuer = "foreign-provider".into();
    f.provider = Some(p);
    assert!(
        apply(
            &mut s,
            &m,
            &i,
            r.revision,
            &input(&m, &i, "m31_t14_submitted_2_1", f),
            None
        )
        .is_err()
    );
    let mut f = facts(&i);
    f.provider = Some(provider(&r, ProviderOutcome::Unknown));
    let mut e = input(&m, &i, "m31_t16_submitted_1_1", f);
    e.now = r.readback_deadline.unwrap();
    let unknown = apply(&mut s, &m, &i, r.revision, &e, None).unwrap().record;
    assert_eq!(
        lookup(&s, &lookup_request(&unknown)).unwrap().record.state,
        "CommitUnknown"
    );
    assert_eq!(replay_count(&s, "m31_slot"), 1);
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_verified(&mut s, &m, &i);
    let mut f = facts(&i);
    f.business_commit = Some(business_commit(&r));
    let e = input(&m, &i, "m31_t19_verified_1_1", f);
    let mut next = next_case(&case);
    next.revision = 2;
    apply(&mut s, &m, &i, r.revision, &e, Some(next.clone())).unwrap();
    next.facts.insert("different-post-fact".into(), Some(true));
    assert_eq!(
        apply(&mut s, &m, &i, r.revision, &e, Some(next))
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    assert_eq!(replay_count(&s, "m31_commit"), 1);
    assert_eq!(replay_count(&s, "m31_outbox"), 1);
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-4", "FR-1592-AC-7")]
fn intent_revision_alias_and_overbound_request_fail_before_any_owner_write() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_dispatching(&mut s, &m, &i);
    let mut alias = i.clone();
    alias.intent.revision = "other-revision".into();
    alias.decision.key.move_attempt = reference("other-E160");
    alias.attempt = reference("other-attempt");
    assert_eq!(
        ingress(&mut s, &alias, &first(&alias), None)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    let mut f = facts(&i);
    f.authority.as_mut().unwrap().original.bytes = vec![255; 65_536];
    let mut n = native(&r, ClaimDisposition::Spent);
    n.original.bytes = vec![255; 65_536];
    f.native_claim = Some(n);
    let mut p = provider(&r, ProviderOutcome::Unknown);
    p.original.bytes = vec![255; 65_536];
    f.provider = Some(p);
    f.control = Some(ControlRead {
        original: OriginalEvidence {
            source: revision("control"),
            bytes: vec![255; 65_536],
        },
        binding: binding(&i),
        kind: ControlKind::Interrupted,
    });
    let mut event = input(&m, &i, "m31_t10_dispatching_1_1", f);
    event.original.bytes = vec![255; 65_536];
    let changes = s.connection.total_changes();
    assert!(apply(&mut s, &m, &i, r.revision, &event, None).is_err());
    assert_eq!(s.connection.total_changes(), changes);
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-2", "FR-1592-AC-4")]
fn reopen_replays_exact_original_ingress_and_readonly_lookup_writes_nothing() {
    let (d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let first_event = first(&i);
    let r = to_dispatching(&mut s, &m, &i);
    let expected = lookup(&s, &lookup_request(&r)).unwrap();
    drop(s);
    let path = d.path().join("cases.sqlite3");
    let mut reopened = CaseStore::open_with_write_access(&path, false, true).unwrap();
    let count = replay_count(&reopened, "m31_history");
    let replayed = ingress(&mut reopened, &i, &first_event, None).unwrap();
    assert_eq!(replayed.record.state, "Proposed");
    assert_eq!(replay_count(&reopened, "m31_history"), count);
    drop(reopened);
    let reader = CaseStore::open(&path, false).unwrap();
    let changes = reader.connection.total_changes();
    assert_eq!(lookup(&reader, &lookup_request(&r)).unwrap(), expected);
    assert_eq!(reader.connection.total_changes(), changes);
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-3", "FR-1592-AC-4")]
fn schema_one_and_two_migration_preserve_original_bytes_without_fabricating_m31() {
    for version in [1, 2] {
        let (d, mut s, case) = fixture_store();
        if version == 2 {
            super::super::original::tests::store_original_fixture(&mut s, &case);
        }
        let current: Vec<u8> = s
            .connection
            .query_row(
                "SELECT CAST(payload AS BLOB) FROM declared_case_current",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let history: Vec<u8> = s
            .connection
            .query_row(
                "SELECT CAST(payload AS BLOB) FROM declared_case_event",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let original: Option<Vec<u8>> = s
            .connection
            .query_row("SELECT payload FROM original_decision", [], |r| r.get(0))
            .optional()
            .unwrap();
        s.connection.execute_batch("DROP TABLE m31_outbox;DROP TABLE m31_commit;DROP TABLE m31_reference;DROP TABLE m31_slot;DROP TABLE m31_original;DROP TABLE m31_history;DROP TABLE m31_current;").unwrap();
        if version == 1 {
            s.connection.execute_batch("DROP TABLE original_factory_outbox;DROP TABLE original_move_commit;DROP TABLE original_decision;").unwrap();
        }
        s.connection
            .pragma_update(None, "user_version", version)
            .unwrap();
        drop(s);
        let path = d.path().join("cases.sqlite3");
        let old_reader = CaseStore::open(&path, false).unwrap();
        let request = lookup_request(&row_record(&identity(&case), "Proposed"));
        assert_eq!(
            lookup(&old_reader, &request).unwrap_err().code,
            ErrorCode::NoRecord
        );
        drop(old_reader);
        let upgraded = CaseStore::open_with_write_access(&path, false, true).unwrap();
        assert_eq!(
            upgraded
                .connection
                .pragma_query_value::<i64, _>(None, "user_version", |r| r.get(0))
                .unwrap(),
            3
        );
        let after: Vec<u8> = upgraded
            .connection
            .query_row(
                "SELECT CAST(payload AS BLOB) FROM declared_case_current",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(after, current);
        let after: Vec<u8> = upgraded
            .connection
            .query_row(
                "SELECT CAST(payload AS BLOB) FROM declared_case_event",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(after, history);
        let after: Option<Vec<u8>> = upgraded
            .connection
            .query_row("SELECT payload FROM original_decision", [], |r| r.get(0))
            .optional()
            .unwrap();
        assert_eq!(after, original);
        for table in [
            "m31_current",
            "m31_history",
            "m31_original",
            "m31_commit",
            "m31_outbox",
            "m31_slot",
            "m31_reference",
        ] {
            assert_eq!(replay_count(&upgraded, table), 0, "{version}: {table}");
        }
    }
}

#[test]
#[trace("FR-1592-AC-3", "FR-1592-AC-4")]
fn correction_projects_actual_original_owner_commit_without_repeating_business_move_or_e161() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_submitted(&mut s, &m, &i);
    let mut f = facts(&i);
    f.provider = Some(provider(&r, ProviderOutcome::Different));
    let r = step(&mut s, &m, &r, "m31_t14_submitted_2_1", f.clone());
    let r = step(&mut s, &m, &r, "m31_t18_readingback_1_1", f);
    let mut unrecorded = business_commit(&r);
    unrecorded.e161 = revision("unrecorded-E161");
    let c = CorrectionRead {
        original: OriginalEvidence {
            source: unrecorded.e161.clone(),
            bytes: vec![8],
        },
        binding: binding(&i),
        provider_result: r.provider_result.as_ref().unwrap().original.source.clone(),
        outcome: ProviderOutcome::Applied,
        commit: Some(unrecorded),
    };
    let mut f = facts(&i);
    f.correction = Some(c);
    assert!(
        apply(
            &mut s,
            &m,
            &i,
            r.revision,
            &input(&m, &i, "m31_t26committed_reconciling_1_1", f),
            None
        )
        .is_err()
    );
    let committed = super::super::original::tests::store_correction_fixture(&mut s, &case);
    let c = CorrectionRead {
        original: OriginalEvidence {
            source: committed.e161.clone(),
            bytes: vec![8],
        },
        binding: binding(&i),
        provider_result: r.provider_result.as_ref().unwrap().original.source.clone(),
        outcome: ProviderOutcome::Applied,
        commit: Some(committed),
    };
    let mut f = facts(&i);
    f.correction = Some(c);
    let event = input(&m, &i, "m31_t26committed_reconciling_1_1", f);
    let outcome = apply(&mut s, &m, &i, r.revision, &event, None).unwrap();
    assert_eq!(outcome.record.state, "Committed");
    assert_eq!(replay_count(&s, "declared_case_event"), 2);
    assert_eq!(replay_count(&s, "original_factory_outbox"), 1);
    assert_eq!(replay_count(&s, "m31_outbox"), 0);
    assert_eq!(
        lookup(&s, &lookup_request(&outcome.record)).unwrap().record,
        outcome.record
    );
}

#[test]
#[trace("FR-1592-AC-6", "FR-1592-AC-7")]
fn bounded_original_graph_and_exact_bytes_compose_without_truncation() {
    let (_d, _s, case) = fixture_store();
    let i = identity(&case);
    let mut r = row_record(&i, "Proposed");
    loop {
        let mut item = evidence(&format!(
            "max-input-{}",
            r.identity.decision.evidence.inputs.len()
        ));
        item.bytes = vec![255; 65_536];
        r.identity.decision.evidence.inputs.push(item);
        if codec::encode(&r).is_err() {
            break;
        }
    }
    let index = r.identity.decision.evidence.inputs.len() - 1;
    let mut low = 0;
    let mut high = 65_536;
    while low < high {
        let middle = (low + high + 1) / 2;
        r.identity.decision.evidence.inputs[index]
            .bytes
            .resize(middle, 255);
        if codec::encode(&r).is_ok() {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    r.identity.decision.evidence.inputs[index]
        .bytes
        .resize(low, 255);
    let mut original = codec::encode(&r).unwrap();
    assert!(original.len() > codec::MAX_REQUEST_BYTES - 8);
    original.resize(codec::MAX_REQUEST_BYTES, b' ');
    let readback = EffectReadback {
        record: Box::new(r),
        original_bytes: original.clone(),
    };
    let bytes = codec::encode(&readback).unwrap();
    assert!(bytes.len() > codec::MAX_REQUEST_BYTES);
    assert!(bytes.len() <= codec::MAX_M29_RESPONSE_BYTES);
    let decoded: EffectReadback = codec::decode(&bytes).unwrap();
    assert_eq!(decoded.original_bytes, original);
    assert_eq!(decoded.record, readback.record);
    let mut over = decoded;
    over.original_bytes.push(b' ');
    assert!(codec::encode(&over).is_err());
}

#[test]
#[trace("FR-1592-AC-2", "FR-1592-AC-4", "FR-1592-AC-5")]
fn late_original_claim_readback_keeps_native_start_and_m14_due_uses_only_its_own_clock() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_dispatching(&mut s, &m, &i);
    let mut f = facts(&i);
    f.authority = None;
    f.current_case = None;
    f.native_claim = Some(native(&r, ClaimDisposition::Spent));
    let mut event = input(&m, &i, "m31_t10_dispatching_1_1", f.clone());
    event.now = 95;
    let mut expired = event.clone();
    expired.facts.native_claim.as_mut().unwrap().claimed_at = Some(95);
    assert!(apply(&mut s, &m, &i, r.revision, &expired, None).is_err());
    let submitted = apply(&mut s, &m, &i, r.revision, &event, None)
        .unwrap()
        .record;
    assert_eq!(
        submitted.readback_deadline,
        Some(60),
        "late delivery cannot restart K31-3"
    );
    let mut f = facts(&i);
    f.provider = Some(provider(&submitted, ProviderOutcome::Unknown));
    let mut event = input(&m, &i, "m31_t16_submitted_1_1", f);
    event.now = 96;
    let unknown = apply(&mut s, &m, &i, submitted.revision, &event, None)
        .unwrap()
        .record;
    let mut f = facts(&i);
    f.reconciliation = Some(reconciliation(&unknown));
    let mut event = input(&m, &i, "m31_t21_commitunknown_1_1", f);
    event.now = 97;
    let reconciling = apply(&mut s, &m, &i, unknown.revision, &event, None)
        .unwrap()
        .record;
    let duty = reconciling.reconciliation.as_ref().unwrap();
    let due = ReconciliationClockRead {
        original: evidence("M14-E085"),
        clock: duty.clock.clone(),
        tick: duty.deadline,
        obligation: duty.obligation.clone(),
        claim: duty.claim.clone(),
        epoch: duty.epoch.clone(),
        ordinal: duty.ordinal,
        budget: duty.budget.clone(),
    };
    let mut f = facts(&i);
    f.reconciliation_due = Some(due.clone());
    let mut event = input(&m, &i, "m31_t25_reconciling_2_1", f);
    event.now = 98;
    let mut wrong = event.clone();
    wrong.facts.reconciliation_due.as_mut().unwrap().clock = i.clock.clone();
    assert!(apply(&mut s, &m, &i, reconciling.revision, &wrong, None).is_err());
    let mut early = event.clone();
    early.facts.reconciliation_due.as_mut().unwrap().tick = 399;
    assert!(apply(&mut s, &m, &i, reconciling.revision, &early, None).is_err());
    let mut wrong = event.clone();
    wrong.facts.reconciliation_due.as_mut().unwrap().budget = revision("different-budget");
    assert!(apply(&mut s, &m, &i, reconciling.revision, &wrong, None).is_err());
    let escalated = apply(&mut s, &m, &i, reconciling.revision, &event, None).unwrap();
    assert_eq!(escalated.record.reconciliation, reconciling.reconciliation);
    assert_eq!(escalated.record.readback_deadline, Some(60));
    assert_eq!(replay_count(&s, "m31_slot"), 1);
    let count = replay_count(&s, "m31_history");
    assert_eq!(
        apply(&mut s, &m, &i, reconciling.revision, &event, None).unwrap(),
        escalated
    );
    assert_eq!(replay_count(&s, "m31_history"), count);
}

#[test]
#[trace("FR-1592-AC-4")]
fn direct_reconciliation_requires_prior_durable_m14_acceptance_and_exact_e009_claim() {
    for via_conflict in [true, false] {
        let (_d, mut s, case) = fixture_store();
        let i = identity(&case);
        let m = model(&i);
        let submitted = to_submitted(&mut s, &m, &i);
        let reconciling = if via_conflict {
            let mut f = facts(&i);
            f.provider = Some(provider(&submitted, ProviderOutcome::Different));
            let reading = step(&mut s, &m, &submitted, "m31_t14_submitted_2_1", f.clone());
            step(&mut s, &m, &reading, "m31_t18_readingback_1_1", f)
        } else {
            let mut f = facts(&i);
            f.control = Some(ControlRead {
                original: evidence("cancel"),
                binding: binding(&i),
                kind: ControlKind::Cancel,
            });
            step(&mut s, &m, &submitted, "m31_t32_submitted_1_1", f)
        };
        assert!(reconciling.reconciliation.is_none());
        let source = reconciliation(&reconciling);
        assert_ne!(
            source.epoch, source.binding.assignment_epoch,
            "independent owner epochs stay distinct"
        );
        reject_premature_m14_result(&mut s, &m, &reconciling, &source);
        let (accepted, receipt) = accept_original_m14(&mut s, &reconciling, &source);
        verify_original_m14_result(&mut s, &m, &accepted, &source, &receipt);
    }
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-2", "FR-1592-AC-4")]
fn admission_requires_original_payload_joins_and_preserves_its_stricter_claim_cutoff() {
    let (_d, mut s, case) = fixture_store();
    let i = identity(&case);
    let m = model(&i);
    let r = to_reserved(&mut s, &m, &i);
    let mut original = admission(&r);
    original.effective_deadline = 20;
    assert_admission_refusals(&mut s, &m, &r, &original);
    let mut f = facts(&i);
    f.reservation = r.reservation.clone();
    f.admission = Some(original.clone());
    let request = input(&m, &i, "m31_t07_reserved_1_1", f);
    let accepted = apply(&mut s, &m, &i, r.revision, &request, None)
        .unwrap()
        .record;
    assert_eq!(accepted.admission.as_ref(), Some(&original));
    let changes = s.connection.total_changes();
    assert_eq!(
        apply(&mut s, &m, &i, r.revision, &request, None)
            .unwrap()
            .record,
        accepted
    );
    assert_eq!(s.connection.total_changes(), changes);
    let mut changed = request.clone();
    changed
        .facts
        .admission
        .as_mut()
        .unwrap()
        .original
        .bytes
        .push(99);
    assert_eq!(
        apply(&mut s, &m, &i, r.revision, &changed, None)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    assert_admission_claim_cutoff(&mut s, &m, &accepted);
}

fn assert_admission_refusals(
    s: &mut CaseStore,
    m: &OperatingSource,
    r: &EffectRecord,
    original: &AdmissionRead,
) {
    let i = &r.identity;
    let mutations: &[(&str, fn(&mut AdmissionRead))] = &[
        ("reservation", |a| a.reservation = revision("foreign-E391")),
        ("authorization", |a| {
            a.authorization = revision("foreign-E004")
        }),
        ("first event", |a| {
            a.binding.first_e160 = reference("foreign-E160")
        }),
        ("intent", |a| a.binding.intent = revision("foreign-intent")),
        ("attempt", |a| {
            a.binding.attempt = reference("foreign-attempt")
        }),
        ("arguments", |a| a.binding.arguments.bytes.push(99)),
        ("case", |a| a.binding.case = reference("foreign-case")),
        ("cut", |a| a.binding.evidence_cut = revision("foreign-cut")),
        ("holder", |a| a.scope.holder = reference("foreign-holder")),
        ("role", |a| {
            a.scope.role_assignment = reference("foreign-role")
        }),
        ("grant", |a| a.scope.grant = revision("foreign-grant")),
        ("epoch", |a| {
            a.scope.assignment_epoch = "foreign-epoch".into()
        }),
        ("key", |a| a.conflict_key = reference("foreign-key")),
        ("policy", |a| a.policy = revision("foreign-policy")),
        ("clock", |a| a.clock = reference("foreign-clock")),
        ("expired", |a| a.effective_deadline = 10),
        ("extension", |a| a.effective_deadline = 91),
    ];
    let changes = s.connection.total_changes();
    for (name, mutate) in mutations {
        let mut a = original.clone();
        mutate(&mut a);
        let mut f = facts(i);
        f.reservation = r.reservation.clone();
        f.admission = Some(a);
        assert!(
            apply(
                s,
                m,
                i,
                r.revision,
                &input(m, i, "m31_t07_reserved_1_1", f),
                None
            )
            .is_err(),
            "{name}"
        );
    }
    for missing in [
        "admission",
        "authority",
        "case",
        "reservation",
        "original authority",
    ] {
        let mut f = facts(i);
        f.reservation = r.reservation.clone();
        f.admission = Some(original.clone());
        match missing {
            "admission" => f.admission = None,
            "authority" => f.authority = None,
            "case" => f.current_case = None,
            "reservation" => f.reservation = None,
            _ => f.authority.as_mut().unwrap().original = evidence("different-E004"),
        }
        assert!(
            apply(
                s,
                m,
                i,
                r.revision,
                &input(m, i, "m31_t07_reserved_1_1", f),
                None
            )
            .is_err(),
            "{missing}"
        );
    }
    assert_eq!(s.connection.total_changes(), changes);
}

fn assert_admission_claim_cutoff(s: &mut CaseStore, m: &OperatingSource, accepted: &EffectRecord) {
    let i = &accepted.identity;
    let mut f = facts(i);
    let mut n = native(accepted, ClaimDisposition::Spent);
    n.claimed_at = Some(20);
    f.native_claim = Some(n);
    let mut at_cutoff = input(m, i, "m31_t10_dispatching_1_1", f);
    at_cutoff.now = 80;
    assert!(apply(s, m, i, accepted.revision, &at_cutoff, None).is_err());
    at_cutoff.facts.native_claim.as_mut().unwrap().claimed_at = Some(19);
    let submitted = apply(s, m, i, accepted.revision, &at_cutoff, None)
        .unwrap()
        .record;
    assert_eq!(submitted.state, "Submitted");
    assert_eq!(submitted.admission, accepted.admission);
    assert_eq!(
        submitted.readback_deadline,
        Some(69),
        "original claim time starts K3 despite late delivery"
    );
    assert_eq!(
        lookup(s, &lookup_request(&submitted)).unwrap().record,
        submitted
    );
}

fn reject_premature_m14_result(
    s: &mut CaseStore,
    m: &OperatingSource,
    reconciling: &EffectRecord,
    source: &ReconciliationRead,
) {
    let i = &reconciling.identity;
    let mut f = facts(&i);
    f.reconciliation = Some(source.clone());
    let mut p = provider(&reconciling, ProviderOutcome::Applied);
    p.original_reconciliation_claim = Some(source.claim.clone());
    p.original_reconciliation_acceptance = Some(SubjectRevision {
        subject: i.intent.subject.clone(),
        revision: (reconciling.revision + 1).to_string(),
    });
    f.provider = Some(p);
    let premature = input(&m, &i, "m31_t22_reconciling_1_1", f);
    let before = replay_count(s, "m31_history");
    assert!(apply(s, m, i, reconciling.revision, &premature, None).is_err());
    assert_eq!(
        replay_count(s, "m31_history"),
        before,
        "supplied E086 and result do not invent prior durable acceptance"
    );
    let mut wrong = source.clone();
    wrong.binding.assignment_epoch = "foreign-assignment-epoch".into();
    assert!(accept_m14_custody(s, i, reconciling.revision, &wrong, &i.clock, 10).is_err());
}

fn accept_original_m14(
    s: &mut CaseStore,
    reconciling: &EffectRecord,
    source: &ReconciliationRead,
) -> (Box<EffectRecord>, SubjectRevision) {
    let i = &reconciling.identity;
    let receipt = accept_m14_custody(s, i, reconciling.revision, source, &i.clock, 10).unwrap();
    let accepted = lookup(s, &lookup_request(reconciling)).unwrap().record;
    assert_eq!(accepted.reconciliation.as_ref(), Some(source));
    assert_eq!(accepted.reconciliation_acceptance.as_ref(), Some(&receipt));
    let changes = s.connection.total_changes();
    assert_eq!(
        accept_m14_custody(s, i, reconciling.revision, source, &i.clock, 10).unwrap(),
        receipt
    );
    assert_eq!(
        s.connection.total_changes(),
        changes,
        "accept-once retry writes nothing"
    );
    let mut replacement = source.clone();
    replacement.epoch = "replacement-M14-epoch".into();
    assert_eq!(
        accept_m14_custody(s, i, accepted.revision, &replacement, &i.clock, 10)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    (accepted, receipt)
}

fn verify_original_m14_result(
    s: &mut CaseStore,
    m: &OperatingSource,
    accepted: &EffectRecord,
    source: &ReconciliationRead,
    receipt: &SubjectRevision,
) {
    let i = &accepted.identity;
    let mut f = facts(&i);
    f.provider = Some(provider(&accepted, ProviderOutcome::Applied));
    let valid = input(&m, &i, "m31_t22_reconciling_1_1", f);
    let mut wrong = valid.clone();
    wrong
        .facts
        .provider
        .as_mut()
        .unwrap()
        .original_reconciliation_claim = Some(revision("foreign-M14-claim"));
    assert!(apply(s, m, i, accepted.revision, &wrong, None).is_err());
    let mut wrong = valid.clone();
    wrong
        .facts
        .provider
        .as_mut()
        .unwrap()
        .original_reconciliation_acceptance = Some(revision("foreign-acceptance"));
    assert!(apply(s, m, i, accepted.revision, &wrong, None).is_err());
    let mut wrong = valid.clone();
    let mut replacement = source.clone();
    replacement.epoch = "replacement-M14-epoch".into();
    wrong.facts.reconciliation = Some(replacement);
    assert!(apply(s, m, i, accepted.revision, &wrong, None).is_err());
    let verified = apply(s, m, i, accepted.revision, &valid, None)
        .unwrap()
        .record;
    assert_eq!(verified.state, "Verified");
    assert_eq!(verified.reconciliation_acceptance.as_ref(), Some(receipt));
    assert_eq!(verified.reconciliation.as_ref(), Some(source));
    assert_eq!(
        replay_count(s, "m31_slot"),
        1,
        "readback acceptance does not release original contention"
    );
    assert_eq!(replay_count(s, "m31_commit"), 0);
    assert_eq!(replay_count(s, "m31_outbox"), 0);
}

#[test]
#[trace(
    "FR-1572-AC-1",
    "FR-1572-AC-2",
    "FR-1572-AC-3",
    "FR-1592-AC-4",
    "FR-1592-AC-8"
)]
fn board_adoption_and_original_claim_survive_fencing_without_reauthorizing_the_holder() {
    use crate::plan::authority::coordination::{
        assignment::tests::{fence_fixture, issued_fixture},
        ingress::witness,
        protection::Owner,
    };
    use sha2::{Digest, Sha256};
    for replace in [false, true] {
        let (_directory, mut store, case) = fixture_store();
        let (mut db, cut) = issued_fixture();
        let name = &cut.program.subject.issued_id;
        let mut i = identity(&case);
        i.model.revision = format!(
            "{:x}",
            Sha256::digest(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/spec/machines/protected-effect/machine_m31.md"
            )))
        );
        i.decision.key.case = cut.case.clone();
        i.decision.key.case_kind = cut.declarations.case_kind.subject.clone();
        i.decision.key.pre_revision = cut.pre_revision.clone();
        i.decision.scope = cut.clone();
        i.validate().unwrap();
        let m = OperatingSource::installed_m31(&i.model).unwrap();
        let dispatching = to_dispatching(&mut store, &m, &i);
        let mut f = facts(&i);
        let claim = native(&dispatching, ClaimDisposition::Spent);
        f.native_claim = Some(claim.clone());
        let event = input(&m, &i, "m31_t10_dispatching_1_1", f);
        let owners = ["Seat", "Dispatch", "Declaration", "Case", "Custody"];
        witness(&mut db, name, &owners, &(&cut, (&i, &event)));
        let mut owner = Owner::open(&mut db, &cut).unwrap();
        // Crash between the Board reservation and the local business write.
        owner.transition(&i, &event).unwrap();
        witness(&mut db, name, &owners, &(&cut, (&i, &event)));
        let mut owner = Owner::open(&mut db, &cut).unwrap();
        let submitted = accept(&mut store, &mut owner, &i, &event).unwrap();
        assert_eq!(submitted.claim.as_ref(), Some(&claim));
        fence_fixture(&mut db, &cut, replace);
        witness(&mut db, name, &owners, &(&cut, (&i, &event)));
        let mut owner = Owner::open(&mut db, &cut).unwrap();
        assert!(owner.transition(&i, &event).is_err());
        let q = lookup_request(&submitted);
        assert!(owner.original(&i, &q).is_err());
        let mut f = facts(&i);
        f.control = Some(ControlRead {
            original: evidence("cancel"),
            binding: binding(&i),
            kind: ControlKind::Cancel,
        });
        let stop = input(&m, &i, "m31_t32_submitted_1_1", f);
        assert!(accept(&mut store, &mut owner, &i, &stop).is_err());
        let dispatch =
            crate::plan::authority::coordination::protection::claim_fixture(&claim.original);
        witness(&mut db, name, &["Runtime"], &(&i, &stop));
        witness(&mut db, name, &["Reconciliation"], &(&i, &stop, &dispatch));
        let mut owner = Owner::open(&mut db, &cut).unwrap();
        let held = accept(&mut store, &mut owner, &i, &stop).unwrap();
        assert_eq!(held.state, "Reconciling");
        assert_eq!(held.claim, submitted.claim);
        assert_eq!(held.reservation, submitted.reservation);
        assert_eq!(replay_count(&store, "m31_slot"), 1);
        let mut source = reconciliation(&held);
        use crate::plan::authority::coordination::intervention::tests::{
            assert_debit, reconciliation_fixture,
        };
        reconciliation_fixture(&mut db, name, &mut source);
        reject_premature_m14_result(&mut store, &m, &held, &source);
        let (accepted, receipt) = accept_original_m14(&mut store, &held, &source);
        let mut owner = Owner::open(&mut db, &cut).unwrap();
        owner.verify_claim(&source).unwrap();
        owner.handoff(&source, &receipt, None).unwrap();
        let mut f = facts(&i);
        f.provider = Some(provider(&accepted, ProviderOutcome::Applied));
        let read = input(&m, &i, "m31_t22_reconciling_1_1", f);
        witness(&mut db, name, &["Reconciliation"], &(&i, &read, &dispatch));
        let mut owner = Owner::open(&mut db, &cut).unwrap();
        let verified = accept(&mut store, &mut owner, &i, &read).unwrap();
        assert_eq!(verified.state, "Verified");
        owner.handoff(&source, &receipt, Some(true)).unwrap();
        assert_debit(&mut db, name, &source);
        assert_eq!(replay_count(&store, "m31_slot"), 1);
    }
}
