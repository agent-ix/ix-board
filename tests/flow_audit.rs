// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Flow commands and their private judgement stream in an isolated relay.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::process::{Command, Output};

use ix_board::program_review::ProgramScope;
use ix_trace_rs::trace;
use redis::streams::StreamRangeReply;
use serde_json::{Value, json};

#[path = "support/relay.rs"]
mod relay_support;
use relay_support::TestRelay;

const PROGRAM: &str = "FLOW-TEST";
const ROLE: &str = "coordinator";

fn command(relay: &TestRelay, directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ix-board"));
    relay.env(&mut command);
    command
        .arg("--json")
        .arg("flow")
        .env("HOME", directory)
        .env("XDG_STATE_HOME", directory.join("state"))
        .env("IX_BOARD_CONFIG_PATH", directory.join("config.toml"))
        .env("IX_BOARD_FLOW_PACK", directory)
        .env("IX_BOARD_FSL", "/bin/echo")
        .env("IX_BOARD_OBLIGATIONS", directory.join("obligations.md"))
        .env("IX_BOARD_TRACE_ROLE", ROLE);
    command
}

fn fixture(directory: &Path) {
    std::fs::write(directory.join("config.toml"), "").unwrap();
    std::fs::write(
        directory.join("pack.json"),
        r#"{"format":"flow-rule-pack/2","lifecycle":"test","process":"test","domain":"test"}"#,
    )
    .unwrap();
}

fn judgement_records(relay: &TestRelay) -> Vec<Value> {
    let mut redis = redis::Client::open(relay.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let rows: StreamRangeReply = redis::cmd("XRANGE")
        .arg(format!(
            "{}board:snapshot:judgements:v1:{}",
            relay.prefix,
            PROGRAM.to_ascii_lowercase()
        ))
        .arg("-")
        .arg("+")
        .query(&mut redis)
        .unwrap();
    rows.ids
        .iter()
        .map(|row| {
            let data = row.get::<String>("data").unwrap();
            let record: Value = serde_json::from_str(&data).unwrap();
            assert_eq!(record["program"], PROGRAM);
            record["event"].clone()
        })
        .collect()
}

fn assert_failed_judgement(output: &Output, record: &Value, code: &str, detail: &str) {
    assert_eq!(output.status.code(), Some(4), "{output:?}");
    let error: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(error["error"], code, "{error}");
    assert!(
        error["message"].as_str().unwrap().contains(detail),
        "{error}"
    );
    assert_eq!(record["answer"], "cannot_decide");
    assert_eq!(record["input_provenance"]["destination_verified"], true);
    assert_eq!(record["input_provenance"]["input_verified"], false);
    assert_eq!(record["facts"]["source_error"]["code"], error["error"]);
    assert_eq!(record["facts"]["source_error"]["message"], error["message"]);
}

#[test]
#[trace("FR-073-AC-5")]
fn flow_audit_live_returns_the_factory_error_and_writes_the_verified_program_stream() {
    let relay = TestRelay::isolated([ProgramScope::new(PROGRAM)]);
    let directory = tempfile::tempdir().unwrap();
    fixture(directory.path());
    let mut redis = redis::Client::open(relay.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    redis::cmd("RPUSH")
        .arg(format!("{}factory:{PROGRAM}:log", relay.prefix))
        .arg("invalid-factory-event")
        .exec(&mut redis)
        .unwrap();

    let output = command(&relay, directory.path())
        .args(["check", "--program", PROGRAM, "--audit"])
        .output()
        .unwrap();
    let records = judgement_records(&relay);
    assert_eq!(records.len(), 1, "{records:?}, {output:?}");
    assert_failed_judgement(&output, &records[0], "log", "line 1");
    assert_eq!(records[0]["input_provenance"]["source"], "live_program");
    assert_eq!(records[0]["input_provenance"]["revision"], 1);
}

#[test]
#[trace("FR-073-AC-5", "FR-080-AC-3")]
fn flow_audit_snapshot_verifies_configured_inputs_and_journals_rejections() {
    let relay = TestRelay::isolated([ProgramScope::new(PROGRAM)]);
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fixture(root);
    let checkins = root.join(format!(".local/state/dev-team/{PROGRAM}/checkins.md"));
    let actions = root.join(format!("state/ix-board/obligations/{PROGRAM}.jsonl"));
    std::fs::create_dir_all(checkins.parent().unwrap()).unwrap();
    std::fs::create_dir_all(actions.parent().unwrap()).unwrap();
    std::fs::write(&checkins, "2026-01-01T00:05:00Z woke\n").unwrap();
    std::fs::write(&actions, "").unwrap();
    std::fs::write(
        root.join("obligations.md"),
        "# Ops\n\n## Obligations\n\n| Id | Title | Role | Every | At | Zone | Window |\n\
         |---|---|---|---|---|---|---|\n| wake | Wake | coordinator | PT30M | | | |\n",
    )
    .unwrap();
    let extract = root.join("trace.json");
    let output = command(&relay, root)
        .args([
            "extract-traces",
            "--program",
            PROGRAM,
            "--role",
            ROLE,
            "--from",
            "2026-01-01T00:00:00Z",
            "--to",
            "2026-01-01T00:10:00Z",
            "--out",
        ])
        .arg(&extract)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let valid: Value = serde_json::from_slice(&std::fs::read(&extract).unwrap()).unwrap();
    let check = || {
        command(&relay, root)
            .args(["snapshot", "--audit-program", PROGRAM, "--traces"])
            .arg(&extract)
            .output()
            .unwrap()
    };
    let output = check();
    assert_eq!(
        output.status.code(),
        Some(1),
        "pack has no rules: {output:?}"
    );
    let records = judgement_records(&relay);
    assert_eq!(records.len(), 1, "{records:?}");
    let audit = &records[0]["input_provenance"];
    assert_eq!(audit["input_verified"], true);
    assert_eq!(audit["traces"][0]["verified"], true);
    assert_eq!(audit["traces"][0]["provenance"], valid["provenance"]);

    let impostor = root.join(format!("other/dev-team/{PROGRAM}/checkins.md"));
    std::fs::create_dir_all(impostor.parent().unwrap()).unwrap();
    std::fs::copy(&checkins, &impostor).unwrap();
    let mut wrong_source = valid.clone();
    wrong_source["provenance"]["sources"]["checkins"] = json!(impostor);
    let mut wrong_facts = valid.clone();
    wrong_facts["traces"][0]["facts"]["obligations_done"] = json!(true);
    let mut label_only = valid;
    label_only["provenance"] = json!({"checkins_program":PROGRAM,"actions_program":PROGRAM});
    for (count, (invalid, detail)) in [
        (wrong_source, "do not match the configured program sources"),
        (
            wrong_facts,
            "facts differ from the configured program inputs",
        ),
        (label_only, "trace input provenance"),
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(&extract, invalid.to_string()).unwrap();
        let output = check();
        let records = judgement_records(&relay);
        assert_eq!(records.len(), count + 2, "{records:?}, {output:?}");
        let record = records.last().unwrap();
        assert_failed_judgement(&output, record, "source", detail);
        let rejected = &record["input_provenance"]["traces"][0];
        assert_eq!(rejected["verified"], false);
        if count < 2 {
            assert_eq!(rejected["provenance"], invalid["provenance"]);
        }
    }

    std::fs::remove_file(&extract).unwrap();
    let output = check();
    let records = judgement_records(&relay);
    assert_eq!(records.len(), 5, "{records:?}, {output:?}");
    assert_failed_judgement(&output, &records[4], "source", "trace.json");
}
