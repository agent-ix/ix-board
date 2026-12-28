// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent IX

use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::*;
use crate::review::tests::recorded_review;

const NOW: i64 = 1_767_225_780_000;
const SINCE: i64 = 1_767_225_600_000;
const PR: &str = "https://github.com/example-org/example-repo/pull/42";

fn readback(fixed_at: Option<char>) -> Value {
    let comments = recorded_review(fixed_at);
    json!({
        "schema":1,"kind":"linear_exact_head_review","pr":PR,"ticket":"EX-7",
        "review_comment":comments[0].id,
        "comments":comments.iter().map(|row|json!({"id":row.id,"createdAt":row.created_at,"body":row.body})).collect::<Vec<_>>(),
    })
}

fn native_readback() -> Value {
    let head = "a".repeat(40);
    json!({
        "schema":1,"authority_kind":"native_session","binding_id":"binding","case_revision":5,
        "hold":null,"observed_at_ms":NOW,"expires_at_ms":NOW+1000,"placement_event_id":"current-placement",
        "binding": {"target":{"case":"case-7","ticket":"EX-7","role":"lead","controller_session":"lead-scope",
            "controller_generation":1,"assignment_generation":1,"plan_revision":"rev","candidate":head},
            "harness":"claude","lane":super::super::tests::LANE,"parent":null,"identity":{"native_session_id":"session",
                "agent_id":null,"herdr_pane":"pane","registration_epoch":"current"},"start_case_revision":1},
        "verification_receipts":[
            {"role":"runner","seat":{"session":"runner-scope","principal":"runner"},"session_generation":1,"candidate":head,
                "event_revision":3,"source":"test-event","artifact":"trusted-test","observed_at":NOW/1000-70,
                "controller_decision":{"status":"accepted"},"result":{"kind":"test","passed":true}},
            {"role":"reviewer","seat":{"session":"review-scope","principal":"assigned reviewer"},"session_generation":1,
                "candidate":head,"event_revision":4,"source":"review-event","artifact":"opaque-workload-artifact",
                "linear_review_readback":readback(Some('a')),
                "observed_at":NOW/1000-30,"controller_decision":{"status":"accepted"},
                "result":{"kind":"review","method":"code-review","adapter_approved":true,"findings":[]}}
        ]
    })
}

fn fixture() -> (
    Configuration,
    Event,
    relay_work_wire::Snapshot,
    PullRequestFact,
    Pull,
) {
    let config = Configuration {
        launcher: "/private/bin/launcher".into(),
        aidlc: "/private/bin/aidlc".into(),
        directory: "/private/runtime".into(),
        case: "case-7".into(),
        binding_id: "binding".into(),
        harness: Harness::Claude,
        required_review_methods: BTreeSet::from(["code-review".into()]),
    };
    let event = serde_json::from_value(
        json!({"hook_event_name":"Stop","session_id":"session","stop_hook_active":false}),
    )
    .unwrap();
    let (_, work, _) = super::super::tests::fixture();
    let pr = serde_json::from_value(json!({
        "url":PR,"repo":"example-repo","number":42,"status":"merged","draft":false
    }))
    .unwrap();
    let pull = serde_json::from_value(json!({
        "at":NOW,"head":"a".repeat(40),"state":"MERGED","draft":false,"review":"REVIEW_REQUIRED",
        "checks":"SUCCESS","mergeable":"UNKNOWN"
    }))
    .unwrap();
    (config, event, work, pr, pull)
}

#[test]
#[trace("FR-057-AC-18")]
fn flow_audit_stop_uses_the_assigned_review_and_exact_head_dispositions() {
    let (config, event, work, pr, pull) = fixture();
    let accepted = |value: Value, expected: BTreeSet<String>| {
        let mut projection: Projection = serde_json::from_value(value).unwrap();
        projection.required_review_methods = expected;
        projection
            .matches(&config, &event, &work, NOW)
            .then(|| projection.completion("code-lead", "EX-7", &pr, &pull, SINCE, NOW))
            .flatten()
    };
    let valid = native_readback();
    let proof = accepted(valid.clone(), config.required_review_methods.clone()).unwrap();
    assert_eq!(proof.head, pull.head);
    assert_eq!(proof.reviews.len(), 1);
    assert_eq!(proof.reviews[0].disposition_comments.len(), 1);
    assert!(
        accepted(
            valid.clone(),
            BTreeSet::from(["code-review".into(), "gap-analysis".into()])
        )
        .is_none()
    );

    for (pointer, replacement) in [
        ("/authority_kind", json!("controller_session")),
        ("/expires_at_ms", json!(NOW)),
        ("/binding/identity/agent_id", json!("other-child")),
        ("/binding/identity/herdr_pane", json!("another-pane")),
        ("/binding/target/ticket", json!("EX-8")),
        ("/binding/target/candidate", json!("b".repeat(40))),
        ("/verification_receipts/1/seat/session", json!("lead-scope")),
        (
            "/verification_receipts/1/observed_at",
            json!(SINCE / 1000 - 1),
        ),
        (
            "/verification_receipts/1/controller_decision",
            json!({"status":"held","reason":"review blocked"}),
        ),
        (
            "/verification_receipts/1/linear_review_readback",
            Value::Null,
        ),
        (
            "/verification_receipts/1/linear_review_readback",
            readback(None),
        ),
        (
            "/verification_receipts/1/linear_review_readback",
            readback(Some('b')),
        ),
        ("/verification_receipts/0/result/passed", json!(false)),
    ] {
        let mut invalid = valid.clone();
        *invalid.pointer_mut(pointer).unwrap() = replacement;
        assert!(
            accepted(invalid, config.required_review_methods.clone()).is_none(),
            "{pointer}"
        );
    }
    let mut self_reported = valid;
    let receipt = &mut self_reported["verification_receipts"][1];
    receipt["artifact"] = json!(receipt["linear_review_readback"].to_string());
    receipt
        .as_object_mut()
        .unwrap()
        .remove("linear_review_readback");
    assert!(accepted(self_reported, config.required_review_methods.clone()).is_none());
}

