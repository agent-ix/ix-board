// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::json;

use super::*;
use crate::lead::declared_policy::{Instruction, embedded};

fn record(
    ticket: &str,
    state: &str,
    facts: serde_json::Value,
    triggers: serde_json::Value,
) -> CaseRecord {
    serde_json::from_value(json!({
        "schema":1,"case_id":format!("case:{ticket}"),"program":"AIDLC","ticket":ticket,
        "lane":"titan:dev:lead","scope_revision":"generation","scope_set_at_ms":10,
        "assignment_epoch_ms":9,"revision":1,"state":state,
        "binding":{"address":"titan:dev:lead","machine":"titan","pane":"pane","session":"session",
                   "process_id":42,"kind":"codex"},
        "transition":{"operation":"test","from":"Ready","to":state,"actor":"fixture",
                      "evidence":[],"at_ms":10},
        "dependencies":[],"facts":facts,"triggers":triggers
    }))
    .unwrap()
}

fn view<'a>(
    scope: &'a [String],
    cases: &'a Projection,
    children: &'a declared_child::Projection,
) -> LaneEvidence<'a> {
    LaneEvidence {
        scope,
        projection: Some(cases),
        children: Some(children),
        authority_gap: None,
        halt_source_verified: true,
        wait: None,
    }
}

fn verified_merged_record(ticket: &str) -> CaseRecord {
    let mut case = record(ticket, "Merged", json!({}), json!({}));
    let repository = "agent-ix/example";
    let commit = "a".repeat(40);
    let number = 8;
    case.transition.operation = "adopt".into();
    case.transition.from.clear();
    case.transition.evidence = vec![format!("github:{repository}#{number}@{commit}")];
    case.verified_merge = Some(
        serde_json::from_value(json!({
            "case_id":case.case_id, "ticket":case.ticket, "program":case.program, "lane":case.lane,
            "native_binding":case.binding, "assignment_epoch_ms":case.assignment_epoch_ms,
            "subject":{"repository":repository,"number":number,"commit":commit},
            "merged_at_ms":9,
        }))
        .unwrap(),
    );
    case
}

#[test]
#[trace("FR-057-AC-27")]
fn recorded_case_facts_without_the_protected_merge_do_not_authorize_close() {
    let policy = embedded().unwrap();
    if policy.verified_merge_trigger_facts().is_none() {
        return;
    }
    let mut unverified = record(
        "SWM-3",
        "Merged",
        json!({"merge_verified":true,"guard:CloseAfterMerge":true}),
        json!({"close":true}),
    );
    unverified.transition.evidence =
        vec!["github:https://github.com/agent-ix/example/pull/8".into()];
    let decision = evaluate_case(policy, &unverified, None).unwrap();
    assert_eq!(decision.rule_id.as_deref(), Some("CL-STOP-07"));
    assert_eq!(decision.resolution, Resolution::OnUnknown);
    assert_eq!(decision.effect.result, EffectResult::Hold);
    assert_eq!(
        decision.missing_fact.as_deref(),
        Some("recorded_case_triggers")
    );
    assert_eq!(
        due_stop_tickets(
            policy,
            &Projection {
                cases: vec![unverified],
                missing_tickets: vec![],
            },
            true,
            |_| true,
        )
        .unwrap(),
        ["SWM-3"]
    );
}

#[test]
#[trace("FR-057-AC-27")]
fn naked_closed_facts_do_not_settle_a_case_under_the_protected_close_policy() {
    let policy = embedded().unwrap();
    if policy.verified_merge_trigger_facts().is_none() {
        return;
    }
    let mut case = verified_merged_record("SWM-3");
    case.state = "Closed".into();
    case.revision = 3;
    case.transition.operation = "close".into();
    case.transition.from = "Merged".into();
    case.transition.to = "Closed".into();
    case.facts
        .insert("close_evidence_verified".into(), Some(true));
    case.facts
        .insert("registered_resume_settled".into(), Some(true));
    let decision = evaluate_case(policy, &case, None).unwrap();
    assert_eq!(decision.rule_id.as_deref(), Some("CL-STOP-08"));
    assert_eq!(decision.effect.result, EffectResult::Hold);
    let legacy = crate::lead::declared_policy::embedded_legacy().unwrap();
    assert_eq!(
        evaluate_case(legacy, &case, None).unwrap().effect.result,
        EffectResult::Settled
    );
}

