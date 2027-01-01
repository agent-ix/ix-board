// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Real SQLite storage tests, without claiming native/source authentication qualification.

use super::*;
use crate::fleet::ledger::declared_cases::CaseTransition;
use ix_factory_contracts::{
    identity::{QualifiedRef, SubjectRevision},
    role_turn::{OriginalReason, ReceiptBinding, ReceiptCardinality, ReceiptRequirement},
    scope::{CaseAuthorityCut, DeclarationBinding, EvidenceCut, OriginalEvidence},
};
use ix_trace_rs::trace;

pub(in crate::fleet::ledger::declared_cases) fn reference(id: &str) -> QualifiedRef {
    QualifiedRef {
        kind: "test-record".into(),
        issuer: "test-owner".into(),
        issued_id: id.into(),
    }
}

pub(in crate::fleet::ledger::declared_cases) fn revision(id: &str) -> SubjectRevision {
    SubjectRevision {
        subject: reference(id),
        revision: "r1".into(),
    }
}

pub(in crate::fleet::ledger::declared_cases) fn evidence(id: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: revision(id),
        bytes: vec![1, 2, 3],
    }
}

pub(in crate::fleet::ledger::declared_cases) fn fixture_store()
-> (tempfile::TempDir, CaseStore, CaseRecord) {
    use std::{collections::BTreeMap, fs, os::unix::fs::PermissionsExt};
    let directory = tempfile::Builder::new()
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    let store = CaseStore::open(&directory.path().join("cases.sqlite3"), true).unwrap();
    let case = CaseRecord {
        schema: 1,
        case_id: "case-1".into(),
        program: "fixture-program".into(),
        ticket: "SWM-1669".into(),
        lane: "test:fixture:lead".into(),
        scope_revision: "assignment-r1".into(),
        scope_set_at_ms: 42,
        assignment_epoch_ms: 42,
        binding: serde_json::from_value(serde_json::json!({
            "machine":"test", "pane":"pane", "session":"session", "process_id":11,
            "kind":"codex", "address":"test:fixture:lead"
        }))
        .unwrap(),
        revision: 1,
        state: "Building".into(),
        dependencies: vec![],
        facts: BTreeMap::new(),
        triggers: BTreeMap::new(),
        verified_merge: None,
        verified_close: None,
        build_start: None,
        transition: CaseTransition {
            operation: "adopt".into(),
            from: "".into(),
            to: "Building".into(),
            actor: "test:fixture:coordinator".into(),
            evidence: vec!["test:original-source".into()],
            at_ms: NOW,
        },
    };
    let bytes = serde_json::to_string(&case).unwrap();
    store.connection.execute("INSERT INTO declared_case_current
        (program,ticket,case_id,lane,assignment_epoch_ms,revision,payload) VALUES(?1,?2,?3,?4,?5,1,?6)",
        params![case.program, case.ticket, case.case_id, case.lane, case.assignment_epoch_ms, bytes]).unwrap();
    store
        .connection
        .execute(
            "INSERT INTO declared_case_event(case_id,revision,payload) VALUES(?1,1,?2)",
            params![case.case_id, bytes],
        )
        .unwrap();
    (directory, store, case)
}

const NOW: i64 = 10_042;

pub(in crate::fleet::ledger::declared_cases) fn store_original_fixture(
    store: &mut CaseStore,
    case: &CaseRecord,
) -> OriginalDecisionRecord {
    let record = original(case);
    record_decision(store, case, &record).unwrap();
    record
}

pub(in crate::fleet::ledger::declared_cases) fn store_correction_fixture(
    store: &mut CaseStore,
    case: &CaseRecord,
) -> OriginalMoveCommit {
    let mut record = original(case);
    record.key.move_attempt = reference("corrective-E160");
    record.key.causal_fact = reference("corrective-cause");
    record.causal_source = evidence("corrective-cause");
    record.decision = revision("corrective-E159");
    record_decision(store, case, &record).unwrap();
    let mut c = commit(&record);
    c.owning_commit = revision("corrective-commit");
    c.e161 = revision("corrective-E161");
    c.outbox = reference("corrective-outbox");
    commit_original_move(store, case, next_case(case), &c).unwrap();
    c
}

