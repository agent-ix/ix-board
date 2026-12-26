// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board factory ingest|log` through the real binary. Neither reads the program store.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use ix_trace_rs::trace;
use serde_json::Value;

struct Setup {
    dir: tempfile::TempDir,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            format!(
                "[factory]\nlog = \"{}/{{program}}.jsonl\"\nlock_wait = 5\n",
                dir.path().display()
            ),
        )
        .unwrap();
        Self { dir }
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"))
            .env("IX_BOARD_CONFIG_PATH", self.dir.path().join("config.toml"))
            .env("HOME", self.dir.path())
            .arg("--json")
            .arg("factory")
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
        )
    }
}

fn build_line(phase: &str, at_ms: i64, extra: &str) -> String {
    format!(
        r#"{{"format":"build-event/1","event_id":"s:r1:{phase}","store_id":"s","request_id":"r1","phase":"{phase}","at_ms":{at_ms},"subjects":[{{"kind":"ticket","id":"T-1","head":"h1"}}]{extra}}}"#
    )
}

#[trace("FR-088-AC-2", "FR-088-AC-11")]
#[test]
fn ingest_appends_each_build_fact_once_and_log_prints_the_events() {
    let setup = Setup::new();
    let events = setup.dir.path().join("build-events.jsonl");
    let lines = [
        build_line(
            "queued",
            1_000,
            r#","units":1,"memory_bytes":2,"queue_position":0"#,
        ),
        build_line("ended", 9_000, r#","outcome":"succeeded","ran":true"#),
    ];
    std::fs::write(&events, format!("{}\n", lines.join("\n"))).unwrap();
    let events = events.to_str().unwrap();
    let args = [
        "ingest",
        "--program",
        "demo",
        "--source",
        "build",
        "--build-events",
        events,
    ];

    let (code, out) = setup.run(&args);
    assert_eq!(code, Some(0), "{out}");
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["appended"], 2);

    let (code, out) = setup.run(&args);
    assert_eq!(code, Some(0));
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (report["appended"].as_i64(), report["duplicates"].as_i64()),
        (Some(0), Some(2))
    );

    let (code, out) = setup.run(&["log", "--program", "demo"]);
    assert_eq!(code, Some(0));
    let logged: Vec<Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(logged.len(), 2);
    assert_eq!(logged[0]["id"], "build:s:r1:queued");
    assert_eq!(logged[0]["event_time"], "1970-01-01T00:00:01.000Z");
    assert_eq!(logged[0]["time_quality"], "exact");
    assert_eq!(logged[1]["payload"]["outcome"], "succeeded");
    assert_eq!(logged[1]["related"][0]["id"], "T-1");
}

#[trace("FR-088-AC-1", "FR-088-AC-6")]
#[test]
fn a_refused_line_exits_4_and_an_unreadable_source_exits_1_with_one_gap() {
    let setup = Setup::new();
    let events = setup.dir.path().join("build-events.jsonl");
    std::fs::write(
        &events,
        format!(
            "{}\n{}\n",
            build_line("started", 1_000, ""),
            build_line("started", 2_000, r#","surprise":1"#)
        ),
    )
    .unwrap();
    let events_arg = events.to_str().unwrap();
    let (code, out) = setup.run(&["ingest", "--program", "demo", "--build-events", events_arg]);
    assert_eq!(code, Some(4), "{out}");
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["appended"], 1);
    assert_eq!(report["refused"][0]["line"], 2);
    assert_eq!(report["refused"][0]["error"], "FE_UNKNOWN_FIELD");

    let missing = setup.dir.path().join("absent.jsonl");
    let missing = missing.to_str().unwrap();
    for _ in 0..2 {
        let (code, _) = setup.run(&["ingest", "--program", "demo", "--build-events", missing]);
        assert_eq!(code, Some(1));
    }
    let (_, out) = setup.run(&["log", "--program", "demo", "--source", "log"]);
    assert_eq!(
        out.lines().count(),
        1,
        "one gap however many times it was read: {out}"
    );

    let (code, _) = setup.run(&["ingest", "--program", "demo", "--source", "widget"]);
    assert_eq!(code, Some(3));
    let (code, _) = setup.run(&["ingest", "--program", "../x", "--build-events", missing]);
    assert_eq!(code, Some(4));
}
