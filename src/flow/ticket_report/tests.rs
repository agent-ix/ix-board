// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::trace;

use super::{Figure, builds, reviews_of, stage_times, tokens};
use crate::flow::log::Observation;
use crate::session_cost::{Counts, Harness, Role, SeriesKey, TokenRecord, Usage};
use crate::tracker::{LabelChange, Ticket, Tracker};

fn reading(at: i64, item: &str, state: Option<&str>) -> (i64, Observation) {
    (
        at,
        Observation {
            format: "flow-observation/1".into(),
            at: String::new(),
            lifecycle: "change".into(),
            item: item.into(),
            state: state.map(str::to_owned),
            state_reason: None,
            facts: BTreeMap::new(),
            findings: Vec::new(),
        },
    )
}

fn items(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn recorded<T>(figure: Figure<T>) -> T {
    match figure {
        Figure::Recorded { value } => value,
        Figure::NotRecorded { reason } => panic!("not recorded: {reason}"),
    }
}

#[test]
#[trace("FR-084-AC-1")]
fn stage_time_is_the_time_between_state_changes_and_repeats_do_not_split_it() {
    let log = [
        reading(100, "r#1", Some("coding")),
        reading(160, "r#1", Some("coding")),
        reading(400, "r#1", Some("review")),
        reading(1000, "r#1", Some("merged")),
        reading(50, "r#2", Some("coding")),
    ];
    let times = recorded(stage_times(&log, &items(&["r#1"])));
    assert_eq!(times.seconds["coding"], 300);
    assert_eq!(times.seconds["review"], 600);
    assert!(!times.seconds.contains_key("merged"));
    assert_eq!(times.current["r#1"].state, "merged");
}

#[test]
#[trace("FR-084-AC-1")]
fn stage_time_sums_the_changes_of_one_ticket() {
    let log = [
        reading(0, "r#1", Some("coding")),
        reading(100, "r#1", Some("review")),
        reading(0, "r#2", Some("coding")),
        reading(50, "r#2", Some("review")),
    ];
    let times = recorded(stage_times(&log, &items(&["r#1", "r#2"])));
    assert_eq!(times.seconds["coding"], 150);
}

#[test]
#[trace("FR-084-AC-2")]
fn a_change_the_log_never_read_is_not_recorded() {
    let log = [reading(0, "r#1", Some("coding"))];
    assert!(matches!(
        stage_times(&log, &items(&["r#9"])),
        Figure::NotRecorded { .. }
    ));
}

fn build_line(request: &str, ticket: &str, code: Option<&str>, cause: Option<&str>) -> String {
    serde_json::json!({
        "store_id": "s", "request_id": request, "ticket": ticket, "owner": "o",
        "host": "titan", "class": "c", "queued_at_ms": 1, "started_at_ms": 2,
        "ended_at_ms": 3, "queue_wait_seconds": 10.0, "run_seconds": 20.0,
        "outcome": "done", "failure_code": code, "exit_code": null, "signal": null,
        "wait_cause": cause,
    })
    .to_string()
}

#[test]
#[trace("FR-084-AC-3")]
fn builds_are_counted_per_ticket_once_and_a_torn_line_is_skipped() {
    let text = [
        build_line("a", "SWM-1", None, Some("queue_hold")),
        build_line("a", "SWM-1", None, Some("queue_hold")),
        build_line("b", "swm-1", Some("IB_X"), None),
        build_line("c", "SWM-2", None, None),
        "{\"store_id\":\"s\",\"requ".to_owned(),
    ]
    .join("\n");
    let found = builds(&text, &["SWM-1".to_owned(), "SWM-3".to_owned()]);
    let one = &found["SWM-1"];
    assert_eq!(one.count, 2);
    assert_eq!(one.failures, 1);
    assert_eq!(one.failure_codes["IB_X"], 1);
    assert_eq!(one.queue_wait_seconds, 20.0);
    assert_eq!(one.run_seconds, 40.0);
    assert_eq!(one.wait_causes["queue_hold"], 1);
    assert_eq!(one.hosts["titan"], 2);
    assert!(!found.contains_key("SWM-2"));
    assert!(!found.contains_key("SWM-3"));
}

fn series(ticket: &str, role: Role, model: &str) -> SeriesKey {
    SeriesKey {
        key: "SWM".into(),
        ticket: ticket.into(),
        role,
        model: model.into(),
        harness: Harness::Claude,
    }
}

fn counts(input: u64, output: u64, calls: u64) -> Counts {
    Counts {
        usage: Usage {
            input,
            output,
            ..Usage::default()
        },
        calls,
        ..Counts::default()
    }
}

#[test]
#[trace("FR-084-AC-4")]
fn tokens_join_durable_records_and_live_series_by_role_and_model() {
    let records = [
        TokenRecord {
            series: series("SWM-1", Role::Coder, "m"),
            counts: counts(10, 5, 2),
            born: 0,
            last_grew: 9,
        },
        TokenRecord {
            series: series("SWM-1", Role::Coder, "m"),
            counts: counts(1, 1, 1),
            born: 20,
            last_grew: 29,
        },
        TokenRecord {
            series: series("SWM-2", Role::Coder, "m"),
            counts: counts(99, 99, 9),
            born: 0,
            last_grew: 9,
        },
    ];
    let mut live = BTreeMap::new();
    live.insert(series("SWM-1", Role::Reviewer, "m"), counts(7, 3, 1));
    let joined = tokens("swm-1", Ok(&records), Ok(&live));
    let durable = recorded(joined.durable);
    assert_eq!(durable.len(), 1);
    assert_eq!(
        (durable[0].input, durable[0].output, durable[0].calls),
        (11, 6, 3)
    );
    let live = recorded(joined.live);
    assert_eq!(live[0].role, "reviewer");
    assert_eq!(live[0].input, 7);
}

#[test]
#[trace("FR-084-AC-5")]
fn a_source_that_was_not_read_or_holds_nothing_for_the_ticket_is_not_recorded() {
    let live = BTreeMap::new();
    let joined = tokens("SWM-1", Err("no --tokens named"), Ok(&live));
    assert_eq!(
        joined.durable,
        Figure::NotRecorded {
            reason: "no --tokens named".into()
        }
    );
    assert!(matches!(joined.live, Figure::NotRecorded { .. }));
}

/// A tracker that holds one ticket with no comments, or fails every read.
struct Stub {
    down: bool,
}

impl Tracker for Stub {
    fn ticket(&self, key: &str) -> Result<Ticket, String> {
        if self.down {
            return Err(format!("no such issue {key}"));
        }
        Ok(Ticket {
            id: "id".into(),
            identifier: key.into(),
            team_id: "team".into(),
            labels: vec![],
            comments: vec![],
        })
    }
    fn post_comment(&self, _: &str, _: &str) -> Result<String, String> {
        unreachable!()
    }
    fn comment_body(&self, _: &str) -> Result<String, String> {
        unreachable!()
    }
    fn ensure_label(&self, _: &Ticket, _: &str) -> Result<LabelChange, String> {
        unreachable!()
    }
    fn remove_label(&self, _: &Ticket, _: &str) -> Result<(), String> {
        unreachable!()
    }
}

#[test]
#[trace("FR-084-AC-6")]
fn a_ticket_the_tracker_cannot_read_is_reported_unread() {
    let (figure, unread) = reviews_of(&Stub { down: true }, "SWM-1");
    assert!(matches!(figure, Figure::NotRecorded { .. }));
    assert!(unread.unwrap().contains("no such issue"));
}

#[test]
#[trace("FR-084-AC-6")]
fn a_ticket_with_no_review_record_is_not_recorded_rather_than_zero() {
    let (figure, unread) = reviews_of(&Stub { down: false }, "SWM-1");
    assert_eq!(
        figure,
        Figure::NotRecorded {
            reason: "SWM-1 holds no review record".into()
        }
    );
    assert_eq!(unread, None);
}