pub(in crate::fleet::ledger::declared_cases) fn original(
    case: &CaseRecord,
) -> OriginalDecisionRecord {
    let scope = CaseAuthorityCut {
        program: revision(&case.program),
        case: reference(&case.case_id),
        pre_revision: case.revision.to_string(),
        state: case.state.clone(),
        assignment: SubjectRevision {
            subject: reference("assignment"),
            revision: case.scope_revision.clone(),
        },
        assignment_epoch: case.assignment_epoch_ms.to_string(),
        role_assignment: reference("role-assignment"),
        holder: reference(&case.lane),
        native_session: reference(&case.binding.session),
        native_generation: reference("native-generation"),
        grant: revision("grant"),
        adoption: evidence("E075"),
        declarations: DeclarationBinding {
            role: revision("role"),
            task_kind: revision("task-kind"),
            case_kind: revision("case-kind"),
            lifecycle: revision("lifecycle"),
            model: revision("model"),
        },
    };
    OriginalDecisionRecord {
        key: OriginalDecisionKey {
            authority: reference("board"),
            causal_fact: reference("cause"),
            move_attempt: reference("E160"),
            case_kind: scope.declarations.case_kind.subject.clone(),
            case: scope.case.clone(),
            pre_revision: scope.pre_revision.clone(),
        },
        decision: revision("E159"),
        causal_source: evidence("cause"),
        scope,
        evidence: EvidenceCut {
            identity: revision("cut"),
            inputs: vec![evidence("input")],
            clock: evidence("clock"),
        },
        outcome: SelectionResult::Move {
            transition: revision("declared-transition"),
            required_receipts: vec![ReceiptRequirement {
                declaration: revision("receipt-requirement"),
                kind: "test-record".into(),
                issuer: "test-owner".into(),
                cardinality: ReceiptCardinality {
                    minimum: 1,
                    maximum: 1,
                },
                constraints: evidence("receipt-requirement"),
            }],
            protected: false,
        },
    }
}

pub(in crate::fleet::ledger::declared_cases) fn next_case(case: &CaseRecord) -> CaseRecord {
    let mut next = case.clone();
    next.state = "Fixing".into();
    next.transition = CaseTransition {
        operation: "test-owned-move".into(),
        from: case.state.clone(),
        to: next.state.clone(),
        actor: case.lane.clone(),
        evidence: vec!["test:receipt".into()],
        at_ms: NOW + 1,
    };
    next
}

pub(in crate::fleet::ledger::declared_cases) fn commit(
    record: &OriginalDecisionRecord,
) -> OriginalMoveCommit {
    OriginalMoveCommit {
        key: record.key.clone(),
        decision: record.decision.clone(),
        transition: revision("declared-transition"),
        owning_commit: revision("owning-commit"),
        post_revision: "2".into(),
        post_state: "Fixing".into(),
        receipts: vec![ReceiptBinding {
            requirement: revision("receipt-requirement"),
            receipt: evidence("receipt"),
        }],
        e161: revision("E161"),
        outbox: reference("outbox"),
        protected_effect: None,
    }
}

fn request(record: &OriginalDecisionRecord) -> M29ReadRequest {
    M29ReadRequest {
        key: record.key.clone(),
        expected_scope: record.scope.clone(),
        expected_evidence: record.evidence.clone(),
    }
}

