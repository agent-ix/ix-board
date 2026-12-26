// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;
use std::path::PathBuf;

use ix_trace_rs::trace;

use super::*;
use crate::plan::document::{Batch, Change, Event, Radius, Risk, Status};

fn pack() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change")
}

fn status(state: &str, ended: bool) -> Status {
    Status {
        lifecycle: "EXAMPLE-JOB".to_owned(),
        state: state.to_owned(),
        since_ms: 0,
        lane: None,
        wait: None,
        ended,
    }
}

fn event(at_s: i64, item: &str, to: &str) -> Event {
    Event {
        at_ms: at_s * 1000,
        item: item.to_owned(),
        to: Some(to.to_owned()),
        ..Event::default()
    }
}

fn plan() -> Plan {
    Plan {
        changes: vec![Change {
            ticket: "T-1".to_owned(),
            repository: "o/r".to_owned(),
            radius: Some(Radius {
                risk: Some(Risk {
                    level: "high".to_owned(),
                    reason: "why".to_owned(),
                }),
                ..Radius::default()
            }),
            status: status("Done", true),
        }],
        batches: vec![Batch {
            name: "B".to_owned(),
            repository: "o/r".to_owned(),
            other_repositories: Vec::new(),
            members: vec!["T-1".to_owned()],
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            waits_on: Vec::new(),
            builds: Vec::new(),
            release_activities: Vec::new(),
            dispatch: None,
            verification: None,
            status: status("Done", true),
        }],
        history: vec![
            event(100, "T-1", "Making"),
            event(400, "T-1", "Checking"),
            event(700, "T-1", "Done"),
        ],
        ..Plan::default()
    }
}

fn args(batches: &[&str], sources: SourceArgs) -> BatchReportArgs {
    BatchReportArgs {
        program: "p".to_owned(),
        batches: batches.iter().map(|name| (*name).to_owned()).collect(),
        sources,
    }
}

fn sources() -> SourceArgs {
    SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: Some(pack()),
        builds: Vec::new(),
        tokens: Vec::new(),
        live_since: None,
        reviews: false,
    }
}

#[test]
#[trace("FR-086-AC-6")]
fn the_json_carries_the_documented_batch_and_ticket_fields() {
    let report = report_of(&args(&[], sources()), &plan()).unwrap();
    let json = serde_json::to_value(&report).unwrap();
    for key in ["format", "program", "batches", "unavailable"] {
        assert!(json.get(key).is_some(), "report lacks {key}");
    }
    assert_eq!(json["format"], "flow-batch-report/1");
    let batch = &json["batches"][0];
    for key in [
        "name",
        "repository",
        "state",
        "finished",
        "time",
        "work_wait",
        "by_risk",
        "risk_not_recorded",
        "time_seconds",
        "planned_time_high_seconds",
        "builds",
        "tokens",
        "files",
        "reviews",
        "quality",
        "tickets",
    ] {
        assert!(batch.get(key).is_some(), "batch lacks {key}");
    }
    // The plan's history gives the time: first working stage to the final state.
    assert_eq!(batch["time"]["value"]["start_ms"], 100_000);
    assert_eq!(batch["time"]["value"]["seconds"], 600);
    assert_eq!(batch["by_risk"][0]["level"], "high");
    assert_eq!(batch["tickets"][0]["risk"]["value"], "high");
    for key in ["tickets", "risk", "work_wait", "time_seconds", "files"] {
        let ticket = &batch["tickets"][0];
        if key != "tickets" {
            assert!(ticket.get(key).is_some(), "ticket lacks {key}");
        }
    }
    assert_eq!(batch["builds"]["actual"]["status"], "not_recorded");
    assert!(
        report
            .render_text()
            .contains("batch B (o/r) Done, finished")
    );
}

#[test]
#[trace("FR-086-AC-6")]
fn an_unknown_batch_is_a_program_error_with_exit_status_3() {
    let error = report_of(&args(&["Nope"], sources()), &plan()).unwrap_err();
    assert_eq!(error.code, FlowCode::Program);
    assert_eq!(error.code.exit(), 3);
    assert!(error.message.contains("no batch Nope"));
}

fn log_line(at: &str, item: &str, state: &str) -> String {
    format!(
        r#"{{"format":"flow-observation/1","at":"{at}","lifecycle":"EXAMPLE-JOB","item":"{item}","state":"{state}","facts":{{}},"findings":[]}}"#
    )
}

