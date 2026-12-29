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

#[test]
#[cfg(unix)]
#[trace("FR-057-AC-18")]
fn assignment_file_failure_is_refused_inside_the_native_stop_worker() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().expect("assignment directory");
    let file = directory.path().join("scope.json");
    std::fs::write(
        &file,
        r#"{"ticket":"QSL-123","repository":"agent-ix/ix-board","lane":"titan:dev:disposable-lead"}"#,
    )
    .expect("write test assignment");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666))
        .expect("make test assignment writable by other users");
    let output = Command::cargo_bin("ix-board")
        .unwrap()
        .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
        .args([
            "lead", "stop", "--program", "QSL", "--lane", "titan:dev:disposable-lead",
            "--enforce", "--require-halt", "--assignment-file",
        ])
        .arg(file)
        .write_stdin(r#"{"hook_event_name":"Stop","session_id":"01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f7","stop_hook_active":false}"#)
        .timeout(std::time::Duration::from_secs(6))
        .assert()
        .success();
    let answer: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
    assert_eq!(answer["decision"], "block");
    assert_eq!(
        answer["reason"],
        "Halt refused. Sandbox assignment file is unavailable or invalid."
    );
}

#[test]
#[cfg(unix)]
#[trace("FR-057-AC-3", "FR-057-AC-18")]
fn assignment_stop_worker_distinguishes_ineligible_and_invalid_main_events() {
    let directory = tempfile::tempdir().expect("assignment directory");
    let absent_file = directory.path().join("absent.json");
    for (event, expected) in [
        (
            r#"{"hook_event_name":"SubagentStop","session_id":"01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f7","stop_hook_active":false,"agent_id":"child"}"#,
            serde_json::json!({}),
        ),
        (
            r#"{"hook_event_name":"Stop","session_id":"invalid","stop_hook_active":false}"#,
            serde_json::json!({
                "decision": "block",
                "reason": "Halt refused. A valid native sandbox main Stop event is required.",
            }),
        ),
    ] {
        let output = Command::cargo_bin("ix-board")
            .unwrap()
            .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
            .args([
                "lead",
                "stop",
                "--program",
                "QSL",
                "--lane",
                "titan:dev:disposable-lead",
                "--enforce",
                "--require-halt",
                "--assignment-file",
            ])
            .arg(&absent_file)
            .write_stdin(event)
            .timeout(std::time::Duration::from_secs(6))
            .assert()
            .success();
        let answer: Value = serde_json::from_slice(&output.get_output().stdout).unwrap();
        assert_eq!(answer, expected);
    }
}
