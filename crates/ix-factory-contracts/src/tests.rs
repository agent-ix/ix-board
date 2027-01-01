// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Structural contract tests do not claim native or original-issuer authentication.

use serde_json::Value;

use crate::{
    Validate, codec,
    error::ErrorCode,
    identity::{QualifiedRef, SubjectRevision},
    role_turn::{OriginalDecisionKey, OriginalDecisionRecord, OriginalReason, SelectionResult},
    scope::{CaseAuthorityCut, DeclarationBinding, EvidenceCut, OriginalEvidence},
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
fn all_error_codes_have_exact_round_trip_spellings() {
    for code in ErrorCode::all() {
        assert_eq!(ErrorCode::from_code(code.as_str()), Some(*code));
    }
    assert_eq!(ErrorCode::from_code("unknown"), None);
}
