// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow history` (FR-078) on a change whose records carry known times.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::MarkerComment;
use crate::fleet::github::{DraftChanges, Push};
use crate::flow::history::{HistoryArgs, observations};
use crate::flow::past::{PastReading, Records as Past, TicketPast, readings, ticket_pasts};

use WorkflowStateType::{Backlog, Completed, Started};

/// The states of [`pull_request_states`] after those of a finished and an escalated change.
fn states() -> Pack {
    let mut pack = pull_request_states();
    // The fixtures record one method; the replay rules are under test, not the required methods.
    pack.required_reviews.clear();
    let state = |state: &str, fact: &str, from: &str| StatePattern {
        state: state.into(),
        when: BTreeMap::from([(fact.to_owned(), json!(true))]),
        entered_from: vec![from.into()],
    };
    pack.states.splice(
        0..0,
        [
            state("Closed", "closed", "closed_at"),
            state("Sent", "merged", "merged_at"),
            state("Stuck", "escalated", "merged_at"),
        ],
    );
    pack
}

/// `pack` without rules, and an evaluator that is then never run.
fn unruled(mut pack: Pack) -> (Pack, Evaluator) {
    pack.rules.clear();
    let evaluator = Evaluator {
        path: "/nonexistent/fsl".into(),
        version: String::new(),
    };
    (pack, evaluator)
}

fn push(at: i64, head: char) -> Push {
    Push {
        at: DAY + at,
        head: head.to_string().repeat(40),
    }
}

/// Pull request 42 with ticket PROG-1. Seconds after [`DAY`]: 0 opened as a draft at head a, 60
/// review of a with findings, 90 push of b, 100 ready, 120 the findings are fixed in b, 400
/// merged, 500 ticket completed, 600 reopened, 700 completed again.
fn recorded() -> Past {
    let mut pr = pull_request(42);
    pr.head = "b".repeat(40);
    pr.merged_at = Some(DAY + 400);
    pr.draft_change = Some((true, DAY + 100));
    let mut own = ticket("PROG-1", &[]);
    own.state_type = Completed;
    own.completed_at = Some("2026-01-01T00:11:40Z".into());
    let comments = BTreeMap::from([("native-1".to_owned(), recorded_review(Some('b')))]);
    Past {
        evidence: evidence(pr, vec![own]),
        pushes: vec![source(vec![push(-30, 'a'), push(90, 'b')])],
        drafts: vec![DraftChanges {
            changes: vec![(true, DAY + 100)],
            complete: true,
        }],
        comments: source(comments),
        tickets: source(BTreeMap::from([(
            "PROG-1".to_owned(),
            TicketPast {
                created_at: DAY - 5000,
                states: vec![
                    (DAY - 4000, Backlog, Started),
                    (DAY + 500, Started, Completed),
                    (DAY + 600, Completed, Started),
                    (DAY + 700, Started, Completed),
                ],
                blocked_by: BTreeMap::new(),
            },
        )])),
    }
}

/// The readings of the one change from `since` seconds after [`DAY`].
fn past(pack: &Pack, records: &Past, since: i64) -> Vec<PastReading> {
    let mut changes = readings(pack, records, DAY + since);
    assert_eq!(changes.len(), 1);
    changes.remove(0)
}

/// The time after [`DAY`] and the state of each reading.
fn placed(readings: &[PastReading]) -> Vec<(i64, Option<&str>)> {
    readings
        .iter()
        .map(|reading| (reading.at - DAY, reading.subject.state.as_deref()))
        .collect()
}

