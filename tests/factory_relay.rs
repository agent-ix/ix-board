// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board factory` and the plan commands through the real binary and a real Redis: the log
//! is one stream in the relay, written atomically with the program document. Uses a throwaway
//! Docker container unless IX_RELAY_TEST_URL points to a Redis for isolated test keys.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/relay.rs"]
mod relay_support;
use relay_support::TestRelay;

use ix_board::program_review::ProgramScope;
use ix_board::program_store::{ProgramStore, RelayStore, StoreError};
use ix_trace_rs::trace;
use serde_json::Value;

impl TestRelay {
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

#[test]
#[trace("FR-089-AC-1", "FR-090-AC-1")]
fn handoff_version_one_remains_readable_by_installed_consumers() {
    use ix_board::factory::{
        event::{ActivityRecorded, NewEvent, Payload},
        log::FactoryLog,
        model::{ProgramId, Subject, Timestamp},
    };
    let mut scope = ProgramScope::new("demo");
    scope.plan = serde_json::from_value(serde_json::json!({
        "changes": [{"ticket":"EX-1","repository":"example/repo","status":{
            "lifecycle":"EXAMPLE-JOB","state":"Listed","since_ms":0
        }}],
        "handoffs": {
            "paths":[{"change":"EX-1","lifecycle":"legacy","operations":[
                {"change":"EX-1","from":"Listed","operation":"clear","to":"Cleared"}
            ]}],
            "outputs":[],"uses":[],"observations":[]
        }
    }))
    .unwrap();
    let relay = TestRelay::isolated([scope, ProgramScope::new("legacy-log")]);
    let mut store = relay.store();
    let id = ProgramId::new("demo").unwrap();
    let activity = serde_json::from_value(serde_json::json!({
        "at_ms":1,"by":"host:demo:editor","command":"handoff edit","item":"demo",
        "from":"{\"record\":\"uses\",\"key\":{\"provider\":\"outside\",\"output\":\"decision\"},\"value\":[]}",
        "to":"{\"record\":\"uses\",\"key\":{\"provider\":\"outside\",\"output\":\"decision\"},\"value\":[]}"
    })).unwrap();
    let at = Timestamp::from_millis(1).unwrap();
    let fact = NewEvent::exact(
        "demo:1:0",
        at,
        Subject::Program(id.clone()),
        Payload::PlanActivityRecorded(ActivityRecorded {
            revision: 1,
            activity,
        }),
    )
    .unwrap();
    FactoryLog::new(&mut store, &id)
        .append(vec![fact.clone()], at)
        .unwrap();
    let legacy = ProgramId::new("legacy-log").unwrap();
    let mut compatible = fact;
    compatible.subject = Subject::Program(legacy.clone());
    FactoryLog::new(&mut store, &legacy)
        .append(vec![compatible], at)
        .unwrap();

    let (code, body) = relay.run(&["factory", "view", "--program", "demo", "--gantt-details"]);
    assert_eq!(code, Some(0), "{body}");
    let view: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(view["format"], "factory-view/1");
    assert!(view["gantt"].get("handoffs").is_none());

    if let Some(board) = std::env::var_os("IX_BOARD_TEST_INSTALLED_READER") {
        let logged = relay
            .env(&mut std::process::Command::new(board))
            .args(["factory", "log", "--program", "legacy-log"])
            .output()
            .unwrap();
        assert!(logged.status.success(), "{:?}", logged.stderr);
        let decoded: Value = serde_json::from_slice(&logged.stdout).unwrap();
        assert_eq!(decoded["format"], "factory-event/1");
        assert_eq!(decoded["kind"], "activity_recorded");
    }
    if let Some(panels) = std::env::var_os("IX_BOARD_TEST_INSTALLED_PANELS") {
        let out = tempfile::tempdir().unwrap();
        let published = relay
            .env(&mut std::process::Command::new(panels))
            .args(["gantt", "--out"])
            .arg(out.path())
            .args([
                "--board",
                env!("CARGO_BIN_EXE_ix-board"),
                "--gantt-details",
                "--timeline-only",
                "demo",
            ])
            .output()
            .unwrap();
        let panel: Value = serde_json::from_slice(
            &std::fs::read(out.path().join("gantt.json")).unwrap_or_else(|error| {
                panic!("{error}: {}", String::from_utf8_lossy(&published.stderr))
            }),
        )
        .unwrap();
        assert!(panel["plans"][0]["unavailable"].is_null(), "{panel}");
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
    let redis = TestRelay::isolated([ProgramScope::new("demo")]);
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

    let rebuilt = TestRelay::isolated([ProgramScope::new("demo")]);
    let (code, out) = rebuilt.run(&[&args[..], &["--since", "999999h"]].concat());
    assert_eq!(code, Some(0), "{out}");
    let (_, out) = rebuilt.run(&["factory", "log", "--program", "demo"]);
    let mut rebuilt: Vec<Value> = out
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let mut live = logged;
    for log in [&mut live, &mut rebuilt] {
        for event in log {
            assert_eq!(event["time_quality"], "exact");
            event.as_object_mut().unwrap().remove("observed_time");
        }
    }
    assert_eq!(live, rebuilt);

    // A repeated conflict is answered once, even in a batch containing the same fact twice.
    let changed = build_line("ended", 9_000, r#","outcome":"failed","ran":true"#);
    std::fs::write(events, format!("{changed}\n{changed}\n")).unwrap();
    let (code, report) = redis.run(&args);
    assert_eq!(code, Some(0), "{report}");
    let (_, retry) = redis.run(&args);
    let report: Value = serde_json::from_str(&retry).unwrap();
    assert_eq!(report["duplicates"], 2);
    let (_, log) = redis.run(&["factory", "log", "--program", "demo", "--source", "log"]);
    assert_eq!(log.lines().count(), 1);
    assert!(log.contains("source_conflict"), "{log}");
}

#[trace("FR-088-AC-1", "FR-088-AC-6", "FR-088-AC-24")]
#[test]
fn a_refused_line_exits_4_an_unreadable_source_exits_1_and_a_relay_that_is_down_exits_4() {
    let redis = TestRelay::isolated([ProgramScope::new("demo")]);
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
    for (group, action) in [
        ("factory", "log"),
        ("factory", "ingest"),
        ("factory", "replay"),
        ("plan", "show"),
        ("plan", "next"),
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"))
            .env("IX_RELAY_URL", "redis://127.0.0.1:1")
            .env("IX_RELAY_PREFIX", &redis.prefix)
            .env("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml")
            .env(
                "IX_BOARD_PLAN_CHANGE_PACK",
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/tests/fixtures/plan-packs/change"
                ),
            )
            .args(["--json", group, action, "--program", "demo"])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(4),
            "{group} {action}: {output:?}"
        );
        let error: Value = serde_json::from_slice(&output.stdout).unwrap();
        let key = if group == "plan" { "error" } else { "code" };
        assert_eq!(error[key], "FE_STORE", "{group} {action}: {error}");
    }
}

#[trace("FR-088-AC-4", "FR-088-AC-20", "FR-088-AC-22")]
#[test]
fn a_plan_command_and_an_ingest_write_one_stream_and_the_step_is_atomic() {
    let redis = TestRelay::isolated([ProgramScope::new("DEMO")]);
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

    let (code, replay) = redis.run(&["factory", "replay", "--program", "DEMO"]);
    assert_eq!(code, Some(0), "{replay}");
    let report: Value = serde_json::from_str(&replay).unwrap();
    assert_eq!(report["format"], "factory-replay/1");
    assert_eq!(report["revision"], 2);
    assert_eq!(report["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        redis.run(&["factory", "replay", "--program", "DEMO"]).1,
        replay
    );

    // The transaction writes the document and the events together, or neither: a taken event id
    // refuses the step and leaves the document as it was.
    let mut store = redis.store();
    let program = store.get("DEMO").unwrap().unwrap();
    let taken = ix_board::factory::stream::Candidate {
        id: "plan:DEMO:3:0".to_owned(),
        payload: "{}".to_owned(),
        line: "x".to_owned(),
    };
    store
        .append_events("DEMO", std::slice::from_ref(&taken), None)
        .unwrap();
    let mut other = taken.clone();
    other.payload = "{\"other\":1}".to_owned();
    let refused = store
        .put_with_events(
            "DEMO",
            Some(program.revision),
            &program.body,
            "test",
            &vec![other].into(),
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
            &vec![taken].into(),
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
        .put_with_events(
            "DEMO",
            Some(program.revision),
            &program.body,
            "test",
            &Default::default(),
        )
        .unwrap();
    assert_eq!(written.revision, program.revision + 1);
}

#[trace("FR-088-AC-13", "FR-088-AC-22")]
#[test]
fn two_hosts_append_to_one_stream_and_each_event_is_in_it_once() {
    let redis = TestRelay::isolated([ProgramScope::new("DEMO")]);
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
                    store.append_events("DEMO", &[candidate], None).unwrap();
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

#[trace("FR-088-AC-20", "FR-088-AC-22")]
#[test]
fn a_broken_log_refuses_the_document_and_delete_clears_the_stream_at_the_right_revision() {
    use redis::Commands;
    let redis = TestRelay::isolated([ProgramScope::new("DEMO")]);
    let mut store = redis.store();
    let before = store.get("DEMO").unwrap().unwrap();
    let event = ix_board::factory::stream::Candidate {
        id: "plan:DEMO:2:0".into(),
        payload: "{}".into(),
        line: "test".into(),
    };
    let mut conn = redis::Client::open(redis.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let key = format!("{}factory:DEMO:log", redis.prefix);
    let () = conn.set(&key, "wrong type").unwrap();
    let write = |store: &mut RelayStore, events: &[ix_board::factory::stream::Candidate]| {
        store.put_with_events(
            "DEMO",
            Some(before.revision),
            &before.body,
            "test",
            &events.to_vec().into(),
        )
    };
    assert!(write(&mut store, std::slice::from_ref(&event)).is_err());
    assert_eq!(store.get("DEMO").unwrap().unwrap(), before);
    let _: usize = conn.del(key).unwrap();
    assert!(matches!(
        write(&mut store, &[event.clone(), event.clone()]),
        Err(StoreError::EventTaken { .. })
    ));
    assert!(store.event_lines("DEMO").unwrap().is_empty());
    // A forecast issued after the plan read the stream invalidates that step even if
    // no one edited the program document.
    let stale = ix_board::factory::stream::EventBatch {
        events: vec![event.clone()],
        read_len: Some(1),
    };
    assert!(matches!(
        store.put_with_events("DEMO", Some(before.revision), &before.body, "test", &stale),
        Err(StoreError::StreamChanged)
    ));
    assert_eq!(store.get("DEMO").unwrap().unwrap(), before);
    let after = write(&mut store, &[event]).unwrap();
    assert_eq!(store.get("DEMO").unwrap().unwrap(), after);
    assert!(matches!(
        store.delete("DEMO", before.revision),
        Err(StoreError::RevisionMismatch { .. })
    ));
    assert_eq!(store.event_lines("DEMO").unwrap(), ["test"]);
    assert!(store.delete("DEMO", after.revision).unwrap());
    store.put("DEMO", None, &before.body, "test").unwrap();
    assert!(store.event_lines("DEMO").unwrap().is_empty());
}
