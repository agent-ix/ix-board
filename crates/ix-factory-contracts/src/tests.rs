// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Structural contract tests do not claim native or original-issuer authentication.

mod protocol;

use ix_trace_rs::trace;
use serde_json::Value;

use crate::{
    Validate, codec,
    error::ErrorCode,
    identity::{QualifiedRef, SubjectRevision},
    role_turn::{OriginalDecisionKey, OriginalDecisionRecord, OriginalReason, SelectionResult},
    scope::{CaseAuthorityCut, DeclarationBinding, EvidenceCut, OriginalEvidence},
};

use crate::permission::{
    OriginalPermissionDisposition, PendSourcePermission, PermissionScope, PermissionStatus,
    SourcePermissionKey,
};

fn reference(id: &str) -> QualifiedRef {
    QualifiedRef {
        kind: "fixture".into(),
        issuer: "original-owner".into(),
        issued_id: id.into(),
    }
}

fn revision(id: &str) -> SubjectRevision {
    SubjectRevision {
        subject: reference(id),
        revision: "r1".into(),
    }
}

fn evidence(id: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: revision(id),
        bytes: vec![1, 2, 3],
    }
}

fn record() -> OriginalDecisionRecord {
    let scope = CaseAuthorityCut {
        program: revision("program"),
        case: reference("case"),
        pre_revision: "1".into(),
        state: "declared-new-state".into(),
        assignment: revision("assignment"),
        assignment_epoch: "epoch-1".into(),
        role_assignment: reference("role-assignment"),
        holder: reference("holder"),
        native_session: reference("session"),
        native_generation: reference("generation"),
        grant: revision("grant"),
        adoption: evidence("original-E075"),
        declarations: DeclarationBinding {
            role: revision("new-role"),
            task_kind: revision("new-task-kind"),
            case_kind: revision("new-case-kind"),
            lifecycle: revision("lifecycle"),
            model: revision("model"),
        },
    };
    OriginalDecisionRecord {
        key: OriginalDecisionKey {
            authority: reference("board"),
            causal_fact: reference("causal"),
            move_attempt: reference("attempt"),
            case_kind: scope.declarations.case_kind.subject.clone(),
            case: scope.case.clone(),
            pre_revision: scope.pre_revision.clone(),
        },
        decision: revision("decision"),
        causal_source: evidence("causal"),
        scope,
        evidence: EvidenceCut {
            identity: revision("cut"),
            inputs: vec![evidence("input")],
            clock: evidence("clock"),
        },
        outcome: SelectionResult::Unknown {
            reason: OriginalReason {
                code: "owner-gap".into(),
                owner: reference("source-owner"),
                evidence: vec![evidence("gap")],
            },
        },
    }
}

/// Provenance: M29 original-decision port; structural validity confers no owner authority.
#[test]
#[trace("FR-1592-AC-6")]
fn exact_original_round_trip_retains_unknown_and_open_declarations() {
    let original = record();
    let bytes = codec::encode(&original).unwrap();
    let decoded: OriginalDecisionRecord = codec::decode(&bytes).unwrap();
    assert_eq!(decoded, original);
    assert_eq!(codec::encode(&decoded).unwrap(), bytes);
    assert!(matches!(decoded.outcome, SelectionResult::Unknown { .. }));
    assert_eq!(
        decoded.scope.declarations.role.subject.issued_id,
        "new-role"
    );
}

fn object_paths(value: &Value, path: &mut Vec<String>, output: &mut Vec<Vec<String>>) {
    if let Value::Object(object) = value {
        output.push(path.clone());
        for (field, child) in object {
            path.push(field.clone());
            object_paths(child, path, output);
            path.pop();
        }
    }
}

fn object_at<'a>(value: &'a mut Value, path: &[String]) -> &'a mut serde_json::Map<String, Value> {
    let mut current = value;
    for field in path {
        current = current.get_mut(field).unwrap();
    }
    current.as_object_mut().unwrap()
}

