// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Owner-private receipt and group representations, without actual native/source qualification.

use super::{
    evidence, largest_evidence, largest_permission_key, largest_reference, largest_revision,
    reference, revision,
};
use crate::{
    Validate, codec,
    error::ErrorCode,
    event::{AssignmentEpoch, BuildCaseBindingV2, E406BuildCodecV1},
    permission::{
        OriginalGroupPermissionDisposition, PendSourcePermissionDomain, SourcePermissionDomain,
        SourcePermissionKey, canonical_members,
    },
    role_turn::{ReceiptBinding, ReceiptCardinality, ReceiptRequirement, SelectionResult},
};
use ix_trace_rs::trace;

/// Provenance: SR-002 requirement/instance separation, without source authentication claims.
#[test]
#[trace("FR-1592-AC-6")]
fn receipt_requirement_exists_before_an_actual_provider_instance() {
    let requirement = ReceiptRequirement {
        declaration: revision("receipt-declaration"),
        kind: "provider-fact".into(),
        issuer: "provider-owner".into(),
        cardinality: ReceiptCardinality {
            minimum: 1,
            maximum: 2,
        },
        constraints: evidence("receipt-declaration"),
    };
    let selection = SelectionResult::Move {
        transition: revision("transition"),
        required_receipts: vec![requirement.clone()],
        protected: true,
    };
    let encoded = codec::encode(&selection).unwrap();
    assert_eq!(
        codec::decode::<SelectionResult>(&encoded).unwrap(),
        selection
    );
    let mut receipt = evidence("later-issued-instance");
    receipt.source.subject.kind = requirement.kind.clone();
    receipt.source.subject.issuer = requirement.issuer.clone();
    let binding = ReceiptBinding {
        requirement: requirement.declaration.clone(),
        receipt,
    };
    assert_eq!(
        codec::decode::<ReceiptBinding>(&codec::encode(&binding).unwrap()).unwrap(),
        binding
    );
    let mut wrong = requirement;
    wrong.constraints.source.revision = "other-revision".into();
    assert_eq!(wrong.validate().unwrap_err().code, ErrorCode::InvalidInput);
    assert_eq!(
        ReceiptCardinality {
            minimum: 0,
            maximum: 1
        }
        .validate()
        .unwrap_err()
        .code,
        ErrorCode::InvalidInput
    );
}

fn group_domain(key: &SourcePermissionKey) -> SourcePermissionDomain {
    SourcePermissionDomain {
        native_authority: key.scope.native_authority.clone(),
        tenant: key.scope.tenant.clone(),
        source_authority: largest_revision(),
        participant: key.participant.clone(),
        participant_epoch: key.participant_epoch.clone(),
        domain: largest_revision(),
        membership_rule: largest_revision(),
        source: largest_revision(),
        scope: largest_evidence(),
    }
}

/// Provenance: ix-build E406-build-codec v1 shape; structural decoding does not authenticate a host.
#[test]
#[trace("FR-1592-AC-6", "FR-1592-AC-7")]
fn e406_build_inventory_round_trips_and_refuses_incomplete_required_members() {
    let registration = E406BuildCodecV1 {
        occurred_at: "2027-01-01T12:00:00Z".into(),
        host_identity: "host:build-01".into(),
        agent_generation: 7,
        boot_id: "boot-1".into(),
        binary_version: "1.2.3".into(),
        protocol_version: "queue-v1".into(),
        capabilities: vec!["build.submit".into()],
        policy_revision: "sha256:policy".into(),
        journal_identity: "journal-1".into(),
        custody_claim_references: Vec::new(),
        custody_claims_complete: true,
    };
    let bytes = codec::encode(&registration).unwrap();
    assert_eq!(
        codec::decode::<E406BuildCodecV1>(&bytes).unwrap(),
        registration
    );

    let mut incomplete = registration.clone();
    incomplete.protocol_version.clear();
    assert_eq!(
        incomplete.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );
    incomplete = registration.clone();
    incomplete.capabilities.clear();
    assert_eq!(
        incomplete.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );

    let mut missing_inventory = serde_json::to_value(registration).unwrap();
    missing_inventory
        .as_object_mut()
        .unwrap()
        .remove("custody_claims_complete");
    assert!(
        codec::decode::<E406BuildCodecV1>(&serde_json::to_vec(&missing_inventory).unwrap())
            .is_err()
    );
}

