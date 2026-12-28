// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::trace;

use super::{
    Figure, GroupMembers, builds, read_build_files, read_token_files, reviews_of, stage_times,
    tokens,
};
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
    let found = builds(
        &text,
        &["SWM-1".to_owned(), "SWM-3".to_owned()],
        &GroupMembers::new(),
    )
    .per_ticket;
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

fn record(series: SeriesKey, counts: Counts, born: i64, last_grew: i64) -> TokenRecord {
    TokenRecord {
        format: "token-record/2".to_owned(),
        host: "host-a".to_owned(),
        tickets: if series.ticket.is_empty() {
            Vec::new()
        } else {
            vec![series.ticket.clone()]
        },
        series,
        counts,
        born,
        last_grew,
    }
}

#[test]
#[trace("FR-084-AC-4")]
fn tokens_join_durable_records_and_live_series_by_role_and_model() {
    let records = [
        record(series("SWM-1", Role::Coder, "m"), counts(10, 5, 2), 0, 9),
        record(series("SWM-1", Role::Coder, "m"), counts(1, 1, 1), 20, 29),
        record(series("SWM-2", Role::Coder, "m"), counts(99, 99, 9), 0, 9),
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

#[test]
#[trace("FR-084-AC-4", "FR-086-AC-6")]
fn the_ticket_report_reads_back_as_the_same_value() {
    use crate::flow::measures;
    use crate::flow::samples::{Journey, Visit};
    let journeys = [Journey {
        item: "r#1".to_owned(),
        visits: vec![Visit {
            stage: "Making".to_owned(),
            start: 10,
            end: Some(70),
        }],
    }];
    let found = measures::segments(&journeys, None, 100);
    let report = super::Report {
        format: "flow-ticket-report/1".to_owned(),
        tickets: vec![super::TicketReport {
            ticket: "T-1".to_owned(),
            stages: Figure::missing("no log"),
            work_wait: measures::work_wait(&found),
            segments: Figure::Recorded { value: found },
            builds: Figure::Recorded {
                value: super::Builds {
                    count: 2,
                    ..super::Builds::default()
                },
            },
            reviews: Figure::missing("none"),
            tokens: tokens(
                "T-1",
                Err("no --tokens named"),
                Err("no --live-since named"),
            ),
        }],
        token_files: vec![super::TokenFileFreshness {
            file: "t.json".to_owned(),
            latest_last_grew: Some(4),
        }],
        build_sources: Some(super::BuildSources {
            matched: 2,
            unmatched: 1,
            hosts: BTreeMap::from([("titan".to_owned(), 9)]),
            files: vec![super::BuildFileFreshness {
                file: "b.jsonl".to_owned(),
                latest_ms: Some(9),
                modified: None,
            }],
        }),
        unavailable: vec![crate::flow::Unavailable {
            source: "builds.jsonl".to_owned(),
            reason: "gone".to_owned(),
        }],
    };
    let json = serde_json::to_string(&report).unwrap();
    let back: super::Report = serde_json::from_str(&json).unwrap();
    assert_eq!(back.tickets, report.tickets);
    assert_eq!(back.unavailable, report.unavailable);
    assert_eq!(back.build_sources, report.build_sources);
    assert_eq!(back.token_files, report.token_files);
    assert_eq!(serde_json::to_string(&back).unwrap(), json);
}

/// A tracker that lists attached pull requests per ticket; `SWM-9` cannot be read.
struct Attached;

impl Tracker for Attached {
    fn ticket(&self, _: &str) -> Result<Ticket, String> {
        unreachable!()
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
    fn pull_requests(&self, key: &str) -> Result<Vec<String>, String> {
        match key {
            "SWM-1" => Ok(vec![
                "agent-ix/ix-board#7".into(),
                "agent-ix/ix-board#9".into(),
            ]),
            "SWM-2" => Ok(vec!["agent-ix/other#1".into()]),
            "SWM-3" => Ok(Vec::new()),
            _ => Err(format!("no such issue {key}")),
        }
    }
}

#[test]
#[trace("FR-084-AC-7")]
fn a_ticket_with_no_change_flag_takes_the_pull_requests_attached_to_it() {
    let mut changes = BTreeMap::from([("SWM-2".to_owned(), items(&["named#5"]))]);
    let mut unread = Vec::new();
    let tickets: Vec<String> = ["SWM-1", "SWM-2", "SWM-3", "SWM-9"]
        .map(str::to_owned)
        .to_vec();
    super::derive_changes(&mut changes, &Attached, &tickets, &mut |source, reason| {
        unread.push(format!("{source}: {reason}"));
    });
    assert_eq!(
        changes.get("SWM-1"),
        Some(&items(&["agent-ix/ix-board#7", "agent-ix/ix-board#9"]))
    );
    assert_eq!(changes.get("SWM-2"), Some(&items(&["named#5"])));
    assert!(!changes.contains_key("SWM-3"));
    assert_eq!(unread, ["ticket attachments: SWM-9: no such issue SWM-9"]);
}

#[test]
#[trace("FR-084-AC-7")]
fn only_github_pull_request_urls_become_changes() {
    let urls = [
        "https://github.com/agent-ix/ix-board/pull/12",
        "https://github.com/agent-ix/ix-board/pull/12#issuecomment-1",
        "https://github.com/agent-ix/ix-board/issues/3",
        "https://example.com/other",
    ];
    assert_eq!(
        crate::tracker::pull_request_changes(urls),
        ["agent-ix/ix-board#12"]
    );
}

fn build_line_on(host: &str, request: &str, ticket: &str) -> String {
    build_line(request, ticket, None, None).replace("\"titan\"", &format!("\"{host}\""))
}

fn write_builds(dir: &std::path::Path, name: &str, lines: &[String]) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, lines.join("\n")).unwrap();
    path
}

#[test]
#[trace("FR-084-AC-3")]
fn builds_files_of_two_hosts_are_counted_per_ticket_with_hosts_split() {
    let dir = tempfile::tempdir().unwrap();
    let titan = write_builds(
        dir.path(),
        "titan.jsonl",
        &[build_line_on("titan", "a", "SWM-1")],
    );
    let terra = write_builds(
        dir.path(),
        "terra.jsonl",
        &[build_line_on("terra", "b", "SWM-1")],
    );
    let mut notes = Vec::new();
    let files = read_build_files(&[titan, terra], &mut |s: &str, r: &str| {
        notes.push((s.to_owned(), r.to_owned()));
    })
    .unwrap();
    let text = super::joined(&files);
    let found = builds(&text, &["SWM-1".to_owned()], &GroupMembers::new()).per_ticket;
    assert_eq!(found["SWM-1"].count, 2);
    assert_eq!(found["SWM-1"].hosts["titan"], 1);
    assert_eq!(found["SWM-1"].hosts["terra"], 1);
    assert!(notes.is_empty());
}

#[test]
#[trace("FR-084-AC-3")]
fn a_request_in_two_builds_files_counts_once() {
    let dir = tempfile::tempdir().unwrap();
    let line = build_line_on("titan", "a", "SWM-1");
    let one = write_builds(dir.path(), "one.jsonl", std::slice::from_ref(&line));
    let two = write_builds(dir.path(), "two.jsonl", &[line]);
    let text = super::joined(&read_build_files(&[one, two], &mut |_: &str, _: &str| {}).unwrap());
    assert_eq!(
        builds(&text, &["SWM-1".to_owned()], &GroupMembers::new()).per_ticket["SWM-1"].count,
        1
    );
}

#[test]
#[trace("FR-084-AC-11")]
fn an_unreadable_builds_file_is_named_and_the_others_still_count() {
    let dir = tempfile::tempdir().unwrap();
    let good = write_builds(
        dir.path(),
        "good.jsonl",
        &[build_line_on("titan", "a", "SWM-1")],
    );
    let bad = dir.path().join("missing.jsonl");
    let mut notes = Vec::new();
    let files = read_build_files(&[bad.clone(), good], &mut |s: &str, r: &str| {
        notes.push((s.to_owned(), r.to_owned()));
    })
    .unwrap();
    let text = super::joined(&files);
    assert_eq!(
        builds(&text, &["SWM-1".to_owned()], &GroupMembers::new()).per_ticket["SWM-1"].count,
        1
    );
    assert_eq!(notes.len(), 1);
    assert!(notes[0].1.contains("missing.jsonl"), "{notes:?}");

    let only = read_build_files(&[bad], &mut |_: &str, _: &str| {}).unwrap_err();
    assert!(only.contains("missing.jsonl"), "{only}");
}

fn write_records(dir: &std::path::Path, name: &str, records: &[TokenRecord]) -> std::path::PathBuf {
    let state = dir.join(format!("{name}.json"));
    let lines: Vec<String> = records
        .iter()
        .map(|record| serde_json::to_string(record).unwrap())
        .collect();
    std::fs::write(dir.join(format!("{name}.records.jsonl")), lines.join("\n")).unwrap();
    std::fs::write(&state, "").unwrap();
    state
}

#[test]
#[trace("FR-084-AC-4")]
fn token_files_of_two_hosts_are_summed_and_a_missing_one_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let record_for = |input, born| {
        record(
            series("SWM-1", Role::Coder, "m"),
            counts(input, 1, 1),
            born,
            born + 1,
        )
    };
    let titan = write_records(dir.path(), "titan", &[record_for(10, 0)]);
    let terra = write_records(dir.path(), "terra", &[record_for(5, 100)]);
    let gone = dir.path().join("gone.json");
    let mut notes = Vec::new();
    let records = read_token_files(&[titan, gone, terra], &mut |s: &str, r: &str| {
        notes.push((s.to_owned(), r.to_owned()));
    })
    .unwrap();
    let durable = recorded(tokens("swm-1", Ok(&records.records), Err("none")).durable);
    assert_eq!(durable.len(), 1);
    assert_eq!((durable[0].input, durable[0].calls), (15, 2));
    assert_eq!(notes.len(), 1);
    assert!(notes[0].1.contains("gone.json"), "{notes:?}");
}

