// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use assert_cmd::Command;
use ix_trace_rs::trace;
use serde_json::Value;

#[test]
#[trace("FR-057-AC-20")]
fn role_state_cli_emits_one_line_and_a_stable_result_exit() {
    for (result, state, next, status) in [
        ("terminal", "resolved", None, 0),
        ("move", "assigned", Some("start_build"), 10),
        ("waiting", "blocked", None, 11),
        ("blocked", "building", None, 12),
        ("unknown", "building", None, 13),
        ("ambiguous", "building", None, 14),
        ("no_applicable_transition", "building", None, 15),
    ] {
        let mut command = Command::cargo_bin("ix-board").unwrap();
        command.args([
            "role-state",
            "--role",
            "coder",
            "--state",
            state,
            "--result",
            result,
        ]);
        if let Some(next) = next {
            command.args(["--next-move", next]);
        }
        let output = command.assert().code(status);
        let stdout = std::str::from_utf8(&output.get_output().stdout).unwrap();
        assert_eq!(stdout.lines().count(), 1);
        let declaration: Value =
            serde_json::from_str(stdout.strip_prefix("ROLE_STATE ").unwrap()).unwrap();
        assert_eq!(
            declaration,
            serde_json::json!({"role":"coder", "state":state, "result":result, "next_move":next})
        );
    }
    for args in [
        ["--role", "coder", "--state", "assigned", "--result", "move"],
        [
            "--role", "coder", "--state", "assigned", "--result", "terminal",
        ],
        [
            "--role",
            "reviewer",
            "--state",
            "requested",
            "--result",
            "waiting",
        ],
    ] {
        Command::cargo_bin("ix-board")
            .unwrap()
            .arg("role-state")
            .args(args)
            .assert()
            .code(2)
            .stdout("");
    }
}

#[test]
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[trace("FR-057-AC-20")]
fn scoped_role_stop_reports_native_main_and_named_child_turns() {
    use serde_json::json;

    let run = |role: &str, hook: &str, child: Option<&str>, message: &str| -> Value {
        let output = Command::cargo_bin("ix-board")
            .unwrap()
            .env("IX_RELAY_URL", "redis://127.0.0.1:1/")
            .args([
                "lead",
                "stop",
                "--program",
                "QSL",
                "--lane",
                "titan:dev:code",
                "--enforce",
                "--require-halt",
                "--role-state",
                role,
            ])
            .write_stdin(
                json!({
                    "hook_event_name":hook, "stop_hook_active":true,
                    "session_id":"01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f7",
                    "agent_id":child.map(|_| "native-child"), "agent_type":child,
                    "last_assistant_message":message,
                })
                .to_string(),
            )
            .timeout(std::time::Duration::from_secs(6))
            .assert()
            .success();
        serde_json::from_slice(&output.get_output().stdout).unwrap()
    };
    const MOVE: &str = r#"ROLE_STATE {"role":"coder","state":"assigned","result":"move","next_move":"start_build"}"#;
    let pending = run("coder", "SubagentStop", Some("dev-team:coder-hard"), MOVE);
    assert_eq!(pending["decision"], "block");
    assert!(pending["reason"].as_str().unwrap().contains("start_build"));
    assert!(
        pending["systemMessage"]
            .as_str()
            .unwrap()
            .contains("assigned")
    );
    assert_eq!(
        run("coder", "SubagentStop", Some("Explore"), MOVE),
        json!({})
    );
    let foreign = run("coder", "SubagentStop", Some("reviewer"), MOVE);
    assert_eq!(foreign["decision"], "block");
    assert!(
        foreign["reason"]
            .as_str()
            .unwrap()
            .contains("does not match this native Stop")
    );

    const TERMINAL: &str =
        r#"ROLE_STATE {"role":"code_lead","state":"closed","result":"terminal","next_move":null}"#;
    let terminal = run("code_lead", "Stop", None, TERMINAL);
    assert_eq!(
        terminal["decision"], "block",
        "a declaration cannot replace missing HALT authority"
    );
    assert!(
        terminal["systemMessage"]
            .as_str()
            .unwrap()
            .contains("No next move")
    );
    assert!(
        terminal["reason"]
            .as_str()
            .unwrap()
            .contains("Halt refused")
    );
    for message in [
        "".to_owned(),
        format!("{TERMINAL}\n{TERMINAL}"),
        TERMINAL.replace("closed", "invented"),
    ] {
        let refused = run("code_lead", "Stop", None, &message);
        assert_eq!(refused["decision"], "block");
        assert!(
            refused["systemMessage"]
                .as_str()
                .unwrap()
                .contains("state unknown")
        );
    }
    const WAIT: &str =
        r#"ROLE_STATE {"role":"coder","state":"blocked","result":"waiting","next_move":null}"#;
    let wait = run("coder", "Stop", None, WAIT);
    assert!(
        wait["reason"]
            .as_str()
            .unwrap()
            .contains("verifiable resume")
    );
    let contradiction = run(
        "code_lead",
        "Stop",
        None,
        &format!(
            "{TERMINAL}\nHALT {{\"ticket\":\"QSL-123\",\"state\":\"waiting\",\"job\":\"x\",\"wake\":\"y\"}}"
        ),
    );
    assert!(
        contradiction["reason"]
            .as_str()
            .unwrap()
            .contains("cannot request a HALT wake")
    );

    const BLOCKED: &str =
        r#"ROLE_STATE {"role":"code_lead","state":"blocked","result":"blocked","next_move":null}"#;
    const BLOCKER_HALT: &str = r#"HALT {"ticket":"QSL-123","state":"blocked","blocker":"QSL-124","evidence":"QSL-124@blocked"}"#;
    let unverified = run(
        "code_lead",
        "Stop",
        None,
        &format!("{BLOCKED}\n{BLOCKER_HALT}"),
    );
    assert_eq!(unverified["decision"], "block");
    assert!(
        unverified["reason"]
            .as_str()
            .unwrap()
            .contains("Halt refused")
    );
    assert!(
        unverified["systemMessage"]
            .as_str()
            .unwrap()
            .contains("No next move")
    );
    let mismatch = run(
        "code_lead",
        "Stop",
        None,
        &format!(
            "{BLOCKED}\nHALT {{\"ticket\":\"QSL-123\",\"state\":\"done\",\"evidence\":\"x\"}}"
        ),
    );
    assert_eq!(mismatch["decision"], "block");
    assert!(
        mismatch["reason"]
            .as_str()
            .unwrap()
            .contains("requires a HALT blocked declaration")
    );
    let mixed_wake = run(
        "code_lead",
        "Stop",
        None,
        &format!(
            "{BLOCKED}\n{BLOCKER_HALT}\nHALT {{\"ticket\":\"QSL-125\",\"state\":\"waiting\",\"job\":\"x\",\"wake\":\"y\"}}"
        ),
    );
    assert_eq!(mixed_wake["decision"], "block");
    assert!(
        mixed_wake["reason"]
            .as_str()
            .unwrap()
            .contains("cannot request a HALT wake")
    );
}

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
