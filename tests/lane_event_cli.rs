// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Local hook and collector command contracts.

use assert_cmd::Command;
use ix_trace_rs::trace;
use std::fs;

#[test]
#[trace("FR-052-AC-1", "FR-052-AC-2", "FR-052-AC-3")]
fn lane_event_cli_hooks_always_succeed_and_collect_without_credentials() {
    let home = tempfile::tempdir().unwrap();
    for input in [
        r#"{"hook_event_name":"UserPromptSubmit","session_id":"cli-session"}"#,
        "bad-json",
    ] {
        Command::cargo_bin("ix-board")
            .unwrap()
            .args(["lane-event", "emit"])
            .env("HOME", home.path())
            .env("IX_LANE", "test:workspace:worker")
            .env_remove("LINEAR_API_KEY")
            .write_stdin(input)
            .assert()
            .success()
            .stdout("");
    }
    let spool = home.path().join(".ix/lane-events");
    let file = fs::read_dir(&spool)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .unwrap();
    let stream = fs::read_to_string(file).unwrap();
    let lines: Vec<_> = stream.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("user_prompt_submit"));
    assert!(lines[1].contains("unparsed"));
    let output = home.path().join("metrics.prom");
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["lane-events", "collect", "--textfile"])
        .arg(&output)
        .env("HOME", home.path())
        .env_remove("LINEAR_API_KEY")
        .assert()
        .success();
    let metrics = fs::read_to_string(output).unwrap();
    assert!(metrics.contains("kind=\"unparsed\"} 1\n"));
    assert!(metrics.contains("ix_lane_open_turn{lane=\"test:workspace:worker\","));
    // An unwritable home and invalid arguments still cannot fail a hook.
    let missing = home.path().join("not-a-directory");
    fs::write(&missing, "x").unwrap();
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["lane-event", "emit"])
        .env("HOME", &missing)
        .env("IX_LANE", "test:workspace:worker")
        .write_stdin("{}")
        .assert()
        .success();
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["lane-event", "emit", "--invalid"])
        .assert()
        .success();
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["lane-event", "--json", "emit", "--invalid"])
        .assert()
        .success();
}

#[test]
#[trace("FR-052-AC-1")]
fn lane_event_cli_codex_notify_argument_and_relay_environment_binding() {
    let home = tempfile::tempdir().unwrap();
    Command::cargo_bin("ix-board")
        .unwrap()
        .args([
            "lane-event",
            "emit",
            r#"{"type":"agent-turn-complete","thread-id":"thread-a","turn-id":"turn-a"}"#,
        ])
        .env("HOME", home.path())
        .env_remove("IX_LANE")
        .env("IX_RELAY_IDENTITY", "test:workspace:worker")
        .assert()
        .success();
    let file = fs::read_dir(home.path().join(".ix/lane-events"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .unwrap();
    let event: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    assert_eq!(event["kind"], "stop");
    assert_eq!(event["session"], "thread-a");
    assert_eq!(event["turn"], "turn-a");
    assert_eq!(event["lane"], "test:workspace:worker");
    assert!(!event["host"].as_str().unwrap().is_empty());
}

#[test]
#[ignore = "explicit local hook latency benchmark on a healthy filesystem"]
#[trace("FR-052-AC-1")]
fn lane_event_cli_latency_benchmark() {
    let home = tempfile::tempdir().unwrap();
    // Measure installed, warmed hook execution separately from the operating
    // system's first-launch verification of a newly linked executable.
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["lane-event", "emit"])
        .env("HOME", home.path())
        .env("IX_LANE", "test:workspace:worker")
        .write_stdin("{}")
        .assert()
        .success();
    let mut maximum = std::time::Duration::ZERO;
    for _ in 0..20 {
        let start = std::time::Instant::now();
        Command::cargo_bin("ix-board")
            .unwrap()
            .args(["lane-event", "emit"])
            .env("HOME", home.path())
            .env("IX_LANE", "test:workspace:worker")
            .write_stdin(r#"{"hook_event_name":"Stop","session_id":"latency"}"#)
            .assert()
            .success();
        maximum = maximum.max(start.elapsed());
    }
    eprintln!("maximum hook process latency over 20 samples: {maximum:?}");
    assert!(
        maximum < std::time::Duration::from_millis(50),
        "{maximum:?}"
    );
}

#[test]
#[trace("FR-052-AC-1", "FR-052-AC-3")]
fn lane_event_cli_commands_appear_in_root_help_and_accept_global_options() {
    Command::cargo_bin("ix-board")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::contains("lane-event"))
        .stdout(predicates::str::contains("lane-events"));
    let home = tempfile::tempdir().unwrap();
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["--json", "lane-event", "emit"])
        .env("HOME", home.path())
        .env("IX_LANE", "test:workspace:worker")
        .write_stdin("{}")
        .assert()
        .success();
}

#[test]
#[trace("FR-052-AC-1", "FR-052-AC-3")]
fn lane_event_cli_global_options_after_subcommand_emit_and_collect() {
    let home = tempfile::tempdir().unwrap();
    for args in [
        ["--json", "lane-event", "emit"],
        ["lane-event", "emit", "--json"],
    ] {
        Command::cargo_bin("ix-board")
            .unwrap()
            .args(args)
            .env("HOME", home.path())
            .env("IX_LANE", "test:workspace:worker")
            .write_stdin(r#"{"hook_event_name":"Notification","session_id":"cli-session"}"#)
            .assert()
            .success();
    }
    let file = fs::read_dir(home.path().join(".ix/lane-events"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "jsonl"))
        .unwrap();
    assert_eq!(fs::read_to_string(file).unwrap().lines().count(), 2);
    let output = home.path().join("metrics.prom");
    Command::cargo_bin("ix-board")
        .unwrap()
        .args(["lane-events", "collect", "--textfile"])
        .arg(&output)
        .arg("--json")
        .env("HOME", home.path())
        .assert()
        .success();
    assert!(
        fs::read_to_string(output)
            .unwrap()
            .contains("kind=\"notification\"} 2\n")
    );
}
