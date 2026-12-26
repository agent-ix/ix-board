// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board factory` and the plan commands through the real binary and a real Redis: the log
//! is one stream in the relay, written atomically with the program document. Set
//! `IX_RELAY_TEST_URL` to a Redis the test may write its own `test:` keys in; without it the
//! tests say so and pass.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use ix_board::program_review::ProgramScope;
use ix_board::program_store::{ProgramStore, RelayStore, StoreError};
use ix_trace_rs::trace;
use serde_json::Value;

/// The Redis of the test, with a key prefix of its own that is emptied on drop.
struct Redis {
    url: String,
    prefix: String,
}

impl Redis {
    fn open(test: &str) -> Option<Self> {
        let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
            eprintln!("skipping {test}: IX_RELAY_TEST_URL unset");
            return None;
        };
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Some(Self {
            url,
            prefix: format!("test:{}:{test}:{nonce}:", std::process::id()),
        })
    }

    fn store(&self) -> RelayStore {
        RelayStore::open(&self.url, &self.prefix, Duration::from_secs(5)).unwrap()
    }

    fn program(&self, name: &str) {
        let body = ProgramScope::new(name).to_body().unwrap();
        self.store().put(name, None, &body, "test").unwrap();
    }

    fn run(&self, args: &[&str]) -> (Option<i32>, String) {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"))
            .env("IX_RELAY_URL", &self.url)
            .env("IX_RELAY_PREFIX", &self.prefix)
            .env("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml")
            .env("PATH", "/nonexistent")
            .env(
                "IX_BOARD_PLAN_CHANGE_PACK",
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/plan-packs/change"
                ),
            )
            .arg("--json")
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
        )
    }
}

impl Drop for Redis {
    fn drop(&mut self) {
        let client = redis::Client::open(self.url.as_str()).unwrap();
        let mut connection = client.get_connection().unwrap();
        let mut cursor = 0_u64;
        loop {
            let Ok((next, keys)): Result<(u64, Vec<String>), _> = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(format!("{}*", self.prefix))
                .arg("COUNT")
                .arg(1000)
                .query(&mut connection)
            else {
                break;
            };
            for key in keys {
                let _: Result<i64, _> = redis::cmd("DEL").arg(key).query(&mut connection);
            }
            if next == 0 {
                break;
            }
            cursor = next;
        }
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
    let Some(redis) = Redis::open("ingest_once") else {
        return;
    };
    redis.program("demo");
    let dir = tempfile::tempdir().unwrap();
    let events = dir.path().join("build-events.jsonl");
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
        "factory",
        "ingest",
        "--program",
        "demo",
        "--source",
        "build",
        "--build-events",
        events,
    ];
    let (code, out) = redis.run(&args);
    assert_eq!(code, Some(0), "{out}");
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["appended"], 2);
    let (code, out) = redis.run(&args);
    assert_eq!(code, Some(0));
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (report["appended"].as_i64(), report["duplicates"].as_i64()),
        (Some(0), Some(2))
    );
    let (code, out) = redis.run(&["factory", "log", "--program", "demo"]);
    assert_eq!(code, Some(0));
    let logged: Vec<Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(logged.len(), 2);
    assert_eq!(logged[0]["id"], "build:s:r1:queued");
    assert_eq!(logged[1]["payload"]["outcome"], "succeeded");
}

