// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Real watcher and relay, without live hosts, worker reports or tracker credentials.

use ix_board::program_review::{LaneRef, ProgramScope};
use ix_trace_rs::trace;
use redis::Commands;
use relay_core::{LaneWriter, PauseEnd};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[path = "support/relay.rs"]
mod relay_support;

use relay_support::{PREFIX, TestRelay};

const FIRST: &str = "host-a:demo:first";
const SECOND: &str = "host-b:demo:second";

struct Watcher(Child);

impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn isolated_cli(fixture: &TestRelay, home: &std::path::Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ix-board"));
    command
        .env_clear()
        .current_dir(home)
        .env("HOME", home)
        .env("PATH", "/nonexistent")
        .env("IX_BOARD_CONFIG_PATH", home.join("config.toml"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    fixture.env(&mut command);
    command
}

#[test]
#[trace("FR-058-AC-2", "FR-058-AC-3", "FR-058-AC-4", "FR-062-AC-4")]
fn watch_rechecks_only_changed_lanes_and_never_treats_events_as_authority() {
    let mut program = ProgramScope::new("DEMO");
    program.lanes = [FIRST, SECOND]
        .map(|address| LaneRef {
            address: address.to_owned(),
            slots: Some(1),
            binding: None,
        })
        .into();
    let fixture = TestRelay::with_programs([program]);
    let mut relay = fixture.connect();
    let mut db = redis::Client::open(fixture.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let operator = LaneWriter::new(&"operator".parse().unwrap(), None);
    let hold = PauseEnd::After(60_000);
    relay
        .pause_lane(&operator, SECOND, hold, "prior pause")
        .unwrap();
    let before: std::collections::BTreeSet<String> = db.keys(format!("{PREFIX}*")).unwrap();

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("config.toml"), "").unwrap();
    let mut watcher = Watcher(
        isolated_cli(&fixture, dir.path())
            .args(["lead", "recover", "--watch", "--program", "DEMO"])
            .spawn()
            .unwrap(),
    );
    let stdout = watcher.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if tx.send(line.unwrap()).is_err() {
                break;
            }
        }
    });
    let next = || {
        let line = rx
            .recv_timeout(Duration::from_secs(15))
            .expect("bounded watcher output");
        let report: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(report["program"], "DEMO");
        assert!(report["automation"].is_null());
        report["recovery"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                assert!(row["action"].is_null(), "{row}");
                (
                    row["lane"].as_str().unwrap().to_owned(),
                    row["outcome"].as_str().unwrap().to_owned(),
                )
            })
            .collect::<Vec<_>>()
    };
    let mut initial = next();
    initial.sort();
    assert_eq!(
        initial,
        [
            (FIRST.to_owned(), "UNKNOWN".into()),
            (SECOND.to_owned(), "PAUSED".into())
        ]
    );

    // A stale resume hint must not undo the actual pause. Even a single bad
    // filter would include the second lane in this batch or trigger a full pass.
    relay
        .pause_lane(&operator, FIRST, hold, "new pause")
        .unwrap();
    let mut batch = redis::pipe();
    batch.atomic();
    for (version, program, lane, kind, subject) in [
        (1, "DEMO", SECOND, "activity", "post_tool"),
        (1, "OTHER", SECOND, "activity", "worker_update"),
        (2, "DEMO", SECOND, "scope", "set"),
        (1, "DEMO", FIRST, "pause", "resume"),
        (1, "DEMO", FIRST, "pause", "resume"),
    ] {
        batch
            .cmd("XADD")
            .arg(format!("{PREFIX}coord-events"))
            .arg("*")
            .arg("v")
            .arg(version)
            .arg("program")
            .arg(program)
            .arg("lane")
            .arg(lane)
            .arg("kind")
            .arg(kind)
            .arg("subject")
            .arg(subject)
            .ignore();
    }
    batch.query::<()>(&mut db).unwrap();
    assert_eq!(next(), [(FIRST.to_owned(), "PAUSED".into())]);
    // A second real transition is a barrier for any duplicate first-lane scan.
    assert!(relay.resume_lane(SECOND).unwrap());
    assert_eq!(next(), [(SECOND.to_owned(), "UNKNOWN".into())]);
    drop(watcher);
    reader.join().unwrap();

    let stream = format!("{PREFIX}coord-events");
    let count: usize = db.xlen(&stream).unwrap();
    let result = isolated_cli(&fixture, dir.path())
        .args(["lead", "events", "--program", "DEMO", "--lane", FIRST])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    let events: Value = serde_json::from_slice(&result.stdout).unwrap();
    let hints = events["invalidations"].as_array().unwrap();
    assert!(hints.iter().all(|hint| hint["lane"] == FIRST));
    assert!(
        hints
            .iter()
            .any(|hint| hint["kind"] == "pause" && hint["subject"] == "pause")
    );
    assert_eq!(events["observations"], serde_json::json!([]));
    assert_eq!(db.xlen::<_, usize>(&stream).unwrap(), count);
    let after: std::collections::BTreeSet<String> = db.keys(format!("{PREFIX}*")).unwrap();
    assert_eq!(before, after, "observation created relay state");
    assert!(relay.lane_scopes().unwrap().is_empty());
    assert_eq!(relay.program_doc("DEMO").unwrap().unwrap().revision, 1);
}

#[test]
#[trace("FR-062-AC-3")]
fn journal_coalesces_identical_coverage_and_rejects_late_observations() {
    let fixture = TestRelay::with_programs([]);
    let mut db = redis::Client::open(fixture.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let stream = "t:board:lead:events:v1:DEMO";
    let marker = format!("{stream}:last:{FIRST}");
    for (ms, revision, accepted) in [
        (10, "a", 1),
        (11, "a", 1),
        (12, "b", 1),
        (10, "a", 0),
        (12, "c", 0),
    ] {
        let actual: i32 = redis::cmd("EVAL")
            .arg(include_str!("../src/lead/sources/append.lua"))
            .arg(2)
            .arg(&marker)
            .arg(stream)
            .arg(ms)
            .arg(revision)
            .arg(FIRST)
            .arg("{}")
            .arg(format!("guard-{ms}"))
            .query(&mut db)
            .unwrap();
        assert_eq!(actual, accepted);
    }
    assert_eq!(db.xlen::<_, usize>(stream).unwrap(), 2);
    assert_eq!(
        db.hget::<_, _, String>(&marker, "guard").unwrap(),
        "guard-12"
    );
    assert!(db.ttl::<_, i64>(&marker).unwrap() > 0);
    assert!(db.ttl::<_, i64>(stream).unwrap() > 0);
    assert!(!db.exists::<_, bool>("t:coord-events").unwrap());
}
