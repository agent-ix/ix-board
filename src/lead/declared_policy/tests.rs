// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::{Value, json, to_vec};

use super::conformance;
use super::*;

mod request_wait;

fn case_input(
    first: Option<bool>,
    second: Option<bool>,
    left: Option<bool>,
    right: Option<bool>,
) -> Value {
    json!({"kind":"case","state":"Fixture",
        "facts":{"left":left,"right":right},
        "triggers":{"freeze_for_review":first,"second_move":second,"third_move":false}})
}

fn lane_input(facts: Value) -> Value {
    json!({"kind":"lane","facts":facts,"scope":["T-2","T-1"],
        "case_moves":{"T-1":["second_move"],"T-2":["freeze_for_review"]}})
}

fn build_input(phase: &str, facts: Value) -> Value {
    let identity = json!({"case_id":"case","ticket":"T-2","parent_session":"session",
        "assignment_generation":"generation","job_id":"job","attempt_id":"attempt"});
    json!({"kind":"build","phase":phase,"state":"Fixture","facts":facts,
        "expected":identity,"observed":identity})
}

fn fixture() -> (Value, Value, Value) {
    let mut policy = json!({"format":"lifecycle-lead-stop/1","lifecycle":"SM-CODE-FACTORY-CHANGE",
        "process":"PROC-CODE-FACTORY","role":"code_lead",
        "case_move_selection":{"applicability":"recorded_case_triggers","evidence":"three_valued_all",
            "resolution":"unique_proven","fallback":"ordered_non_moves",
            "on_unknown":{"result":"hold","instruction":"verify_case_evidence"},
            "on_ambiguity":{"result":"hold","instruction":"verify_case_evidence"}},
        "operation_evidence":{},
        "case_rules":[{"id":"case-fixture","state":"Fixture","overlays":["registered_build_wait"],"branches":[
            {"requires":["left"],"effect":{"result":"move","owner":"code-lead","operation":"freeze_for_review"}},
            {"requires":["right"],"effect":{"result":"move","owner":"code-lead","operation":"second_move"}},
            {"requires":["third"],"effect":{"result":"move","owner":"code-lead","operation":"third_move"}},
            {"requires":[],"effect":{"result":"hold","instruction":"verify_case_evidence"}}
        ]}],
        "child_rule":{"id":"child-fixture","branches":[{"requires":["unknown_child"],
            "effect":{"result":"hold","instruction":"declare_child_binding","select":"native_child_id_byte_order"}}]},
        "lane_rules":[
            {"id":"lane-child","branches":[{"requires":["unknown_child"],"effect":{
                "result":"hold","rule":"child-fixture","select":"native_child_id_byte_order"}}]},
            {"id":"lane-move","branches":[{"requires":["independent_moves"],"effect":{"result":"move",
                "instruction":"selected_case_move","select":"scope_ticket_order","on_ambiguity":"verify_case_evidence",
                "independence":"declared_dependencies"}}]},
            {"id":"lane-allow","branches":[{"requires":["lane_authority_verified","live_child_inventory_verified",
                "all_case_dispositions_valid","exact_halt_evidence_verified"],"effect":{"result":"allow"}}]}
        ],
        "build_wait_rules":[
            {"id":"build-register","branches":[{"requires":["running_build_verified","registration_binding_matches"],"effect":
                {"result":"register_wait","substate":"registered_build_wait"}}]},
            {"id":"build-stop","branches":[{"requires":["wait_registration_current","running_build_verified",
                "native_wait_halt_matches","lane_dispositions_permit_wait"],"effect":
                {"result":"wait","substate":"registered_build_wait","disposition":"waiting"}}]},
            {"id":"build-wake","branches":[{"requires":["wait_registration_current","terminal_build_verified",
                "accepted_wait_stop_matches","delivery_unclaimed"],"effect":
                {"result":"wake","substate":"end_registered_build_wait","delivery":"claim_once","instruction":"inspect_build_result"}}]}
        ],
        "lane_fallback":{"result":"hold","instruction":"verify_case_evidence"}
    });
    for rule in policy["build_wait_rules"].as_array_mut().unwrap() {
        let effect = &mut rule["branches"][0]["effect"];
        effect["lifecycle"] = json!("retain");
        effect["tracker_read"] = json!("none");
        effect["match"] = json!([
            "case_id",
            "ticket",
            "parent_session",
            "assignment_generation",
            "job_id",
            "attempt_id"
        ]);
    }
    let names = policy["case_rules"]
        .as_array()
        .unwrap()
        .iter()
        .chain([&policy["child_rule"]])
        .chain(policy["lane_rules"].as_array().unwrap())
        .chain(policy["build_wait_rules"].as_array().unwrap())
        .flat_map(|rule| rule["branches"].as_array().unwrap())
        .flat_map(|branch| branch["requires"].as_array().unwrap())
        .map(|name| {
            (
                name.as_str().unwrap().to_owned(),
                json!({"type":"boolean","sources":["protected_case"]}),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    policy["facts"] = Value::Object(names);
    let lifecycle = json!({"format":"lifecycle/1","id":"SM-CODE-FACTORY-CHANGE","title":"Fixture","states":["Fixture"],"moves":[
        {"from":"Fixture","to":"Fixture","operation":"freeze_for_review","guard":null},
        {"from":"Fixture","to":"Fixture","operation":"second_move","guard":null},
        {"from":"Fixture","to":"Fixture","operation":"third_move","guard":null}
    ]});
    let binding = json!({"compensation":"default","bindings":[
        {"role":"code-lead","command_or_producer":"case controller","evidence":"receipt"}
    ]});
    let execution = json!({"format":"lifecycle-execution/1","compensation":{"default":{
        "refusal":"hold","timeout":"hold","crash":"hold","illegal_stop":"hold"}},
        "lifecycles":{"SM-CODE-FACTORY-CHANGE":{"roles":{"code-lead":{"owned":["Fixture"],"wait":[],"resume_owner_field":null}},
        "operations":{"freeze_for_review":binding,"second_move":binding,"third_move":binding}}}});
    (policy, lifecycle, execution)
}

fn load(parts: &(Value, Value, Value)) -> Result<Policy, PolicyError> {
    Policy::parse(
        &to_vec(&parts.0).unwrap(),
        &to_vec(&parts.1).unwrap(),
        &to_vec(&parts.2).unwrap(),
    )
}

fn evaluate(policy: &Policy, input: Value) -> Decision {
    policy
        .evaluate(&serde_json::from_value(input).unwrap())
        .unwrap()
}

#[test]
#[trace("FR-057-AC-18")]
fn case_requires_a_unique_proven_trigger_under_three_valued_evidence() {
    let policy = load(&fixture()).unwrap();
    for (first, second, left, right, resolution, operation) in [
        (
            Some(true),
            Some(true),
            Some(true),
            Some(true),
            Resolution::OnAmbiguity,
            None,
        ),
        (
            Some(true),
            Some(true),
            Some(true),
            None,
            Resolution::OnUnknown,
            None,
        ),
        (
            Some(true),
            None,
            Some(true),
            Some(false),
            Resolution::Matched,
            Some("freeze_for_review"),
        ),
        (
            Some(true),
            Some(false),
            Some(true),
            None,
            Resolution::Matched,
            Some("freeze_for_review"),
        ),
        (
            Some(false),
            Some(false),
            None,
            None,
            Resolution::CaseFallback,
            None,
        ),
    ] {
        let answer = evaluate(&policy, case_input(first, second, left, right));
        assert_eq!(answer.resolution, resolution);
        assert_eq!(answer.effect.operation.as_deref(), operation);
    }
    let mut input = case_input(Some(true), Some(true), Some(true), Some(true));
    input["triggers"]["third_move"] = json!(true);
    let answer = evaluate(&policy, input);
    assert_eq!(answer.resolution, Resolution::OnUnknown);
    assert_eq!(answer.missing_fact.as_deref(), Some("third"));
}

#[test]
#[trace("FR-057-AC-18")]
fn lane_stop_fails_closed_and_selects_exact_independent_work_in_scope_order() {
    let policy = load(&fixture()).unwrap();
    let unavailable_halt = json!({"lane_authority_verified":true,"live_child_inventory_verified":true,
        "all_case_dispositions_valid":true,"exact_halt_evidence_verified":null});
    assert_eq!(
        evaluate(&policy, lane_input(unavailable_halt)).resolution,
        Resolution::LaneFallback
    );
    let independent = evaluate(&policy, lane_input(json!({"independent_moves":true})));
    assert_eq!(independent.ticket.as_deref(), Some("T-2"));
    assert_eq!(
        independent.effect.operation.as_deref(),
        Some("freeze_for_review")
    );
    let mut child = lane_input(json!({"independent_moves":true,"unknown_child":true}));
    child["unbound_children"] = json!(["z", "a"]);
    let decision = evaluate(&policy, child);
    assert_eq!(decision.rule_id.as_deref(), Some("lane-child"));
    assert_eq!(decision.child_id.as_deref(), Some("a"));
}

#[test]
#[trace("FR-058-AC-2")]
fn build_wait_requires_the_exact_attempt_and_accepted_stop() {
    let policy = load(&fixture()).unwrap();
    let wake = json!({"wait_registration_current":true,"terminal_build_verified":true,
        "accepted_wait_stop_matches":true,"delivery_unclaimed":true});
    let decision = evaluate(&policy, build_input("wake", wake.clone()));
    assert_eq!(decision.effect.delivery, Some(Delivery::ClaimOnce));
    assert_eq!(decision.effect.tracker_read, Some(TrackerRead::None));
    let mut wrong_attempt = build_input("wake", wake);
    wrong_attempt["observed"]["attempt_id"] = json!("another-attempt");
    let decision = evaluate(&policy, wrong_attempt);
    assert_eq!(decision.resolution, Resolution::BuildRefused);
    assert_eq!(decision.missing_fact.as_deref(), Some("attempt_id"));
    let early = evaluate(
        &policy,
        build_input(
            "wake",
            json!({"terminal_build_verified":true,
        "wait_registration_current":true,"delivery_unclaimed":true}),
        ),
    );
    assert_eq!(early.resolution, Resolution::BuildRefused);
    assert_eq!(
        early.missing_fact.as_deref(),
        Some("accepted_wait_stop_matches")
    );
}

#[test]
#[trace("FR-057-AC-18", "FR-058-AC-2")]
fn loader_rejects_bad_cross_references_and_weakened_stop_effects() {
    for path in [
        "/case_rules/0/state",
        "/case_rules/0/branches/0/effect/operation",
        "/lane_rules/1/id",
        "/facts/left/sources/0",
        "/lane_rules/2/branches/0/requires/3",
        "/build_wait_rules/2/branches/0/effect/tracker_read",
        "/build_wait_rules/2/branches/0/effect/delivery",
    ] {
        let mut parts = fixture();
        *parts.0.pointer_mut(path).unwrap() = json!("child-fixture");
        assert!(
            matches!(
                load(&parts),
                Err(PolicyError::InvalidPolicy(_) | PolicyError::Decode(_, _, _))
            ),
            "{path}"
        );
    }
}

#[test]
#[trace("FR-057-AC-18")]
fn loader_requires_the_declared_code_factory_process_and_lifecycle() {
    let mut wrong_process = fixture();
    wrong_process.0["process"] = json!("PROC-DIFFERENT");
    assert!(matches!(
        load(&wrong_process),
        Err(PolicyError::InvalidPolicy(_))
    ));

    let mut wrong_lifecycle = fixture();
    wrong_lifecycle.0["lifecycle"] = json!("SM-DIFFERENT");
    wrong_lifecycle.1["id"] = json!("SM-DIFFERENT");
    let lifecycles = wrong_lifecycle.2["lifecycles"].as_object_mut().unwrap();
    let execution = lifecycles.remove("SM-CODE-FACTORY-CHANGE").unwrap();
    lifecycles.insert("SM-DIFFERENT".into(), execution);
    assert!(matches!(
        load(&wrong_lifecycle),
        Err(PolicyError::InvalidPolicy(_))
    ));
}

fn corpus() -> Value {
    let references = [
        (
            "case-fixture",
            case_input(Some(true), Some(false), Some(true), None),
            json!({"result":"move","operation":"freeze_for_review","owner":"code-lead"}),
        ),
        (
            "child-fixture",
            json!({"kind":"child","facts":{"unknown_child":true},"unbound_children":["a"]}),
            json!({"result":"hold","instruction":"declare_child_binding","child_id":"a"}),
        ),
        (
            "lane-child",
            json!({"kind":"lane","scope":[],"facts":{"unknown_child":true},"unbound_children":["a"]}),
            json!({"result":"hold","instruction":"declare_child_binding","child_id":"a"}),
        ),
        (
            "lane-move",
            lane_input(json!({"independent_moves":true})),
            json!({"result":"move","instruction":"selected_case_move","operation":"freeze_for_review","ticket":"T-2"}),
        ),
        (
            "lane-allow",
            lane_input(
                json!({"lane_authority_verified":true,"live_child_inventory_verified":true,
            "all_case_dispositions_valid":true,"exact_halt_evidence_verified":true}),
            ),
            json!({"result":"allow"}),
        ),
        (
            "build-register",
            build_input(
                "register",
                json!({"running_build_verified":true,"registration_binding_matches":true}),
            ),
            json!({"result":"register_wait","substate":"registered_build_wait","lifecycle":"retain",
                "tracker_read":"none","ticket":"T-2"}),
        ),
        (
            "build-stop",
            build_input(
                "stop",
                json!({"wait_registration_current":true,"running_build_verified":true,
            "native_wait_halt_matches":true,"lane_dispositions_permit_wait":true}),
            ),
            json!({"result":"wait","substate":"registered_build_wait","disposition":"waiting","lifecycle":"retain",
                "tracker_read":"none","ticket":"T-2"}),
        ),
        (
            "build-wake",
            build_input(
                "wake",
                json!({"wait_registration_current":true,"terminal_build_verified":true,
            "accepted_wait_stop_matches":true,"delivery_unclaimed":true}),
            ),
            json!({"result":"wake","instruction":"inspect_build_result","substate":"end_registered_build_wait",
                "lifecycle":"retain","tracker_read":"none","ticket":"T-2","delivery":"claim_once"}),
        ),
    ];
    let checks: Vec<_> = references.into_iter().map(|(rule_id,input,mut expect)| {
        expect["resolution"] = json!("matched");
        expect["rule_id"] = json!(rule_id);
        json!({"rule_id":rule_id,"scenarios":[{"id":"principal","input":input,"expect":expect}]})
    }).collect();
    json!({"format":"lifecycle-lead-stop-checks/1","policy_sha256":"test-digest","checks":checks})
}

#[test]
#[trace("FR-057-AC-18")]
fn conformance_checks_cover_the_export_and_compare_resolution() {
    let policy = load(&fixture()).unwrap();
    let verify =
        |suite: &Value| conformance::verify(&policy, &to_vec(suite).unwrap(), "test-digest");
    let mut suite = corpus();
    assert_eq!(verify(&suite).unwrap(), 8);
    suite["checks"][0]["scenarios"][0]["expect"]["resolution"] = json!("lane_fallback");
    assert!(matches!(
        verify(&suite),
        Err(conformance::Error::Mismatch(..))
    ));
    let mut suite = corpus();
    suite["checks"].as_array_mut().unwrap().pop();
    assert!(matches!(
        verify(&suite),
        Err(conformance::Error::MissingRule(_))
    ));
    suite["checks"][0]["rule_id"] = json!("orphan");
    assert!(matches!(
        verify(&suite),
        Err(conformance::Error::OrphanRule(_))
    ));
    suite["checks"][0]["rule_id"] = json!("child-fixture");
    assert!(matches!(
        verify(&suite),
        Err(conformance::Error::DuplicateRule(_))
    ));
    let mut suite = corpus();
    suite["checks"][0]["scenarios"][0]["input"] =
        case_input(Some(true), Some(true), Some(true), None);
    suite["checks"][0]["scenarios"][0]["expect"] = json!({"rule_id":"case-fixture",
        "resolution":"on_unknown","result":"hold","instruction":"verify_case_evidence",
        "missing_fact":"right"});
    assert!(matches!(
        verify(&suite),
        Err(conformance::Error::UnexercisedRule(_))
    ));
}

#[test]
#[cfg(not(feature = "declared-lead-policy"))]
#[trace("FR-057-AC-18")]
fn ordinary_build_reports_unavailable_without_private_inputs() {
    assert!(matches!(embedded(), Err(PolicyError::Unavailable)));
    assert_eq!(embedded_sha256(), None);
}

#[test]
#[cfg(feature = "declared-lead-policy")]
#[trace("FR-057-AC-18")]
fn release_runtime_loads_the_exact_conformance_checked_policy() {
    use sha2::{Digest, Sha256};

    let policy = embedded().unwrap();
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/declared-lead-policy.json"));
    let digest = format!("{:x}", Sha256::digest(bytes));
    assert_eq!(embedded_sha256(), Some(digest.as_str()));
    let initial = policy.initial_state().unwrap();
    assert!(
        policy
            .canonical_transitions()
            .any(|edge| edge.from == initial)
    );
}
