// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Actual refresh-hook CLI boundaries that must skip all remote source work.

use std::time::Duration;

use assert_cmd::Command;
use ix_board::program_review::LaneRef;
use ix_board::program_review::ProgramScope;
use ix_board::work_scope::{Scope, ScopeRef, ScopeRefKind};
use ix_trace_rs::trace;

#[path = "support/relay.rs"]
mod relay_support;

#[test]
#[trace("FR-054-AC-25")]
fn coordinator_strict_continuation_blocks_if_the_program_cannot_be_read() {
    for input in [
        r#"{"hook_event_name":"Stop","session_id":"native-session","stop_hook_active":true}"#,
        "{truncated",
    ] {
        let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
        let output = command
            .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
            .args([
                "coordinator",
                "hook",
                "--program",
                "demo",
                "--refresh",
                "--require-complete",
                "--timeout",
                "2s",
            ])
            .write_stdin(input)
            .timeout(Duration::from_secs(5))
            .assert()
            .success()
            .get_output()
            .clone();
        let decision: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(decision["decision"], "block");
    }
}

#[test]
#[trace("FR-054-AC-25")]
fn coordinator_scoped_refresh_continuation_cannot_end_after_one_nudge() {
    let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
    let output = command
        .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
        .args([
            "coordinator",
            "hook",
            "--program",
            "demo",
            "--refresh",
            "--timeout",
            "2s",
        ])
        .write_stdin(
            r#"{"hook_event_name":"Stop","session_id":"native-session","stop_hook_active":true}"#,
        )
        .timeout(Duration::from_secs(5))
        .assert()
        .success()
        .get_output()
        .clone();
    let decision: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(decision["decision"], "block");
}

#[test]
#[trace("FR-054-AC-25")]
fn coordinator_hook_resolves_mixed_case_program_from_a_real_roster() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let state = directory.path().join("guard.sqlite3");
    let config = directory.path().join("config.toml");
    std::fs::write(&config, format!("[coordinator]\nstate_path={state:?}\n"))
        .expect("scratch guard configuration");

    let mut program = ProgramScope::new("AIDLC");
    program.coordinator = Some("test-host:aidlc:coord".into());
    program.enforce = true;
    program.linear_team = Some("SWM".into());
    program.lanes.push(LaneRef {
        address: "test-host:aidlc:worker".into(),
        slots: None,
        binding: None,
    });
    program.scope = Some(Scope::new(
        vec![ScopeRef {
            kind: ScopeRefKind::Ticket,
            id: "SWM-1389".into(),
            label: Some("Case-sensitive coordinator regression".into()),
        }],
        None,
        "test-host:aidlc:coord",
    ));
    let relay = relay_support::TestRelay::with_programs([program]);

    let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
    let output = command
        .envs(relay.vars())
        .env("IX_BOARD_CONFIG_PATH", &config)
        .env("IX_RELAY_MACHINE", "test-host")
        .env("HERDR_PANE_ID", "w1:p1")
        .args([
            "coordinator",
            "hook",
            "--program",
            "AIDLC",
            "--refresh",
            "--require-complete",
            "--require-halt",
            "--timeout",
            "2s",
        ])
        .write_stdin(
            r#"{"hook_event_name":"Stop","session_id":"native-session","stop_hook_active":true}"#,
        )
        .timeout(Duration::from_secs(5))
        .assert()
        .success()
        .get_output()
        .clone();
    let decision: serde_json::Value = serde_json::from_slice(&output.stdout).expect("hook JSON");
    assert_eq!(decision["decision"], "block");
    let reason = decision["reason"].as_str().expect("block reason");
    assert!(
        reason.contains("fresh coordinator identity unavailable"),
        "the exact AIDLC program and its real roster must resolve before the intentional missing-caller block: {decision}"
    );
    assert!(
        !reason.contains("no program aidlc"),
        "program lookup must preserve the registered case: {decision}"
    );
    assert!(
        !state.exists(),
        "missing verified identity must stop before a coordinator report is written"
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8")]
fn refresh_flags_keep_skip_cases_valid_json_without_creating_state_or_attempts() {
    for (name, input) in [
        (
            "non-stop",
            r#"{"hook_event_name":"UserPromptSubmit","session_id":"native-session"}"#,
        ),
        (
            "subagent",
            r#"{"hook_event_name":"Stop","session_id":"native-session","agent_id":"child-session"}"#,
        ),
        (
            "observation",
            r#"{"hook_event_name":"Stop","session_id":"native-session","agent_type":"program-manager"}"#,
        ),
        ("malformed-input", "{not-json}"),
    ] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let config = directory.path().join("config.toml");
        let state = directory.path().join("guard.sqlite3");
        std::fs::write(&config, format!("[coordinator]\nstate_path={state:?}\n"))
            .expect("scratch guard configuration");
        let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
        let output = command
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
            .args([
                "coordinator",
                "hook",
                "--program",
                "demo",
                "--refresh",
                "--timeout",
                "2s",
            ])
            .write_stdin(input)
            .timeout(Duration::from_secs(5))
            .assert()
            .success()
            .get_output()
            .clone();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output.stdout)
                .expect("one valid Claude JSON object"),
            serde_json::json!({}),
            "skip case {name}"
        );
        assert!(
            !String::from_utf8_lossy(&output.stderr).contains("unexpected argument"),
            "the actual CLI must recognize --refresh/--timeout before applying skip case {name}"
        );
        assert!(
            !state.exists(),
            "skip case {name} must return before opening guard state"
        );
        let files = std::fs::read_dir(directory.path())
            .expect("scratch files")
            .map(|entry| {
                entry
                    .expect("file")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            files.len(),
            1,
            "skip case {name} must not create refresh markers or state: {files:?}"
        );
    }
}
