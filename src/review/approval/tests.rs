// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
};

use clap::{CommandFactory, Parser};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    review::{Code, Command, Env, ReviewError, run_with},
    tracker::{GraphQl, LinearTracker, Tracker},
};

const NOW: &str = "2026-01-02T00:00:00.000Z";
const SECRET: &str = "lin_api_DO_NOT_PRINT";

#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Answers each request with the next reply and keeps what was asked.
struct Linear {
    replies: RefCell<VecDeque<Value>>,
    asked: RefCell<Vec<(String, Value)>>,
    /// Each reading of the clock, the last one repeated.
    clock: Vec<&'static str>,
    credential: bool,
    ticks: Cell<usize>,
}

impl Linear {
    fn new(replies: impl IntoIterator<Item = Value>) -> Self {
        Self {
            replies: RefCell::new(replies.into_iter().collect()),
            asked: RefCell::default(),
            clock: vec![NOW],
            credential: true,
            ticks: Cell::new(0),
        }
    }
}

impl GraphQl for &Linear {
    fn call(&self, query: &str, variables: Value) -> Result<Value, String> {
        self.asked.borrow_mut().push((query.to_owned(), variables));
        self.replies
            .borrow_mut()
            .pop_front()
            .ok_or_else(|| format!("HTTP 502 for {SECRET}: {{\"title\":\"Issue title\"}}"))
    }
}

/// Runs the command line and returns its exit status, standard output and standard error.
fn run(linear: &Linear, args: &[&str]) -> (u8, Value, String) {
    let tracker = || -> Result<Box<dyn Tracker + '_>, ReviewError> {
        if linear.credential {
            Ok(Box::new(LinearTracker(linear)))
        } else {
            Err(ReviewError::new(Code::Tracker, "no credential"))
        }
    };
    let clock = || {
        let tick = linear.ticks.replace(linear.ticks.get() + 1);
        linear.clock[tick.min(linear.clock.len() - 1)]
            .parse()
            .unwrap()
    };
    let env = Env {
        tracker: &tracker,
        keep: &|_, _| panic!("no evidence"),
        diff: &|_| panic!("no diff"),
        records: &|_, _| panic!("no records"),
        programs: &|| panic!("no programs"),
        gate: &|_, _| panic!("no gate"),
        clock: &clock,
    };
    let cli = Cli::try_parse_from(["review", "approval"].iter().chain(args)).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_with(cli.command, &env, &mut out, &mut err);
    (
        code,
        serde_json::from_slice(&out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

const PINS: [&str; 10] = [
    "--workspace-id",
    "workspace-1",
    "--issue-id",
    "issue-1",
    "--state-id",
    "approved",
    "--event-id",
    "event-3",
    "--actor-id",
    "person-1",
];

fn pinned<'a>(rest: &[&'a str]) -> Vec<&'a str> {
    PINS.iter().chain(rest).copied().collect()
}

fn day() -> Vec<&'static str> {
    pinned(&["--max-age-seconds", "86400"])
}

/// An event of `issue-1` by `person-1`.
fn event(id: &str, at: &str, from: Option<&str>, to: Option<&str>) -> Value {
    json!({
        "id": id, "createdAt": at, "fromStateId": from, "toStateId": to,
        "actorId": "person-1", "autoClosed": null, "issue": {"id": "issue-1"},
        "fromTeamId": null, "toTeamId": null, "issueImport": null,
        "actor": {"id": "person-1", "active": true, "app": false}, "botActor": null
    })
}

/// The approval `event-3` with what came before it, newest first.
fn history() -> Vec<Value> {
    vec![
        event("event-4", "2026-01-01T12:30:00.000Z", None, None),
        event(
            "event-3",
            "2026-01-01T12:00:00.250Z",
            Some("review"),
            Some("approved"),
        ),
        event("event-2", "2026-01-01T11:00:00.000Z", None, None),
        event(
            "event-1",
            "2026-01-01T10:00:00.000Z",
            Some("todo"),
            Some("review"),
        ),
    ]
}