/// Provenance: shared strict M29 codec; unknown fields refuse at every nested object boundary.
#[test]
#[trace("FR-1592-AC-6")]
fn every_nested_object_refuses_unknown_fields_and_each_member_refuses_wrong_type() {
    let value: Value = serde_json::from_slice(&codec::encode(&record()).unwrap()).unwrap();
    let mut paths = Vec::new();
    object_paths(&value, &mut Vec::new(), &mut paths);
    for path in paths {
        let mut unknown = value.clone();
        object_at(&mut unknown, &path).insert("unexpected_authority".into(), Value::Bool(true));
        assert!(
            codec::decode::<OriginalDecisionRecord>(&serde_json::to_vec(&unknown).unwrap())
                .is_err(),
            "unknown field accepted at {path:?}"
        );
        let fields: Vec<_> = object_at(&mut value.clone(), &path)
            .keys()
            .cloned()
            .collect();
        for field in fields {
            let mut wrong = value.clone();
            object_at(&mut wrong, &path).insert(field.clone(), Value::Null);
            assert!(
                codec::decode::<OriginalDecisionRecord>(&serde_json::to_vec(&wrong).unwrap())
                    .is_err(),
                "null member accepted at {path:?}/{field}"
            );
        }
    }
}

/// Provenance: shared strict owner protocol; unsupported is distinct from unreadable.
#[test]
#[trace("FR-1592-AC-6")]
fn version_duplicate_fields_and_malformed_types_refuse_with_typed_codes() {
    assert_eq!(
        codec::decode::<QualifiedRef>(br#"{"version":2,"record":{}}"#)
            .unwrap_err()
            .code,
        ErrorCode::UnsupportedVersion
    );
    assert_eq!(
        codec::decode::<QualifiedRef>(
            br#"{"version":1,"record":{"kind":"x","issuer":"a","issuer":"b","issued_id":"i"}}"#
        )
        .unwrap_err()
        .code,
        ErrorCode::Unreadable
    );
    assert_eq!(
        codec::decode::<QualifiedRef>(
            br#"{"version":1,"record":{"kind":7,"issuer":"a","issued_id":"i"}}"#
        )
        .unwrap_err()
        .code,
        ErrorCode::Unreadable
    );
}

/// Provenance: exact M29 case/causal join, separate E075 adoption and current case revision.
#[test]
#[trace("FR-1592-AC-6")]
fn changed_case_or_causal_reference_is_not_a_valid_original_join() {
    let mut original = record();
    original.scope.case.issuer = "another-owner".into();
    assert_eq!(
        original.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );
    let mut original = record();
    original.causal_source.source.subject.issued_id = "other-causal-fact".into();
    assert_eq!(
        original.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );
    let mut original = record();
    original.scope.pre_revision = "current-2".into();
    original.key.pre_revision = "current-2".into();
    assert!(
        original.validate().is_ok(),
        "current revision must not rewrite E075 lineage bytes"
    );
    assert_eq!(original.scope.adoption.bytes, [1, 2, 3]);
}

/// Provenance: owner boundary failure catalogue, distinct from seven E159 outcomes.
#[test]
#[trace("FR-1592-AC-6")]
fn all_error_codes_have_exact_round_trip_spellings() {
    for code in ErrorCode::all() {
        assert_eq!(ErrorCode::from_code(code.as_str()), Some(*code));
    }
    assert_eq!(ErrorCode::from_code("unknown"), None);
}

fn largest_reference() -> QualifiedRef {
    // Quotes/backslashes are the worst permitted JSON string expansion (2 encoded bytes per
    // input byte). Controls, which could expand to six, are rejected by structural validation.
    let component = "\\".repeat(4096);
    QualifiedRef {
        kind: component.clone(),
        issuer: component.clone(),
        issued_id: component,
    }
}

fn largest_revision() -> SubjectRevision {
    SubjectRevision {
        subject: largest_reference(),
        revision: "\\".repeat(4096),
    }
}

fn largest_evidence() -> OriginalEvidence {
    OriginalEvidence {
        source: largest_revision(),
        bytes: vec![255; 65_536],
    }
}

fn largest_permission_key() -> SourcePermissionKey {
    SourcePermissionKey {
        participant: largest_reference(),
        participant_epoch: "\\".repeat(4096),
        source: largest_revision(),
        guard: largest_revision(),
        scope: PermissionScope {
            native_authority: largest_reference(),
            tenant: largest_reference(),
            case: largest_revision(),
            assignment: largest_revision(),
            assignment_epoch: "\\".repeat(4096),
            native_generation: largest_reference(),
            first_e160: largest_reference(),
            intent: largest_reference(),
            admission: largest_reference(),
            transition: largest_revision(),
        },
    }
}

/// Provenance: SWM-1669 Runtime-owner counterexample, exact admitted pend/readback composition.
#[test]
#[trace("FR-1592-AC-7")]
fn member_readback_maximum_accepted_pend_and_maximum_receipt_metadata_compose_without_losing_original_bytes()
 {
    let pend = PendSourcePermission {
        operation: largest_reference(),
        key: largest_permission_key(),
        invalidation: largest_evidence(),
        causal_input: largest_evidence(),
        previous_owner_revision: "\\".repeat(4096),
        reason: "\\".repeat(4096),
    };
    let mut request_bytes = codec::encode(&pend).unwrap();
    assert!(
        request_bytes.len() > 525_000,
        "exercise the reported multi-evidence failure"
    );
    assert!(
        request_bytes.len() <= codec::MAX_REQUEST_BYTES,
        "all maximal structural pend fields must remain encodable"
    );
    // Legal trailing whitespace fills the complete admitted request bound. Readback preserves
    // these original bytes instead of normalizing or silently truncating them.
    request_bytes.resize(codec::MAX_REQUEST_BYTES, b' ');
    assert_eq!(
        codec::decode::<PendSourcePermission>(&request_bytes).unwrap(),
        pend
    );
    let receipt = OriginalPermissionDisposition {
        operation: pend.operation.clone(),
        request_bytes: request_bytes.clone(),
        native_commit: largest_revision(),
        audit: largest_evidence(),
        status: PermissionStatus::PendingInvalidation,
        key: pend.key.clone(),
    };
    let bytes = codec::encode(&receipt).unwrap();
    assert!(
        bytes.len() > codec::MAX_REQUEST_BYTES,
        "old global response cap must fail this case"
    );
    assert!(bytes.len() <= codec::MAX_PERMISSION_RESPONSE_BYTES);
    let readback: OriginalPermissionDisposition = codec::decode(&bytes).unwrap();
    assert_eq!(readback, receipt);
    assert_eq!(readback.request_bytes, request_bytes);
    assert_eq!(readback.audit.bytes, vec![255; 65_536]);
    let mut oversized_response = bytes;
    oversized_response.resize(codec::MAX_PERMISSION_RESPONSE_BYTES + 1, b' ');
    assert_eq!(
        codec::decode::<OriginalPermissionDisposition>(&oversized_response)
            .unwrap_err()
            .code,
        ErrorCode::Unreadable
    );

    let mut oversized_request = request_bytes;
    oversized_request.push(b' ');
    assert_eq!(
        codec::decode::<PendSourcePermission>(&oversized_request)
            .unwrap_err()
            .code,
        ErrorCode::Unreadable
    );
    let mut oversized_receipt = receipt;
    oversized_receipt.request_bytes = oversized_request;
    assert_eq!(
        codec::encode(&oversized_receipt).unwrap_err().code,
        ErrorCode::InvalidInput
    );
}

#[test]
#[trace("FR-1592-AC-6")]
fn member_readback_requires_exact_admitted_request_operation_and_key() {
    let pend = PendSourcePermission {
        operation: reference("pend"),
        key: largest_permission_key(),
        invalidation: largest_evidence(),
        causal_input: largest_evidence(),
        previous_owner_revision: "r1".into(),
        reason: "withdrawn".into(),
    };
    let bytes = codec::encode(&pend).unwrap();
    let receipt = OriginalPermissionDisposition {
        operation: pend.operation.clone(),
        request_bytes: bytes.clone(),
        native_commit: revision("native"),
        audit: largest_evidence(),
        status: PermissionStatus::PendingInvalidation,
        key: pend.key.clone(),
    };
    let encoded = codec::encode(&receipt).unwrap();
    assert_eq!(
        codec::decode::<OriginalPermissionDisposition>(&encoded)
            .unwrap()
            .request_bytes,
        bytes
    );
    let mut malformed = receipt.clone();
    malformed.request_bytes = b"not an envelope".to_vec();
    assert!(codec::encode(&malformed).is_err());
    let mut foreign = receipt.clone();
    foreign.operation = reference("other-operation");
    assert!(codec::encode(&foreign).is_err());
    let mut foreign = receipt;
    foreign.key.participant_epoch = "other-epoch".into();
    assert!(codec::encode(&foreign).is_err());

    let registration = crate::permission::SourcePermissionRegistration {
        operation: pend.operation.clone(),
        key: pend.key.clone(),
        authority: revision("source-authority"),
        adapter: revision("adapter"),
        endpoint: revision("endpoint"),
        decoder: revision("decoder"),
        adoption: evidence("adoption"),
    };
    let request = codec::encode(&registration).unwrap();
    let receipt = OriginalPermissionDisposition {
        operation: registration.operation,
        request_bytes: request.clone(),
        native_commit: revision("native"),
        audit: evidence("audit"),
        status: PermissionStatus::Unknown,
        key: registration.key,
    };
    assert_eq!(
        codec::decode::<OriginalPermissionDisposition>(&codec::encode(&receipt).unwrap())
            .unwrap()
            .request_bytes,
        request
    );
}

/// Provenance: M29 original decision and commit readback must compose both accepted components.
#[test]
#[trace("FR-1592-AC-7")]
fn m29_readback_composes_two_maximum_original_components_and_refuses_beyond_its_bound() {
    use crate::role_turn::{M29ReadResponse, OriginalMoveCommit};
    let mut decision = record();
    let transition = revision("selected-transition");
    decision.outcome = SelectionResult::Move {
        transition: transition.clone(),
        required_receipts: vec![],
        protected: false,
    };
    let commit = OriginalMoveCommit {
        key: decision.key.clone(),
        decision: decision.decision.clone(),
        transition,
        owning_commit: revision("owning-commit"),
        post_revision: "2".into(),
        post_state: "new-state".into(),
        receipts: vec![],
        e161: revision("E161"),
        outbox: reference("outbox"),
        protected_effect: None,
    };
    let mut decision_bytes = codec::encode(&decision).unwrap();
    decision_bytes.resize(codec::MAX_REQUEST_BYTES, b' ');
    let mut commit_bytes = codec::encode(&commit).unwrap();
    commit_bytes.resize(codec::MAX_REQUEST_BYTES, b' ');
    let response = M29ReadResponse {
        decision,
        decision_bytes: decision_bytes.clone(),
        commit: Some(commit),
        commit_bytes: Some(commit_bytes.clone()),
    };
    let bytes = codec::encode(&response).unwrap();
    assert!(bytes.len() > codec::MAX_PERMISSION_RESPONSE_BYTES);
    let decoded: M29ReadResponse = codec::decode(&bytes).unwrap();
    assert_eq!(decoded, response);
    assert_eq!(decoded.decision_bytes, decision_bytes);
    assert_eq!(decoded.commit_bytes, Some(commit_bytes));
    let mut too_large = bytes;
    too_large.resize(codec::MAX_M29_RESPONSE_BYTES + 1, b' ');
    assert_eq!(
        codec::decode::<M29ReadResponse>(&too_large)
            .unwrap_err()
            .code,
        ErrorCode::Unreadable
    );
}
