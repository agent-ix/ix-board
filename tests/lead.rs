// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use assert_cmd::Command;
use ix_trace_rs::trace;
use serde_json::Value;

#[test]
#[trace("FR-057-AC-3")]
fn shadow_stop_reports_unknown_for_ineligible_input_without_blocking() {
    let output = Command::cargo_bin("ix-board")
        .unwrap()
        .args([
            "lead",
            "stop",
            "--program",
            "QSL",
            "--lane",
            "draco:QSL:code",
        ])
        .write_stdin(r#"{"hook_event_name":"Stop","session_id":"a","stop_hook_active":true}"#)
        .assert()
        .success();
    let output = output.get_output();
    let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(diagnostic["status"], "UNKNOWN");
    assert_eq!(diagnostic["reason"], "ineligible event");
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        serde_json::json!({})
    );
}

#[test]
#[trace("FR-057-AC-18")]
fn halt_mode_refuses_an_unverified_native_stop() {
    let output = Command::cargo_bin("ix-board")
        .unwrap()
        .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
        .args([
            "lead",
            "stop",
            "--program",
            "QSL",
            "--lane",
            "draco:QSL:code",
            "--enforce",
            "--require-halt",
        ])
        .write_stdin(r#"{"hook_event_name":"Stop","session_id":"","stop_hook_active":true}"#)
        .timeout(std::time::Duration::from_secs(6))
        .assert()
        .success();
    let answer: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
    assert_eq!(answer["decision"], "block");
}