fn group_of(name: &str, members: &[&str]) -> GroupMembers {
    GroupMembers::from([(
        name.to_uppercase(),
        members.iter().map(|ticket| (*ticket).to_owned()).collect(),
    )])
}

#[test]
#[trace("FR-084-AC-8")]
fn a_group_build_shows_against_each_member_and_counts_once() {
    let text = [
        build_line_on("titan", "g", "L1"),
        build_line_on("titan", "g", "L1"),
        build_line_on("terra", "own", "SWM-1"),
        build_line_on("terra", "other", "SWM-9"),
        build_line_on("terra", "other-group", "L2"),
    ]
    .join("\n");
    let tickets = ["SWM-1".to_owned(), "SWM-2".to_owned()];
    let read = builds(
        &text,
        &tickets,
        &group_of("l1", &["SWM-1", "SWM-2", "SWM-3"]),
    );
    assert_eq!(read.per_ticket["SWM-1"].count, 2);
    assert_eq!(read.per_ticket["SWM-2"].count, 1);
    assert_eq!((read.matched, read.unmatched), (2, 2));
}

#[test]
#[trace("FR-084-AC-9")]
fn a_retried_request_is_a_second_build_and_a_group_with_no_plan_is_unmatched() {
    let text = [
        build_line_on("titan", "first", "SWM-1"),
        build_line_on("titan", "retry", "SWM-1"),
        build_line_on("titan", "g", "L1"),
    ]
    .join("\n");
    let read = builds(&text, &["SWM-1".to_owned()], &GroupMembers::new());
    assert_eq!(read.per_ticket["SWM-1"].count, 2);
    assert_eq!((read.matched, read.unmatched), (2, 1));
}

