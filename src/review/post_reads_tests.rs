// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What `review post` asks of the tracker, counted at the transport.

use std::rc::Rc;

use serde_json::{Value, json};

use super::super::record::LABEL;
use super::super::{PostOutcome, ReviewError};
use super::*;
use crate::flow::pack::time_text;
use crate::flow::review_evidence::tests::{Comment, matches};
use crate::tracker::{Answer, CallFailure};

const DAY: i64 = 86_400;
/// When the comments a test starts with were posted, in Unix seconds.
const OLD: i64 = 1_790_000_000;

#[derive(Clone)]
struct History(Rc<RefCell<State>>);

/// How one comment create goes wrong.
#[derive(Clone, Copy)]
enum Fault {
    /// Written, and the answer is lost.
    LostAnswer,
    /// Never arrives, and there is no answer.
    LostRequest,
    /// The tracker says it did not write it.
    Refused,
    /// A request limit holds it back.
    Held,
}

#[derive(Default)]
struct State {
    comments: Vec<Comment>,
    requests: usize,
    /// Comments written through this transport.
    posts: usize,
    /// Comment creates sent, whatever came of them.
    creates: usize,
    /// Comments others post just before the create of this number, from 1.
    race: Vec<(usize, Comment)>,
    fault: Option<(usize, Fault)>,
    label_on_ticket: bool,
    label_exists: bool,
    refuse_next: bool,
    /// Leaves the newest comment out of every list.
    list_lags: bool,
}

fn on_ticket(id: &str, at: i64, body: &str) -> Comment {
    Comment {
        id: id.to_owned(),
        ticket: "issue-1".to_owned(),
        created: at,
        updated: at,
        body: body.to_owned(),
    }
}

impl State {
    /// One page of the ticket's comments, newest first as Linear lists them.
    fn page(&self, variables: &Value) -> Value {
        let mut listed: Vec<_> = self
            .comments
            .iter()
            .filter(|c| variables.get("filter").is_none_or(|f| matches(f, c)))
            .collect();
        listed.sort_by_key(|c| std::cmp::Reverse((c.created, c.id.clone())));
        if self.list_lags && !listed.is_empty() {
            listed.remove(0);
        }
        let start: usize = variables["after"]
            .as_str()
            .map_or(0, |cursor| cursor.parse().unwrap());
        let nodes: Vec<_> = listed
            .iter()
            .skip(start)
            .take(100)
            .map(|c| json!({"id": c.id, "createdAt": time_text(c.created), "body": c.body}))
            .collect();
        let next = start + nodes.len();
        let more = next < listed.len();
        let labels = if self.label_on_ticket {
            vec![json!({"name": LABEL})]
        } else {
            vec![]
        };
        json!({"issue": {
            "id": "issue-1", "identifier": "EX-7", "team": {"id": "team-1"},
            "labels": {"nodes": labels},
            "comments": {"nodes": nodes, "pageInfo": {
                "hasNextPage": more, "endCursor": more.then(|| next.to_string())
            }}
        }})
    }

    fn create(&mut self, body: &str) -> Result<Value, String> {
        self.creates += 1;
        let number = self.creates;
        let (now, later) = std::mem::take(&mut self.race)
            .into_iter()
            .partition(|(at, _)| *at == number);
        self.race = later;
        self.comments.extend(now.into_iter().map(|(_, c)| c));
        let fault = self
            .fault
            .filter(|(at, _)| *at == number)
            .map(|(_, fault)| fault);
        match fault {
            Some(Fault::LostRequest) => return Err("connection reset".into()),
            Some(Fault::Refused) => {
                return Ok(json!({"commentCreate": {"success": false, "comment": null}}));
            }
            Some(Fault::Held) => return Err(HELD.into()),
            Some(Fault::LostAnswer) | None => {}
        }
        self.posts += 1;
        let id = format!("new-{}", self.posts);
        let at = OLD + DAY + i64::try_from(self.posts).unwrap();
        self.comments.push(on_ticket(&id, at, body));
        if fault.is_some() {
            return Err("timed out".into());
        }
        Ok(json!({"commentCreate": {"success": true, "comment": {"id": id}}}))
    }
}

