// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::super::sources;
use super::{CONFIRM_QUERIES, CONFIRM_SECONDS, Kept, UNUSED_SECONDS, named_pulls};
use crate::fleet::github::ChangePullRequest;
use crate::flow::pack::{time_seconds, time_text};
use crate::tracker::GraphQl;

/// The time the tests run at, in Unix seconds.
const NOW: i64 = 1_800_000_000;
const DAY: i64 = 86_400;

/// One tracker comment.
#[derive(Clone)]
pub(crate) struct Comment {
    pub(crate) id: String,
    pub(crate) ticket: String,
    pub(crate) created: i64,
    pub(crate) updated: i64,
    pub(crate) body: String,
}

/// Whether a comment matches the parts of a tracker comment filter that ix-board sends. A part it
/// does not know fails the test, so a filter is never ignored.
fn matches(filter: &Value, comment: &Comment) -> bool {
    let within = |list: &Value, value: &str| {
        list["in"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry == value)
    };
    let since =
        |bound: &Value, at: i64| at >= time_seconds(bound["gte"].as_str().unwrap()).unwrap();
    filter.as_object().unwrap().iter().all(|(name, wanted)| {
        let any = |list: &Value| list.as_array().unwrap().iter().any(|f| matches(f, comment));
        match name.as_str() {
            "and" => wanted
                .as_array()
                .unwrap()
                .iter()
                .all(|f| matches(f, comment)),
            "or" => any(wanted),
            "id" => within(wanted, &comment.id),
            "issue" => within(&wanted["id"], &comment.ticket),
            "createdAt" => since(wanted, comment.created),
            "updatedAt" => since(wanted, comment.updated),
            "body" => match (wanted["startsWith"].as_str(), wanted["contains"].as_str()) {
                (Some(prefix), None) => comment.body.starts_with(prefix),
                (None, Some(part)) => comment.body.contains(part),
                _ => panic!("unknown body filter {wanted}"),
            },
            other => panic!("unknown filter {other}"),
        }
    })
}

/// The answer of a tracker that holds `comments` to a comment query: one page of the size the query
/// asks for, with only the fields it names.
pub(crate) fn answer(comments: &[Comment], query: &str, variables: &Value) -> Value {
    let size = query.split_once("first: ").unwrap().1;
    let size: usize = size.split_once(',').unwrap().0.parse().unwrap();
    let from: usize = variables["after"]
        .as_str()
        .map_or(0, |after| after.parse().unwrap());
    let found = comments
        .iter()
        .filter(|comment| matches(&variables["filter"], comment))
        .collect::<Vec<_>>();
    let more = found.len() > from + size;
    let nodes = found
        .into_iter()
        .skip(from)
        .take(size)
        .map(|comment| {
            let mut node = json!({
                "id": comment.id,
                "createdAt": time_text(comment.created),
                "updatedAt": time_text(comment.updated),
                "body": comment.body,
                "issue": { "id": comment.ticket },
            });
            let selection = query.split_once("nodes {").unwrap().1;
            node.as_object_mut().unwrap().retain(|field, _| {
                selection
                    .split("pageInfo")
                    .next()
                    .unwrap()
                    .replace("issue { id }", "issue")
                    .split_whitespace()
                    .any(|word| word == field)
            });
            node
        })
        .collect::<Vec<_>>();
    let end = more.then(|| (from + size).to_string());
    json!({ "comments": { "nodes": nodes, "pageInfo": { "hasNextPage": more, "endCursor": end } } })
}

/// A tracker in memory that counts its requests and can stop answering.
#[derive(Default)]
struct Tracker {
    comments: RefCell<Vec<Comment>>,
    requests: Cell<usize>,
    fails_after: Cell<Option<usize>>,
}

impl GraphQl for Tracker {
    fn call(&self, query: &str, variables: Value) -> Result<Value, String> {
        if self
            .fails_after
            .get()
            .is_some_and(|n| self.requests.get() >= n)
        {
            return Err("allowance used up".to_owned());
        }
        self.requests.set(self.requests.get() + 1);
        Ok(answer(&self.comments.borrow(), query, &variables))
    }
}

impl Tracker {
    /// A record on `ticket` that names pull request `number`.
    fn post(&self, id: &str, ticket: &str, number: u64, at: i64) {
        self.comments.borrow_mut().push(Comment {
            id: id.to_owned(),
            ticket: ticket.to_owned(),
            created: at,
            updated: at,
            body: format!("<!-- reviewer id=SR-001 pr=example-repo#{number} -->\nfirst text"),
        });
    }

