// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use serde_json::{Value, json};
use std::rc::Rc;

#[derive(Clone)]
struct History(Rc<RefCell<State>>);

struct State {
    comments: Vec<MarkerComment>,
    requests: usize,
    posts: usize,
    race: Option<MarkerComment>,
    label_present: bool,
    refuse_next: bool,
}

impl GraphQl for History {
    fn call(&self, query: &str, variables: Value) -> Result<Value, String> {
        let mut state = self.0.borrow_mut();
        if std::mem::take(&mut state.refuse_next) {
            return Err("tracker request budget is held".into());
        }
        state.requests += 1;
        if query.contains("query ReviewTicket(") || query.contains("query ReviewPostTicket(") {
            let filtered = query.contains(
                "filter: {and: [{body: {contains: \"<!--\"}}, {body: {contains: \"reviewer\"}}]}",
            );
            let comments: Vec<_> = state
                .comments
                .iter()
                .filter(|comment| {
                    !filtered
                        || (comment.body.contains("reviewer") && comment.body.contains("<!--"))
                })
                .collect();
            let start = variables["after"]
                .as_str()
                .map(|cursor| cursor.parse::<usize>().unwrap())
                .unwrap_or_default();
            let nodes: Vec<_> = comments.iter().skip(start).take(100).map(|comment| {
                json!({"id": comment.id, "createdAt": comment.created_at, "body": comment.body})
            }).collect();
            let next = start + nodes.len();
            let more = next < comments.len();
            return Ok(json!({"issue": {
                "id": "issue-1", "identifier": "EX-7", "team": {"id": "team-1"},
                "labels": {"nodes": if state.label_present {vec![json!({"name":"has-review"})]} else {vec![]}},
                "comments": {"nodes": nodes, "pageInfo": {
                    "hasNextPage": more, "endCursor": more.then(|| next.to_string())
                }}
            }}));
        }
        if query.contains("mutation ReviewComment(") {
            if let Some(race) = state.race.take() {
                state.comments.push(race);
            }
            state.posts += 1;
            let id = format!("new-{}", state.posts);
            let at = format!("2026-01-02T00:00:{:02}Z", state.posts);
            state.comments.push(MarkerComment {
                id: Some(id.clone()),
                created_at: Some(at),
                body: variables["body"].as_str().unwrap().to_owned(),
            });
            return Ok(json!({"commentCreate": {"success": true, "comment": {"id": id}}}));
        }
        if query.contains("query ReviewCommentRead(") {
            let id = variables["id"].as_str().unwrap();
            let comment = state
                .comments
                .iter()
                .find(|comment| comment.id.as_deref() == Some(id))
                .unwrap();
            return Ok(json!({"comment": {"id": id, "body": comment.body}}));
        }
        if query.contains("query ReviewLabel(") {
            return Ok(json!({"issueLabels":{"nodes":[{"id":"review-label","team":null}]}}));
        }
        if query.contains("mutation ReviewLabelAdd(") {
            state.label_present = true;
            return Ok(json!({"issueAddLabel":{"success":true}}));
        }
        panic!("unexpected review-post operation: {query}")
    }
}

/// The original unfiltered read route measures the same workload before the change.
struct Unfiltered<'a>(&'a LinearTracker<History>);

impl Tracker for Unfiltered<'_> {
    fn ticket(&self, key: &str) -> Result<Ticket, String> {
        self.0.ticket(key)
    }
    fn post_comment(&self, issue: &str, body: &str) -> Result<String, String> {
        self.0.post_comment(issue, body)
    }
    fn comment_body(&self, id: &str) -> Result<String, String> {
        self.0.comment_body(id)
    }
    fn ensure_label(&self, ticket: &Ticket, name: &str) -> Result<LabelChange, String> {
        self.0.ensure_label(ticket, name)
    }
    fn remove_label(&self, ticket: &Ticket, name: &str) -> Result<(), String> {
        self.0.remove_label(ticket, name)
    }
}