const HELD: &str = "tracker request budget is held";

impl GraphQl for History {
    fn try_call(&self, query: &str, variables: Value) -> Result<Answer, CallFailure> {
        self.call(query, variables)
            .map(|data| Answer {
                data,
                answered_at: None,
            })
            .map_err(|message| match message.as_str() {
                HELD => CallFailure::Held(message),
                _ => CallFailure::Unanswered(message),
            })
    }

    fn call(&self, query: &str, variables: Value) -> Result<Value, String> {
        let mut state = self.0.borrow_mut();
        if std::mem::take(&mut state.refuse_next) {
            return Err(HELD.into());
        }
        state.requests += 1;
        if query.contains("query ReviewTicket(") || query.contains("query ReviewPostTicket(") {
            assert_eq!(query.contains("filter"), variables.get("filter").is_some());
            return Ok(state.page(&variables));
        }
        if query.contains("mutation ReviewComment(") {
            return state.create(variables["body"].as_str().unwrap());
        }
        if query.contains("query ReviewCommentRead(") {
            let id = variables["id"].as_str().unwrap();
            let comment = state.comments.iter().find(|c| c.id == id).unwrap();
            return Ok(json!({"comment": {"id": id, "body": comment.body}}));
        }
        if query.contains("query ReviewLabel(") {
            let found = if state.label_exists {
                vec![json!({"id": "review-label", "team": null})]
            } else {
                vec![]
            };
            return Ok(json!({"issueLabels": {"nodes": found}}));
        }
        if query.contains("mutation ReviewLabelCreate(") {
            state.label_exists = true;
            return Ok(
                json!({"issueLabelCreate": {"success": true, "issueLabel": {"id": "new-label"}}}),
            );
        }
        if query.contains("mutation ReviewLabelAdd(") {
            state.label_on_ticket = true;
            return Ok(json!({"issueAddLabel": {"success": true}}));
        }
        panic!("unexpected review-post operation: {query}")
    }
}

impl History {
    /// A labelled ticket with `unrelated` ordinary comments and the reviews `SR-001` to
    /// `SR-<records>`, all of them older than the overlap of the last read.
    fn new(unrelated: usize, records: usize) -> Self {
        let mut comments: Vec<_> = (0..unrelated)
            .map(|index| {
                let body = if index % 2 == 0 {
                    "the reviewer observed a build wait"
                } else {
                    "a lane observed a build wait <!-- note -->"
                };
                on_ticket(&format!("operation-{index}"), OLD, body)
            })
            .collect();
        comments.extend((1..=records).map(|index| {
            on_ticket(
                &format!("marker-{index}"),
                OLD - i64::try_from(records - index).unwrap() * DAY,
                &format!("<!-- reviewer repo=example-org/example-repo id=SR-{index:03} -->"),
            )
        }));
        Self(Rc::new(RefCell::new(State {
            comments,
            label_on_ticket: true,
            label_exists: true,
            ..State::default()
        })))
    }

    /// What `run` gives and the requests it made. Each run is a new command: a new tracker.
    fn spent<T>(&self, run: impl FnOnce(&LinearTracker<History>) -> T) -> (T, usize) {
        let before = self.0.borrow().requests;
        let result = run(&LinearTracker(self.clone()));
        (result, self.0.borrow().requests - before)
    }

    fn post(&self, method: &str) -> Result<super::super::Posted, ReviewError> {
        self.spent(|t| post(&review_request(method, 'a'), &clean("SR-001"), t))
            .0
    }

    /// One call with a clean review by each method.
    fn batch(&self, methods: &[&str]) -> (Vec<Result<super::super::Posted, ReviewError>>, usize) {
        let requests: Vec<_> = methods.iter().map(|m| review_request(m, 'a')).collect();
        let file = clean("SR-001");
        let records: Vec<_> = requests.iter().map(|r| (r, &file)).collect();
        self.spent(|t| post_all(&records, t).unwrap().results)
    }