fn count(store: &CaseStore, table: &str) -> i64 {
    // Table names are fixed by test calls, never caller-controlled production identifiers.
    store
        .connection
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
#[trace("FR-1592-AC-8")]
fn production_boundary_never_promotes_decoded_assignment_or_declaration_fixtures() {
    let (_directory, store, case) = fixture_store();
    let record = original(&case);
    let proposed = commit(&record);
    for _ in 0..2 {
        assert_eq!(
            boundary::record_decision(&record).unwrap_err().code,
            ErrorCode::UnsupportedBoundary
        );
        assert_eq!(
            boundary::commit_move(&record, &proposed, &next_case(&case))
                .unwrap_err()
                .code,
            ErrorCode::UnsupportedBoundary
        );
        assert_eq!(
            boundary::read_original(&request(&record)).unwrap_err().code,
            ErrorCode::UnsupportedBoundary
        );
    }
    for table in [
        "original_decision",
        "original_move_commit",
        "original_factory_outbox",
    ] {
        assert_eq!(count(&store, table), 0, "closed boundary mutated {table}");
    }
    assert_eq!(count(&store, "declared_case_event"), 1);
    let current: String = store
        .connection
        .query_row(
            "SELECT payload FROM declared_case_current WHERE case_id=?1",
            params![case.case_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(serde_json::from_str::<CaseRecord>(&current).unwrap(), case);
}

#[test]
#[trace("FR-1592-AC-8")]
fn production_reader_cannot_publish_even_existing_original_storage_fixtures() {
    let (_directory, mut store, case) = fixture_store();
    let record = original(&case);
    record_decision(&mut store, &case, &record).unwrap();
    assert!(read_original(&store, &request(&record)).is_ok());
    assert_eq!(
        boundary::read_original(&request(&record)).unwrap_err().code,
        ErrorCode::UnsupportedBoundary
    );
    assert_eq!(count(&store, "original_decision"), 1);
    assert_eq!(count(&store, "original_factory_outbox"), 0);
}

#[test]
#[trace("FR-1592-AC-3")]
fn original_commit_current_history_and_outbox_are_one_transaction_and_replay_is_readback() {
    let (directory, mut store, case) = fixture_store();
    let decision = original(&case);
    let decision_bytes = record_decision(&mut store, &case, &decision).unwrap();
    let commit = commit(&decision);
    let bytes = commit_original_move(&mut store, &case, next_case(&case), &commit).unwrap();
    assert_eq!(
        commit_original_move(&mut store, &case, next_case(&case), &commit).unwrap(),
        bytes
    );
    assert_eq!(
        record_decision(&mut store, &case, &decision).unwrap(),
        decision_bytes
    );
    assert_eq!(count(&store, "original_decision"), 1);
    assert_eq!(count(&store, "original_move_commit"), 1);
    assert_eq!(count(&store, "original_factory_outbox"), 1);
    assert_eq!(count(&store, "declared_case_event"), 2);
    let reader = CaseStore::open(&directory.path().join("cases.sqlite3"), false).unwrap();
    let response = read_original(&reader, &request(&decision)).unwrap();
    assert_eq!(response.decision_bytes, decision_bytes);
    assert_eq!(response.commit_bytes, Some(bytes));
    assert_eq!(response.commit, Some(commit));
    assert_eq!(
        count(&reader, "original_factory_outbox"),
        1,
        "reader must not publish or enqueue"
    );
    assert!(
        reader
            .connection
            .execute("DELETE FROM declared_case_current", [])
            .is_err()
    );
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-3")]
fn changed_original_content_and_reused_attempt_identity_cannot_be_recorded_twice() {
    let (_directory, mut store, case) = fixture_store();
    let original = original(&case);
    record_decision(&mut store, &case, &original).unwrap();
    let mut changed = original.clone();
    changed.evidence.clock.bytes.push(4);
    assert_eq!(
        record_decision(&mut store, &case, &changed)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    let mut changed = original.clone();
    changed.key.causal_fact = reference("other-cause");
    changed.causal_source = evidence("other-cause");
    changed.decision = revision("other-decision");
    assert_eq!(
        record_decision(&mut store, &case, &changed)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    assert_eq!(count(&store, "original_decision"), 1);
}

#[test]
#[trace("FR-1592-AC-3")]
fn outbox_failure_rolls_back_business_current_history_and_original_commit() {
    let (_directory, mut store, case) = fixture_store();
    let decision = original(&case);
    record_decision(&mut store, &case, &decision).unwrap();
    store
        .connection
        .execute_batch(
            "CREATE TRIGGER fail_original_outbox BEFORE INSERT ON original_factory_outbox
        BEGIN SELECT RAISE(ABORT,'injected write failure'); END;",
        )
        .unwrap();
    assert!(commit_original_move(&mut store, &case, next_case(&case), &commit(&decision)).is_err());
    let revision: i64 = store
        .connection
        .query_row("SELECT revision FROM declared_case_current", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(revision, 1);
    assert_eq!(count(&store, "declared_case_event"), 1);
    assert_eq!(count(&store, "original_move_commit"), 0);
    assert_eq!(count(&store, "original_factory_outbox"), 0);
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-3")]
fn missing_record_recorded_unknown_and_wrong_pins_are_distinct_and_never_commit() {
    let (_directory, mut store, case) = fixture_store();
    let mut decision = original(&case);
    assert_eq!(
        read_original(&store, &request(&decision)).unwrap_err().code,
        ErrorCode::NoRecord
    );
    decision.outcome = SelectionResult::Unknown {
        reason: OriginalReason {
            code: "missing-source".into(),
            owner: reference("source-owner"),
            evidence: vec![],
        },
    };
    record_decision(&mut store, &case, &decision).unwrap();
    assert_eq!(
        read_original(&store, &request(&decision))
            .unwrap()
            .decision
            .outcome,
        decision.outcome
    );
    assert_eq!(
        commit_original_move(&mut store, &case, next_case(&case), &commit(&decision))
            .unwrap_err()
            .code,
        ErrorCode::MismatchedPins
    );
    let mut wrong = request(&decision);
    wrong.expected_scope.grant.revision = "other-grant-revision".into();
    assert_eq!(
        read_original(&store, &wrong).unwrap_err().code,
        ErrorCode::MismatchedPins
    );
    assert_eq!(count(&store, "original_move_commit"), 0);
    assert_eq!(count(&store, "original_factory_outbox"), 0);
}

#[test]
#[trace("FR-1592-AC-3")]
fn wrong_receipts_protected_join_and_changed_commit_bytes_refuse() {
    let (_directory, mut store, case) = fixture_store();
    let decision = original(&case);
    record_decision(&mut store, &case, &decision).unwrap();
    let mut wrong = commit(&decision);
    wrong.receipts[0].receipt.source.subject.issuer = "foreign-owner".into();
    assert_eq!(
        commit_original_move(&mut store, &case, next_case(&case), &wrong)
            .unwrap_err()
            .code,
        ErrorCode::MismatchedPins
    );
    let accepted = commit(&decision);
    commit_original_move(&mut store, &case, next_case(&case), &accepted).unwrap();
    let mut changed = accepted.clone();
    changed.receipts[0].receipt.bytes.push(4);
    assert_eq!(
        commit_original_move(&mut store, &case, next_case(&case), &changed)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
    let mut changed_next = next_case(&case);
    changed_next
        .facts
        .insert("changed-after-commit".into(), Some(true));
    assert_eq!(
        commit_original_move(&mut store, &case, changed_next, &accepted)
            .unwrap_err()
            .code,
        ErrorCode::ConflictingOriginals
    );
}

#[test]
#[trace("FR-1592-AC-3")]
fn competing_case_revision_wins_without_partial_original_commit() {
    let (directory, mut first, case) = fixture_store();
    let original = original(&case);
    record_decision(&mut first, &case, &original).unwrap();
    let second =
        CaseStore::open_with_write_access(&directory.path().join("cases.sqlite3"), false, true)
            .unwrap();
    let tx = second.connection.unchecked_transaction().unwrap();
    adopt::write_case_revision(&tx, &case, next_case(&case)).unwrap();
    tx.commit().unwrap();
    assert_eq!(
        commit_original_move(&mut first, &case, next_case(&case), &commit(&original))
            .unwrap_err()
            .code,
        ErrorCode::MismatchedPins
    );
    assert_eq!(count(&first, "declared_case_event"), 2);
    assert_eq!(count(&first, "original_move_commit"), 0);
    assert_eq!(count(&first, "original_factory_outbox"), 0);
}

#[test]
#[trace("FR-1592-AC-1", "FR-1592-AC-3")]
fn version_one_migration_preserves_history_without_inventing_originals() {
    let (directory, store, case) = fixture_store();
    store
        .connection
        .execute_batch(
            "DROP TABLE m31_outbox; DROP TABLE m31_commit; DROP TABLE m31_reference;
        DROP TABLE m31_slot; DROP TABLE m31_original; DROP TABLE m31_history; DROP TABLE m31_current;
        DROP TABLE original_factory_outbox;
        DROP TABLE original_move_commit; DROP TABLE original_decision; PRAGMA user_version=1;",
        )
        .unwrap();
    let request = request(&original(&case));
    let historical = CaseStore::open(&directory.path().join("cases.sqlite3"), false).unwrap();
    assert_eq!(
        read_original(&historical, &request).unwrap_err().code,
        ErrorCode::NoRecord
    );
    let migrated =
        CaseStore::open_with_write_access(&directory.path().join("cases.sqlite3"), false, true)
            .unwrap();
    assert_eq!(count(&migrated, "declared_case_event"), 1);
    assert_eq!(count(&migrated, "declared_case_current"), 1);
    assert_eq!(count(&migrated, "original_decision"), 0);
    assert_eq!(
        read_original(&migrated, &request).unwrap_err().code,
        ErrorCode::NoRecord
    );
}

#[test]
#[trace("FR-1592-AC-3", "FR-1592-AC-4")]
fn caller_decoded_protected_receipts_cannot_qualify_a_native_claim_or_commit() {
    let (_directory, mut store, case) = fixture_store();
    let mut original = original(&case);
    let SelectionResult::Move { protected, .. } = &mut original.outcome else {
        panic!("move fixture")
    };
    *protected = true;
    record_decision(&mut store, &case, &original).unwrap();
    let mut proposed = commit(&original);
    proposed.protected_effect = Some(ix_factory_contracts::role_turn::ProtectedEffectJoin {
        commit: evidence("original-protected-commit"),
        first_e160: original.key.move_attempt.clone(),
        intent: reference("original-intent"),
        reservation: evidence("original-reservation"),
        claim: evidence("caller-decoded-claim"),
        provider_receipt: evidence("receipt"),
    });
    assert_eq!(
        commit_original_move(&mut store, &case, next_case(&case), &proposed)
            .unwrap_err()
            .code,
        ErrorCode::UnsupportedBoundary
    );
    assert_eq!(count(&store, "declared_case_event"), 1);
    assert_eq!(count(&store, "original_move_commit"), 0);
    assert_eq!(count(&store, "original_factory_outbox"), 0);
}

#[test]
#[trace("FR-1592-AC-3")]
fn same_instance_cannot_count_twice_for_one_declared_requirement() {
    let (_directory, mut store, case) = fixture_store();
    let mut original = original(&case);
    let SelectionResult::Move {
        required_receipts, ..
    } = &mut original.outcome
    else {
        panic!("move fixture")
    };
    required_receipts[0].cardinality = ReceiptCardinality {
        minimum: 2,
        maximum: 2,
    };
    record_decision(&mut store, &case, &original).unwrap();
    let mut proposed = commit(&original);
    proposed.receipts.push(proposed.receipts[0].clone());
    assert_eq!(
        commit_original_move(&mut store, &case, next_case(&case), &proposed)
            .unwrap_err()
            .code,
        ErrorCode::MismatchedPins
    );
    assert_eq!(count(&store, "original_move_commit"), 0);
    assert_eq!(count(&store, "original_factory_outbox"), 0);
}
