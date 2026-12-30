// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;

fn request_fixture() -> (Value, Value, Value) {
    let (mut policy, lifecycle, execution) = fixture();
    policy["format"] = json!("lifecycle-lead-stop/2");
    let mut wait = policy["build_wait_rules"].as_array().unwrap().clone();
    wait[0]["id"] = json!("BuildWaitRegister");
    wait[0]["branches"][0]["requires"][0] = json!("accepted_nonterminal_build_request_verified");
    wait[1]["id"] = json!("BuildWaitStop");
    wait[1]["branches"][0]["requires"] = json!([
        "wait_registration_current",
        "accepted_nonterminal_build_request_verified",
        "stop_admission_binding_matches",
        "native_wait_halt_matches",
        "lane_dispositions_permit_wait"
    ]);
    wait[2]["id"] = json!("BuildWaitWake");
    wait[2]["branches"][0]["requires"]
        .as_array_mut()
        .unwrap()
        .insert(2, json!("terminal_request_binding_matches"));
    wait.insert(2, json!({
        "id": "BuildWaitAdmit",
        "branches": [{
            "requires": ["wait_registration_current", "build_admission_verified", "admission_binding_compatible"],
            "effect": {"result":"bind_build_attempt","lifecycle":"retain","substate":"registered_build_wait","tracker_read":"none"}
        }]
    }));
    for rule in &mut wait {
        rule["branches"][0]["effect"]["match"] = json!([
            "case_id",
            "ticket",
            "parent_session",
            "assignment_generation",
            "request_id"
        ]);
    }
    policy["build_wait_rules"] = json!(wait);
    let facts = policy["facts"].as_object_mut().unwrap();
    facts.remove("running_build_verified");
    let sources: &[(&str, &[&str])] = &[
        ("accepted_nonterminal_build_request_verified", &["ix_build"]),
        (
            "registration_binding_matches",
            &[
                "protected_case",
                "lane_scope",
                "native_journal",
                "ix_build",
                "wake_registry",
            ],
        ),
        (
            "wait_registration_current",
            &["wake_registry", "protected_case", "lane_scope"],
        ),
        (
            "stop_admission_binding_matches",
            &["ix_build", "wake_registry"],
        ),
        (
            "native_wait_halt_matches",
            &["native_journal", "wake_registry"],
        ),
        (
            "lane_dispositions_permit_wait",
            &[
                "protected_case",
                "lane_scope",
                "native_journal",
                "wake_registry",
                "relay_dispatch",
            ],
        ),
        ("build_admission_verified", &["ix_build"]),
        (
            "admission_binding_compatible",
            &["ix_build", "wake_registry"],
        ),
        ("terminal_build_verified", &["ix_build", "native_journal"]),
        (
            "terminal_request_binding_matches",
            &["ix_build", "wake_registry"],
        ),
        (
            "accepted_wait_stop_matches",
            &["native_journal", "wake_registry"],
        ),
        ("delivery_unclaimed", &["wake_registry"]),
    ];
    for &(fact, sources) in sources {
        facts.insert(fact.into(), json!({"type":"boolean","sources":sources}));
    }
    (policy, lifecycle, execution)
}

fn request(
    parts: &(Value, Value, Value),
    phase: &str,
    expected_admitted: bool,
    observed_admitted: bool,
) -> Value {
    let index = match phase {
        "register" => 0,
        "stop" => 1,
        "admit" => 2,
        "wake" => 3,
        _ => panic!("invalid test phase"),
    };
    let facts = parts.0["build_wait_rules"][index]["branches"][0]["requires"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fact| (fact.as_str().unwrap().to_owned(), Value::Bool(true)))
        .collect::<serde_json::Map<_, _>>();
    let identity = |admitted| {
        let mut value = json!({"case_id":"case", "ticket":"T-2", "parent_session":"session",
            "assignment_generation":"generation", "request_id":"exact-native-request"});
        if admitted {
            value["job_id"] = json!("job");
            value["attempt_id"] = json!("attempt");
        }
        value
    };
    json!({"kind":"request_build", "phase":phase, "state":"Fixture", "facts":facts,
        "expected":identity(expected_admitted), "observed":identity(observed_admitted)})
}