    fn records(&self) -> record::Records {
        record::read(&self.comments())
    }

    fn comments(&self) -> Vec<MarkerComment> {
        self.0
            .borrow()
            .comments
            .iter()
            .map(marker_comment)
            .collect()
    }
}

fn marker_comment(comment: &Comment) -> MarkerComment {
    MarkerComment {
        id: Some(comment.id.clone()),
        created_at: Some(time_text(comment.created)),
        body: comment.body.clone(),
    }
}

/// The requests of one post as the command made them before it read the history once: the history,
/// the create, the comment by its id, and the history again.
fn earlier_route(
    tracker: &LinearTracker<History>,
    method: &str,
    read: impl Fn(&str) -> Result<Ticket, String>,
) {
    let ticket = read("EX-7").unwrap();
    let plan = plan(
        &review_request(method, 'a'),
        &clean("SR-001"),
        &ticket.comments,
    )
    .unwrap();
    let id = tracker.post_comment(&ticket.id, &plan.body).unwrap();
    tracker.ensure_label(&ticket, LABEL).unwrap();
    tracker.comment_body(&id).unwrap();
    read("EX-7").unwrap();
}

const SIX: [&str; 6] = [
    "code-review",
    "rust-review",
    "gap-analysis",
    "spec-review",
    "spec-review/integrity",
    "spec-review/evidence",
];

#[test]
#[trace("FR-066-AC-14", "FR-066-AC-15")]
fn review_post_cost_ignores_unrelated_conversation() {
    for unrelated in [0, 100, 500] {
        let history = History::new(unrelated, 3);
        let (posted, spent) =
            history.spent(|t| post(&review_request(SIX[0], 'a'), &clean("SR-001"), t).unwrap());
        assert_eq!((posted.sr_id.as_str(), spent), ("SR-004", 3), "{unrelated}");

        let unlabelled = History::new(unrelated, 3);
        unlabelled.0.borrow_mut().label_on_ticket = false;
        unlabelled.0.borrow_mut().label_exists = false;
        let (posted, spent) =
            unlabelled.spent(|t| post(&review_request(SIX[0], 'a'), &clean("SR-001"), t).unwrap());
        assert_eq!((posted.label, spent), (LabelChange::Added, 6));

        let earlier = History::new(unrelated, 3);
        let ((), spent) = earlier.spent(|t| earlier_route(t, SIX[0], |key| t.review_ticket(key)));
        assert_eq!(spent, 4, "with the filtered history read twice");
        let earlier = History::new(unrelated, 3);
        earlier.0.borrow_mut().label_on_ticket = false;
        earlier.0.borrow_mut().label_exists = false;
        let ((), spent) = earlier.spent(|t| earlier_route(t, SIX[0], |key| t.review_ticket(key)));
        assert_eq!(spent, 7, "and the label created");
    }
    let unfiltered = History::new(500, 3);
    let ((), spent) = unfiltered.spent(|t| earlier_route(t, SIX[0], |key| t.ticket(key)));
    assert_eq!(spent, 14, "with every comment read twice");
}

#[test]
#[trace("FR-066-AC-2", "FR-066-AC-15", "FR-066-AC-16")]
fn six_records_in_one_call_cost_eight_requests() {
    let history = History::new(500, 3);
    let (results, spent) = history.batch(&SIX);
    assert_eq!(
        spent, 8,
        "one history read, six creates, one read of them all"
    );
    let ids: Vec<_> = results.iter().map(|r| &r.as_ref().unwrap().sr_id).collect();
    assert_eq!(
        ids,
        ["SR-004", "SR-005", "SR-006", "SR-007", "SR-008", "SR-009"]
    );
    let records = history.records();
    assert_eq!((records.reviews.len(), records.losers.len()), (6, 0));

    let singles = History::new(500, 3);
    let ((), spent) = singles.spent(|_| {
        for method in SIX {
            singles.post(method).unwrap();
        }
    });
    assert_eq!(spent, 18, "six calls of one record");

    let filtered = History::new(500, 3);
    let ((), spent) = filtered.spent(|t| {
        for method in SIX {
            earlier_route(t, method, |key| t.review_ticket(key));
        }
    });
    assert_eq!(spent, 24, "six calls with the filtered history read twice");
    let unfiltered = History::new(500, 3);
    let ((), spent) = unfiltered.spent(|t| {
        for method in SIX {
            earlier_route(t, method, |key| t.ticket(key));
        }
    });
    assert_eq!(spent, 84, "six calls with every comment read twice");
}

