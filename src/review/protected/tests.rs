// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{cell::RefCell, collections::VecDeque};

use ix_trace_rs::trace;

use super::*;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const PR: &str = "https://github.com/fixture/private/pull/6";
const AT: &str = "2026-08-25T12:00:00Z";

#[derive(Default)]
pub(super) struct Replies {
    answers: RefCell<VecDeque<Value>>,
    pub(super) calls: RefCell<Vec<(String, Value)>>,
}

impl Replies {
    pub(super) fn of<const N: usize>(answers: [Value; N]) -> LinearTracker<Self> {
        LinearTracker(Self {
            answers: RefCell::new(answers.into()),
            calls: RefCell::default(),
        })
    }
}

impl GraphQl for Replies {
    fn call(&self, query: &str, variables: Value) -> Result<Value, String> {
        self.calls.borrow_mut().push((query.to_owned(), variables));
        Ok(self
            .answers
            .borrow_mut()
            .pop_front()
            .expect("unexpected provider call"))
    }
}

pub(super) fn scope() -> Scope {
    Scope {
        workspace_id: "workspace-1".into(),
        issue_id: "issue-42".into(),
        author_id: "author-1".into(),
        ticket: "FIX-42".into(),
        repository: "fixture/private".into(),
        pr_number: 6,
        candidate: HEAD.into(),
        method: "code-review".into(),
    }
}

pub(super) fn body() -> String {
    format!(
        "<!-- reviewer repo=fixture/private visibility=private quoin=1 module=m@1 id=SR-010 method=code-review lang=rust pr=private#6 head={HEAD} model=model-x run=run-a -->\n\n**SR-010 · #6 · PASS**\n\n+++ [reviewer data]\n\n```yaml\nclean: true\nscope: []\nfindings: []\nbindings: []\n```\n\n+++"
    )
}

pub(super) fn envelope(kind: &str) -> Value {
    let expires = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
        + 60_000;
    let mut request = json!({
        "schema": 1, "challenge": "challenge-fixture",
        "request": {
            "kind": kind,
            "operation": {
                "schema": 1, "id": "operation-1", "expires_at_ms": expires,
                "checkpoint": {"ticket": "FIX-42", "repository": "fixture/private", "candidate": HEAD,
                    "method": "code-review", "findings": [], "reviewer_principal": "native-1"},
                "turn": {"binding_id": "native-1"},
                "target": {"workspace_id": "workspace-1", "issue_id": "issue-42", "author_id": "author-1",
                    "pr_number": 6, "pr_url": PR, "body": body()}
            }
        }
    });
    if kind == "read_review_snapshot" {
        request["request"]["posted"] = json!({
            "operation_id": "operation-1", "issue_id": "issue-42", "author_id": "author-1",
            "comment_id": "comment-original", "submitted_body": body()
        });
    }
    request
}

pub(super) fn identity(viewer: &str) -> Value {
    json!({"organization": {"id": "workspace-1"}, "viewer": {"id": viewer},
        "issue": {"id": "issue-42", "identifier": "FIX-42"}})
}

pub(super) fn comment(id: &str, body: &str) -> Value {
    json!({"id": id, "body": body, "createdAt": AT})
}

pub(super) fn proof(author: &str) -> Value {
    json!({"organization": {"id": "workspace-1"}, "comment": {
        "id": "comment-original", "createdAt": AT, "updatedAt": AT, "body": body(),
        "issue": {"id": "issue-42", "identifier": "FIX-42"}, "user": {"id": author}
    }})
}

pub(super) fn page(nodes: Vec<Value>, next: Option<&str>) -> Value {
    json!({"issue": {"id": "issue-42", "identifier": "FIX-42", "team": {"id": "team-1"},
        "labels": {"nodes": []}, "comments": {
            "nodes": nodes, "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next}
        }
    }})
}

pub(super) fn head(url: &str) -> Result<String, String> {
    assert_eq!(url, PR);
    Ok(HEAD.to_owned())
}

fn run(request: &Value, mode: Mode, tracker: &LinearTracker<Replies>) -> Result<Value, Refusal> {
    dispatch(
        &serde_json::to_vec(request).unwrap(),
        mode,
        &scope(),
        tracker,
        &head,
    )
}