#[test]
#[trace("FR-086-AC-6")]
fn a_ticket_takes_its_stays_from_the_log_when_a_change_names_it_else_from_the_plan() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("log.jsonl");
    std::fs::write(
        &log,
        format!(
            "{}\n{}\n",
            log_line("2026-01-01T00:00:00Z", "o/r#9", "Making"),
            log_line("2026-01-01T00:10:00Z", "o/r#9", "Done")
        ),
    )
    .unwrap();
    let plan_journeys = samples::from_plan(&plan());
    let tickets = ["T-1".to_owned()];

    let mapped = SourceArgs {
        log: Some(log.clone()),
        changes: vec!["T-1=o/r#9".to_owned()],
        ..sources()
    };
    let gathered = gather(&mapped, &tickets, &GroupMembers::new()).unwrap();
    let found = journeys_of(&gathered, "T-1", &plan_journeys).unwrap();
    assert_eq!(found[0].item, "o/r#9");

    let unmapped = SourceArgs {
        log: Some(log),
        ..sources()
    };
    let gathered = gather(&unmapped, &tickets, &GroupMembers::new()).unwrap();
    let found = journeys_of(&gathered, "T-1", &plan_journeys).unwrap();
    assert_eq!(found[0].item, "T-1");

    let none = journeys_of(&gathered, "T-2", &plan_journeys).unwrap_err();
    assert!(none.contains("no move of T-2"), "{none}");
}

#[test]
#[trace("FR-086-AC-6")]
fn the_batch_report_reads_back_as_the_same_value() {
    let report = report_of(&args(&[], sources()), &plan()).unwrap();
    let json = serde_json::to_string(&report).unwrap();
    let back: Report = serde_json::from_str(&json).unwrap();
    assert_eq!(back.format, report.format);
    assert_eq!(back.batches, report.batches);
    assert_eq!(serde_json::to_string(&back).unwrap(), json);
}

#[test]
#[trace("FR-084-AC-3")]
fn a_landing_group_maps_to_the_tickets_of_its_batches() {
    let mut plan = plan();
    let batch = plan.batches[0].name.clone();
    let members = plan.batches[0].members.clone();
    plan.landing_groups = vec![
        serde_json::from_value(serde_json::json!({
            "name": "l1", "repository": "o/r",
            "members": [{"batch": batch, "joined_ms": 1}],
            "status": serde_json::to_value(plan.batches[0].status.clone()).unwrap(),
        }))
        .unwrap(),
    ];
    let map = group_members(&plan);
    let want: std::collections::BTreeSet<String> =
        members.iter().map(|ticket| ticket.to_uppercase()).collect();
    assert_eq!(map["L1"], want);
}

#[test]
#[trace("FR-084-AC-8")]
fn a_batch_maps_to_its_own_tickets() {
    let plan = plan();
    let want: std::collections::BTreeSet<String> = plan.batches[0]
        .members
        .iter()
        .map(|ticket| ticket.to_uppercase())
        .collect();
    assert_eq!(
        group_members(&plan)[&plan.batches[0].name.to_uppercase()],
        want
    );
}

#[test]
#[trace("FR-084-AC-8")]
fn a_group_build_counts_once_in_the_batch_and_shows_against_each_member() {
    let mut plan = plan();
    plan.changes = ["SWM-1", "SWM-2"]
        .map(|ticket| Change {
            ticket: ticket.to_owned(),
            ..plan.changes[0].clone()
        })
        .to_vec();
    plan.batches[0].members = vec!["SWM-1".to_owned(), "SWM-2".to_owned()];
    plan.landing_groups = vec![
        serde_json::from_value(serde_json::json!({
            "name": "L1", "repository": "o/r",
            "members": [{"batch": "B", "joined_ms": 1}],
            "status": serde_json::to_value(plan.batches[0].status.clone()).unwrap(),
        }))
        .unwrap(),
    ];
    let dir = tempfile::tempdir().unwrap();
    let actual = |figure: &Figure<u64>| match figure {
        Figure::Recorded { value } => *value,
        Figure::NotRecorded { reason } => panic!("not recorded: {reason}"),
    };
    for submitted_as in ["L1", "B"] {
        let file = dir.path().join(format!("builds-{submitted_as}.jsonl"));
        let line = serde_json::json!({
            "store_id": "s", "request_id": "r1", "ticket": submitted_as, "host": "titan",
            "queue_wait_seconds": 1.0, "run_seconds": 2.0, "failure_code": null,
            "wait_cause": null, "queued_at_ms": 1, "ended_at_ms": 3,
        });
        std::fs::write(&file, line.to_string()).unwrap();
        let report = report_of(
            &args(
                &[],
                SourceArgs {
                    builds: vec![file],
                    ..sources()
                },
            ),
            &plan,
        )
        .unwrap();
        let batch = &report.batches[0];
        assert_eq!(actual(&batch.comparison.builds.actual), 1, "{submitted_as}");
        assert_eq!(batch.tickets.len(), 2, "{submitted_as}");
        for ticket in &batch.tickets {
            assert_eq!(
                actual(&ticket.comparison.builds.actual),
                1,
                "{submitted_as}"
            );
        }
        let sources = report.build_sources.as_ref().unwrap();
        assert_eq!(
            (sources.matched, sources.unmatched),
            (1, 0),
            "{submitted_as}"
        );
    }
}