#[test]
#[trace("FR-066-AC-14", "FR-066-AC-15")]
fn a_long_record_history_is_read_once() {
    let history = History::new(500, 250);
    let (posted, spent) =
        history.spent(|t| post(&review_request(SIX[0], 'a'), &clean("SR-001"), t).unwrap());
    assert_eq!(posted.sr_id, "SR-251");
    assert_eq!(
        spent, 5,
        "three history pages, the create, and one page of changes"
    );
}

/// Every form of marker the parser reads, and comments it does not.
fn corpus() -> Vec<MarkerComment> {
    let marked = |kind: &str, rest: &str| format!("<!-- {kind} {rest} -->");
    let review = review_body_for_42();
    let lead = "repo=example-org/example-repo pr=example-repo#42 kind=rebase exit=0";
    let at = format!("from={} head={}", head('a'), head('b'));
    [
        review.clone(),
        review.replacen("<!-- ", "\t <!--", 1),
        review.replace("SR-001", "SR-1"),
        marked("reviewer", "id=SR-900"),
        "<!--reviewer id=SR-901-->\r\nmalformed".to_owned(),
        handwritten_dispositions("round", "pr=example-repo#42 ", 9).body,
        marked("reviewer-dispositions", "id=SR-902"),
        marked("lead-record", &format!("{lead} {at}")),
        marked("lead-record", lead),
        marked("  lead-record", &format!("{lead} {at}")),
        "the reviewer wrote <!-- a note -->".to_owned(),
        "<!-- operational note -->".to_owned(),
        "a lead-record without a marker".to_owned(),
        "build finished".to_owned(),
    ]
    .iter()
    .zip(1..)
    .map(|(body, minute)| comment(&format!("c{minute:02}"), minute, body))
    .collect()
}

fn passing(filter: &Value, comments: &[MarkerComment]) -> Vec<MarkerComment> {
    comments
        .iter()
        .filter(|c| matches(filter, &on_ticket("any", 0, &c.body)))
        .cloned()
        .collect()
}

#[test]
#[trace("FR-066-AC-12", "FR-066-AC-14")]
fn the_provider_filters_keep_every_record_the_parser_reads() {
    let all = corpus();
    let whole = record::read(&all);
    assert!(!whole.lead.is_empty() && !whole.dispositions.is_empty() && !whole.lost.is_empty());
    assert!(whole.invalid.len() >= 4, "{:?}", whole.invalid);
    let kept = passing(&record::any_record_filter(), &all);
    assert_eq!(kept.len(), all.len() - 3);
    assert_eq!(
        format!("{:?}", record::read(&kept)),
        format!("{whole:?}"),
        "a protected check decides from the kept comments as from all of them"
    );
    let reviews = record::read(&passing(&record::review_filter(), &all));
    assert_eq!(reviews.max_sr, whole.max_sr);
    assert_eq!(reviews.losers, whole.losers);
    assert_eq!(
        format!("{:?}{:?}", reviews.reviews, reviews.dispositions),
        format!("{:?}{:?}", whole.reviews, whole.dispositions)
    );
}