#[test]
#[trace("FR-058-AC-2")]
fn request_wait_matches_queued_and_admitted_phases() {
    let parts = request_fixture();
    let policy = load(&parts).unwrap();
    assert_eq!(policy.format(), PolicyFormat::V2);
    for (phase, bound, observed, result) in [
        ("register", false, false, EffectResult::RegisterWait),
        ("stop", false, false, EffectResult::Wait),
        ("admit", false, true, EffectResult::BindBuildAttempt),
        ("admit", true, true, EffectResult::BindBuildAttempt),
        ("stop", true, true, EffectResult::Wait),
        ("wake", true, true, EffectResult::Wake),
        ("wake", false, false, EffectResult::Wake),
    ] {
        let decision = evaluate(&policy, request(&parts, phase, bound, observed));
        assert_eq!(decision.resolution, Resolution::Matched, "{phase}");
        assert_eq!(decision.effect.result, result, "{phase}");
        assert_eq!(decision.ticket.as_deref(), Some("T-2"));
        assert_eq!(decision.effect.tracker_read, Some(TrackerRead::None));
    }
}

#[test]
#[trace("FR-058-AC-2")]
fn request_wait_refuses_wrong_request_partial_pairs_unbound_attempt_or_unknown_terminal_order() {
    let parts = request_fixture();
    let policy = load(&parts).unwrap();
    for (phase, bound, observed, field, value, reason) in [
        (
            "register",
            false,
            false,
            "/observed/request_id",
            json!("other"),
            "request_id",
        ),
        (
            "stop",
            false,
            true,
            "/facts/stop_admission_binding_matches",
            json!(true),
            "stop_admission_binding_matches",
        ),
        (
            "admit",
            false,
            true,
            "/observed/attempt_id",
            Value::Null,
            "admission_binding_compatible",
        ),
        (
            "admit",
            true,
            true,
            "/observed/attempt_id",
            json!("different"),
            "admission_binding_compatible",
        ),
        (
            "wake",
            false,
            false,
            "/facts/terminal_build_verified",
            Value::Null,
            "terminal_build_verified",
        ),
        (
            "wake",
            false,
            true,
            "/facts/terminal_request_binding_matches",
            json!(true),
            "terminal_request_binding_matches",
        ),
    ] {
        let mut input = request(&parts, phase, bound, observed);
        *input.pointer_mut(field).unwrap() = value;
        let decision = evaluate(&policy, input);
        assert_eq!(decision.resolution, Resolution::BuildRefused, "{field}");
        assert_eq!(decision.missing_fact.as_deref(), Some(reason), "{field}");
        assert!(decision.effect.delivery.is_none(), "{field}");
    }
}

#[test]
#[trace("FR-058-AC-2")]
fn policy_and_conformance_reject_mixed_versions_and_weakened_request_authority() {
    let mut parts = request_fixture();
    let v2 = load(&parts).unwrap();
    let v1 = load(&fixture()).unwrap();
    let mut input = request(&parts, "wake", true, true);
    input["facts"] = json!({});
    let incompatible =
        |policy: &Policy, wire| policy.evaluate(&serde_json::from_value(wire).unwrap());
    assert!(matches!(
        incompatible(&v1, input),
        Err(PolicyError::InvalidInput(_))
    ));
    assert!(matches!(
        incompatible(&v2, build_input("wake", json!({}))),
        Err(PolicyError::InvalidInput(_))
    ));
    assert!(matches!(
        conformance::verify(&v2, &to_vec(&corpus()).unwrap(), "test-digest"),
        Err(conformance::Error::Format)
    ));
    parts.0["facts"]["terminal_build_verified"]["sources"] = json!(["ix_build"]);
    assert!(matches!(
        load(&parts),
        Err(PolicyError::InvalidPolicy(
            "invalid request build fact authority"
        ))
    ));
}