#[test]
fn independent_move_survives_unknown_case_but_missing_authority_wins_first() {
    let policy = embedded().unwrap();
    let scope = ["SWM-1".into(), "SWM-2".into()];
    let mut cases = Projection {
        cases: vec![
            record("SWM-1", "Ready", json!({}), json!({"assign":true})),
            verified_merged_record("SWM-2"),
        ],
        missing_tickets: vec![],
    };
    let mut children = declared_child::Projection::default();
    let answer = evaluate(policy, view(&scope, &cases, &children), |_, _| {
        HaltEvidence::Missing
    })
    .unwrap();
    assert_eq!(answer.lane.ticket.as_deref(), Some("SWM-2"));
    assert_eq!(answer.lane.effect.operation.as_deref(), Some("close"));
    assert_eq!(answer.counts.get(&Resolution::OnUnknown), Some(&1));

    children.unbound_child_ids.push("child-a".into());
    let answer = evaluate(policy, view(&scope, &cases, &children), |_, _| {
        HaltEvidence::Missing
    })
    .unwrap();
    assert_eq!(
        answer.lane.effect.instruction,
        Some(Instruction::DeclareChildBinding)
    );

    cases.cases.remove(0);
    cases.missing_tickets.push("SWM-1".into());
    let answer = evaluate(policy, view(&scope, &cases, &children), |_, _| {
        HaltEvidence::Missing
    })
    .unwrap();
    assert_eq!(
        answer.lane.effect.instruction,
        Some(Instruction::VerifyLaneAssignment)
    );
    assert_eq!(
        answer.lane.missing_fact.as_deref(),
        Some("declared_case:SWM-1")
    );
}

#[test]
fn exact_delivery_proves_dispatch_but_neither_audit_nor_unqualified_delegation() {
    let policy = embedded().unwrap();
    let mut record = record("SWM-1", "Assigned", json!({}), json!({}));
    let binding = |kind: &str, tickets: &[&str]| -> declared_child::DeclaredBinding {
        serde_json::from_value(json!({
            "schema":1,"child_id":"child-a","kind":kind,"tickets":tickets,
            "parent":{"program":"AIDLC","binding":record.binding,
                "assignment":{"revision":"generation","set_at_ms":10,"tickets":{"SWM-1":9,"SWM-2":10}}},
            "source":"declared_repair","call":null,
            "envelope_sha256":"fixture","committed_at_ms":10,
        })).unwrap()
    };
    let audit = declared_child::Projection {
        bindings: vec![binding("audit", &["SWM-1", "SWM-2"])],
        ..Default::default()
    };
    let delivery = declared_child::Projection {
        bindings: vec![binding("delivery", &["SWM-1"])],
        ..Default::default()
    };
    let answer = evaluate_case(policy, &record, Some(&audit)).unwrap();
    assert_eq!(answer.effect.result, EffectResult::Hold);
    assert_eq!(answer.missing_fact.as_deref(), Some("dispatch_verified"));
    let answer = evaluate_case(policy, &record, Some(&delivery)).unwrap();
    assert_eq!(answer.effect.result, EffectResult::Handoff);

    record.facts.insert("dispatch_verified".into(), Some(false));
    let answer = evaluate_case(policy, &record, Some(&delivery)).unwrap();
    assert_eq!(answer.effect.result, EffectResult::Hold);
    assert_eq!(answer.missing_fact.as_deref(), Some("dispatch_verified"));

    record.state = "Building".into();
    let answer = evaluate_case(policy, &record, Some(&delivery)).unwrap();
    assert_eq!(answer.effect.result, EffectResult::Hold);
    assert_eq!(answer.missing_fact.as_deref(), Some("delegation_verified"));
}

