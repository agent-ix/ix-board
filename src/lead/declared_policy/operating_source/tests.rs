// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Structural joins through actual quire-rs types, without claiming source/native authentication.

use super::*;
use ix_factory_contracts::{
    identity::QualifiedRef,
    machine::{
        MachineActorBinding, MachineGuardBinding, MachineGuardEvidence, MachineUnknownDisposition,
    },
};
use ix_trace_rs::trace;
use quire_rs::semantic::{EnumValueDecl, IdentityDecl, SourceLocus};

#[test]
#[trace("FR-1592-AC-6")]
fn actual_owned_machine_frontmatter_parses_without_weakening_missing_or_duplicate_refusal() {
    let (source, _, _) = fixture();
    let bytes = include_bytes!("../../../..//spec/machines/change/machine.md");
    let context = test_machine_context("spec/machines/change/machine.md");
    let extracted = extract_semantic(
        std::str::from_utf8(bytes).unwrap(),
        &context,
        &RequiredSections::default(),
    );
    assert!(
        extracted.diagnostics.is_empty(),
        "{:?}",
        extracted.diagnostics
    );
    assert_eq!(
        extracted.availability.record_keys.as_ref().unwrap()["operating_contract"].state,
        AvailabilityState::NotApplicable
    );
    let parsed = OperatingSource::parse(&source, bytes, &context, &RequiredSections::default())
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        parsed
            .transition("M06-SubmitManagedBuilding", &source)
            .unwrap()
            .1
            .to,
        "Building"
    );
    let raw = std::str::from_utf8(bytes).unwrap();
    let missing = raw.replace("operating_contract:", "missing_contract:");
    assert!(
        OperatingSource::parse(
            &source,
            missing.as_bytes(),
            &context,
            &RequiredSections::default()
        )
        .is_err()
    );
    let duplicate = raw.replacen(
        "operating_contract:",
        "operating_contract: {}\noperating_contract:",
        1,
    );
    assert!(
        OperatingSource::parse(
            &source,
            duplicate.as_bytes(),
            &context,
            &RequiredSections::default()
        )
        .is_err()
    );
    let unavailable=test_machine_context("spec/machines/change/machine.md").with_record_schema(
        &serde_json::json!({"type":"object","properties":{"operating_contract":{"$ref":"missing.json"}}}),&BTreeMap::new());
    assert!(
        OperatingSource::parse(&source, bytes, &unavailable, &RequiredSections::default()).is_err()
    );
}

fn locus() -> SourceLocus {
    SourceLocus {
        source_identity: "ix://agent-ix/ix-board/spec".into(),
        path: "spec/machines/change/machine.md".into(),
        start_line: 1,
        start_column: 1,
        end_line: Some(1),
        end_column: Some(2),
    }
}

