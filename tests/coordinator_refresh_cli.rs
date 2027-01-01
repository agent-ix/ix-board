// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Actual refresh-hook CLI boundaries, including case-sensitive program resolution.

use std::time::Duration;

use assert_cmd::Command;
use ix_board::program_review::{LaneRef, ProgramScope};
use ix_board::work_scope::{Scope, ScopeRef, ScopeRefKind};
use ix_trace_rs::trace;
use relay_core::{AgentName, HerdrPlaceIds, Place, Registration, SessionId};

#[path = "support/relay.rs"]
mod relay_support;

fn write_coordinator_fixture(
    path: &std::path::Path,
    scope_revision: &str,
    observed_ms: i64,
    binding_verified_ms: i64,
    terminal: bool,
) {
    let ticket = "SWM-1389";
    let fetched_at = observed_ms.div_euclid(1000);
    let state = if terminal { "Done" } else { "Ready" };
    let state_type = if terminal { "completed" } else { "unstarted" };
    let inventory = if terminal {
        serde_json::json!({
            "observed_ms": fetched_at * 1000,
            "ready": [],
            "open_tickets": {},
            "member_tickets": [ticket],
            "actionable_tickets": [],
            "terminal_tickets": {"SWM-1389": "completed"},
            "evidence_complete": true,
            "unavailable": []
        })
    } else {
        serde_json::json!({
            "observed_ms": fetched_at * 1000,
            "ready": [ticket],
            "open_tickets": {"SWM-1389": state},
            "member_tickets": [ticket],
            "actionable_tickets": [ticket],
            "terminal_tickets": {},
            "evidence_complete": true,
            "unavailable": []
        })
    };
    let document = serde_json::json!({
        "observation": {
            "observed_ms": observed_ms,
            "scope_revision": scope_revision,
            "binding": {
                "session_id": "native-session",
                "pane": "w1:p1",
                "verified_at_ms": binding_verified_ms
            },
            "lanes": [{
                "signals": null,
                "lane": "test-host:aidlc:worker",
                "class": "IDLE",
                "observed": null,
                "assignments": [ticket],
                "unavailable": null,
                "idle_epoch": "fixture-idle-turn",
                "idle_proven_since_ms": observed_ms - 700_000,
                "pause": null,
                "scope": null,
                "out_of_scope": null
            }],
            "inventory": inventory,
            "faults": {},
            "assignment": "ready_queue"
        },
        "snapshot": {
            "projects": [],
            "issues": [{
                "id": "swm-1389-fixture",
                "identifier": ticket,
                "title": "Coordinator hook fixture",
                "description": null,
                "state": state,
                "state_name": state,
                "state_type": state_type,
                "parent_id": null,
                "team_key": "SWM",
                "assignee_id": null,
                "assignee_name": null,
                "project_id": null,
                "project_milestone_id": null,
                "priority": 2.0,
                "sort_order": 0.0,
                "blocked_by": [],
                "created_at": null,
                "updated_at": null,
                "attachment_urls": [],
                "attachments_complete": true,
                "started_at": null,
                "completed_at": null,
                "pull_requests": [],
                "labels": [],
                "labels_complete": true
            }],
            "fetched_at": fetched_at
        }
    });
    std::fs::write(path, serde_json::to_vec(&document).expect("fixture JSON"))
        .expect("write coordinator source fixture");
}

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
fn strict_stop_coordinator_hook_resolves_mixed_case_program_from_a_real_roster() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let state = directory.path().join("guard.sqlite3");
    let config = directory.path().join("config.toml");
    let cache = directory.path().join("xdg-cache");
    let xdg_config = directory.path().join("xdg-config");
    let board_cache = directory.path().join("linear-cache.sqlite3");
    std::fs::create_dir_all(&cache).expect("isolated cache directory");
    std::fs::create_dir_all(&xdg_config).expect("isolated config directory");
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
    let scope_revision = program.report_revision();
    let relay = relay_support::TestRelay::with_programs([program]);
    let mut bus = relay.connect();
    let machine = "test-host".parse().expect("fixture machine name");
    let session: SessionId = "native-session".parse().expect("fixture session ID");
    let observed_ms = bus.lane_lists().expect("fixture relay clock").now_ms;
    bus.register(&Registration {
        name: AgentName::for_session(&machine, &session),
        machine,
        kind: "codex".into(),
        session_id: Some(session.clone()),
        cwd: None,
        codex_home: None,
        herdr_pane: Some("w1:p1".parse().expect("fixture pane ID")),
        place: Some(Place {
            workspace: "aidlc".into(),
            tab: "coord".into(),
            herdr_ids: Some(HerdrPlaceIds {
                workspace: "w1".parse().expect("fixture workspace ID"),
                tab: "w1:t1".parse().expect("fixture tab ID"),
                pane: "w1:p1".parse().expect("fixture pane ID"),
                session_id: session,
                verified_at_ms: observed_ms,
            }),
        }),
        last_seen_ms: observed_ms,
    })
    .expect("verified coordinator binding");
    let fixture = directory.path().join("coordinator-fixture.json");
    let run = |message: &str| {
        let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
        let input = serde_json::json!({
            "hook_event_name": "Stop",
            "session_id": "native-session",
            "stop_hook_active": true,
            "last_assistant_message": message
        });
        let output = command
            .envs(relay.vars())
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("IX_RELAY_MACHINE", "test-host")
            .env("HERDR_PANE_ID", "w1:p1")
            .env("XDG_CACHE_HOME", &cache)
            .env("XDG_CONFIG_HOME", &xdg_config)
            .env("IX_BOARD_CACHE_PATH", &board_cache)
            .env("IX_BOARD_COORDINATOR_TEST_FIXTURE", &fixture)
            .env_remove("LINEAR_API_KEY")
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
            .write_stdin(input.to_string())
            .timeout(Duration::from_secs(5))
            .assert()
            .success()
            .get_output()
            .clone();
        serde_json::from_slice::<serde_json::Value>(&output.stdout).expect("hook JSON")
    };
    write_coordinator_fixture(&fixture, &scope_revision, observed_ms, observed_ms, false);
    let blocked = run("");
    assert_eq!(blocked["decision"], "block", "open assignment: {blocked}");
    let reason = blocked["reason"].as_str().expect("block reason");
    assert!(reason.contains("SWM-1389"), "ticket absent: {blocked}");
    assert!(
        reason.contains("test-host:aidlc:worker"),
        "idle lane absent: {blocked}"
    );
    assert!(
        !reason.contains("no program aidlc"),
        "program lookup must preserve the registered case: {blocked}"
    );

    let terminal_observed_ms = bus.lane_lists().expect("fresh fixture clock").now_ms;
    write_coordinator_fixture(
        &fixture,
        &scope_revision,
        terminal_observed_ms,
        observed_ms,
        true,
    );
    let allowed =
        run("HALT {\"ticket\":\"SWM-1389\",\"state\":\"done\",\"evidence\":\"linear:SWM-1389\"}");
    assert!(
        allowed["decision"].is_null(),
        "terminal ticket should allow Stop: {allowed}"
    );
    assert!(
        state.exists(),
        "the exact AIDLC program must enter the coordinator refresh path before the source block"
    );
    let database = rusqlite::Connection::open(&state).expect("coordinator state");
    let stored_program: String = database
        .query_row("SELECT program FROM guard_reports LIMIT 1", [], |row| {
            row.get(0)
        })
        .expect("normalized coordinator state key");
    assert_eq!(stored_program, "aidlc", "state keys remain normalized");
    // Both process invocations use a tempdir source fixture and the test's private relay.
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