#[test]
#[trace("FR-057-AC-18")]
fn flow_audit_reviewer_stop_requires_its_own_controller_seat() {
    let (config, _, _, pr, pull) = fixture();
    let mut value = native_readback();
    value["binding"]["target"]["role"] = json!("reviewer");
    value["binding"]["target"]["controller_session"] = json!("review-scope");
    value["hold"] = json!("independent review blocked");
    let receipt = &mut value["verification_receipts"][1];
    let original = readback(None);
    receipt["linear_review_readback"] = original.clone();
    receipt["controller_decision"] = json!({"status":"held","reason":"review blocked"});
    receipt["reviewer_turn"] = json!({"schema":1,"outcome":"record_with_findings",
        "review_comment":original["review_comment"],"findings":["FND-001","FND-002"]});
    let mut projection: Projection = serde_json::from_value(value).unwrap();
    projection.required_review_methods = config.required_review_methods;
    let turns = projection
        .reviewer_turns("EX-7", &pr, &pull, SINCE, NOW)
        .unwrap();
    assert_eq!(turns[0].outcome, ReviewerOutcome::RecordWithFindings);
    assert_eq!(turns[0].findings.len(), 2);
    assert!(
        projection
            .completion("code-lead", "EX-7", &pr, &pull, SINCE, NOW)
            .is_none()
    );
    let turn = projection.verification_receipts[1]
        .reviewer_turn
        .take()
        .unwrap();
    assert!(
        projection
            .reviewer_turns("EX-7", &pr, &pull, SINCE, NOW)
            .is_none()
    );
    projection.verification_receipts[1].reviewer_turn = Some(turn);
    projection.binding.target.controller_session = "other-reviewer".into();
    assert!(
        projection
            .reviewer_turns("EX-7", &pr, &pull, SINCE, NOW)
            .is_none()
    );
}

#[test]
#[trace("FR-057-AC-18")]
fn flow_audit_current_head_disposition_closes_linked_older_review() {
    let (config, _, _, pr, pull) = fixture();
    let current_since = SINCE + 90_000;
    let mut value = native_readback();
    value["binding"]["target"]["assignment_generation"] = json!(2);
    let mut readback = readback(Some('a'));
    let prior_head = "b".repeat(40);
    let first = &mut readback["comments"][0];
    first["body"] = json!(first["body"].as_str().unwrap().replacen(
        &format!("head={}", pull.head),
        &format!("head={prior_head}"),
        1
    ));
    let old_comment = first["id"].clone();
    let accept = |readback: Value, observed_at: i64| {
        let mut value = value.clone();
        value["verification_receipts"][1]["linear_review_readback"] = readback;
        value["verification_receipts"][1]["observed_at"] = json!(observed_at);
        let mut projection: Projection = serde_json::from_value(value).unwrap();
        projection.required_review_methods = config.required_review_methods.clone();
        projection.completion("code-lead", "EX-7", &pr, &pull, current_since, NOW)
    };
    assert!(accept(readback.clone(), NOW / 1000 - 30).is_none());
    readback["schema"] = json!(2);
    readback["prior_assignments"] = json!([{
        "case":"prior-case","plan_revision":"prior-plan","assignment_generation":1,"controller_generation":1,
        "seat":{"session":"review-scope","principal":"assigned reviewer"}, "candidate":prior_head,
        "from_ms":SINCE,"until_ms":current_since,"comment_ids":[old_comment]
    }]);
    let approved = accept(readback.clone(), NOW / 1000 - 30).unwrap();
    assert_eq!(approved.reviews[0].disposition_comments.len(), 1);
    assert!(accept(readback.clone(), SINCE / 1000 + 119).is_none());
    let mut wrong_seat = readback.clone();
    wrong_seat["prior_assignments"][0]["seat"]["session"] = json!("foreign");
    assert!(accept(wrong_seat, NOW / 1000 - 30).is_none());
    readback["comments"].as_array_mut().unwrap().pop();
    assert!(accept(readback, NOW / 1000 - 30).is_none());
}

#[test]
#[trace("FR-057-AC-18")]
fn flow_audit_reads_a_ready_frame_before_the_protected_native_status() {
    let (config, _, _, _, _) = fixture();
    let readback = native_readback();
    let output = format!(
        "{}\n{readback}\n",
        json!({"schema":1,"socket":"/private/runtime/n-0123456789abcdef"})
    );
    let mut stream = std::io::Cursor::new(output.as_bytes());
    let ready = read_frame(&mut stream).unwrap();
    assert!(read_ready(&ready, &config.directory).is_some());
    assert!(read_ready(&ready, Path::new("/other/controller")).is_none());
    let final_frame = read_frame(&mut stream).unwrap();
    assert!(serde_json::from_slice::<Projection>(&final_frame).is_ok());
    assert!(read_ready(&final_frame, &config.directory).is_none());
    assert!(read_frame(&mut std::io::Cursor::new(readback.to_string())).is_none());
}