fn fixture() -> (SubjectRevision, MachineOperatingContract, ModelDeclarations) {
    let source = SubjectRevision {
        subject: QualifiedRef {
            kind: "state_machine".into(),
            issuer: "agent-ix/ix-board".into(),
            issued_id: "M06".into(),
        },
        revision: "approved-model-r1".into(),
    };
    let contract = MachineOperatingContract {
        owner: "ix://agent-ix/ix-board/board-case-controller".into(),
        subject: "ix://agent-ix/ix-board/case-identity".into(),
        common_contract: "ix://agent-ix/dev-team/FR-020".into(),
        common_revision: "common-r1".into(),
        initial_state: "Assigned".into(),
        terminal_states: vec![],
        actors: vec![MachineActorBinding {
            id: "managed_submitter".into(),
            authority: "ix://agent-ix/ix-board/FR-057".into(),
        }],
        transitions: vec![MachineTransitionBinding {
            id: "M06-SubmitManagedBuilding".into(),
            operation: "m06_submit_managed_building".into(),
            event: "ix://agent-ix/ix-board/E158".into(),
            actor: "managed_submitter".into(),
            guard_mode: MachineGuardMode::Clause,
            permitted_effects: vec!["ix://agent-ix/ix-board/M06-ManagedSubmit".into()],
            emitted_events: vec!["ix://agent-ix/ix-board/E040".into()],
        }],
        guards: vec![MachineGuardBinding {
            clause: "CurrentManagedCut".into(),
            evidence: vec![MachineGuardEvidence {
                fact: "ix://agent-ix/ix-board/AssignmentCaseBinding".into(),
                authority: "ix://agent-ix/ix-board/M12".into(),
                freshness_rule: None,
            }],
            on_unknown: MachineUnknownDisposition::WaitForEvidence,
        }],
        clocks: vec![],
    };
    let model = ModelDeclarations {
        identity: Some(IdentityDecl {
            value: "M06".into(),
            source_span: locus(),
        }),
        states: Some(
            ["Assigned", "Building"]
                .into_iter()
                .map(|state| EnumValueDecl {
                    value: state.into(),
                    doc: None,
                    source_span: locus(),
                })
                .collect(),
        ),
        transitions: Some(vec![TransitionDecl {
            from: "Assigned".into(),
            to: "Building".into(),
            trigger: "m06_submit_managed_building".into(),
            guard: Some("CurrentManagedCut".into()),
            guard_expression: None,
            emits: None,
            source_span: locus(),
        }]),
        ..ModelDeclarations::default()
    };
    (source, contract, model)
}

#[test]
#[trace("FR-1592-AC-6")]
fn exact_authored_row_and_target_resolve_only_at_the_original_model_pin() {
    let (source, contract, model) = fixture();
    let parsed = OperatingSource::compile(source.clone(), contract, model).unwrap();
    let (binding, row) = parsed
        .transition("M06-SubmitManagedBuilding", &source)
        .unwrap();
    assert_eq!(
        (&*binding.operation, &*row.from, &*row.to),
        ("m06_submit_managed_building", "Assigned", "Building")
    );
    assert_eq!(parsed.source(), &source);
    assert!(
        parsed.transition("start_build", &source).is_err(),
        "legacy spelling is not an authored row ID"
    );
    let mut wrong = source;
    wrong.revision = "another-model-revision".into();
    assert_eq!(
        parsed
            .transition("M06-SubmitManagedBuilding", &wrong)
            .unwrap_err()
            .code,
        ErrorCode::MismatchedPins
    );
}

#[test]
#[trace("FR-1592-AC-6")]
fn duplicate_semantic_operations_and_missing_guard_binding_refuse() {
    let (source, contract, mut model) = fixture();
    let duplicate = model.transitions.as_ref().unwrap()[0].clone();
    model.transitions.as_mut().unwrap().push(duplicate);
    assert!(OperatingSource::compile(source, contract, model).is_err());
    let (source, mut contract, model) = fixture();
    contract.guards.clear();
    assert!(OperatingSource::compile(source, contract, model).is_err());
    let (source, contract, mut model) = fixture();
    model.transitions.as_mut().unwrap()[0].to = "invented-target".into();
    assert!(OperatingSource::compile(source, contract, model).is_err());
}

#[test]
#[trace("FR-1592-AC-6")]
fn source_without_actual_operating_record_context_has_no_legacy_parser_fallback() {
    let (source, _, _) = fixture();
    let module = quire_rs::SemanticModule {
        contract_version: "0.4.5".into(),
        package: "agent-ix/ix-board".into(),
        exports: vec![],
        imports: BTreeMap::new(),
        import_types: BTreeMap::new(),
        targets: vec![],
        compatibility_posture: "strict".into(),
        legacy_forms: "forbid".into(),
        mappings: vec![],
    };
    let context = SemanticContext::new(
        module,
        "spec/machines/change/machine.md",
        quire_rs::BundleIndex::default(),
    );
    let error = OperatingSource::parse(&source, b"# M06\n", &context, &RequiredSections::default())
        .err()
        .unwrap();
    assert_eq!(error.code, ErrorCode::Unreadable);
}
