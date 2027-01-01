// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::codec;
use ix_trace_rs::trace;

fn fixture() -> MachineOperatingContract {
    MachineOperatingContract {
        owner: "ix://agent-ix/ix-board/board-case-controller".into(),
        subject: "ix://agent-ix/ix-board/case-identity".into(),
        common_contract: "ix://agent-ix/dev-team/FR-020".into(),
        common_revision: "common-r1".into(),
        initial_state: "Assigned".into(),
        terminal_states: vec![],
        actors: vec![MachineActorBinding {
            id: "declared_submitter".into(),
            authority: "ix://owner/role/submit".into(),
        }],
        transitions: vec![MachineTransitionBinding {
            id: "M06-SubmitManagedBuilding".into(),
            operation: "m06_submit_managed_building".into(),
            event: "ix://agent-ix/ix-board/E158".into(),
            actor: "declared_submitter".into(),
            guard_mode: MachineGuardMode::Clause,
            permitted_effects: vec!["ix://agent-ix/ix-board/M06-ManagedSubmit".into()],
            emitted_events: vec![
                "ix://agent-ix/ix-board/E040".into(),
                "ix://agent-ix/ix-board/E161".into(),
            ],
        }],
        guards: vec![MachineGuardBinding {
            clause: "QualifiedCurrentCut".into(),
            evidence: vec![MachineGuardEvidence {
                fact: "ix://owner/current/cut".into(),
                authority: "ix://owner/current/authority".into(),
                freshness_rule: None,
            }],
            on_unknown: MachineUnknownDisposition::WaitForEvidence,
        }],
        clocks: vec![],
    }
}

#[test]
#[trace("FR-1592-AC-6")]
fn operating_representation_retains_actual_row_event_actor_effect_and_completion_bindings() {
    let source = fixture();
    let decoded: MachineOperatingContract =
        codec::decode(&codec::encode(&source).unwrap()).unwrap();
    assert_eq!(decoded, source);
    assert_eq!(decoded.transitions[0].id, "M06-SubmitManagedBuilding");
    assert_eq!(decoded.transitions[0].event, "ix://agent-ix/ix-board/E158");
    assert_eq!(
        decoded.guards[0].on_unknown,
        MachineUnknownDisposition::WaitForEvidence
    );
}

#[test]
#[trace("FR-1592-AC-6")]
fn unknown_nested_fields_and_guard_modes_cannot_silently_change_source_semantics() {
    let original: serde_json::Value =
        serde_json::from_slice(&codec::encode(&fixture()).unwrap()).unwrap();
    let mut changed = original.clone();
    changed["record"]["transitions"][0]["pretend_authorized"] = serde_json::Value::Bool(true);
    assert!(
        codec::decode::<MachineOperatingContract>(&serde_json::to_vec(&changed).unwrap()).is_err()
    );
    let mut changed = original;
    changed["record"]["transitions"][0]["guard_mode"] = "allow_if_unknown".into();
    assert!(
        codec::decode::<MachineOperatingContract>(&serde_json::to_vec(&changed).unwrap()).is_err()
    );
}

#[test]
#[trace("FR-1592-AC-6")]
fn ambiguous_operations_and_unbound_actors_refuse_before_any_row_can_be_resolved() {
    let mut changed = fixture();
    let mut duplicate = changed.transitions[0].clone();
    duplicate.id = "M06-Other".into();
    changed.transitions.push(duplicate);
    assert!(changed.validate().is_err());
    let mut changed = fixture();
    changed.transitions[0].actor = "undeclared_actor".into();
    assert!(changed.validate().is_err());
    let mut changed = fixture();
    changed.guards[0].evidence.clear();
    assert!(changed.validate().is_err());
}