    fn spent<T>(&self, run: impl FnOnce() -> T) -> (T, usize) {
        let before = self.requests.get();
        let result = run();
        (result, self.requests.get() - before)
    }
}

fn pull(number: u64, created_at: i64) -> ChangePullRequest {
    ChangePullRequest {
        repository: "example-org/example-repo".to_owned(),
        number,
        url: format!("https://github.com/example-org/example-repo/pull/{number}"),
        title: String::new(),
        body: String::new(),
        head_ref: format!("branch-{number}"),
        head: format!("{number:040x}"),
        head_repository: None,
        draft: false,
        conflicting: None,
        created_at,
        merged_at: None,
        draft_change: None,
        updated_at: created_at,
    }
}

type Found = Result<BTreeMap<String, BTreeSet<(String, String)>>, String>;

/// Ticket, comment and body of each record found.
fn listed(comments: Result<sources::Comments, String>) -> Found {
    Ok(comments?
        .into_iter()
        .map(|(ticket, comments)| {
            let records = comments
                .into_iter()
                .map(|comment| (comment.id.unwrap(), comment.body))
                .collect();
            (ticket, records)
        })
        .collect())
}

struct Store(tempfile::TempDir);

impl Store {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }

    fn open<'a>(&self, tracker: &'a Tracker, now: i64) -> Kept<'a> {
        self.open_with(tracker, &|| usize::MAX, now)
    }

    fn open_with<'a>(
        &self,
        tracker: &'a Tracker,
        left: &'a dyn Fn() -> usize,
        now: i64,
    ) -> Kept<'a> {
        Kept::open(
            tracker,
            left,
            "workspace",
            &self.0.path().join("cache.sqlite3"),
            now,
        )
        .unwrap()
    }

    /// One run at `now` that may make `limit` requests. What it does not defer must be what a full
    /// read of the tracker gives. Gives the requests made and the pull requests deferred.
    fn limited(
        &self,
        tracker: &Tracker,
        prs: &[ChangePullRequest],
        now: i64,
        limit: usize,
    ) -> (usize, BTreeSet<String>) {
        let before = tracker.requests.get();
        let left = || limit - (tracker.requests.get() - before);
        let found = self
            .open_with(tracker, &left, now)
            .review_comments(prs)
            .unwrap();
        let spent = tracker.requests.get() - before;
        let answered = prs
            .iter()
            .filter(|pr| {
                !found
                    .deferred
                    .contains(&format!("example-repo#{}", pr.number))
            })
            .cloned()
            .collect::<Vec<_>>();
        let kept = listed(Ok(found.comments)).unwrap();
        for (ticket, records) in listed(sources::review_comments(tracker, &answered)).unwrap() {
            assert_eq!(kept.get(&ticket), Some(&records), "{ticket}");
        }
        (spent, found.deferred)
    }

    /// One run at `now`, whose answer must be what a full read of the tracker gives.
    fn run(&self, tracker: &Tracker, prs: &[ChangePullRequest], now: i64) -> usize {
        let (found, spent) =
            tracker.spent(|| self.open(tracker, now).review_comments(prs).unwrap());
        assert!(found.deferred.is_empty(), "{:?}", found.deferred);
        let kept = listed(Ok(found.comments)).unwrap();
        assert_eq!(
            kept,
            listed(sources::review_comments(tracker, prs)).unwrap()
        );
        spent
    }
}