#[test]
#[trace("FR-066-AC-12")]
fn writer_verifies_provider_scope_then_submits_exact_original_body() {
    let tracker = Replies::of([
        identity("author-1"),
        page(vec![], None),
        json!({"commentCreate": {"success": true, "comment": {"id": "comment-original"}}}),
    ]);
    let reply = run(&envelope("post_reserved_review"), Mode::Writer, &tracker).unwrap();
    assert_eq!(reply["challenge"], "challenge-fixture");
    assert_eq!(reply["result"]["comment_id"], "comment-original");
    let calls = tracker.0.calls.borrow();
    assert_eq!(calls.len(), 3);
    assert!(calls[0].0.contains("ProtectedReviewPostTarget"));
    assert!(calls[2].0.contains("mutation ReviewComment"));
    assert_eq!(calls[2].1, json!({"issueId": "issue-42", "body": body()}));
}

#[test]
#[trace("FR-066-AC-12")]
fn wrong_mode_scope_and_expiry_are_refused_before_contacting_providers() {
    let tracker = Replies::of([]);
    let mut request = envelope("post_reserved_review");
    assert!(matches!(
        run(&request, Mode::Reader, &tracker),
        Err(Refusal::Scope)
    ));
    request["request"]["operation"]["target"]["issue_id"] = json!("issue-999");
    assert!(matches!(
        run(&request, Mode::Writer, &tracker),
        Err(Refusal::Scope)
    ));
    request["request"]["operation"]["target"]["issue_id"] = json!("issue-42");
    request["request"]["operation"]["expires_at_ms"] = json!(1);
    assert!(matches!(
        run(&request, Mode::Writer, &tracker),
        Err(Refusal::Expired)
    ));
    assert!(tracker.0.calls.borrow().is_empty());
}

#[test]
#[trace("FR-066-AC-12")]
fn wrong_current_author_and_advanced_head_do_not_mutate() {
    let request = envelope("post_reserved_review");
    let wrong_author = Replies::of([identity("author-2")]);
    assert!(matches!(
        run(&request, Mode::Writer, &wrong_author),
        Err(Refusal::Linear)
    ));
    let stale = Replies::of([identity("author-1"), page(vec![], None)]);
    let reply = dispatch(
        &serde_json::to_vec(&request).unwrap(),
        Mode::Writer,
        &scope(),
        &stale,
        &|_| Ok("f".repeat(40)),
    );
    assert!(matches!(reply, Err(Refusal::Candidate)));
    for tracker in [wrong_author, stale] {
        assert!(
            tracker
                .0
                .calls
                .borrow()
                .iter()
                .all(|(query, _)| query.trim_start().starts_with("query"))
        );
    }
}

#[test]
#[trace("FR-066-AC-12")]
fn reader_exhausts_history_and_returns_owning_parser_result_without_a_mutation() {
    let tracker = Replies::of([
        proof("author-1"),
        page(
            vec![comment("comment-earlier", "Unrelated comment")],
            Some("next-page"),
        ),
        page(vec![comment("comment-original", &body())], None),
    ]);
    let reply = run(&envelope("read_review_snapshot"), Mode::Reader, &tracker).unwrap();
    let snapshot = &reply["result"];
    assert_eq!(snapshot["complete"], true);
    assert_eq!(snapshot["method"], "code-review");
    assert_eq!(snapshot["marker_repository"], "fixture/private");
    assert_eq!(snapshot["marker_pr_number"], 6);
    assert_eq!(snapshot["marker_head"], HEAD);
    assert_eq!(snapshot["findings"], json!([]));
    assert_eq!(
        snapshot["comments"],
        json!([{
            "id": "comment-original", "issue_id": "issue-42", "author_id": "author-1",
            "created_at": AT, "body": body()
        }])
    );
    let calls = tracker.0.calls.borrow();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[2].1["after"], "next-page");
    assert!(
        calls
            .iter()
            .all(|(query, _)| query.trim_start().starts_with("query"))
    );
}

#[test]
#[trace("FR-066-AC-12")]
fn changed_duplicate_or_wrong_author_readback_is_refused() {
    let request = envelope("read_review_snapshot");
    let wrong_author = Replies::of([proof("author-2")]);
    assert!(matches!(
        run(&request, Mode::Reader, &wrong_author),
        Err(Refusal::Linear)
    ));
    let edited = Replies::of([
        proof("author-1"),
        page(vec![comment("comment-original", "Edited")], None),
    ]);
    assert!(matches!(
        run(&request, Mode::Reader, &edited),
        Err(Refusal::Linear)
    ));
    let duplicate = Replies::of([
        proof("author-1"),
        page(
            vec![
                comment("comment-original", &body()),
                comment("other-record", &body().replace("SR-010", "SR-011")),
            ],
            None,
        ),
    ]);
    assert!(matches!(
        run(&request, Mode::Reader, &duplicate),
        Err(Refusal::Record)
    ));
}
