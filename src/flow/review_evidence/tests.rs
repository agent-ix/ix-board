// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::trace;
use serde_json::{Value, json};

use super::super::sources;
use super::{
    CONFIRM_QUERIES, CONFIRM_SECONDS, Kept, RESUME_SECONDS, UNUSED_SECONDS, keep_posted,
    named_pulls,
};
use crate::MarkerComment;
use crate::fleet::github::ChangePullRequest;
use crate::flow::pack::{time_seconds, time_text};
use crate::tracker::{Answer, CallFailure, GraphQl};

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
///
/// The fields of a filter must all match. Linear reads an object inside an `or` list differently:
/// one of its fields is enough. An object of several fields inside an `and` list was never tried
/// there, so it fails the test.
pub(crate) fn matches(filter: &Value, comment: &Comment) -> bool {
    let fields = filter.as_object().unwrap();
    fields
        .iter()
        .all(|(name, wanted)| part(name, wanted, comment))
}

fn part(name: &str, wanted: &Value, comment: &Comment) -> bool {
    let within = |list: &Value, value: &str| {
        list["in"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry == value)
    };
    let since =
        |bound: &Value, at: i64| at >= time_seconds(bound["gte"].as_str().unwrap()).unwrap();
    let mut listed = wanted.as_array().into_iter().flatten();
    match name {
        "and" => listed.all(|filter| {
            assert_eq!(filter.as_object().unwrap().len(), 1, "untried {filter}");
            matches(filter, comment)
        }),
        "or" => listed.any(|filter| {
            let mut fields = filter.as_object().unwrap().iter();
            fields.any(|(name, wanted)| part(name, wanted, comment))
        }),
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
}

/// The answer of a tracker that holds `comments` to a comment query: one page of the size the query
/// asks for, with only the fields it names. Like Linear it lists the newest comment first and goes
/// on after the last one given, so a comment posted between two pages is on neither.
pub(crate) fn answer(comments: &[Comment], query: &str, variables: &Value) -> Value {
    let size = query.split_once("first: ").unwrap().1;
    let size: usize = size.split_once(',').unwrap().0.parse().unwrap();
    let place = |comment: &Comment| format!("{:012} {}", comment.created, comment.id);
    let mut found = comments
        .iter()
        .filter(|comment| matches(&variables["filter"], comment))
        .filter(|comment| {
            variables["after"]
                .as_str()
                .is_none_or(|after| place(comment).as_str() < after)
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|comment| std::cmp::Reverse(place(comment)));
    let end = (found.len() > size).then(|| place(found[size - 1]));
    let nodes = found
        .into_iter()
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
    json!({ "comments": { "nodes": nodes,
        "pageInfo": { "hasNextPage": end.is_some(), "endCursor": end } } })
}

/// A tracker in memory that counts its requests and can stop answering.
#[derive(Default)]
struct Tracker {
    comments: RefCell<Vec<Comment>>,
    requests: Cell<usize>,
    fails_after: Cell<Option<usize>>,
    /// Refuse the next request that goes on from an earlier page.
    refuses_a_place: Cell<bool>,
    /// The tracker's own time, which its answers carry.
    clock: Cell<i64>,
    /// Leaves the time out of the answers.
    undated: Cell<bool>,
    /// How far the clock of the host is ahead.
    host_ahead: Cell<i64>,
    asked: RefCell<Vec<Value>>,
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
        self.asked.borrow_mut().push(variables.clone());
        Ok(answer(&self.comments.borrow(), query, &variables))
    }

    fn try_call(&self, query: &str, variables: Value) -> Result<Answer, CallFailure> {
        if !variables["after"].is_null() && self.refuses_a_place.take() {
            return Err(CallFailure::Refused("unknown cursor".to_owned()));
        }
        let data = self
            .call(query, variables)
            .map_err(CallFailure::Unanswered)?;
        Ok(Answer {
            data,
            answered_at: (!self.undated.get()).then(|| self.clock.get()),
        })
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

    /// `count` records on ticket t1 for pull request 1.
    fn burst(&self, name: &str, count: usize, at: i64) {
        for n in 0..count {
            self.post(&format!("{name}{n:03}"), "t1", 1, at);
        }
    }

    /// Whether request `n` began a read, rather than going on with one.
    fn begins(&self, n: usize) -> bool {
        self.asked.borrow()[n]["after"].is_null()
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
        tracker.clock.set(now);
        Kept::open(
            tracker,
            left,
            "workspace",
            &self.0.path().join("cache.sqlite3"),
            now + tracker.host_ahead.get(),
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
        let left = || limit.saturating_sub(tracker.requests.get() - before);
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
    // The tracker's time, one read of updates and three searches of 20 pull requests. The tracker finds a part of a
    // number too (#1 is in #10), so two searches find more than the 20 tickets one read takes.
    assert_eq!(store.run(&tracker, &prs, NOW), 2 + 3 + 5);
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
    // Stopped after the time, the updates and the first group of pull requests.
    tracker.fails_after.set(Some(5));
    let error = store.open(&tracker, NOW).review_comments(&prs).unwrap_err();
    assert!(error.contains("allowance used up"), "{error}");
    tracker.fails_after.set(None);
    assert_eq!(store.run(&tracker, &prs, NOW + 300), 10 - 5 + 1);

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
#[trace("FR-076-AC-30", "FR-071-AC-17")]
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

    // More updates than a run can page through: nothing is answered until a run has read all that
    // changed up to its own start, and the burst is not read again without end.
    tracker.burst("burst", 850, now + 400);
    let (spent, deferred) = store.limited(&tracker, &prs, now + 600, 8);
    assert_eq!((spent, deferred.len()), (8, 60));
    let mut at = now + 600;
    let mut runs = 0;
    while !store.limited(&tracker, &prs, at, 8).1.is_empty() {
        at += 1_800;
        runs += 1;
        assert!(runs < 6, "the burst is read again and again");
    }
    assert!(runs > 0);
}

#[test]
#[trace("FR-071-AC-15", "FR-076-AC-30")]
fn a_run_that_finishes_an_earlier_read_of_updates_also_reads_what_came_after_it() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let mut prs = vec![pull(1, NOW - 9 * DAY)];
    tracker.post("first", "t1", 1, NOW - 8 * DAY);
    store.run(&tracker, &prs, NOW);

    // The first page of three, and then no request is left.
    tracker.burst("burst", 250, NOW + 100);
    assert_eq!(store.limited(&tracker, &prs, NOW + 300, 1).1.len(), 1);

    // A reviewer posts on the pull request, and another one is opened and reviewed.
    tracker.post("findings", "t1", 1, NOW + 2_400);
    prs.push(pull(2, NOW + 2_500));
    tracker.post("other", "t2", 2, NOW + 2_600);

    // The rest of the old read alone is no answer.
    let (spent, deferred) = store.limited(&tracker, &prs, NOW + 3_000, 2);
    assert_eq!((spent, deferred.len()), (2, 2));
    // The run that also reads what came since answers with both new records.
    let found = store
        .open(&tracker, NOW + 3_300)
        .review_comments(&prs)
        .unwrap();
    assert!(found.deferred.is_empty());
    let has = |ticket: &str, id: &str| {
        found.comments[ticket]
            .iter()
            .any(|comment| comment.id.as_deref() == Some(id))
    };
    assert!(has("t1", "findings") && has("t2", "other"));

    // The same in one run that has the requests for both reads.
    tracker.burst("again", 250, NOW + 10_000);
    store.limited(&tracker, &prs, NOW + 10_100, 1);
    tracker.post("late", "t1", 1, NOW + 11_000);
    let from = tracker.requests.get();
    assert!(store.limited(&tracker, &prs, NOW + 11_100, 20).1.is_empty());
    assert!(
        !tracker.begins(from),
        "it goes on where the last run stopped"
    );
}

#[test]
#[trace("FR-071-AC-17")]
fn the_clock_of_the_host_hides_no_record() {
    const HOURS: i64 = 3_600;
    // How far the host is ahead when the evidence is created, and in the runs after that.
    for (created, later) in [(2, 2), (-2, -2), (2, 0), (-2, 0), (0, 2), (0, -2)] {
        let (tracker, store) = (Tracker::default(), Store::new());
        tracker.host_ahead.set(created * HOURS);
        // Reviewed while the evidence is created: just before, and just after.
        let mut prs = vec![pull(1, NOW - 9 * DAY), pull(2, NOW - 40)];
        tracker.post("first", "t1", 1, NOW - 8 * DAY);
        tracker.post("before", "t2", 2, NOW - 20);
        store.run(&tracker, &prs, NOW);
        tracker.post("after", "t1", 1, NOW + 1);
        store.run(&tracker, &prs, NOW + 2);

        tracker.host_ahead.set(later * HOURS);
        for at in [NOW + 300, NOW + 3 * HOURS, NOW + 3 * HOURS + 300] {
            // `run` compares with a full read: a later record on a known pull request, and one
            // on a pull request opened since the last run.
            let number = prs.len() as u64 + 1;
            tracker.post(&format!("again{number}"), "t1", 1, at - 60);
            prs.push(pull(number, at - 50));
            tracker.post(
                &format!("new{number}"),
                &format!("t{number}"),
                number,
                at - 40,
            );
            store.run(&tracker, &prs, at);
        }
    }
}

#[test]
#[trace("FR-071-AC-17")]
fn an_answer_without_the_trackers_time_is_no_start_for_a_read() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let prs = [pull(1, NOW - 9 * DAY)];
    tracker.post("first", "t1", 1, NOW - 8 * DAY);
    let deferred = |at: i64| store.limited(&tracker, &prs, at, 8).1.len();
    tracker.undated.set(true);
    assert_eq!(deferred(NOW), 1, "the evidence is not created");
    tracker.undated.set(false);
    assert_eq!(deferred(NOW + 300), 0);
    tracker.post("second", "t1", 1, NOW + 400);
    tracker.undated.set(true);
    assert_eq!(
        deferred(NOW + 600),
        1,
        "what is kept is not taken as current"
    );
    tracker.undated.set(false);
    assert_eq!(deferred(NOW + 5_000), 0);
}

#[test]
#[trace("FR-071-AC-15")]
fn a_kept_read_starts_again_after_six_hours_or_when_its_place_is_refused() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let prs = [pull(1, NOW - 9 * DAY)];
    tracker.post("first", "t1", 1, NOW - 8 * DAY);
    store.run(&tracker, &prs, NOW);
    tracker.burst("burst", 250, NOW + 100);
    let cut_short = |at: i64| {
        assert_eq!(store.limited(&tracker, &prs, at, 1).1.len(), 1);
        tracker.requests.get()
    };

    // A tracker that gives no answer does not cost the place.
    let mut from = cut_short(NOW + 300);
    tracker.fails_after.set(Some(from));
    let failed = store.open(&tracker, NOW + 600).review_comments(&prs);
    assert!(failed.unwrap_err().contains("allowance"));
    tracker.fails_after.set(None);
    from = cut_short(NOW + 900);
    assert!(!tracker.begins(from - 1));

    // One that refuses the place costs one run.
    tracker.refuses_a_place.set(true);
    let refused = store.open(&tracker, NOW + 1_200).review_comments(&prs);
    assert!(refused.unwrap_err().contains("unknown cursor"));
    from = cut_short(NOW + 1_500);
    assert!(tracker.begins(from - 1));

    // Just under six hours it goes on, at six hours it starts again.
    from = cut_short(NOW + 1_500 + RESUME_SECONDS - 1);
    assert!(!tracker.begins(from - 1));
    from = cut_short(NOW + 1_500 + RESUME_SECONDS);
    assert!(tracker.begins(from - 1));
    store.run(&tracker, &prs, NOW + 1_800 + RESUME_SECONDS);
}

#[test]
#[trace("FR-071-AC-15")]
fn an_old_record_edited_lately_is_kept_for_the_pull_request_it_now_names() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let mut prs = vec![pull(1, NOW - 9 * DAY)];
    tracker.post("first", "t1", 1, NOW - 8 * DAY);
    store.run(&tracker, &prs, NOW);
    // A record from long ago names pull request 2 from now on, which this program does not check.
    tracker.post("old", "t2", 2, NOW - 30 * DAY);
    tracker.comments.borrow_mut()[1].updated = NOW + 100;
    store.run(&tracker, &prs, NOW + 300);
    // Later updates move the start of the next read past the edit.
    tracker.post("next", "t1", 1, NOW + 3_000);
    store.run(&tracker, &prs, NOW + 3_100);
    // Pull request 2 is younger than the kept evidence, so it is not searched for.
    prs.push(pull(2, NOW + 50));
    let found = store
        .open(&tracker, NOW + 3_400)
        .review_comments(&prs)
        .unwrap();
    assert!(found.deferred.is_empty());
    assert_eq!(found.comments["t2"].len(), 1);
}