/// Provenance: FR-1546 E163/E403 v2 generic committed case binding; owner qualification remains M12-owned.
#[test]
#[trace("FR-1592-AC-6", "FR-1592-AC-7")]
fn e163_v2_case_binding_preserves_epoch_and_omits_inapplicable_specializations() {
    let reference = |kind: &str, issued_id: &str| crate::identity::QualifiedRef {
        kind: kind.into(),
        issuer: "ix://agent-ix/ix-board".into(),
        issued_id: issued_id.into(),
    };
    let binding = BuildCaseBindingV2 {
        assignment: reference("Assignment", "a-1"),
        assignment_revision: "r-4".into(),
        case: reference("Case", "c-9"),
        case_revision: "cr-2".into(),
        role_definition: reference("RoleDefinition", "role-1"),
        role_definition_revision: "rr-3".into(),
        task_kind_definition: reference("TaskKindDefinition", "kind-2"),
        task_kind_definition_revision: "tr-8".into(),
        assignment_epoch: AssignmentEpoch {
            assignment: reference("Assignment", "a-1"),
            epoch: 12,
        },
        requester: reference("Principal", "p-1"),
        operation: reference("Operation", "op-7"),
        program_revision: None,
        ticket: None,
        worktree: None,
    };
    let bytes = codec::encode(&binding).unwrap();
    assert_eq!(
        codec::decode::<BuildCaseBindingV2>(&bytes).unwrap(),
        binding
    );
    let json = String::from_utf8(bytes).unwrap();
    assert!(!json.contains("program_revision"));
    assert!(!json.contains("\"ticket\""));
    assert!(!json.contains("\"worktree\""));

    let mut mismatched = binding;
    mismatched.assignment_epoch.assignment.issued_id = "a-2".into();
    assert_eq!(
        mismatched.validate().unwrap_err().code,
        ErrorCode::InvalidInput
    );
}

/// Provenance: SR-001 group receipt capacity, full membership and original-byte composition.
#[test]
#[trace("FR-1592-AC-6", "FR-1592-AC-7")]
fn group_readback_preserves_complete_membership_fence_and_maximum_metadata() {
    let first = largest_permission_key();
    let mut second = first.clone();
    second.guard.revision.replace_range(0..1, "x");
    let members = canonical_members(&[first.clone(), second]).unwrap();
    let request = PendSourcePermissionDomain {
        operation: largest_reference(),
        domain: group_domain(&first),
        invalidation: evidence("original-invalidation"),
        causal_input: evidence("original-cause"),
        previous_owner_revision: "\\".repeat(4096),
        reason: "\\".repeat(4096),
    };
    let mut request_bytes = codec::encode(&request).unwrap();
    request_bytes.resize(codec::MAX_REQUEST_BYTES, b' ');
    assert_eq!(
        codec::decode::<PendSourcePermissionDomain>(&request_bytes).unwrap(),
        request
    );
    let receipt = OriginalGroupPermissionDisposition {
        operation: request.operation.clone(),
        request_bytes: request_bytes.clone(),
        domain: request.domain.clone(),
        members: members.clone(),
        fence: largest_evidence(),
        native_commit: largest_revision(),
        audit: largest_evidence(),
    };
    let mut metadata = receipt.clone();
    metadata.request_bytes.clear();
    assert!(
        codec::envelope_size(&metadata).unwrap() > codec::MAX_PERMISSION_METADATA_BYTES,
        "full group metadata must compose domain/set/fence above the smaller per-key bound"
    );
    let bytes = codec::encode(&receipt).unwrap();
    assert!(bytes.len() <= codec::MAX_GROUP_RESPONSE_BYTES);
    let decoded: OriginalGroupPermissionDisposition = codec::decode(&bytes).unwrap();
    assert_eq!(decoded, receipt);
    assert_eq!(decoded.members, members);
    assert_eq!(decoded.request_bytes, request_bytes);
    let mut overbound = bytes;
    overbound.resize(codec::MAX_GROUP_RESPONSE_BYTES + 1, b' ');
    assert_eq!(
        codec::decode::<OriginalGroupPermissionDisposition>(&overbound)
            .unwrap_err()
            .code,
        ErrorCode::Unreadable
    );
}

/// Provenance: SR-001 explicit empty-set fence and full-set nontruncation representation.
#[test]
#[trace("FR-1592-AC-6", "FR-1592-AC-7")]
fn group_empty_is_explicit_and_duplicate_foreign_or_overcapacity_members_refuse() {
    let key = largest_permission_key();
    let request = PendSourcePermissionDomain {
        operation: reference("empty-group-invalidation"),
        domain: group_domain(&key),
        invalidation: evidence("invalidation"),
        causal_input: evidence("cause"),
        previous_owner_revision: "r1".into(),
        reason: "owner-change".into(),
    };
    let empty = OriginalGroupPermissionDisposition {
        operation: request.operation.clone(),
        request_bytes: codec::encode(&request).unwrap(),
        domain: request.domain.clone(),
        members: vec![],
        fence: evidence("original-empty-set-fence"),
        native_commit: revision("native-cas"),
        audit: evidence("audit"),
    };
    let bytes = codec::encode(&empty).unwrap();
    assert_eq!(
        codec::decode::<OriginalGroupPermissionDisposition>(&bytes).unwrap(),
        empty
    );
    assert!(canonical_members(&[key.clone(), key.clone()]).is_err());
    assert!(
        canonical_members(&vec![key.clone(); crate::permission::MAX_GROUP_MEMBERS + 1]).is_err()
    );
    let mut wrong = empty;
    let mut foreign = key;
    foreign.scope.tenant.issued_id = "independent-native-tenant".into();
    wrong.members = vec![foreign];
    assert_eq!(wrong.validate().unwrap_err().code, ErrorCode::InvalidInput);
}