#[test]
fn reviewer_move_is_visible_without_granting_the_lead_and_absent_dependency_is_named() {
    let policy = embedded().unwrap();
    let children = declared_child::Projection::default();
    let scope = ["SWM-1".into()];
    let mut cases = Projection {
        cases: vec![record(
            "SWM-1",
            "InReview",
            json!({"exact_head_verified":true,
            "independent_review_verified":true,"review_findings_present":true}),
            json!({"record_findings":true,"merge":false}),
        )],
        missing_tickets: vec![],
    };
    let answer = evaluate(policy, view(&scope, &cases, &children), |_, _| {
        HaltEvidence::Missing
    })
    .unwrap();
    assert_eq!(
        answer.cases[0].effect.operation.as_deref(),
        Some("record_findings")
    );
    assert_eq!(
        answer.lane.effect.instruction,
        Some(Instruction::VerifyCaseEvidence)
    );
    assert_eq!(
        answer.lane.missing_fact.as_deref(),
        Some("declared_move_owner_authority")
    );

    cases.cases[0] = verified_merged_record("SWM-1");
    cases.cases[0].dependencies.push("SWM-OTHER".into());
    let answer = evaluate(policy, view(&scope, &cases, &children), |_, _| {
        HaltEvidence::Missing
    })
    .unwrap();
    assert_eq!(
        answer.lane.missing_fact.as_deref(),
        Some("case_dependency:SWM-OTHER")
    );
}

#[test]
#[trace("FR-057-AC-20")]
fn declared_stop_result_checks_every_case_in_either_order() {
    let policy = embedded().unwrap();
    let children = declared_child::Projection::default();
    let blocked = record(
        "SWM-1",
        "Blocked",
        json!({"resume_state_matches":true,"blocker_verified":true,"named_owner_verified":true,"resume_registered":true}),
        json!({"unblock":false}),
    );
    let delegated = record(
        "SWM-2",
        "Building",
        json!({"delegation_verified":true,"exact_head_verified":false}),
        json!({}),
    );
    let scope = ["SWM-1".into(), "SWM-2".into()];
    let mut cases = Projection {
        cases: vec![blocked.clone(), delegated],
        ..Default::default()
    };
    for _ in 0..2 {
        let mut evaluation = evaluate(policy, view(&scope, &cases, &children), |_, _| {
            HaltEvidence::Verified
        })
        .unwrap();
        assert_eq!(evaluation.stop_result(), Some(TurnResult::Waiting));
        evaluation.cases[0].resolution = Resolution::OnUnknown;
        assert_eq!(evaluation.stop_result(), None);
        cases.cases.reverse();
    }
    cases.cases = vec![blocked];
    let scope = ["SWM-1".into()];
    let evaluation = evaluate(policy, view(&scope, &cases, &children), |_, _| {
        HaltEvidence::Verified
    })
    .unwrap();
    assert_eq!(evaluation.stop_result(), Some(TurnResult::Blocked));
}

