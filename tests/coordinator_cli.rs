// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exercise the installed command boundary without live fleet or credential dependencies.

use assert_cmd::Command;
use ix_board::coordinator::{Report, ResultKind};
use ix_trace_rs::trace;

fn command(config: &std::path::Path) -> Command {
    let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
    command.env("IX_BOARD_CONFIG_PATH", config);
    command
}

#[test]
#[trace("FR-054-AC-11", "FR-054-AC-8")]
fn explicit_adoption_rejects_invalid_roster_before_any_assignment_or_guard_state_write() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let config = directory.path().join("config.toml");
    let scope = directory.path().join("scope.toml");
    let roster = directory.path().join("roster.json");
    let state = directory.path().join("guard.sqlite3");
    std::fs::write(&scope, "program='demo'\ncoordinator='host-a:demo:plan'\n[[projects]]\nname='Demo'\nprimary_initiative='Demo'\n[[repos]]\nname='agent-ix/demo'\npurpose='demo'\n[[lanes]]\naddress='host-a:demo:code'\nowns='demo'\n").expect("scope");
    std::fs::write(
        &config,
        format!("[coordinator]\nstate_path={state:?}\n[programs.demo]\nscope={scope:?}\n"),
    )
    .expect("configuration");
    std::fs::write(&roster, "{malformed").expect("invalid roster");
    let output = command(&config)
        .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
        .args([
            "coordinator",
            "adopt",
            "--program",
            "demo",
            "--timeout",
            "2s",
            "--roster",
        ])
        .arg(&roster)
        .arg("--json")
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let report: serde_json::Value =
        serde_json::from_slice(&output).expect("typed adoption JSON boundary");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["adopted"], false);
    assert_eq!(report["baseline"], serde_json::Value::Null);
    assert_eq!(report["written_lanes"], serde_json::json!([]));
    assert!(
        report["errors"][0]
            .as_str()
            .expect("error")
            .contains("roster adoption")
    );
    assert!(
        !state.exists(),
        "invalid input must not create guard state or reach plan writes"
    );
    let draft = command(&config)
        .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
        .args([
            "coordinator",
            "adopt",
            "--program",
            "demo",
            "--draft",
            "--status-request",
            "draft-request",
            "--timeout",
            "2s",
            "--json",
        ])
        .assert()
        .code(1)
        .get_output()
        .clone();
    let failed_draft: serde_json::Value = serde_json::from_slice(&draft.stdout)
        .expect("read-only draft failure is typed JSON, not an unsupported flag");
    assert_eq!(failed_draft["adopted"], false);
    assert_eq!(failed_draft["written_lanes"], serde_json::json!([]));
    assert!(
        !state.exists(),
        "failed read-only draft cannot create a cache, baseline or budget store"
    );
}

#[test]
#[trace("FR-054-AC-1", "FR-054-AC-7")]
fn check_and_hook_have_distinct_exit_and_json_protocols_without_configuration() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let config = directory.path().join("config.toml");
    std::fs::write(&config, "").expect("empty explicit configuration");
    let output = command(&config)
        .args(["coordinator", "check", "--program", "missing", "--json"])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let report: Report = serde_json::from_slice(&output).expect("one versioned report");
    assert_eq!(report.result, ResultKind::Unknown);
    assert!(!report.complete);
    assert!(report.binding.is_none());
    let output = command(&config)
        .args(["coordinator", "hook", "--program", "missing"])
        .write_stdin(r#"{"hook_event_name":"Stop","session_id":"test-session"}"#)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output).expect("hook output"),
        serde_json::json!({})
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8")]
fn malformed_hook_cli_allows_stopping_with_valid_empty_json() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let config = directory.path().join("absent.toml");
    let output = command(&config)
        .args(["coordinator", "hook", "--program"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output).expect("fail-open JSON"),
        serde_json::json!({})
    );
}

#[test]
#[trace("FR-054-AC-1", "FR-054-AC-2", "FR-054-AC-8")]
fn failed_live_source_persists_unknown_and_refresh_attempt_without_consuming_fleet_state() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let config = directory.path().join("config.toml");
    let scope = directory.path().join("scope.toml");
    let state = directory.path().join("guard.sqlite3");
    std::fs::write(&scope, "program='demo'\ncoordinator='host-a:demo:plan'\n[[projects]]\nname='Demo'\nprimary_initiative='Demo'\n[[repos]]\nname='agent-ix/demo'\npurpose='demo'\n[[lanes]]\naddress='host-a:demo:code'\nowns='demo'\n").expect("explicit scope");
    let config_text = format!(
        "[coordinator]\nstate_path={:?}\n[programs.demo]\nscope={:?}\n",
        state, scope
    );
    std::fs::write(&config, config_text).expect("scratch guard config");
    let output = command(&config)
        .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
        .args([
            "coordinator",
            "check",
            "--program",
            "demo",
            "--timeout",
            "2s",
            "--json",
        ])
        .assert()
        .code(1)
        .get_output()
        .stdout
        .clone();
    let report: Report = serde_json::from_slice(&output).expect("supervised report");
    assert_eq!(report.result, ResultKind::Unknown);
    assert!(!report.complete);
    assert!(report.binding.is_none());
    assert!(state.exists());
    assert!(
        std::fs::read_dir(directory.path())
            .expect("scratch files")
            .any(|entry| entry
                .expect("file")
                .file_name()
                .to_string_lossy()
                .ends_with(".attempt"))
    );
    let db = rusqlite::Connection::open(&state).expect("guard state");
    let tables: u32 = db.query_row("SELECT count(*) FROM sqlite_master WHERE name IN ('tick','action','assignment_history')", [], |row| row.get(0)).expect("table count");
    assert_eq!(
        tables, 0,
        "guard storage never consumes fleet ladder or assignment tables"
    );
}