#[test]
#[trace("FR-076-AC-30")]
fn open_pull_requests_are_read_first_and_then_the_newest() {
    let (tracker, store) = (Tracker::default(), Store::new());
    // Numbers of three digits, so none is a part of another. The older half is still open.
    let mut prs = Vec::new();
    for number in 101..=180 {
        let mut pr = pull(number, NOW - 60 * DAY + number as i64);
        pr.merged_at = (number > 140).then_some(NOW - DAY);
        prs.push(pr);
        let ticket = format!("t{number}");
        tracker.post(&format!("c{number}"), &ticket, number, NOW - 20 * DAY);
    }
    let names = |numbers: std::ops::RangeInclusive<u64>| {
        numbers
            .map(|number| format!("example-repo#{number}"))
            .collect::<BTreeSet<_>>()
    };
    // The updates, and one search and one read of tickets for each group of twenty. The first run
    // also asks for the time.
    let first = store.limited(&tracker, &prs, NOW, 6).1;
    assert_eq!(first, &names(101..=120) | &names(141..=180));
    let second = store.limited(&tracker, &prs, NOW + 300, 5).1;
    assert_eq!(second, names(141..=180));
    let third = store.limited(&tracker, &prs, NOW + 600, 5).1;
    assert_eq!(third, names(141..=160));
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

/// A record posted at `at` on `ticket` for pull request `number`, at the tracker and as
/// `review post` hands it to the kept evidence.
fn posted(tracker: &Tracker, id: &str, ticket: &str, number: u64, at: i64) -> MarkerComment {
    tracker.post(id, ticket, number, at);
    let comments = tracker.comments.borrow();
    let comment = comments.last().unwrap();
    MarkerComment {
        id: Some(comment.id.clone()),
        created_at: Some(time_text(comment.created)),
        body: comment.body.clone(),
    }
}

/// The ids of the records the evidence at `store` holds.
fn held(store: &Store) -> Vec<String> {
    let connection = rusqlite::Connection::open(store.0.path().join("cache.sqlite3")).unwrap();
    let mut statement = connection
        .prepare("SELECT id FROM review_evidence_records ORDER BY id")
        .unwrap();
    let ids = statement.query_map([], |row| row.get(0)).unwrap();
    ids.collect::<Result<_, _>>().unwrap()
}

#[test]
#[trace("FR-066-AC-18", "FR-071-AC-15")]
fn a_posted_record_is_kept_at_once_and_costs_the_next_run_no_read_of_its_ticket() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let path = store.0.path().join("cache.sqlite3");
    let prs = [pull(1, NOW - 30 * DAY)];
    let first = posted(&tracker, "first", "t1", 1, NOW - 20 * DAY);
    // No run has begun the evidence, so nothing says what else it lacks: it stays absent.
    keep_posted(&path, "workspace", "t1", &[first]).unwrap();
    assert!(!path.exists());
    store.run(&tracker, &prs, NOW);
    assert_eq!(held(&store), ["first"]);

    let second = posted(&tracker, "second", "t1", 1, NOW + 60);
    keep_posted(&path, "workspace", "t1", std::slice::from_ref(&second)).unwrap();
    keep_posted(&path, "another-workspace", "t1", &[second]).unwrap();
    assert_eq!(held(&store), ["first", "second"]);
    // The run finds what a full read finds, for its one read of updates.
    assert_eq!(store.run(&tracker, &prs, NOW + 120), 1);
}