#[test]
#[trace("FR-057-AC-18", "FR-057-AC-20")]
fn declared_build_wait_uses_other_dispositions_before_final_halt_verification() {
    let policy = crate::lead::declared_policy::embedded_legacy().unwrap();
    let children = declared_child::Projection::default();
    let scope = ["SWM-1".into(), "SWM-2".into()];
    let mut cases = Projection {
        cases: vec![
            record("SWM-1", "Building", json!({}), json!({})),
            record(
                "SWM-2",
                "Closed",
                json!({"close_evidence_verified":true,"registered_resume_settled":true}),
                json!({}),
            ),
        ],
        missing_tickets: vec![],
    };
    let identity = BuildIdentity {
        case_id: "case:SWM-1".into(),
        ticket: "SWM-1".into(),
        parent_session: "session".into(),
        assignment_generation: "generation".into(),
        job_id: "job".into(),
        attempt_id: "attempt".into(),
    };
    let mut wait = AttemptWaitStop {
        expected: identity.clone(),
        observed: identity,
        registration_current: Some(true),
        running_build_verified: Some(true),
        native_wait_halt_matches: Some(true),
    };
    let evaluate_wait = |cases: &Projection, wait: &AttemptWaitStop, other_halt| {
        let wait = WaitStop::Attempt(wait.clone());
        let mut evidence = view(&scope, cases, &children);
        evidence.wait = Some(&wait);
        evaluate(policy, evidence, |record, _| {
            if record.ticket == "SWM-1" {
                HaltEvidence::Verified
            } else {
                other_halt
            }
        })
        .unwrap()
    };
    let answer = evaluate_wait(&cases, &wait, HaltEvidence::Missing);
    assert_eq!(answer.build_wait.unwrap().effect.result, EffectResult::Wait);
    assert_eq!(
        answer.lane.effect.instruction,
        Some(Instruction::DeclareHalt)
    );
    assert_eq!(answer.lane.ticket.as_deref(), Some("SWM-2"));
    let answer = evaluate_wait(&cases, &wait, HaltEvidence::Verified);
    assert_eq!(answer.lane.effect.result, EffectResult::Allow);
    assert_eq!(answer.stop_result(), Some(TurnResult::Waiting));

    wait.observed.attempt_id = "another-attempt".into();
    let answer = evaluate_wait(&cases, &wait, HaltEvidence::Verified);
    assert_eq!(
        answer.build_wait.unwrap().resolution,
        Resolution::BuildRefused
    );
    assert_eq!(
        answer.lane.effect.instruction,
        Some(Instruction::VerifyCaseEvidence)
    );

    wait.observed.attempt_id = "attempt".into();
    cases.cases[1] = record(
        "SWM-2",
        "Merged",
        json!({"merge_verified":true,"guard:CloseAfterMerge":true}),
        json!({"close":true}),
    );
    let answer = evaluate_wait(&cases, &wait, HaltEvidence::Verified);
    assert_eq!(
        answer.build_wait.unwrap().resolution,
        Resolution::BuildRefused
    );
    assert_eq!(answer.lane.effect.operation.as_deref(), Some("close"));
}

#[test]
#[trace("FR-057-AC-18")]
fn request_wait_uses_the_canonical_building_and_fixing_overlays() {
    let policy = embedded().unwrap();
    if policy.format() != crate::lead::declared_policy::PolicyFormat::V2 {
        return;
    }
    let children = declared_child::Projection::default();
    let scope = ["SWM-1".into()];
    let identity = RequestBuildIdentity {
        case_id: "case:SWM-1".into(),
        ticket: "SWM-1".into(),
        parent_session: "session".into(),
        assignment_generation: "generation".into(),
        request_id: "accepted-provider-request".into(),
        job_id: None,
        attempt_id: None,
    };
    let wait = WaitStop::Request {
        expected: identity.clone(),
        observed: identity,
    };
    for state in ["Building", "Fixing", "Ready"] {
        let cases = Projection {
            cases: vec![record("SWM-1", state, json!({}), json!({}))],
            missing_tickets: Vec::new(),
        };
        let mut evidence = view(&scope, &cases, &children);
        evidence.wait = Some(&wait);
        let answer = evaluate(policy, evidence, |_, _| HaltEvidence::Verified).unwrap();
        if state == "Ready" {
            assert_eq!(
                answer.build_wait.unwrap().resolution,
                Resolution::BuildRefused
            );
        } else {
            assert_eq!(answer.stop_result(), Some(TurnResult::Waiting), "{state}");
            assert_eq!(answer.build_wait.unwrap().resolution, Resolution::Matched);
        }
    }
}