#[test]
#[trace("FR-078-AC-1", "FR-078-AC-3", "FR-078-AC-4")]
fn a_change_with_known_times_replays_its_states_in_order() {
    let pack = states();
    let records = recorded();
    let all = past(&pack, &records, -1000);
    assert_eq!(
        placed(&all),
        [
            (0, Some("Draft")),
            (60, Some("Rework")),
            // The push moved the head off the review.
            (90, Some("Draft")),
            (100, Some("Asked")),
            // The fix round reached the head: other facts, same state.
            (120, Some("Asked")),
            (400, Some("Sent")),
            (500, Some("Closed")),
            (600, Some("Sent")),
            (700, Some("Closed")),
        ]
    );
    let at = |seconds: i64| {
        &all.iter()
            .find(|reading| reading.at == DAY + seconds)
            .unwrap()
            .subject
    };
    // The facts are those of the moment, not of now.
    assert_eq!(time(at(60), "observed_at"), Some(60));
    assert_eq!(time(at(60), "last_push_at"), Some(-30));
    assert_eq!(time(at(60), "findings_recorded_at"), Some(60));
    assert_eq!(time(at(60), "in_state_since"), Some(60));
    assert_eq!(time(at(60), "merged_at"), None);
    assert_eq!(time(at(90), "draft_at"), Some(0));
    assert_eq!(yes(at(90), "review_recorded"), Some(false));
    assert_eq!(time(at(120), "review_passed_at"), Some(120));
    assert_eq!(time(at(500), "closed_at"), Some(500));
    assert_eq!(time(at(600), "closed_at"), None);
    assert_eq!(time(at(700), "closed_at"), Some(700));

    // A window starts with the state the change had then.
    assert_eq!(
        placed(&past(&pack, &records, 450)),
        [
            (450, Some("Sent")),
            (500, Some("Closed")),
            (600, Some("Sent")),
            (700, Some("Closed")),
        ]
    );
}

#[test]
#[trace("FR-078-AC-1")]
fn the_last_reading_has_the_facts_a_check_observes_now() {
    let pack = states();
    let records = recorded();
    let last = past(&pack, &records, -1000).pop().unwrap().subject;
    let mut now = Evidence {
        checked_at: DAY + 700,
        ..recorded().evidence
    };
    now.reviews = reviews(Some('b'));
    now.pull_requests[0].last_push = source(DAY + 90);
    let mut now = one(&now);
    name_state(&pack, &mut now);
    let values = |subject: &Subject| {
        subject
            .facts
            .iter()
            .map(|(name, fact)| (name.clone(), fact.value))
            .collect::<Vec<_>>()
    };
    assert_eq!(last.state, now.state);
    assert_eq!(values(&last), values(&now));
}

/// [`recorded`] with its merge and its ticket's end undone, so a state rests on the open facts.
fn open() -> Past {
    let mut records = recorded();
    records.evidence.pull_requests[0].pr.merged_at = None;
    let snapshot = records.evidence.snapshot.as_mut().unwrap();
    snapshot.issues[0].state_type = Started;
    let tickets = records.tickets.value.as_mut().unwrap();
    tickets.get_mut("PROG-1").unwrap().states.truncate(1);
    records
}

