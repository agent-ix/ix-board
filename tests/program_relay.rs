// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Programs in the relay: the program commands through the real binary, and the revision check
//! under concurrent writers, against a throwaway Redis (`docker`, redis:7).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use ix_board::program_registry::{self, Programs};
use ix_board::program_review::ProgramScope;
use ix_trace_rs::trace;
use serde_json::Value;

#[path = "support/relay.rs"]
mod relay_support;

use relay_support::TestRelay;

fn ix_board(relay: &TestRelay, config: &std::path::Path, args: &[&str]) -> std::process::Output {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
    relay.env(&mut command);
    command
        .env("IX_BOARD_CONFIG_PATH", config)
        .env("PATH", "/nonexistent")
        .args(args)
        .output()
        .unwrap()
}

fn json(output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| panic!("{error}: {output:?}"))
}

#[trace(
    "FR-055-AC-10",
    "FR-055-AC-17",
    "FR-055-AC-18",
    "FR-055-AC-19",
    "FR-055-AC-20"
)]
#[test]
fn program_commands_create_and_edit_the_relay_document_and_list_reports_invalid_ones() {
    let relay = TestRelay::with_programs([]);
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let run = |args: &[&str]| ix_board(&relay, &config, args);

    let created = run(&[
        "--json",
        "program",
        "create",
        "DEMO",
        "--coordinator",
        "host-a:demo:lead",
        "--workspace",
        "demo",
        "--linear-team",
        "DM",
    ]);
    assert!(created.status.success(), "{created:?}");
    assert_eq!(json(&created)["revision"], 1);
    let again = run(&[
        "program",
        "create",
        "DEMO",
        "--coordinator",
        "host-a:demo:lead",
        "--workspace",
        "demo",
    ]);
    assert!(!again.status.success());
    assert!(
        String::from_utf8_lossy(&again.stderr).contains("already exists"),
        "{again:?}"
    );

    for args in [
        &[
            "program",
            "set",
            "DEMO",
            "--enforce",
            "true",
            "--orchestrator",
            "host-a:demo:orch",
        ][..],
        &[
            "program",
            "lane",
            "add",
            "DEMO",
            "host-b:demo:lane-1",
            "--slots",
            "2",
        ],
        &[
            "program",
            "repo",
            "add",
            "DEMO",
            "example-org/demo",
            "--purpose",
            "code",
        ],
    ] {
        let output = run(&[&["--json"][..], args].concat());
        assert!(output.status.success(), "{args:?}: {output:?}");
    }
    let shown = json(&run(&["--json", "program", "show", "DEMO"]));
    assert_eq!(shown["revision"], 4);
    assert_eq!(shown["enforce"], true);
    assert_eq!(shown["orchestrator"], "host-a:demo:orch");
    assert_eq!(shown["lanes"][0]["address"], "host-b:demo:lane-1");
    assert_eq!(shown["repos"][0]["name"], "example-org/demo");
    assert_eq!(shown["linear_team"], "DM");

    // A document another writer stored in another schema version is reported, not dropped.
    relay
        .connect()
        .put_program_doc(
            "OLD",
            None,
            &serde_json::json!({"version": 2, "program": "OLD"}),
            "someone",
        )
        .unwrap();
    let listed = run(&["--json", "program", "list"]);
    assert!(listed.status.success(), "{listed:?}");
    let listed = json(&listed);
    assert_eq!(listed["programs"].as_array().unwrap().len(), 1);
    assert_eq!(listed["unreadable"][0]["program"], "OLD");
    assert_eq!(listed["unreadable"][0]["revision"], 1);
    assert!(
        listed["unreadable"][0]["error"]
            .as_str()
            .unwrap()
            .contains("version 2")
    );

    // The configuration may no longer register programs.
    std::fs::write(&config, "[programs.DEMO]\nscope = \"/x.toml\"\n").unwrap();
    let refused = run(&["program", "list"]);
    assert!(!refused.status.success());
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("programs live in the relay"),
        "{refused:?}"
    );
}

#[trace("FR-055-AC-19")]
#[test]
fn concurrent_edits_through_the_relay_revision_check_all_land() {
    let mut program = ProgramScope::new("DEMO");
    program.coordinator = Some("host-a:demo:lead".to_owned());
    let relay = TestRelay::with_programs([program]);
    std::thread::scope(|threads| {
        for writer in 0..4 {
            let relay = &relay;
            threads.spawn(move || {
                let mut connection = relay.connect();
                for lane in 0..3 {
                    program_registry::edit_roster(
                        &mut connection,
                        "DEMO",
                        &format!("writer-{writer}"),
                        &format!("host-{writer}:demo:lane-{lane}"),
                        Some(None),
                    )
                    .unwrap();
                }
            });
        }
    });
    let programs = Programs::read(&mut relay.connect()).unwrap();
    let stored = program_registry::resolve(&programs, "DEMO").unwrap();
    assert_eq!(stored.lane_addresses().len(), 12, "no edit was lost");
    assert_eq!(stored.revision(), 13);
}