#[test]
#[trace("FR-066-AC-18")]
fn a_posted_record_never_stands_for_the_unread_records_of_its_ticket() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let path = store.0.path().join("cache.sqlite3");
    let known = [pull(1, NOW - 30 * DAY)];
    tracker.post("first", "t1", 1, NOW - 20 * DAY);
    // An old record of pull request 2, on a ticket no run has read.
    tracker.post("old", "t2", 2, NOW - 20 * DAY);
    store.run(&tracker, &known, NOW);
    let new = posted(&tracker, "new", "t2", 2, NOW + 60);
    keep_posted(&path, "workspace", "t2", &[new]).unwrap();

    // A run that has requests for the updates only gives no answer for it.
    let both = [known[0].clone(), pull(2, NOW - 30 * DAY)];
    let (_, deferred) = store.limited(&tracker, &both, NOW + 120, 1);
    assert_eq!(deferred, BTreeSet::from(["example-repo#2".to_owned()]));
    // The next one reads the ticket, so it holds the old record as well.
    store.run(&tracker, &both, NOW + 180);
    assert_eq!(held(&store), ["first", "new", "old"]);
}

#[test]
#[trace("FR-066-AC-18")]
fn a_record_the_evidence_already_read_is_not_replaced_by_the_posted_text() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let path = store.0.path().join("cache.sqlite3");
    let prs = [pull(1, NOW - 30 * DAY)];
    store.run(&tracker, &prs, NOW);
    let sent = posted(&tracker, "c1", "t1", 1, NOW + 60);
    {
        let mut comments = tracker.comments.borrow_mut();
        comments[0].body.push_str(" edited");
        comments[0].updated = NOW + 90;
    }
    store.run(&tracker, &prs, NOW + 120);
    keep_posted(&path, "workspace", "t1", &[sent]).unwrap();
    // Long after the edit, no read of updates would bring it back.
    store.run(&tracker, &prs, NOW + 3 * DAY);
}