#[test]
#[trace("FR-078-AC-2")]
fn a_moment_its_records_do_not_decide_has_no_state_and_says_why() {
    let pack = states();
    let mut records = open();
    records.evidence.escalations = source(vec![escalation("PROG-1", true)]);
    let all = past(&pack, &records, 0);
    assert_eq!(
        placed(&all),
        [
            (0, Some("Draft")),
            (60, Some("Rework")),
            (90, Some("Draft")),
            (100, Some("Asked")),
            (120, Some("Asked")),
            (200, Some("Stuck")),
        ]
    );
    // When it was resolved is not recorded, so after it was filed the state is not known until
    // the merge, which comes before it in the pack, decides.
    records.pushes[0]
        .value
        .as_mut()
        .unwrap()
        .push(push(300, 'c'));
    records.evidence.pull_requests[0].pr.head = "c".repeat(40);
    records.evidence.pull_requests[0].pr.merged_at = Some(DAY + 400);
    let (pack, evaluator) = unruled(pack);
    let lines = observations(&pack, &evaluator, readings(&pack, &records, DAY + 200)).unwrap();
    let lines = lines
        .iter()
        .map(|line| serde_json::to_value(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        lines
            .iter()
            .map(|line| (line["at"].as_str().unwrap(), &line["state"]))
            .collect::<Vec<_>>(),
        [
            ("2026-01-01T00:03:20Z", &json!("Stuck")),
            ("2026-01-01T00:05:00Z", &Value::Null),
            ("2026-01-01T00:06:40Z", &json!("Sent")),
        ]
    );
    let reason = lines[1]["state_reason"].as_str().unwrap();
    assert!(
        reason.contains("escalated: ") && reason.contains("e1 was resolved"),
        "{reason}"
    );
    assert!(lines[1]["facts"].get("escalated").is_none());
    assert!(lines[2].get("state_reason").is_none());

    // GitHub keeps no past conflict, and the relay no past lane scope.
    for (fact, reason) in [
        ("conflicting", "earlier conflicts"),
        ("assigned", "not kept"),
    ] {
        assert!(all[0].subject.missing[fact].contains(reason), "{fact}");
        assert!(!all[0].subject.facts.contains_key(fact), "{fact}");
    }
}

#[test]
#[trace("FR-078-AC-2", "FR-078-AC-3")]
fn the_time_before_the_earliest_record_read_is_not_known() {
    let pack = states();
    let mut records = open();
    records.pushes[0].value.as_mut().unwrap().remove(0);
    let first = &past(&pack, &records, 0)[0].subject;
    assert_eq!(first.state, None);
    for fact in ["last_push_at", "review_recorded", "findings_recorded_at"] {
        assert!(
            first.missing[fact].contains("does not reach back"),
            "{fact}"
        );
    }

    let mut records = open();
    records.drafts[0].complete = false;
    let all = past(&pack, &records, 0);
    assert_eq!(
        placed(&all),
        [
            (0, None),
            // Open findings come first in the pack, whatever the draft state was.
            (60, Some("Rework")),
            (90, None),
            (100, Some("Asked")),
            (120, Some("Asked")),
        ]
    );
    assert!(all[0].subject.missing["draft"].contains("draft state before"));
}

#[test]
#[trace("FR-078-AC-4")]
fn a_blocked_by_relation_counts_from_its_creation_to_the_end_of_the_blocking_ticket() {
    let pack = states();
    let mut records = open();
    let snapshot = records.evidence.snapshot.as_mut().unwrap();
    snapshot.issues[0].blocked_by = vec![IssueId("PROG-2".into())];
    let mut blocker = ticket("PROG-2", &[]);
    blocker.state_type = WorkflowStateType::Canceled;
    snapshot.issues.push(blocker);
    let tickets = records.tickets.value.as_mut().unwrap();
    tickets.get_mut("PROG-1").unwrap().blocked_by = BTreeMap::from([("PROG-2".into(), DAY + 200)]);
    tickets.insert(
        "PROG-2".into(),
        TicketPast {
            created_at: DAY + 10,
            states: vec![(DAY + 300, Started, WorkflowStateType::Canceled)],
            blocked_by: BTreeMap::new(),
        },
    );
    let all = past(&pack, &records, 110);
    assert_eq!(
        placed(&all),
        [
            (110, Some("Asked")),
            (120, Some("Asked")),
            (200, Some("Held")),
            (300, Some("Asked")),
        ]
    );
    // The end of the wait starts the state again, as in a check.
    assert_eq!(time(&all[3].subject, "in_state_since"), Some(300));

    // A blocking ticket Linear has no history of is not taken for finished or open.
    records.tickets.value.as_mut().unwrap().remove("PROG-2");
    let last = past(&pack, &records, 250).remove(0).subject;
    assert_eq!(last.state, None);
    assert!(last.missing["blocked"].contains("was not read"));

    // Before its ticket was created the change had none.
    let tickets = records.tickets.value.as_mut().unwrap();
    tickets.get_mut("PROG-1").unwrap().created_at = DAY + 150;
    let first = &past(&pack, &records, 0)[0].subject;
    assert!(first.missing["closed"].contains("no ticket"));
}

#[test]
#[trace("FR-078-AC-8")]
fn an_unread_source_leaves_the_state_unknown_until_another_decides_it() {
    let pack = states();
    let mut records = recorded();
    records.tickets.value = Err("linear down".into());
    let all = past(&pack, &records, 0);
    assert!(all.iter().all(|reading| reading.subject.state.is_none()));
    assert!(all[0].subject.missing["closed"].contains("linear down"));

    let mut records = recorded();
    records.pushes[0].value = Err("activity down".into());
    records.comments.value = Err("comments down".into());
    let all = past(&pack, &records, 0);
    assert_eq!(
        placed(&all),
        [
            (0, None),
            (100, None),
            (400, Some("Sent")),
            (500, Some("Closed")),
            (600, Some("Sent")),
            (700, Some("Closed")),
        ]
    );
    let missing = &all[0].subject.missing;
    assert!(missing["last_push_at"].contains("activity down"));
    assert!(missing["review_recorded"].contains("activity down"));
    // After the merge the head is known without the pushes.
    let missing = &all[2].subject.missing;
    assert!(missing["review_recorded"].contains("comments down"));
}

#[test]
#[trace("FR-078-AC-6")]
fn the_same_records_give_the_same_lines_ordered_by_time_and_change() {
    let (pack, evaluator) = unruled(states());
    let both = |reversed: bool| {
        let (mut first, mut second) = (recorded(), recorded());
        second.evidence.pull_requests[0].pr.number = 7;
        if reversed {
            std::mem::swap(&mut first, &mut second);
        }
        first
            .evidence
            .pull_requests
            .append(&mut second.evidence.pull_requests);
        first.pushes.append(&mut second.pushes);
        first.drafts.append(&mut second.drafts);
        let lines = observations(&pack, &evaluator, readings(&pack, &first, DAY)).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("log.jsonl");
        log::create(&path, &lines).unwrap();
        std::fs::read_to_string(path).unwrap()
    };
    let text = both(false);
    assert_eq!(text, both(false));
    assert_eq!(text, both(true));
    let order = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|line| {
            let number = line["item"].as_str().unwrap().rsplit_once('#').unwrap().1;
            (
                line["at"].as_str().unwrap().to_owned(),
                number.parse::<u64>().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    assert!(order.is_sorted(), "{order:?}");
    assert_eq!(
        order
            .iter()
            .map(|(_, number)| number)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([&7, &42])
    );
}

#[test]
#[trace("FR-078-AC-5")]
fn a_past_line_lists_the_rules_the_moment_breaks_and_none_it_cannot_decide() {
    let Some(evaluator) = fsl("past findings") else {
        return;
    };
    let mut records = recorded();
    // A second push after the scan bound of 600 seconds, on a pull request still open then.
    records.evidence.pull_requests[0].pr.merged_at = Some(DAY + 900);
    records.pushes[0] = source(vec![push(0, 'b')]);
    let lines = observations(&example(), &evaluator, readings(&example(), &records, DAY)).unwrap();
    let findings = |at: &str| {
        let line = lines.iter().find(|line| line.at == at).unwrap();
        let rules = line.findings.iter().map(|finding| finding.rule.as_str());
        rules.collect::<Vec<_>>()
    };
    // The weight is never supplied, and no line says that it could not be told.
    assert!(findings("2026-01-01T00:10:00Z").is_empty());
    assert_eq!(findings("2026-01-01T00:11:40Z"), ["ScannedWithinBound"]);
    assert!(findings("2026-01-01T00:15:00Z").is_empty());
}

#[test]
#[trace("FR-078-AC-7")]
fn an_existing_log_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("log.jsonl");
    std::fs::write(&path, "kept\n").unwrap();
    let args = HistoryArgs {
        program: "none".into(),
        since: 60,
        log: path.clone(),
        // Not reached: the log is looked at before the pack is loaded.
        pack: PackArgs {
            dir: PackDir {
                pack: Some("/nonexistent/pack".into()),
            },
            fsl: "/nonexistent/fsl".into(),
        },
    };
    let error = crate::flow::history::run(&args, false).unwrap_err();
    assert_eq!((error.code, error.code.exit()), (FlowCode::Log, 4));
    assert_eq!(log::create(&path, &[]).unwrap_err().code, FlowCode::Log);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "kept\n");
}

#[test]
#[trace("FR-078-AC-6")]
fn the_window_can_be_given_in_days() {
    let since = |text: &str| {
        Cli::try_parse_from([
            "flow",
            "history",
            "--program",
            "P",
            "--since",
            text,
            "--log",
            "l",
        ])
        .map(|cli| match cli.command {
            Command::History(args) => args.since,
            _ => panic!("not a history"),
        })
    };
    assert_eq!(since("7d").unwrap(), 7 * 86_400);
    assert_eq!(since("36h").unwrap(), 36 * 3600);
    for wrong in ["0d", "d", "7", "7w"] {
        assert!(since(wrong).is_err(), "{wrong}");
    }
}

#[test]
#[trace("FR-078-AC-4")]
fn a_ticket_history_is_read_to_its_last_page() {
    let event = |at: &str, from: &str, to: &str| json!({ "createdAt": at, "fromState": { "type": from }, "toState": { "type": to } });
    let page = |nodes: Value, next: Option<&str>| json!({ "nodes": nodes, "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next } });
    let ticket = |history: Value, relations: Value| json!({ "id": "n1", "createdAt": "2026-01-01T00:00:00Z", "history": history, "inverseRelations": relations });
    let relation = |kind: &str, by: &str| json!({ "createdAt": "2026-01-01T00:02:00Z", "type": kind, "issue": { "id": by } });
    let linear = Canned {
        responses: RefCell::new(vec![
            json!({ "issues": { "nodes": [ticket(
                page(
                    json!([
                        event("2026-01-01T00:09:00Z", "started", "completed"),
                        { "createdAt": "2026-01-01T00:08:00Z", "fromState": null, "toState": null },
                        event("2026-01-01T00:07:00Z", "started", "started"),
                    ]),
                    Some("h1"),
                ),
                page(json!([relation("blocks", "n2"), relation("related", "n3")]), None),
            )] } }),
            json!({ "issue": ticket(
                page(json!([event("2026-01-01T00:05:00Z", "backlog", "started")]), None),
                page(json!([]), None),
            ) }),
        ]),
        calls: RefCell::default(),
    };
    let pasts = ticket_pasts(&linear, &BTreeSet::from(["n1".to_owned()])).unwrap();
    assert_eq!(
        pasts["n1"],
        TicketPast {
            created_at: DAY,
            states: vec![
                (DAY + 300, Backlog, Started),
                (DAY + 540, Started, Completed),
            ],
            blocked_by: BTreeMap::from([("n2".to_owned(), DAY + 120)]),
        }
    );
    let calls = linear.calls.borrow();
    assert_eq!(calls[0]["filter"]["id"]["in"], json!(["n1"]));
    assert_eq!(calls[1]["history"], "h1");
    drop(calls);
    let error = ticket_pasts(&linear, &BTreeSet::from(["n1".to_owned()])).unwrap_err();
    assert!(error.contains("no more responses"), "{error}");
}

#[test]
#[trace("FR-078-AC-3")]
fn a_review_comment_counts_from_the_time_it_was_posted() {
    let pack = states();
    let mut records = open();
    // A record that cannot be read blocks the review facts only from its time on.
    let comments = records.comments.value.as_mut().unwrap();
    let mut broken: MarkerComment = comments["native-1"][0].clone();
    broken.id = Some("broken".into());
    broken.body = broken
        .body
        .replace("clean:", "cleaned:")
        .replace("SR-001", "SR-002");
    broken.created_at = Some("2026-01-01T00:04:00Z".into());
    comments.get_mut("native-1").unwrap().push(broken);
    let all = past(&pack, &records, 0);
    assert_eq!(placed(&all[4..]), [(120, Some("Asked")), (240, None)]);
}

#[test]
#[trace("FR-078-AC-8")]
fn a_source_that_was_not_read_is_listed_in_the_report_and_the_run_is_not_clean() {
    use crate::flow::Unavailable;
    use crate::flow::history::HistoryReport;
    let (pack, evaluator) = unruled(states());
    let report = |unavailable: Vec<Unavailable>| HistoryReport {
        format: "flow-history/1",
        program: "PROG".into(),
        from: "from".into(),
        to: "to".into(),
        repositories: vec!["example-org/example-repo".into()],
        pack: (&pack).into(),
        evaluator: evaluator.clone(),
        log: "log.jsonl".into(),
        changes: 1,
        readings: 1,
        span: None,
        states: BTreeMap::new(),
        unknown: BTreeMap::new(),
        broken: BTreeMap::new(),
        unavailable,
    };
    let whole = report(vec![]);
    assert!(whole.clean());
    let partial = report(vec![Unavailable {
        source: "linear tickets".into(),
        reason: "linear down".into(),
    }]);
    assert!(!partial.clean());
    let text = partial.render_text();
    assert!(
        text.contains("linear tickets") && text.contains("linear down"),
        "{text}"
    );
}
