// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board fleet status` through the real binary.

use assert_cmd::Command;
use ix_trace_rs::trace;

fn fleet_status(json: bool) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    fleet_status_with(json, &dir.path().join("ledger.sqlite3"))
}

fn fleet_status_with(json: bool, ledger: &std::path::Path) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let mut command = Command::cargo_bin("ix-board").unwrap();
    command
        .env("IX_BOARD_CONFIG_PATH", &config)
        .env("IX_RELAY_URL", "redis://127.0.0.1:1")
        .env("IX_BOARD_LEDGER_PATH", ledger)
        .env_remove("IX_PROMETHEUS_URL");
    if json {
        command.arg("--json");
    }
    command.args(["fleet", "status"]).output().unwrap()
}

#[trace("FR-034-AC-15")]
#[test]
fn json_and_text_report_an_unreadable_relay_with_the_partial_error_code() {
    let json = fleet_status(true);
    assert_eq!(json.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(value["evidence_complete"], false);
    assert_eq!(value["rows"].as_array().unwrap().len(), 0);
    assert_eq!(value["defects"][0]["kind"], "unreadable_source");
    assert_eq!(value["defects"][0]["source"], "relay");
    assert!(value["defects"][0].get("observed_ms").is_some());
    let text = fleet_status(false);
    assert_eq!(text.status.code(), Some(1));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("defect: unreadable_source source=relay"));
    assert!(text.trim_end().ends_with("evidence_complete: false"));
}

#[cfg(unix)]
#[test]
#[ignore = "SWM-674 live-source acceptance: requires redis-server and readable local Herdr topology"]
#[trace("FR-034-AC-15", "FR-034-AC-17", "FR-034-AC-38")]
fn registration_notice_and_source_defects_keep_cli_stdout_as_json() {
    use std::process::{Child, Stdio};
    use std::time::{Duration, Instant};

    struct RedisProcess(Child);
    impl Drop for RedisProcess {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let dir = tempfile::Builder::new()
        .prefix("swm674-")
        .tempdir_in("/tmp")
        .unwrap();
    let socket = dir.path().join("redis.sock");
    let mut server = RedisProcess(
        std::process::Command::new("redis-server")
            .args([
                "--port",
                "0",
                "--save",
                "",
                "--appendonly",
                "no",
                "--unixsocket",
            ])
            .arg(&socket)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("install redis-server for the SWM-674 live-source acceptance test"),
    );
    let url = format!("redis+unix://{}", socket.display());
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut relay = loop {
        match relay_core::Relay::connect(&url, Duration::from_millis(100)) {
            Ok(relay) => break relay.with_prefix("swm674:"),
            Err(error) => {
                assert!(
                    server.0.try_wait().unwrap().is_none(),
                    "scratch Redis exited: {error}"
                );
                assert!(
                    Instant::now() < deadline,
                    "scratch Redis not ready: {error}"
                );
                std::thread::yield_now();
            }
        }
    };
    let machine = relay_core::machine_name().unwrap();
    for (argv, inventory) in [(["agent", "list"], false), (["pane", "list"], true)] {
        let topology = std::process::Command::new("herdr")
            .args(argv)
            .output()
            .unwrap();
        let text = String::from_utf8(topology.stdout).unwrap();
        let parsed = if inventory {
            ix_board::fleet::contract::herdr::panes(&text)
        } else {
            ix_board::fleet::contract::herdr::agents(&text)
        };
        parsed.unwrap_or_else(|error| {
            panic!(
                "live-source prerequisite {argv:?}: {error}; stderr={}",
                String::from_utf8_lossy(&topology.stderr)
            )
        });
    }
    relay
        .register(&relay_core::Registration {
            name: "swm674-historical".parse().unwrap(),
            machine: machine.clone(),
            kind: "codex".into(),
            session_id: Some("swm674-closed-session".parse().unwrap()),
            cwd: None,
            codex_home: None,
            herdr_pane: Some("wZZ:pZZ".parse().unwrap()),
            place: None,
            last_seen_ms: 1,
        })
        .unwrap();
    relay
        .publish_lane_list(&"fixture".parse().unwrap(), &["fixture:team:lane".into()])
        .unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "[fleet]\nhost_timeout_secs = 5\n").unwrap();
    let relay_config = dir.path().join("relay.toml");
    std::fs::write(&relay_config, "").unwrap();
    let output = Command::cargo_bin("ix-board")
        .unwrap()
        .env("IX_BOARD_CONFIG_PATH", &config)
        .env("IX_BOARD_LEDGER_PATH", dir.path().join("ledger.sqlite3"))
        .env("IX_RELAY_CONFIG", &relay_config)
        .env("IX_RELAY_URL", &url)
        .env("IX_RELAY_PREFIX", "swm674:")
        .env("IX_RELAY_MACHINE", machine.as_str())
        .env_remove("IX_PROMETHEUS_URL")
        .args(["fleet", "status", "--json"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("1 closed-pane registration(s) retained as informational history"),
        "status={:?} stdout={} stderr={stderr}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(report["evidence_complete"], false);
    assert_eq!(report["rows"][0]["lane"], "fixture:team:lane");
    assert!(!report["defects"].as_array().unwrap().is_empty());
}

fn ledger_query(ledger: &std::path::Path, view: &str) -> std::process::Output {
    Command::cargo_bin("ix-board")
        .unwrap()
        .env("IX_BOARD_LEDGER_PATH", ledger)
        .env("IX_BOARD_CONFIG_PATH", ledger.with_extension("toml"))
        .args(["--json", "fleet", "ledger", "query", view])
        .output()
        .unwrap()
}

#[test]
fn status_writes_the_ledger_and_query_reads_the_defect_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = dir.path().join("ledger.sqlite3");
    std::fs::write(ledger.with_extension("toml"), "").unwrap();
    let first = fleet_status_with(true, &ledger);
    let first: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    // The relay is unreachable, so the run carries only host time: no relay first-seen exists.
    let seen = first["defects"][0]["observed_ms"].as_i64().unwrap();
    assert!(first["defects"][0].get("first_seen_ms").is_none());
    let second = fleet_status_with(true, &ledger);
    let second: serde_json::Value = serde_json::from_slice(&second.stdout).unwrap();
    assert!(second["defects"][0].get("first_seen_ms").is_none());
    let before = std::fs::read(&ledger).unwrap();
    let out = ledger_query(&ledger, "defect_rows");
    assert_eq!(out.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["view"], "defect_rows");
    assert_eq!(value["rows"].as_array().unwrap().len(), 2, "rows: {value}");
    assert_eq!(value["rows"][0]["source"], "relay");
    assert!(value["rows"][0]["first_seen_at"].is_null());
    assert_eq!(
        value["rows"][0]["first_seen_host_ms"].as_i64().unwrap(),
        seen
    );
    assert_eq!(value["rows"][1]["source"], "relay:session_turn");
    assert!(value["rows"][1]["first_seen_at"].is_null());
    assert_eq!(std::fs::read(&ledger).unwrap(), before);
    let none = dir.path().join("none.sqlite3");
    std::fs::write(none.with_extension("toml"), "").unwrap();
    let missing = ledger_query(&none, "defect_rows");
    assert_eq!(missing.status.code(), Some(3));
}

#[trace("FR-039-AC-5")]
#[test]
fn status_with_an_unwritable_ledger_reports_ledger_unwritable() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = dir.path().join("a-directory");
    std::fs::create_dir(&ledger).unwrap();
    let out = fleet_status_with(true, &ledger);
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["evidence_complete"], false);
    let kinds: Vec<&str> = value["defects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["kind"].as_str().unwrap())
        .collect();
    assert!(kinds.contains(&"ledger_unwritable"), "{kinds:?}");
    assert!(kinds.contains(&"unreadable_source"), "{kinds:?}");
}