#[test]
#[trace("FR-066-AC-2", "FR-066-AC-4", "FR-066-AC-5", "FR-066-AC-14")]
fn repeated_fresh_posts_skip_operational_history_and_keep_all_review_pages() {
    let history = History::new(500, 101);
    // Even a malformed marker reserves its SR id; whitespace and '<!--reviewer' are accepted.
    history.0.borrow_mut().comments.push(on_ticket(
        "highest",
        OLD - 200 * DAY,
        "\t<!--reviewer id=SR-900 -->",
    ));
    for (index, method) in SIX.iter().enumerate() {
        let posted = history.post(method).unwrap();
        assert_eq!(posted.outcome, PostOutcome::Posted);
        assert_eq!(posted.sr_id, format!("SR-{}", 901 + index));
        let duplicate = history.post(method).unwrap_err();
        assert_eq!(duplicate.code, Code::Duplicate);
        assert_eq!(
            duplicate.comment_id.as_deref(),
            Some(posted.comment_id.as_str())
        );
    }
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
    let (posted, _) =
        history.spent(|t| post(&round_request(SIX[0], 'b', 1, true), &file, t).unwrap());
    assert_eq!(posted.sr_id, "SR-901");
    assert_eq!(posted.kind, super::super::Kind::ReviewerDispositions);
    let state = history.0.borrow();
    assert_eq!(state.posts, 7, "duplicate attempts must submit no comment");
    // Two history pages each time, then a create and one read for each record that is posted.
    assert_eq!(state.requests, 13 * 2 + 7 * 2);
}

#[test]
#[trace("FR-066-AC-4", "FR-066-AC-9", "FR-066-AC-14", "FR-066-AC-15")]
fn two_reviewers_posting_at_once_end_with_distinct_sr_ids() {
    // The other reviewer read the same history and its record arrives first, or an old comment
    // is edited to carry the id. Both are found although the history is not read again.
    let mut competing = review_request("other-review", 'a');
    competing.pr = "example-repo#43".into();
    competing.first_id = Some(4);
    let race = plan(&competing, &clean("SR-001"), &[]).unwrap().body;
    let created = on_ticket("earlier", OLD + DAY, &race);
    let edited = Comment {
        created: OLD - 90 * DAY,
        ..created.clone()
    };
    for theirs in [created, edited] {
        let history = History::new(500, 3);
        history.0.borrow_mut().race.push((1, theirs));
        let (first, spent) =
            history.spent(|t| post(&review_request(SIX[0], 'a'), &clean("SR-001"), t).unwrap());
        assert_eq!((first.outcome, spent), (PostOutcome::SrIdCollision, 3));
        assert_eq!(first.collision.unwrap().winner_comment_id, "earlier");
        let second = history.post(SIX[0]).unwrap();
        assert_eq!(second.outcome, PostOutcome::Posted);
        assert_eq!(second.sr_id, "SR-005");
        assert_eq!(history.post(SIX[0]).unwrap_err().code, Code::Duplicate);
        assert_eq!(history.0.borrow().posts, 2);
        let mut ids: Vec<_> = history.records().reviews.iter().map(|r| r.sr).collect();
        ids.sort_unstable();
        assert_eq!(ids, [4, 5]);
    }
}

#[test]
#[trace("FR-066-AC-9", "FR-066-AC-16")]
fn a_batch_that_loses_one_sr_id_is_completed_by_running_it_again() {
    let mut competing = review_request("other-review", 'a');
    competing.pr = "example-repo#43".into();
    competing.first_id = Some(5);
    let race = plan(&competing, &clean("SR-001"), &[]).unwrap().body;
    let history = History::new(500, 3);
    // It arrives while the call is at work: before its second record.
    history
        .0
        .borrow_mut()
        .race
        .push((2, on_ticket("earlier", OLD + DAY + 1, &race)));
    let (results, spent) = history.batch(&SIX[..3]);
    let outcomes: Vec<_> = results
        .iter()
        .map(|r| r.as_ref().unwrap().outcome)
        .collect();
    assert_eq!(
        outcomes,
        [
            PostOutcome::Posted,
            PostOutcome::SrIdCollision,
            PostOutcome::Posted
        ]
    );
    assert_eq!(spent, 5);
    let (again, spent) = history.batch(&SIX[..3]);
    assert_eq!(again[0].as_ref().unwrap_err().code, Code::Duplicate);
    assert_eq!(again[1].as_ref().unwrap().sr_id, "SR-007");
    assert_eq!(again[2].as_ref().unwrap_err().code, Code::Duplicate);
    assert_eq!(spent, 3);
    let mut ids: Vec<_> = history.records().reviews.iter().map(|r| r.sr).collect();
    ids.sort_unstable();
    assert_eq!(ids, [4, 5, 6, 7]);
}