#[test]
#[trace("FR-071-AC-15")]
fn refresh_claim_is_exclusive_and_stale_drop_cannot_release_a_successor() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let path = store.0.path().join("cache.sqlite3");
    let mut first = store.open(&tracker, NOW);
    let same = || Kept::open(&tracker, &|| usize::MAX, "workspace", &path, NOW);
    assert!(same().is_err());
    let other = Kept::open(&tracker, &|| usize::MAX, "other", &path, NOW).unwrap();
    assert!(other.connection.is_autocommit());
    first.claim.release(&first.connection).unwrap();
    let mut successor = same().unwrap();
    assert!(first.begin().is_err());
    assert_eq!(tracker.requests.get(), 0);
    assert!(first.mark_covered(&BTreeMap::new()).is_err());
    drop(first);
    assert!(same().is_err());
    assert!(successor.begin().unwrap());
    drop(successor);
    assert!(same().is_ok());
}

#[test]
#[trace("FR-071-AC-15")]
fn retention_never_moves_a_different_workspace_coverage_cut() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let mut first = store.open(&tracker, NOW);
    let path = store.0.path().join("cache.sqlite3");
    let mut other = Kept::open(&tracker, &|| usize::MAX, "other", &path, NOW).unwrap();
    assert!(other.begin().unwrap());
    first.now += UNUSED_SECONDS + DAY;
    first.forget_unused(&BTreeSet::new()).unwrap();
    let cut: i64 = other
        .connection
        .query_row(
            "SELECT covered_from FROM review_evidence WHERE namespace='other'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(cut, NOW);
}

#[test]
#[trace("FR-071-AC-15", "FR-066-AC-18")]
fn a_posted_positive_fences_the_prior_refresh_once() {
    let (tracker, store) = (Tracker::default(), Store::new());
    let path = store.0.path().join("cache.sqlite3");
    let mut stale = store.open(&tracker, NOW);
    assert!(stale.begin().unwrap());
    let comment = posted(&tracker, "first", "t1", 1, NOW + 60);
    keep_posted(&path, "workspace", "t1", std::slice::from_ref(&comment)).unwrap();
    assert!(stale.mark_covered(&BTreeMap::new()).is_err());
    let mut successor = store.open(&tracker, NOW + 60);
    keep_posted(&path, "workspace", "t1", &[comment]).unwrap();
    drop(stale);
    successor.mark_covered(&BTreeMap::new()).unwrap();
    assert_eq!(held(&store), ["first"]);
}