#[test]
#[trace("FR-071-AC-15")]
fn a_run_reads_only_what_changed_and_finds_what_a_full_read_finds() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let mut prs = Vec::new();
    for number in 1..=60 {
        prs.push(pull(number, NOW - 30 * DAY));
        tracker.post(
            &format!("c{number}"),
            &format!("t{number}"),
            number,
            NOW - 20 * DAY,
        );
    }
    // One read of updates and three searches of 20 pull requests. The tracker finds a part of a
    // number too (#1 is in #10), so two searches find more than the 20 tickets one read takes.
    assert_eq!(store.run(&tracker, &prs, NOW), 1 + 3 + 5);
    assert_eq!(store.run(&tracker, &prs, NOW + 300), 1);

    // Order, heads and pull requests that left the window ask for nothing more.
    prs.reverse();
    prs[4].head = "f".repeat(40);
    prs.pop();
    assert_eq!(store.run(&tracker, &prs, NOW + 600), 1);

    // Another host posts on a known ticket and edits an old record.
    tracker.post("later", "t9", 9, NOW + 700);
    let edited = "<!-- reviewer id=SR-001 pr=example-repo#8 -->\nedited text";
    {
        let mut comments = tracker.comments.borrow_mut();
        comments[7].body = edited.to_owned();
        comments[7].updated = NOW + 710;
    }
    assert_eq!(store.run(&tracker, &prs, NOW + 900), 1);

    // A new pull request is reviewed on a ticket with an older record: that ticket is read whole.
    tracker.post("old", "t99", 7, NOW - 40 * DAY);
    prs.push(pull(61, NOW + 1_000));
    tracker.post("new", "t99", 61, NOW + 1_100);
    assert_eq!(store.run(&tracker, &prs, NOW + 1_200), 2);
    assert_eq!(store.run(&tracker, &prs, NOW + 1_500), 1);

    // An old pull request that enters the window is searched for once.
    tracker.post("entered", "t200", 200, NOW - 5 * DAY);
    prs.push(pull(200, NOW - 6 * DAY));
    assert_eq!(store.run(&tracker, &prs, NOW + 1_800), 3);
    assert_eq!(store.run(&tracker, &prs, NOW + 2_100), 1);
}

#[test]
#[trace("FR-071-AC-15")]
fn a_deleted_record_is_dropped_within_a_bounded_number_of_requests() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let prs = [pull(1, NOW - 9 * DAY)];
    for n in 0..1_300 {
        tracker.post(&format!("c{n:04}"), "t1", 1, NOW - 8 * DAY);
    }
    store.run(&tracker, &prs, NOW);
    // The record keeps its place but no longer starts as one: updates do not list it.
    tracker.comments.borrow_mut()[0].body = "withdrawn".to_owned();
    tracker.comments.borrow_mut().remove(1);
    let late = NOW + CONFIRM_SECONDS;
    let most = 1 + CONFIRM_QUERIES;
    assert_eq!(store.run(&tracker, &prs, late), most);
    // The rest is confirmed by the next run, and then none is due.
    assert_eq!(store.run(&tracker, &prs, late + 300), 3);
    assert_eq!(store.run(&tracker, &prs, late + 600), 1);
}

#[test]
#[trace("FR-071-AC-15")]
fn a_first_read_that_is_cut_short_resumes_and_a_failure_is_not_an_answer() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let mut prs = Vec::new();
    for number in 1..=60 {
        prs.push(pull(number, NOW - 30 * DAY));
        tracker.post(
            &format!("c{number}"),
            &format!("t{number}"),
            number,
            NOW - 20 * DAY,
        );
    }
    // Stopped after the updates, the first group of pull requests and the second search.
    tracker.fails_after.set(Some(5));
    let error = store.open(&tracker, NOW).review_comments(&prs).unwrap_err();
    assert!(error.contains("allowance used up"), "{error}");
    tracker.fails_after.set(None);
    assert_eq!(store.run(&tracker, &prs, NOW + 300), 9 - 5 + 1);

    // Complete kept evidence does not stand in for a tracker that does not answer.
    tracker.fails_after.set(Some(0));
    assert!(
        store
            .open(&tracker, NOW + 600)
            .review_comments(&prs)
            .is_err()
    );
    tracker.fails_after.set(None);

    // After a long pause only the updates are read and the records confirmed.
    let late = NOW + UNUSED_SECONDS + 600;
    assert_eq!(store.run(&tracker, &prs[20..40], late), 2);
    // The pull requests that run did not use were forgotten, and are searched for again.
    assert_eq!(store.run(&tracker, &prs, late + 300), 1 + 2 + 3);
}