#[test]
#[trace("FR-066-AC-4", "FR-066-AC-17")]
fn a_create_without_an_answer_is_looked_up_and_never_sent_twice() {
    // It arrived: the same call finds it by its body.
    let history = History::new(500, 3);
    history.0.borrow_mut().fault = Some((1, Fault::LostAnswer));
    let (posted, spent) =
        history.spent(|t| post(&review_request(SIX[0], 'a'), &clean("SR-001"), t).unwrap());
    assert_eq!(
        (posted.outcome, posted.comment_id.as_str(), spent),
        (PostOutcome::Posted, "new-1", 3)
    );
    assert_eq!(history.post(SIX[0]).unwrap_err().code, Code::Duplicate);
    assert_eq!(history.0.borrow().creates, 1);

    // It is not listed: uncertain, and the records after it are not sent.
    let history = History::new(500, 3);
    history.0.borrow_mut().fault = Some((2, Fault::LostRequest));
    let (results, _) = history.batch(&SIX[..4]);
    assert_eq!(results[0].as_ref().unwrap().outcome, PostOutcome::Posted);
    let unknown = results[1].as_ref().unwrap_err();
    assert_eq!((unknown.code, unknown.code.exit()), (Code::WriteUnknown, 4));
    assert_eq!(unknown.sr_id.as_deref(), Some("SR-005"));
    assert!(unknown.comment_id.is_none());
    for unsent in &results[2..] {
        let unsent = unsent.as_ref().unwrap_err();
        assert_eq!(unsent.code, Code::Tracker);
        assert!(unsent.message.contains("not posted"), "{}", unsent.message);
    }
    assert_eq!(history.0.borrow().creates, 2);

    // The write arrives after all, before the call is given again: only the rest is posted.
    let late = plan(
        &PostRequest {
            first_id: Some(5),
            ..review_request(SIX[1], 'a')
        },
        &clean("SR-001"),
        &[],
    )
    .unwrap();
    history
        .0
        .borrow_mut()
        .comments
        .push(on_ticket("late", OLD + DAY + 9, &late.body));
    let (again, _) = history.batch(&SIX[..4]);
    for held in &again[..2] {
        assert_eq!(held.as_ref().unwrap_err().code, Code::Duplicate);
    }
    let ids: Vec<_> = again[2..]
        .iter()
        .map(|r| &r.as_ref().unwrap().sr_id)
        .collect();
    assert_eq!(ids, ["SR-006", "SR-007"]);
    assert_eq!(history.records().reviews.len(), 4);
}

#[test]
#[trace("FR-066-AC-17")]
fn a_create_the_tracker_refused_is_reported_as_not_posted() {
    let history = History::new(0, 0);
    history.0.borrow_mut().fault = Some((1, Fault::Refused));
    refused(
        history.post(SIX[0]),
        Code::Tracker,
        "did not create the comment",
    );
    let tracker = LinearTracker(history.clone());
    history.0.borrow_mut().fault = Some((2, Fault::Refused));
    assert!(matches!(
        tracker.try_post_comment("issue-1", "x"),
        Err(CallFailure::Refused(_))
    ));
    assert_eq!(history.post(SIX[0]).unwrap().sr_id, "SR-001");
}