#[test]
#[trace("FR-066-AC-2", "FR-066-AC-4", "FR-066-AC-5", "FR-066-AC-14")]
fn repeated_fresh_posts_skip_operational_history_and_keep_all_review_pages() {
    fn workload(filtered: bool, methods: usize) -> (usize, Vec<String>) {
        let mut comments: Vec<_> = (0..500)
            .map(|index| {
                comment(
                    &format!("operation-{index}"),
                    0,
                    if index % 2 == 0 {
                        "reviewer observed a build wait"
                    } else {
                        "lane observed a build wait"
                    },
                )
            })
            .collect();
        comments.extend((1..=101).map(|index| {
            comment(
                &format!("marker-{index}"),
                0,
                &format!("<!-- reviewer id=SR-{index:03} -->"),
            )
        }));
        // Even a malformed marker reserves its SR id; whitespace and '<!--reviewer' are accepted.
        comments.push(comment("highest", 0, "\t<!--reviewer id=SR-900 -->"));
        comments.push(comment(
            "false-positive",
            0,
            "the reviewer checked this build <!-- operational note -->",
        ));
        let history = History(Rc::new(RefCell::new(State {
            comments,
            requests: 0,
            posts: 0,
            race: None,
            label_present: true,
            refuse_next: false,
        })));
        let mut ids = Vec::new();
        for index in 0..methods {
            // Each command constructs a new tracker against a fresh, growing provider history.
            let tracker = LinearTracker(history.clone());
            let original = Unfiltered(&tracker);
            let reads: &dyn Tracker = if filtered { &tracker } else { &original };
            let request = review_request(&format!("method-{index}"), 'a');
            let posted = post(&request, &clean("SR-001"), reads).unwrap();
            assert_eq!(posted.outcome, super::super::PostOutcome::Posted);
            ids.push(posted.sr_id);
            let duplicate = post(&request, &clean("SR-001"), reads).unwrap_err();
            assert_eq!(duplicate.code, Code::Duplicate);
            assert_eq!(
                duplicate.comment_id.as_deref(),
                Some(posted.comment_id.as_str())
            );
        }
        let tracker = LinearTracker(history.clone());
        let original = Unfiltered(&tracker);
        let reads: &dyn Tracker = if filtered { &tracker } else { &original };
        let round = DispositionData {
            dispositions: vec![],
            new_findings: vec![],
        };
        let file = sr(
            "SR-901",
            &placeholder(),
            &data(vec![]),
            &format!("\n## Dispositions (round 1)\n\n{}", yaml_block(&round)),
        );
        let posted = post(&round_request("method-0", 'b', 1, true), &file, reads).unwrap();
        assert_eq!(posted.sr_id, "SR-901");
        assert_eq!(posted.kind, super::super::Kind::ReviewerDispositions);
        let state = history.0.borrow();
        assert_eq!(
            state.posts,
            methods + 1,
            "duplicate attempts must submit no comment"
        );
        (state.requests, ids)
    }

    let before = workload(false, 6);
    let after = workload(true, 6);
    assert_eq!(
        before.1, after.1,
        "allocation must retain every accepted marker"
    );
    assert_eq!(
        after.1,
        ["SR-901", "SR-902", "SR-903", "SR-904", "SR-905", "SR-906"]
    );
    assert_eq!(
        before.0, 147,
        "fresh full-history request count before filtering"
    );
    assert_eq!(
        after.0, 52,
        "fresh filtered-history request count after filtering"
    );
    let seven_before = workload(false, 7);
    let seven_after = workload(true, 7);
    assert_eq!(seven_before.1, seven_after.1);
    assert_eq!((seven_before.0, seven_after.0), (170, 60));
}

#[test]
#[trace("FR-066-AC-4", "FR-066-AC-9", "FR-066-AC-14")]
fn filtered_live_history_detects_concurrent_sr_collision_and_refuses_repost_duplicate() {
    let mut competing = review_request("other-review", 'a');
    competing.pr = "example-repo#43".into();
    let race = plan(&competing, &clean("SR-001"), &[]).unwrap();
    let history = History(Rc::new(RefCell::new(State {
        comments: vec![],
        requests: 0,
        posts: 0,
        race: Some(comment("earlier", 0, &race.body)),
        label_present: true,
        refuse_next: false,
    })));
    let request = review_request("code-review", 'a');
    let first = post(&request, &clean("SR-001"), &LinearTracker(history.clone())).unwrap();
    assert_eq!(first.outcome, super::super::PostOutcome::SrIdCollision);
    assert_eq!(first.collision.unwrap().winner_comment_id, "earlier");
    let second = post(&request, &clean("SR-001"), &LinearTracker(history.clone())).unwrap();
    assert_eq!(second.outcome, super::super::PostOutcome::Posted);
    assert_eq!(second.sr_id, "SR-002");
    let third = post(&request, &clean("SR-001"), &LinearTracker(history.clone())).unwrap_err();
    assert_eq!(third.code, Code::Duplicate);
    assert_eq!(history.0.borrow().posts, 2);
}