#[trace("FR-088-AC-1", "FR-088-AC-6", "FR-088-AC-24")]
#[test]
fn a_refused_line_exits_4_an_unreadable_source_exits_1_and_a_relay_that_is_down_exits_4() {
    let Some(redis) = Redis::open("refused_line") else {
        return;
    };
    redis.program("demo");
    let dir = tempfile::tempdir().unwrap();
    let events = dir.path().join("build-events.jsonl");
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
    let ingest = |file: &str| {
        redis.run(&[
            "factory",
            "ingest",
            "--program",
            "demo",
            "--build-events",
            file,
        ])
    };
    let (code, out) = ingest(events_arg);
    assert_eq!(code, Some(4), "{out}");
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["appended"], 1);
    assert_eq!(report["refused"][0]["line"], 2);
    assert_eq!(report["refused"][0]["error"], "FE_UNKNOWN_FIELD");

    let missing = dir.path().join("absent.jsonl");
    let missing = missing.to_str().unwrap();
    for _ in 0..2 {
        assert_eq!(ingest(missing).0, Some(1));
    }
    let (_, out) = redis.run(&["factory", "log", "--program", "demo", "--source", "log"]);
    assert_eq!(out.lines().count(), 1, "one gap however often it was read");
    let (code, _) = redis.run(&[
        "factory",
        "ingest",
        "--program",
        "nobody",
        "--build-events",
        missing,
    ]);
    assert_eq!(code, Some(3), "a program with no document has no log");

    // With the relay down nothing is read or written and the command exits 4.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"))
        .env("IX_RELAY_URL", "redis://127.0.0.1:1")
        .env("IX_RELAY_PREFIX", &redis.prefix)
        .env("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml")
        .args(["--json", "factory", "log", "--program", "demo"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
}

#[trace("FR-088-AC-20", "FR-088-AC-22")]
#[test]
fn a_plan_command_and_an_ingest_write_one_stream_and_the_step_is_atomic() {
    let Some(redis) = Redis::open("one_stream") else {
        return;
    };
    redis.program("DEMO");
    let (code, out) = redis.run(&[
        "plan",
        "--program",
        "DEMO",
        "add",
        "EX-1",
        "--repository",
        "example-org/parcels",
    ]);
    assert_eq!(code, Some(0), "{out}");
    let dir = tempfile::tempdir().unwrap();
    let events = dir.path().join("build-events.jsonl");
    std::fs::write(&events, format!("{}\n", build_line("started", 1_000, ""))).unwrap();
    let (code, out) = redis.run(&[
        "factory",
        "ingest",
        "--program",
        "DEMO",
        "--build-events",
        events.to_str().unwrap(),
    ]);
    assert_eq!(code, Some(0), "{out}");
    let (_, out) = redis.run(&["factory", "log", "--program", "DEMO"]);
    let ids: Vec<String> = out
        .lines()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["id"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(ids, ["plan:DEMO:2:0", "build:s:r1:started"]);

    // The script writes the document and the events together, or neither: a taken event id
    // refuses the step and leaves the document as it was.
    let mut store = redis.store();
    let program = store.get("DEMO").unwrap().unwrap();
    let taken = ix_board::factory::stream::Candidate {
        id: "plan:DEMO:3:0".to_owned(),
        payload: "{}".to_owned(),
        line: "x".to_owned(),
    };
    store
        .append_events("DEMO", std::slice::from_ref(&taken))
        .unwrap();
    let mut other = taken.clone();
    other.payload = "{\"other\":1}".to_owned();
    let refused = store
        .put_with_events(
            "DEMO",
            Some(program.revision),
            &program.body,
            "test",
            &[other],
        )
        .unwrap_err();
    assert!(
        matches!(refused, StoreError::EventTaken { conflict: true, .. }),
        "{refused:?}"
    );
    assert_eq!(
        store.get("DEMO").unwrap().unwrap().revision,
        program.revision
    );
    let same = store
        .put_with_events(
            "DEMO",
            Some(program.revision),
            &program.body,
            "test",
            &[taken],
        )
        .unwrap_err();
    assert!(matches!(
        same,
        StoreError::EventTaken {
            conflict: false,
            ..
        }
    ));
    // A write with no events is the relay's own write.
    let written = store
        .put_with_events("DEMO", Some(program.revision), &program.body, "test", &[])
        .unwrap();
    assert_eq!(written.revision, program.revision + 1);
}

#[trace("FR-088-AC-13", "FR-088-AC-22")]
#[test]
fn two_hosts_append_to_one_stream_and_each_event_is_in_it_once() {
    let Some(redis) = Redis::open("two_hosts") else {
        return;
    };
    redis.program("DEMO");
    let handles: Vec<_> = (0..2)
        .map(|host| {
            let mut store = redis.store();
            std::thread::spawn(move || {
                for n in 0..30 {
                    // Both hosts append the shared events 0..10 and their own the rest.
                    let id = if n < 10 {
                        format!("repo:o/r#1:pushed:{n}")
                    } else {
                        format!("repo:o/r#1:pushed:h{host}-{n}")
                    };
                    let candidate = ix_board::factory::stream::Candidate {
                        id,
                        payload: "{\"head\":\"a\"}".to_owned(),
                        line: format!("line {host} {n}"),
                    };
                    store.append_events("DEMO", &[candidate]).unwrap();
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let mut store = redis.store();
    assert_eq!(store.event_lines("DEMO").unwrap().len(), 10 + 2 * 20);
}