#[test]
#[trace("FR-076-AC-30")]
fn a_run_with_few_requests_defers_what_it_cannot_read_and_later_runs_finish_it() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let mut prs = Vec::new();
    for number in 1..=60 {
        prs.push(pull(number, NOW - 30 * DAY));
        let ticket = format!("t{number}");
        tracker.post(&format!("c{number}"), &ticket, number, NOW - 20 * DAY);
    }
    // Pull request 60 is on a ticket with more records than one run can read.
    for n in 0..900 {
        tracker.post(&format!("long{n:03}"), "t60", 60, NOW - 10 * DAY);
    }
    let mut waiting = prs.len();
    let mut runs = 0;
    while waiting > 0 {
        let (spent, deferred) = store.limited(&tracker, &prs, NOW + 300 * runs, 8);
        assert!(spent <= 8, "{spent}");
        assert!(deferred.len() <= waiting, "no answer is lost");
        waiting = deferred.len();
        runs += 1;
        assert!(runs < 12, "{waiting} still deferred");
    }
    assert!(runs > 1);
    let now = NOW + 300 * runs;
    assert_eq!(store.limited(&tracker, &prs, now, 8), (1, BTreeSet::new()));

    // With no request at all nothing is known to be current, so nothing is answered.
    let (spent, deferred) = store.limited(&tracker, &prs, now + 300, 0);
    assert_eq!((spent, deferred.len()), (0, 60));

    // More updates than a run can page through: nothing is answered until the last page.
    for n in 0..450 {
        tracker.post(&format!("burst{n:03}"), "t1", 1, now + 400);
    }
    let (spent, deferred) = store.limited(&tracker, &prs, now + 600, 3);
    assert_eq!((spent, deferred.len()), (3, 60));
    let (spent, deferred) = store.limited(&tracker, &prs, now + 900, 3);
    assert_eq!((spent, deferred.len()), (2, 0));
}

#[test]
#[trace("FR-076-AC-30")]
fn cancel_times_beyond_the_limit_are_deferred_and_read_by_later_runs() {
    let tracker = Cancels(RefCell::default());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite3");
    let tickets = (0..200)
        .map(|n| (format!("n{n:03}"), Some("u1".to_owned())))
        .collect::<BTreeMap<_, _>>();
    let run = || {
        let before = tracker.0.borrow().len();
        let left = || 8 - (tracker.0.borrow().len() - before);
        let (times, deferred) = Kept::open(&tracker, &left, "workspace", &path, NOW)
            .unwrap()
            .cancel_times(&tickets)
            .unwrap();
        assert!(deferred.iter().all(|ticket| !times.contains_key(ticket)));
        assert_eq!(times.len() + deferred.len(), 200);
        (tracker.0.borrow().len() - before, deferred.len())
    };
    assert_eq!(run(), (8, 40));
    assert_eq!(run(), (2, 0));
    assert_eq!(run(), (0, 0));
}

/// A tracker that knows when tickets were canceled.
struct Cancels(RefCell<Vec<Value>>);

impl GraphQl for Cancels {
    fn call(&self, _: &str, variables: Value) -> Result<Value, String> {
        let asked = variables["filter"]["id"]["in"].clone();
        let nodes = asked
            .as_array()
            .unwrap()
            .iter()
            .map(|id| json!({ "id": id, "canceledAt": time_text(NOW - 60) }))
            .collect::<Vec<_>>();
        self.0.borrow_mut().push(asked);
        Ok(
            json!({ "issues": { "nodes": nodes, "pageInfo": { "hasNextPage": false, "endCursor": null } } }),
        )
    }
}

#[test]
#[trace("FR-071-AC-16")]
fn a_cancel_time_is_read_once_for_each_update_of_its_ticket() {
    let tracker = Cancels(RefCell::default());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite3");
    let read = |tickets: &[(&str, Option<&str>)]| {
        let tickets = tickets
            .iter()
            .map(|(id, at)| ((*id).to_owned(), at.map(str::to_owned)))
            .collect::<BTreeMap<_, _>>();
        let (times, deferred) = Kept::open(&tracker, &|| usize::MAX, "workspace", &path, NOW)
            .unwrap()
            .cancel_times(&tickets)
            .unwrap();
        assert!(deferred.is_empty());
        assert!(times.values().all(|at| *at == NOW - 60));
        assert_eq!(times.len(), tickets.len());
    };
    read(&[("n1", Some("u1")), ("n2", Some("u1")), ("n3", None)]);
    read(&[("n1", Some("u1")), ("n2", Some("u2"))]);
    read(&[("n1", Some("u1")), ("n2", Some("u2"))]);
    read(&[("n3", None)]);
    assert_eq!(
        *tracker.0.borrow(),
        [json!(["n1", "n2", "n3"]), json!(["n2"]), json!(["n3"])]
    );
}

#[test]
#[trace("FR-071-AC-15")]
fn pull_requests_are_named_as_record_markers_and_text_write_them() {
    let body = "<!-- reviewer pr=a.b_c-d#12 --> org/other#3, (é#4) #5 word# x#y last#6";
    assert_eq!(
        named_pulls(body).into_iter().collect::<Vec<_>>(),
        ["a.b_c-d#12", "last#6", "other#3"]
    );
}