#[test]
#[trace("FR-084-AC-10")]
fn freshness_is_the_latest_record_per_host_and_per_file() {
    let line = |host: &str, request: &str, ended: i64| {
        build_line_on(host, request, "SWM-1")
            .replace("\"ended_at_ms\":3", &format!("\"ended_at_ms\":{ended}"))
    };
    let dir = tempfile::tempdir().unwrap();
    let titan = write_builds(
        dir.path(),
        "titan.jsonl",
        &[line("titan", "a", 50), line("titan", "b", 70)],
    );
    let terra = write_builds(dir.path(), "terra.jsonl", &[line("terra", "c", 60)]);
    let files = read_build_files(&[titan, terra], &mut |_: &str, _: &str| {}).unwrap();
    let read = builds(
        &super::joined(&files),
        &["SWM-1".to_owned()],
        &GroupMembers::new(),
    );
    assert_eq!(read.hosts["titan"], 70);
    assert_eq!(read.hosts["terra"], 60);
    let fresh: Vec<_> = files.iter().map(super::BuildFile::freshness).collect();
    assert_eq!(
        (fresh[0].latest_ms, fresh[1].latest_ms),
        (Some(70), Some(60))
    );
    assert!(fresh[0].modified.is_some());
}

#[test]
#[trace("FR-084-AC-12")]
fn the_same_token_file_given_twice_counts_once_and_the_later_record_wins() {
    let dir = tempfile::tempdir().unwrap();
    let record_for = |input, last_grew| {
        record(
            series("SWM-1", Role::Coder, "m"),
            counts(input, 1, 1),
            5,
            last_grew,
        )
    };
    let titan = write_records(dir.path(), "titan", &[record_for(10, 6)]);
    let terra = write_records(dir.path(), "terra", &[record_for(14, 9)]);
    let read = read_token_files(
        &[titan.clone(), titan.clone(), terra],
        &mut |_: &str, _: &str| {},
    )
    .unwrap();
    assert_eq!(read.records.len(), 1);
    assert_eq!(read.records[0].counts.usage.input, 14);
    let again = read_token_files(&[titan.clone(), titan], &mut |_: &str, _: &str| {}).unwrap();
    assert_eq!(again.records.len(), 1);
    assert_eq!(again.records[0].counts.usage.input, 10);
}