fn page(nodes: &[Value], state: &str, next: Option<&str>) -> Value {
    json!({
        "organization": {"id": "workspace-1"},
        "issue": {
            "id": "issue-1", "identifier": "EX-7", "updatedAt": "2026-01-01T12:30:00.000Z",
            "archivedAt": null, "trashed": null, "state": {"id": state},
            "history": {"nodes": nodes, "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next}}
        }
    })
}

/// The history on one page, read twice.
fn whole(nodes: &[Value], state: &str) -> Linear {
    let page = page(nodes, state, None);
    Linear::new([page.clone(), page])
}

/// The history on two pages, then the first page again.
fn paged() -> [Value; 3] {
    let nodes = history();
    let first = page(&nodes[..2], "approved", Some("cursor-1"));
    [first.clone(), page(&nodes[2..], "approved", None), first]
}

#[track_caller]
fn refused(linear: &Linear, args: &[&str], reason: &str, exit: u8) {
    let (code, json, err) = run(linear, args);
    assert_eq!(json["error"], reason, "{json}");
    assert_eq!(code, exit);
    assert_eq!(json.as_object().unwrap().len(), 2, "{json}");
    assert_eq!(err.trim_end(), json["message"].as_str().unwrap());
}

/// Refuses the one-page history that `change` makes of the approval.
#[track_caller]
fn refused_after(change: impl FnOnce(&mut Vec<Value>), state: &str, reason: &str) {
    let mut nodes = history();
    change(&mut nodes);
    refused(&whole(&nodes, state), &day(), reason, 1);
}

fn sha256(text: &str) -> String {
    format!("{:x}", Sha256::digest(text))
}

#[test]
#[trace("FR-096-AC-1")]
fn an_approval_that_holds_gives_the_pinned_ids_and_digests_that_can_be_recomputed() {
    let linear = Linear::new(paged());
    let (code, mut json, err) = run(
        &linear,
        &pinned(&[
            "--max-age-seconds",
            "86400",
            "--expires-at",
            "2026-01-03T01:00:00+01:00",
        ]),
    );
    assert_eq!((code, err.as_str()), (0, ""));
    let digest = json.as_object_mut().unwrap().remove("digest").unwrap();
    let events = concat!(
        r#"[{"actor_id":"person-1","at":"2026-01-01T12:30:00.000Z","from_state_id":null,"id":"event-4","to_state_id":null},"#,
        r#"{"actor_id":"person-1","at":"2026-01-01T12:00:00.250Z","from_state_id":"review","id":"event-3","to_state_id":"approved"},"#,
        r#"{"actor_id":"person-1","at":"2026-01-01T11:00:00.000Z","from_state_id":null,"id":"event-2","to_state_id":null},"#,
        r#"{"actor_id":"person-1","at":"2026-01-01T10:00:00.000Z","from_state_id":"todo","id":"event-1","to_state_id":"review"}]"#,
    );
    let evidence = format!(
        concat!(
            r#"{{"actor_id":"person-1","event_at":"2026-01-01T12:00:00.250Z","event_id":"event-3","events_read":4,"#,
            r#""expires_at":"2026-01-02T12:00:00.250Z","format":"linear-approval/1","history_digest":"{}","#,
            r#""issue_id":"issue-1","read_at":"2026-01-02T00:00:00.000Z","state_id":"approved","ticket":"EX-7","#,
            r#""workspace_id":"workspace-1"}}"#
        ),
        sha256(events)
    );
    assert_eq!(json, serde_json::from_str::<Value>(&evidence).unwrap());
    assert_eq!(digest, sha256(&evidence));

    let (_, again, _) = run(&whole(&history(), "approved"), &day());
    assert_eq!(again["history_digest"], json["history_digest"]);
    let mut other = history();
    other[2]["actorId"] = json!("person-2");
    let (code, changed, _) = run(&whole(&other, "approved"), &day());
    assert_eq!(code, 0);
    assert_ne!(changed["history_digest"], json["history_digest"]);
    assert_ne!(changed["digest"], digest);
}

#[test]
#[trace("FR-096-AC-2", "FR-096-AC-7")]
fn every_page_is_read_in_turn_and_the_first_again_with_queries_only() {
    let linear = Linear::new(paged());
    assert_eq!(run(&linear, &day()).0, 0);
    let asked = linear.asked.borrow();
    let variables: Vec<&Value> = asked.iter().map(|(_, variables)| variables).collect();
    assert_eq!(
        variables,
        [
            &json!({"id": "issue-1", "after": null}),
            &json!({"id": "issue-1", "after": "cursor-1"}),
            &json!({"id": "issue-1", "after": null}),
        ]
    );
    for (query, _) in asked.iter() {
        assert!(query.trim_start().starts_with("query "), "{query}");
        for text in [
            "includeArchived: true",
            "archivedAt trashed",
            "autoClosed",
            "fromTeamId toTeamId issueImport { id }",
            "actor { id active app } botActor",
        ] {
            assert!(query.contains(text), "{text}");
        }
        let query = query.to_ascii_lowercase();
        for text in [
            "mutation",
            "name",
            "email",
            "title",
            "description",
            "body",
            "url",
        ] {
            assert!(!query.contains(text), "{text}");
        }
    }
}

#[test]
#[trace("FR-096-AC-2")]
fn an_incomplete_history_is_refused() {
    let [first, last, _] = paged();
    let nodes = history();
    // Each request fails in turn.
    for answered in [
        vec![],
        vec![first.clone()],
        vec![first.clone(), last.clone()],
    ] {
        refused(&Linear::new(answered), &day(), "read_failed", 4);
    }
    for answer in [
        json!({"organization": {"id": "workspace-1"}, "issue": null}),
        json!({"organization": null, "issue": first["issue"]}),
    ] {
        refused(&Linear::new([answer]), &day(), "read_failed", 4);
    }
    let mut unreadable = nodes.clone();
    unreadable[2]["createdAt"] = json!("yesterday");
    refused(&whole(&unreadable, "approved"), &day(), "read_failed", 4);
    // An event whose account has no id cannot be compared with its actor.
    let mut no_id = nodes.clone();
    no_id[1]["actor"].as_object_mut().unwrap().remove("id");
    refused(&whole(&no_id, "approved"), &day(), "read_failed", 4);

    let mut no_cursor = first.clone();
    no_cursor["issue"]["history"]["pageInfo"]["endCursor"] = Value::Null;
    let repeated = page(&nodes[2..], "approved", Some("cursor-1"));
    let empty = page(&[], "approved", Some("cursor-2"));
    for answered in [
        vec![no_cursor],
        vec![first.clone(), repeated],
        vec![first, empty],
    ] {
        let linear = Linear::new(answered);
        refused(&linear, &day(), "history_truncated", 4);
        assert!(linear.replies.borrow().is_empty());
    }
}

#[test]
#[trace("FR-096-AC-2")]
fn an_answer_that_leaves_out_a_field_is_not_read_as_a_field_without_a_value() {
    for field in [
        "autoClosed",
        "botActor",
        "actor",
        "actorId",
        "fromStateId",
        "toStateId",
        "fromTeamId",
        "toTeamId",
        "issueImport",
    ] {
        // Also on an event that is not the pinned one.
        for node in [1, 2] {
            let mut nodes = history();
            nodes[node].as_object_mut().unwrap().remove(field).unwrap();
            refused(&whole(&nodes, "approved"), &day(), "read_failed", 4);
        }
    }
    for field in ["archivedAt", "trashed"] {
        let mut page = page(&history(), "approved", None);
        let issue = page["issue"].as_object_mut().unwrap();
        issue.remove(field).unwrap();
        refused(&Linear::new([page.clone(), page]), &day(), "read_failed", 4);
    }
}

#[test]
#[trace("FR-096-AC-2")]
fn a_history_over_the_page_limit_is_refused_and_one_at_the_limit_is_read() {
    let pages = |count: usize| {
        let mut pages: Vec<Value> = (1..count)
            .map(|number| {
                let quiet = event(
                    &format!("quiet-{number}"),
                    "2026-01-01T13:00:00.000Z",
                    None,
                    None,
                );
                page(&[quiet], "approved", Some(&format!("cursor-{number}")))
            })
            .collect();
        pages.push(page(&history(), "approved", None));
        pages.push(pages[0].clone());
        Linear::new(pages)
    };
    let (code, json, _) = run(&pages(50), &day());
    assert_eq!((code, &json["events_read"]), (0, &json!(53)));
    let over = pages(51);
    refused(&over, &day(), "history_truncated", 4);
    assert_eq!(over.asked.borrow().len(), 50);
}

#[test]
#[trace("FR-096-AC-2")]
fn a_change_between_requests_is_refused() {
    for request in [1, 2] {
        for (field, value) in [
            ("/organization/id", "workspace-2"),
            ("/issue/id", "issue-2"),
            ("/issue/identifier", "EX-8"),
            ("/issue/updatedAt", "2026-01-01T12:31:00.000Z"),
            ("/issue/state/id", "review"),
            ("/issue/archivedAt", "2026-01-01T12:31:00.000Z"),
        ] {
            let mut answers = paged();
            *answers[request].pointer_mut(field).unwrap() = json!(value);
            refused(&Linear::new(answers), &day(), "changed_during_read", 4);
        }
        let mut answers = paged();
        answers[request]["issue"]["trashed"] = json!(true);
        refused(&Linear::new(answers), &day(), "changed_during_read", 4);
    }
    // The issue moved out and back, and only its newest events show it.
    let mut answers = paged();
    answers[2]["issue"]["history"]["nodes"]
        .as_array_mut()
        .unwrap()
        .insert(0, event("event-5", NOW, None, None));
    refused(&Linear::new(answers), &day(), "changed_during_read", 4);
}

#[test]
#[trace("FR-096-AC-3")]
fn another_workspace_issue_or_events_that_do_not_fit_are_refused() {
    let mut elsewhere = page(&history(), "approved", None);
    elsewhere["organization"]["id"] = json!("workspace-2");
    refused(
        &Linear::new([elsewhere.clone(), elsewhere]),
        &day(),
        "wrong_workspace",
        1,
    );
    let mut other = page(&history(), "approved", None);
    other["issue"]["id"] = json!("issue-2");
    refused(
        &Linear::new([other.clone(), other]),
        &day(),
        "wrong_issue",
        1,
    );
    // The issue's key is not its id.
    let mut by_key = day();
    by_key[3] = "EX-7";
    refused(&whole(&history(), "approved"), &by_key, "wrong_issue", 1);

    refused_after(
        |nodes| nodes[1]["issue"]["id"] = json!("issue-2"),
        "approved",
        "wrong_issue",
    );
    refused_after(
        |nodes| nodes.insert(2, nodes[1].clone()),
        "approved",
        "event_repeated",
    );
    refused_after(|nodes| nodes.swap(1, 2), "approved", "event_out_of_order");
    refused_after(
        |nodes| nodes[1]["id"] = json!("event-9"),
        "approved",
        "event_missing",
    );
    refused_after(|nodes| nodes.clear(), "approved", "event_missing");
}

#[test]
#[trace("FR-096-AC-3")]
fn an_archived_or_trashed_issue_is_refused() {
    let read = |archived: Value, trashed: Value| {
        let mut page = page(&history(), "approved", None);
        page["issue"]["archivedAt"] = archived;
        page["issue"]["trashed"] = trashed;
        Linear::new([page.clone(), page])
    };
    let at = json!("2026-01-01T12:20:00.000Z");
    refused(&read(at.clone(), Value::Null), &day(), "archived", 1);
    refused(&read(at, json!(true)), &day(), "trashed", 1);
    refused(&read(Value::Null, json!(true)), &day(), "trashed", 1);
    assert_eq!(run(&read(Value::Null, json!(false)), &day()).0, 0);
}

#[test]
#[trace("FR-096-AC-3")]
fn order_is_judged_on_fractions_of_a_second() {
    let at = |newer: &str, older: &str| {
        let mut nodes = history();
        nodes[1]["createdAt"] = json!(newer);
        nodes[3]["createdAt"] = json!(older);
        nodes.remove(2);
        whole(&nodes, "approved")
    };
    let (early, late) = ("2026-01-01T12:00:00.250Z", "2026-01-01T12:00:00.251Z");
    assert_eq!(run(&at(late, early), &day()).0, 0);
    // Two moves at one time have no order.
    for linear in [at(early, late), at(early, early)] {
        refused(&linear, &day(), "event_out_of_order", 1);
    }
    refused_after(
        |nodes| nodes[0]["createdAt"] = json!("2026-01-02T00:00:00.001Z"),
        "approved",
        "event_out_of_order",
    );
}

#[test]
#[trace("FR-096-AC-3")]
fn a_gap_in_the_moves_is_refused() {
    refused_after(
        |nodes| nodes[3]["toStateId"] = json!("building"),
        "approved",
        "history_broken",
    );
    refused_after(
        |nodes| {
            nodes[1]["fromStateId"] = Value::Null;
            nodes[3]["toStateId"] = Value::Null;
        },
        "approved",
        "history_broken",
    );
    // The current state was entered by a move that the history lacks.
    refused_after(|_| {}, "released", "history_broken");
}

#[test]
#[trace("FR-096-AC-4")]
fn another_state_or_another_actor_is_refused() {
    refused_after(
        |nodes| nodes[1]["toStateId"] = json!("approved-too"),
        "approved-too",
        "wrong_state",
    );
    refused_after(
        |nodes| {
            nodes[1]["fromStateId"] = json!("approved");
            nodes[3]["toStateId"] = json!("approved");
        },
        "approved",
        "wrong_state",
    );
    // The first move names no state that was left, and the pinned event is no move.
    refused_after(
        |nodes| {
            nodes.truncate(2);
            nodes[1]["fromStateId"] = Value::Null;
        },
        "approved",
        "wrong_state",
    );
    let mut comment = day();
    comment[7] = "event-2";
    refused(&whole(&history(), "approved"), &comment, "wrong_state", 1);

    // A name in the answer changes nothing.
    refused_after(
        |nodes| {
            nodes[1]["actorId"] = json!("person-2");
            nodes[1]["actor"]["name"] = json!("person-1");
        },
        "approved",
        "wrong_actor",
    );
}

#[test]
#[trace("FR-096-AC-4")]
fn an_event_that_no_active_person_made_is_refused() {
    for (field, value) in [
        ("botActor", json!({"type": "integration"})),
        ("autoClosed", json!(true)),
        (
            "actor",
            json!({"id": "person-1", "active": true, "app": true}),
        ),
        ("actorId", Value::Null),
    ] {
        refused_after(|nodes| nodes[1][field] = value, "approved", "not_a_person");
    }
    for actor in [
        json!({"id": "person-1", "active": false, "app": false}),
        Value::Null,
    ] {
        refused_after(
            |nodes| nodes[1]["actor"] = actor,
            "approved",
            "actor_inactive",
        );
    }
    // The account is active, but it is not the one the event names.
    refused_after(
        |nodes| nodes[1]["actor"]["id"] = json!("person-2"),
        "approved",
        "actor_mismatch",
    );
}

#[test]
#[trace("FR-096-AC-4")]
fn a_move_that_came_with_a_team_transfer_or_an_import_is_refused() {
    for (field, value, reason) in [
        ("fromTeamId", json!("team-1"), "team_moved"),
        ("toTeamId", json!("team-2"), "team_moved"),
        ("issueImport", json!({"id": "import-1"}), "imported"),
    ] {
        refused_after(|nodes| nodes[1][field] = value.clone(), "approved", reason);
        // On an earlier event it says nothing about the approval.
        let mut nodes = history();
        nodes[3][field] = value;
        assert_eq!(run(&whole(&nodes, "approved"), &day()).0, 0);
    }
}

#[test]
#[trace("FR-096-AC-5")]
fn a_later_move_out_is_refused_even_when_the_issue_came_back() {
    let out = event(
        "event-5",
        "2026-01-01T13:00:00.000Z",
        Some("approved"),
        Some("review"),
    );
    let back = event(
        "event-6",
        "2026-01-01T14:00:00.000Z",
        Some("review"),
        Some("approved"),
    );
    refused_after(|nodes| nodes.insert(0, out.clone()), "review", "moved_out");
    refused_after(
        |nodes| drop(nodes.splice(0..0, [back, out.clone()])),
        "approved",
        "moved_out",
    );
}

#[test]
#[trace("FR-096-AC-6")]
fn an_approval_is_refused_from_its_expiry_on() {
    // The event is 43199.75 seconds old.
    let approval = || whole(&history(), "approved");
    refused(
        &approval(),
        &pinned(&["--max-age-seconds", "43199"]),
        "expired",
        1,
    );
    let (code, json, _) = run(&approval(), &pinned(&["--max-age-seconds", "43200"]));
    assert_eq!(
        (code, &json["expires_at"]),
        (0, &json!("2026-01-02T00:00:00.250Z"))
    );
    let until = pinned(&[
        "--expires-at",
        "2026-01-02T00:00:00.001Z",
        "--max-age-seconds",
        "86400",
    ]);
    let (code, json, _) = run(&approval(), &until);
    assert_eq!(
        (code, &json["expires_at"]),
        (0, &json!("2026-01-02T00:00:00.001Z"))
    );
    // A later expiry does not extend the maximum age.
    let far = pinned(&[
        "--expires-at",
        "2036-01-01T00:00:00Z",
        "--max-age-seconds",
        "43200",
    ]);
    let (code, json, _) = run(&approval(), &far);
    assert_eq!(
        (code, &json["expires_at"]),
        (0, &json!("2026-01-02T00:00:00.250Z"))
    );
    // It expires while the history is read.
    let mut slow = approval();
    slow.clock = vec![NOW, "2026-01-02T00:00:00.001Z"];
    refused(&slow, &until, "expired", 1);
    assert_eq!(slow.asked.borrow().len(), 2);
}

#[test]
#[trace("FR-096-AC-6")]
fn a_request_that_cannot_hold_is_refused_before_linear_is_asked() {
    let none = Linear::new([]);
    let until = |at| pinned(&["--max-age-seconds", "86400", "--expires-at", at]);
    refused(&none, &until(NOW), "expired", 1);
    refused(&none, &until("tomorrow"), "invalid_request", 3);
    let long = "a".repeat(257);
    for id in ["", "a b", "a\"b", "é", long.as_str()] {
        for pin in [1, 3, 5, 7, 9] {
            let mut args = day();
            args[pin] = id;
            refused(&none, &args, "invalid_request", 3);
        }
    }
    assert!(none.asked.borrow().is_empty());
    for args in [
        pinned(&[]),
        pinned(&["--max-age-seconds", "0"]),
        pinned(&["--expires-at", "2026-01-03T00:00:00Z"]),
    ] {
        assert!(Cli::try_parse_from(["review", "approval"].into_iter().chain(args)).is_err());
    }
}

#[test]
#[trace("FR-096-AC-7")]
fn refusals_hold_nothing_that_linear_or_the_credential_said() {
    let (code, json, err) = run(&Linear::new([]), &day());
    assert_eq!(code, 4);
    for text in [json.to_string(), err] {
        assert!(!text.contains(SECRET) && !text.contains("title"), "{text}");
    }
    let mut odd = page(&history(), "approved", None);
    odd["issue"]["history"]["nodes"][0]["createdAt"] = json!(SECRET);
    let (_, json, err) = run(&Linear::new([odd.clone(), odd]), &day());
    assert_eq!(json["error"], "read_failed");
    assert!(!json.to_string().contains(SECRET) && !err.contains(SECRET));

    let mut missing = Linear::new([]);
    missing.credential = false;
    let (code, json, _) = run(&missing, &day());
    assert_eq!((code, &json["error"]), (4, &json!("tracker")));
}

#[test]
#[trace("FR-096-AC-7")]
fn the_help_names_every_field_and_reason() {
    let help = Cli::command()
        .find_subcommand_mut("approval")
        .unwrap()
        .render_long_help()
        .to_string();
    for word in [
        "linear-approval/1",
        "history_digest",
        "events_read",
        "expires_at",
        "invalid_request",
        "wrong_workspace",
        "wrong_issue",
        "trashed",
        "archived",
        "event_repeated",
        "event_out_of_order",
        "event_missing",
        "history_broken",
        "wrong_state",
        "team_moved",
        "imported",
        "not_a_person",
        "wrong_actor",
        "actor_mismatch",
        "actor_inactive",
        "moved_out",
        "read_failed",
        "history_truncated",
        "changed_during_read",
    ] {
        assert!(help.contains(word), "{word}");
    }
}

#[test]
#[trace("FR-096-AC-8")]
fn the_help_says_what_the_evidence_does_not_show() {
    let mut cli = Cli::command();
    let command = cli.find_subcommand_mut("approval").unwrap();
    let about = command.get_about().unwrap().to_string();
    let help = command.render_long_help().to_string();
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    for text in [
        "names the account that moved the issue, not a human",
        "an approver account whose credentials no agent holds",
        "The digest is not signed. Run this command yourself",
        "Do not pin a completed or canceled state",
        "--max-age-seconds is required",
    ] {
        assert!(help.contains(text), "{text}");
    }
    assert_eq!(
        about,
        "Read from Linear's history which account approved a change by moving its issue"
    );
}