#[test]
#[trace("FR-038-AC-25")]
fn tick_clock_overflow_refuses_with_json_before_reading_any_source() {
    let out = Command::cargo_bin("ix-board")
        .unwrap()
        .args([
            "--json",
            "fleet",
            "tick",
            "--timeout",
            "18446744073709551615s",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["evidence_complete"], false);
    assert_eq!(value["tick_id"], 0);
    assert!(
        value["unavailable"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("supported clock range")
    );
}

fn capacity(ledger: &std::path::Path, args: &[&str]) -> std::process::Output {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    Command::cargo_bin("ix-board")
        .unwrap()
        .env("IX_BOARD_CONFIG_PATH", &config)
        .env("IX_BOARD_LEDGER_PATH", ledger)
        .env_remove("IX_PROMETHEUS_URL")
        .args(["--json", "fleet", "capacity"])
        .args(args)
        .output()
        .unwrap()
}

#[trace("FR-041-AC-14")]
#[test]
fn capacity_commands_accept_the_hosts_of_the_newest_engine_run_with_no_host_list_configured() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = dir.path().join("ledger.sqlite3");
    drop(
        ix_board::fleet::ledger::Ledger::open(&ledger, &ix_board::fleet::FleetConfig::default())
            .unwrap(),
    );
    rusqlite::Connection::open(&ledger)
        .unwrap()
        .execute_batch(
            "INSERT INTO run(kind,relay_ms,tick_interval_s) VALUES('status',1000000,300);
             INSERT INTO lane_tick(run_seq,lane,host,class,observed_ms,evidence)
               VALUES(1,'host-a:team:lane','host-a','IDLE',1000000,'{}');",
        )
        .unwrap();
    let start = capacity(
        &ledger,
        &[
            "start",
            "host-a",
            "--trigger",
            "first",
            "--at-ms",
            "1000001",
        ],
    );
    assert!(
        start.status.success(),
        "{}",
        String::from_utf8_lossy(&start.stderr)
    );
    let unknown = capacity(
        &ledger,
        &[
            "start",
            "host-z",
            "--trigger",
            "first",
            "--at-ms",
            "1000002",
        ],
    );
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("host-z"));
    let drain = capacity(
        &ledger,
        &[
            "drain",
            "host-a",
            "host-a:team:lane",
            "--reason",
            "memory_below_reserve",
            "--at-ms",
            "1000003",
        ],
    );
    assert!(
        drain.status.success(),
        "{}",
        String::from_utf8_lossy(&drain.stderr)
    );
    let remove = capacity(
        &ledger,
        &["remove", "host-a", "host-a:team:lane", "--at-ms", "1000004"],
    );
    assert!(
        remove.status.success(),
        "{}",
        String::from_utf8_lossy(&remove.stderr)
    );
}