#[test]
#[trace("FR-066-AC-4", "FR-066-AC-5", "FR-066-AC-7", "FR-066-AC-14")]
fn small_reviewer_workflow_keeps_budget_retry_duplicate_and_disposition_counts() {
    fn workload(filtered: bool) -> usize {
        let history = History(Rc::new(RefCell::new(State {
            comments: vec![comment("operation", 0, "build finished")],
            requests: 0,
            posts: 0,
            race: None,
            label_present: false,
            refuse_next: true,
        })));
        let request = review_request("code-review", 'a');
        let file = with_findings("SR-001", vec![finding("FND-001", Severity::High)]);
        let invoke = |request: &PostRequest, file: &SrFile| {
            let tracker = LinearTracker(history.clone());
            let original = Unfiltered(&tracker);
            post(request, file, if filtered { &tracker } else { &original })
        };
        assert_eq!(invoke(&request, &file).unwrap_err().code, Code::Tracker);
        assert_eq!(
            history.0.borrow().requests,
            0,
            "held admission sends no provider request"
        );
        assert_eq!(invoke(&request, &file).unwrap().sr_id, "SR-001");
        assert_eq!(
            history.0.borrow().requests,
            6,
            "first post also finds and adds the review label"
        );
        assert_eq!(invoke(&request, &file).unwrap_err().code, Code::Duplicate);
        assert_eq!(
            invoke(&review_request("gap-analysis", 'a'), &clean("SR-001"))
                .unwrap()
                .sr_id,
            "SR-002"
        );
        for round in 1..=3 {
            let outcomes = DispositionData {
                dispositions: vec![if round < 3 {
                    open("FND-001")
                } else {
                    fixed("FND-001")
                }],
                new_findings: vec![],
            };
            let file = dispositions_sr("SR-001", round, &outcomes, "");
            let request = round_request("code-review", 'b', round, round == 3);
            assert_eq!(invoke(&request, &file).unwrap().round, Some(round));
            if round == 3 {
                assert_eq!(invoke(&request, &file).unwrap_err().code, Code::Duplicate);
            }
        }
        let state = history.0.borrow();
        assert_eq!(state.posts, 5);
        state.requests
    }
    assert_eq!(
        workload(false),
        21,
        "measured small-ticket baseline workflow shape"
    );
    assert_eq!(
        workload(true),
        21,
        "filtering cannot reduce an already single-page history"
    );
}

/// The retained SWM-1389 read at 09:00:13Z had 332 comments. Their marker mix is
/// unavailable, so this fixture models that total with a conservative synthetic
/// marker subset and the observed six fresh methods / five round-one posts.
#[test]
#[trace("FR-066-AC-2", "FR-066-AC-5", "FR-066-AC-7", "FR-066-AC-14")]
fn retained_epic_history_with_six_review_methods_and_five_dispositions() {
    fn workload(filtered: bool) -> usize {
        let mut comments: Vec<_> = (0..231)
            .map(|index| {
                comment(
                    &format!("operation-{index}"),
                    0,
                    "reviewer is waiting for the build",
                )
            })
            .collect();
        comments.extend((1..=100).map(|index| {
            comment(
                &format!("marker-{index}"),
                0,
                &format!("<!-- reviewer id=SR-{index:03} -->"),
            )
        }));
        comments.push(comment("highest", 0, "\t<!--reviewer id=SR-900 -->"));
        assert_eq!(comments.len(), 332);
        let history = History(Rc::new(RefCell::new(State {
            comments,
            requests: 0,
            posts: 0,
            race: None,
            label_present: true,
            refuse_next: false,
        })));
        let invoke = |request: &PostRequest, file: &SrFile| {
            let tracker = LinearTracker(history.clone());
            let original = Unfiltered(&tracker);
            post(request, file, if filtered { &tracker } else { &original }).unwrap()
        };
        for index in 0..6 {
            let posted = invoke(
                &review_request(&format!("method-{index}"), 'a'),
                &clean("SR-001"),
            );
            assert_eq!(posted.sr_id, format!("SR-{}", 901 + index));
        }
        let outcomes = DispositionData {
            dispositions: vec![],
            new_findings: vec![],
        };
        for index in 0..5 {
            let id = format!("SR-{}", 901 + index);
            let file = dispositions_sr(&id, 1, &outcomes, "");
            let posted = invoke(
                &round_request(&format!("method-{index}"), 'b', 1, true),
                &file,
            );
            assert_eq!(posted.sr_id, id);
        }
        let state = history.0.borrow();
        assert_eq!(state.posts, 11);
        state.requests
    }
    assert_eq!(
        workload(false),
        90,
        "four full-history pages per ticket read"
    );
    assert_eq!(
        workload(true),
        56,
        "two synthetic-marker pages per live review read"
    );
}