#[test]
#[trace("FR-066-AC-17")]
fn a_create_a_request_limit_held_back_is_reported_as_not_posted() {
    let history = History::new(0, 0);
    history.0.borrow_mut().fault = Some((3, Fault::Held));
    let (results, _) = history.batch(&SIX[..4]);
    let outcomes: Vec<_> = results
        .iter()
        .map(|result| match result {
            Ok(posted) => Ok(posted.sr_id.as_str()),
            Err(error) => Err((error.code, error.message.starts_with("not posted: "))),
        })
        .collect();
    let not_posted = Err((Code::Tracker, true));
    assert_eq!(
        outcomes,
        [Ok("SR-001"), Ok("SR-002"), not_posted, not_posted]
    );
    assert!(results[2].as_ref().unwrap_err().message.contains(HELD));
    // Nothing was written, so the same call posts what is missing.
    assert_eq!(history.records().reviews.len(), 2);
    let (again, _) = history.batch(&SIX[..4]);
    assert_eq!(again[2].as_ref().unwrap().sr_id, "SR-003");
    assert_eq!(history.records().reviews.len(), 4);
}

#[test]
#[trace("FR-066-AC-7", "FR-066-AC-9")]
fn a_comment_the_list_does_not_show_yet_is_read_back_by_its_id() {
    let history = History::new(0, 3);
    history.0.borrow_mut().list_lags = true;
    let (posted, spent) =
        history.spent(|t| post(&review_request(SIX[0], 'a'), &clean("SR-001"), t).unwrap());
    // The list also lacked SR-003, which the new record then took.
    assert_eq!((posted.sr_id.as_str(), spent), ("SR-003", 4));
    assert_eq!(posted.outcome, PostOutcome::SrIdCollision);
    assert_eq!(posted.read_back, "passed");
}

#[test]
#[trace("FR-066-AC-4", "FR-066-AC-5", "FR-066-AC-7", "FR-066-AC-15")]
fn small_reviewer_workflow_keeps_budget_retry_duplicate_and_disposition_counts() {
    let history = History::new(1, 0);
    history.0.borrow_mut().label_on_ticket = false;
    history.0.borrow_mut().refuse_next = true;
    let file = with_findings("SR-001", vec![finding("FND-001", Severity::High)]);
    let invoke = |request: &PostRequest, file: &SrFile| history.spent(|t| post(request, file, t)).0;
    let request = review_request("code-review", 'a');
    assert_eq!(invoke(&request, &file).unwrap_err().code, Code::Tracker);
    assert_eq!(
        history.0.borrow().requests,
        0,
        "held admission sends no provider request"
    );
    assert_eq!(invoke(&request, &file).unwrap().sr_id, "SR-001");
    assert_eq!(
        history.0.borrow().requests,
        5,
        "first post also finds and adds the review label"
    );
    assert_eq!(invoke(&request, &file).unwrap_err().code, Code::Duplicate);
    assert_eq!(history.post("gap-analysis").unwrap().sr_id, "SR-002");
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
    // Five records at three requests, two duplicates at one, and the label at two.
    assert_eq!(state.requests, 5 * 3 + 2 + 2);
}

#[test]
#[trace("FR-066-AC-5", "FR-066-AC-15", "FR-066-AC-16")]
fn the_disposition_rounds_of_a_pass_are_one_call() {
    let history = History::new(500, 3);
    let (reviews, _) = history.batch(&SIX);
    let outcomes = DispositionData {
        dispositions: vec![],
        new_findings: vec![],
    };
    let rounds: Vec<_> = SIX
        .iter()
        .zip(&reviews)
        .map(|(method, review)| {
            let id = &review.as_ref().unwrap().sr_id;
            let file = sr(
                id,
                &placeholder(),
                &data(vec![]),
                &format!("\n## Dispositions (round 1)\n\n{}", yaml_block(&outcomes)),
            );
            (round_request(method, 'b', 1, true), file)
        })
        .collect();
    let records: Vec<_> = rounds.iter().map(|(r, f)| (r, f)).collect();
    let (batch, spent) = history.spent(|t| post_all(&records, t).unwrap());
    assert_eq!(spent, 8);
    for (posted, review) in batch.results.iter().zip(&reviews) {
        let posted = posted.as_ref().unwrap();
        assert_eq!(posted.sr_id, review.as_ref().unwrap().sr_id);
        assert_eq!(posted.kind, super::super::Kind::ReviewerDispositions);
    }
    assert_eq!(history.records().dispositions.len(), 6);
}