fn write_state(dir: &std::path::Path, name: &str, live: &[TokenRecord]) -> std::path::PathBuf {
    let series: Vec<_> = live
        .iter()
        .map(|record| {
            serde_json::json!({
                "key": record.series,
                "totals": {"counts": record.counts, "grew_at": record.last_grew, "born": record.born},
            })
        })
        .collect();
    let state = dir.join(format!("{name}.json"));
    let saved = serde_json::json!({
        "version": 2, "counting_since": 0, "saved_at": 0, "series": series,
        "files": {}, "seen": {}, "down_until": {},
    });
    std::fs::write(&state, saved.to_string()).unwrap();
    state
}

#[test]
#[trace("FR-084-AC-14")]
fn a_live_series_counts_once_when_it_later_expires_into_the_records() {
    let dir = tempfile::tempdir().unwrap();
    let record_for = |input, last_grew| {
        record(
            series("SWM-1", Role::Coder, "m"),
            counts(input, 1, 1),
            5,
            last_grew,
        )
    };
    // Live only: no records file beside the state file.
    let live = write_state(dir.path(), "live", &[record_for(10, 6)]);
    let read = read_token_files(&[live], &mut |_: &str, _: &str| {}).unwrap();
    assert_eq!(read.records.len(), 1);
    assert_eq!(read.records[0].counts.usage.input, 10);
    assert_eq!(read.files[0].latest_last_grew, Some(6));

    // The same life live on one read and expired on the next: once, the later record.
    let both = write_state(dir.path(), "both", &[record_for(10, 6)]);
    write_records(dir.path(), "both", &[record_for(14, 9)]);
    let read = read_token_files(&[both], &mut |_: &str, _: &str| {}).unwrap();
    assert_eq!(read.records.len(), 1);
    assert_eq!(read.records[0].counts.usage.input, 14);
}

#[test]
#[trace("FR-084-AC-10")]
fn each_token_file_reports_the_latest_growth_of_its_records() {
    let dir = tempfile::tempdir().unwrap();
    let record_for = |born, last_grew| {
        record(
            series("SWM-1", Role::Coder, "m"),
            counts(1, 1, 1),
            born,
            last_grew,
        )
    };
    let titan = write_records(dir.path(), "titan", &[record_for(0, 7), record_for(10, 30)]);
    let terra = write_records(dir.path(), "terra", &[record_for(0, 12)]);
    let read = read_token_files(&[titan, terra], &mut |_: &str, _: &str| {}).unwrap();
    assert_eq!(read.files[0].latest_last_grew, Some(30));
    assert_eq!(read.files[1].latest_last_grew, Some(12));
    assert!(read.files[0].file.ends_with("titan.json"));
}
