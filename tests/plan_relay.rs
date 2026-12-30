// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board plan` through the real binary, against a throwaway Redis (`docker`, redis:7).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use ix_board::program_review::ProgramScope;
use ix_trace_rs::trace;
use serde_json::Value;

#[path = "support/relay.rs"]
mod relay_support;

use relay_support::TestRelay;

#[trace(
    "FR-075-AC-1",
    "FR-075-AC-3",
    "FR-075-AC-4",
    "FR-075-AC-13",
    "FR-075-AC-16"
)]
#[test]
fn plan_commands_write_the_program_document_and_exit_by_the_kind_of_refusal() {
    let relay = TestRelay::isolated([ProgramScope::new("DEMO")]);
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let pack = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plan-packs/change"
    );
    let plan = |pack: Option<&str>, args: &[&str]| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
        relay
            .env(&mut command)
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("PATH", "/nonexistent")
            .env_remove("IX_BOARD_PLAN_CHANGE_PACK")
            .args(["--json", "plan", "--program", "DEMO"])
            .args(args);
        if let Some(pack) = pack {
            command.env("IX_BOARD_PLAN_CHANGE_PACK", pack);
        }
        let output = command.output().unwrap();
        let json = serde_json::from_slice::<Value>(&output.stdout)
            .unwrap_or_else(|error| panic!("{error}: {output:?}"));
        (output.status.code(), json)
    };
    let add = ["add", "EX-1", "--repository", "example-org/parcels"];

    let (code, error) = plan(None, &add);
    assert_eq!(code, Some(3), "{error}");
    assert_eq!(error["error"], "rules");

    let (code, added) = plan(Some(pack), &add);
    assert_eq!(code, Some(0), "{added}");
    assert_eq!(added["format"], "plan-change/1");
    assert_eq!(added["revision"], 2);

    let (code, error) = plan(Some(pack), &["move", "EX-1", "finish"]);
    assert_eq!(code, Some(2), "{error}");
    assert_eq!(error["error"], "undeclared_move");
    let clear = ["--revision", "1", "move", "EX-1", "clear"];
    let (code, error) = plan(Some(pack), &clear);
    assert_eq!(code, Some(2), "{error}");
    assert_eq!(error["error"], "stale_revision");
    let (code, moved) = plan(Some(pack), &["move", "EX-1", "clear"]);
    assert_eq!(code, Some(0), "{moved}");
    assert_eq!(moved["events"][0]["to"], "Cleared");

    let (code, shown) = plan(None, &["show"]);
    assert_eq!(code, Some(0), "{shown}");
    assert_eq!(shown["revision"], 3);
    assert_eq!(shown["plan"]["changes"][0]["status"]["state"], "Cleared");
    assert_eq!(shown["plan"]["history"].as_array().unwrap().len(), 2);
}

#[trace("FR-031-AC-9", "FR-031-AC-10")]
#[test]
fn a_controller_command_that_asks_linear_nothing_is_listed_as_a_run() {
    let relay = TestRelay::isolated([ProgramScope::new("DEMO")]);
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let pack = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plan-packs/change"
    );
    let board = |args: &[&str]| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
        let output = relay
            .env(&mut command)
            .env("HOME", dir.path())
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("IX_BOARD_CACHE_PATH", dir.path().join("linear.sqlite3"))
            .env("IX_BOARD_PLAN_CHANGE_PACK", pack)
            .env("PATH", "/nonexistent")
            .env_remove("IX_BOARD_REQUEST_CALLER")
            .env_remove("IX_BOARD_REQUEST_PROGRAM")
            .env("IX_BOARD_REQUEST_LANE", "host:example:plan")
            .env_remove("LINEAR_API_KEY")
            .arg("--json")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    // The program has no change, so the controller has nothing to observe.
    board(&["plan", "--program", "DEMO", "controller"]);
    let report = board(&["cache", "requests", "--by-run", "--program", "DEMO"]);
    let runs = report["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 1, "{report}");
    assert_eq!(runs[0]["command"], "plan.controller");
    assert_eq!(runs[0]["lane"], "host:example:plan");
    assert_eq!(runs[0]["requests"], 0);
    assert_eq!(runs[0]["observation_limit"], 8);
    assert!(runs[0]["finished_at"].is_i64(), "{report}");
}
