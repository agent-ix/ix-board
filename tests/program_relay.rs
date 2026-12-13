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
                let mut connection = relay.store();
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
    let programs = Programs::read(&mut relay.store()).unwrap();
    let stored = program_registry::resolve(&programs, "DEMO").unwrap();
    assert_eq!(stored.lane_addresses().len(), 12, "no edit was lost");
    assert_eq!(stored.revision(), 13);
}

/// Writes a program record the relay could never have written: its revision does not decode.
fn corrupt(relay: &TestRelay, name: &str) {
    let mut connection = redis::Client::open(relay.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let key = format!("{}program:{name}", relay_support::PREFIX);
    let _: () = redis::cmd("HSET")
        .arg(&key)
        .arg("revision")
        .arg("x")
        .arg("body")
        .arg("{}")
        .query(&mut connection)
        .unwrap();
    let _: () = redis::cmd("SADD")
        .arg(format!("{}programs", relay_support::PREFIX))
        .arg(name)
        .query(&mut connection)
        .unwrap();
}

#[trace(
    "FR-019-AC-7",
    "FR-055-AC-8",
    "FR-055-AC-10",
    "FR-055-AC-20",
    "FR-055-AC-21"
)]
#[test]
fn names_are_case_sensitive_and_a_program_is_replaced_by_delete_and_create() {
    let relay = TestRelay::with_programs([]);
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let run = |args: &[&str]| ix_board(&relay, &config, args);
    let create = |name: &str| {
        run(&[
            "program",
            "create",
            name,
            "--coordinator",
            "host-a:demo:lead",
            "--workspace",
            "demo",
        ])
    };
    assert!(create("Demo").status.success());
    let variant = create("DEMO");
    assert!(!variant.status.success());
    assert!(
        String::from_utf8_lossy(&variant.stderr).contains("program names are case-sensitive"),
        "{variant:?}"
    );
    let shown = run(&["program", "show", "demo"]);
    assert!(!shown.status.success());
    assert!(
        String::from_utf8_lossy(&shown.stderr).contains("no program demo; did you mean Demo?"),
        "{shown:?}"
    );

    // A document in another schema version is listed with its revision, deleted at that
    // revision only, and recreated.
    relay
        .connect()
        .put_program_doc(
            "OLD",
            None,
            &serde_json::json!({"version": 2, "program": "OLD"}),
            "someone",
        )
        .unwrap();
    let listed = json(&run(&["--json", "program", "list"]));
    assert_eq!(listed["unreadable"][0]["program"], "OLD");
    assert_eq!(listed["unreadable"][0]["revision"], 1);
    let edit = run(&["program", "set", "OLD", "--linear-team", "OL"]);
    assert!(
        String::from_utf8_lossy(&edit.stderr).contains("program delete OLD --revision 1"),
        "{edit:?}"
    );
    let stale = run(&["program", "delete", "OLD", "--revision", "2"]);
    assert!(!stale.status.success());
    assert!(
        String::from_utf8_lossy(&stale.stderr).contains("is at revision 1, not 2"),
        "{stale:?}"
    );
    let deleted = run(&["--json", "program", "delete", "OLD", "--revision", "1"]);
    assert!(deleted.status.success(), "{deleted:?}");
    assert_eq!(
        json(&deleted),
        serde_json::json!({"program": "OLD", "revision": 1})
    );
    assert!(create("OLD").status.success());
    let listed = json(&run(&["--json", "program", "list"]));
    assert_eq!(listed["programs"].as_array().unwrap().len(), 2);
    assert_eq!(listed["unreadable"], serde_json::json!([]));
}

#[trace("FR-055-AC-16", "FR-055-AC-20", "FR-055-AC-21")]
#[test]
fn a_record_that_does_not_decode_is_listed_and_deleted_and_the_other_programs_keep_working() {
    let mut program = ProgramScope::new("DEMO");
    program.coordinator = Some("host-a:demo:lead".to_owned());
    let relay = TestRelay::with_programs([program]);
    corrupt(&relay, "ZZZ");
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let run = |args: &[&str]| ix_board(&relay, &config, args);
    let listed = run(&["--json", "program", "list"]);
    assert!(listed.status.success(), "{listed:?}");
    let listed = json(&listed);
    assert_eq!(listed["programs"][0]["program"], "DEMO");
    assert_eq!(listed["unreadable"][0]["program"], "ZZZ");
    assert_eq!(listed["unreadable"][0]["revision"], Value::Null);
    let reason = listed["unreadable"][0]["error"].as_str().unwrap();
    assert!(reason.contains("field revision"), "{reason}");
    let set = run(&["program", "set", "DEMO", "--linear-team", "DM"]);
    assert!(set.status.success(), "{set:?}");
    let shown = run(&["program", "show", "ZZZ"]);
    assert!(
        String::from_utf8_lossy(&shown.stderr)
            .contains("delete it with `ix-board program delete ZZZ` (no --revision)"),
        "{shown:?}"
    );
    // A revision cannot name a record that does not decode, and a valid document is deleted
    // only at its revision.
    let with_revision = run(&["program", "delete", "ZZZ", "--revision", "1"]);
    assert!(!with_revision.status.success());
    assert!(
        String::from_utf8_lossy(&with_revision.stderr).contains("(no --revision)"),
        "{with_revision:?}"
    );
    let valid = run(&["program", "delete", "DEMO"]);
    assert!(!valid.status.success());
    assert!(
        String::from_utf8_lossy(&valid.stderr)
            .contains("`ix-board program delete DEMO --revision 2`"),
        "{valid:?}"
    );
    let deleted = run(&["--json", "program", "delete", "ZZZ"]);
    assert!(deleted.status.success(), "{deleted:?}");
    assert_eq!(
        json(&deleted),
        serde_json::json!({"program": "ZZZ", "revision": null})
    );
    let listed = json(&run(&["--json", "program", "list"]));
    assert_eq!(listed["unreadable"], serde_json::json!([]));
    assert_eq!(listed["programs"][0]["program"], "DEMO");
}

#[trace("FR-061-AC-1", "FR-061-AC-5", "FR-061-AC-6")]
#[test]
fn automation_grants_survive_program_edits_and_only_planner_can_revoke() {
    let planner = "host-a:demo:plan";
    let program = ProgramScope::from_body(
        "DEMO",
        &serde_json::json!({
            "version":1,"program":"DEMO","planner":planner,"coordinator":"host-a:demo:lead",
            "lanes":[{"address":"host-a:demo:code"}],
            "automation":{"queues":[{"name":"parser","approved_by":planner,"approval_id":"1-1",
            "tickets":["DM-1","DM-2"],"lanes":["host-a:demo:code"],"target_inventory":2}]}
        }),
    )
    .unwrap();
    let relay = TestRelay::with_programs([program]);
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let edited = ix_board(
        &relay,
        &config,
        &["--json", "program", "set", "DEMO", "--clear-coordinator"],
    );
    assert!(edited.status.success(), "{edited:?}");
    let shown = json(&edited);
    assert!(shown["coordinator"].is_null());
    assert_eq!(
        shown["automation"]["queues"][0]["tickets"],
        serde_json::json!(["DM-1", "DM-2"])
    );
    let revoke = |address: &str| {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
        relay
            .env(&mut cmd)
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("PATH", caller(dir.path(), address))
            .args(["--json", "program", "revoke-queue", "DEMO", "parser"])
            .output()
            .unwrap()
    };
    assert!(!revoke("host-a:demo:code").status.success());
    let revoked = revoke(planner);
    assert!(revoked.status.success(), "{revoked:?}");
    assert!(json(&revoked).get("automation").is_none());
    assert!(
        relay
            .connect()
            .program_doc("DEMO")
            .unwrap()
            .unwrap()
            .body
            .get("automation")
            .is_none()
    );
}

/// A directory holding an `agent-msg` that reports `address` as the caller.
fn caller(dir: &std::path::Path, address: &str) -> std::path::PathBuf {
    whoami(
        dir,
        &format!(r#"{{"name":"{address}","address":"{address}","source":"location"}}"#),
    )
}

/// A directory holding an `agent-msg` whose `whoami --json` prints `reply`.
fn whoami(dir: &std::path::Path, reply: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = bin.join("agent-msg");
    std::fs::write(&script, format!("#!/bin/sh\necho '{reply}'\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

#[trace("FR-055-AC-22")]
#[test]
fn a_session_with_no_identity_has_no_program_of_its_own() {
    let mut program = ProgramScope::new("DEMO");
    program.coordinator = Some("host-a:demo:lead".to_owned());
    program.herdr_workspace = Some("demo".to_owned());
    let relay = TestRelay::with_programs([program]);
    corrupt(&relay, "ZZZ");
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let run = |reply: &str, args: &[&str]| {
        let bin = whoami(dir.path(), reply);
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
        relay.env(&mut command);
        command
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("IX_BOARD_LEDGER_PATH", dir.path().join("ledger.sqlite3"))
            .env("PATH", &bin)
            .env_remove("IX_PROMETHEUS_URL")
            .args(args)
            .output()
            .unwrap()
    };
    // Not a placed lead, and a lead with no verified address: no identity either way.
    for (reply, reason) in [
        (r#"{"lead":false}"#, "not a Herdr-placed lead"),
        (
            r#"{"name":"unverified","source":"location","address":null}"#,
            "has no verified address",
        ),
    ] {
        // No program is the session's own; a record that does not decode may be anyone's.
        let mine = run(reply, &["--json", "program", "list", "--mine"]);
        assert_eq!(mine.status.code(), Some(0), "{reply}: {mine:?}");
        let mine = json(&mine);
        assert_eq!(mine["programs"], serde_json::json!([]), "{reply}");
        assert_eq!(mine["unreadable"][0]["program"], "ZZZ", "{reply}");
        assert_eq!(mine["unreadable"].as_array().unwrap().len(), 1, "{reply}");
        // No default program: exit 2, no_program, and the reason with the remedy.
        for args in [
            &["--json", "program", "show"][..],
            &["coordinator", "check", "--json"],
            &["--json", "fleet", "status"],
        ] {
            let output = run(reply, args);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{reply} {args:?}: {output:?}"
            );
            assert_eq!(
                json(&output),
                serde_json::json!({"error": "no_program", "workspace": ""}),
                "{reply} {args:?}"
            );
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.contains(reason) && stderr.contains("pass --program P"),
                "{reply} {args:?}: {stderr}"
            );
        }
        // A named program still works.
        let named = run(reply, &["--json", "program", "show", "DEMO"]);
        assert!(named.status.success(), "{reply}: {named:?}");
    }
    // Any third shape is still an invalid answer.
    let bad = run(r#"{"lead":true}"#, &["program", "show"]);
    assert_eq!(bad.status.code(), Some(3), "{bad:?}");
    assert!(
        String::from_utf8_lossy(&bad.stderr).contains("shared native identity response invalid"),
        "{bad:?}"
    );
}

#[trace("FR-055-AC-16")]
#[test]
fn fleet_commands_refuse_the_callers_unreadable_program_and_only_status_runs_without_a_relay() {
    let relay = TestRelay::with_programs([]);
    relay
        .connect()
        .put_program_doc(
            "OWN",
            None,
            &serde_json::json!({
                "version": 2,
                "program": "OWN",
                "lanes": [{"address": "host-b:own:lane-1"}]
            }),
            "someone",
        )
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let bin = caller(dir.path(), "host-b:own:lane-1");
    let fleet = |args: &[&str], url: Option<&str>| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
        relay.env(&mut command);
        if let Some(url) = url {
            command.env("IX_RELAY_URL", url);
        }
        command
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("IX_BOARD_LEDGER_PATH", dir.path().join("ledger.sqlite3"))
            .env("PATH", &bin)
            .env_remove("IX_PROMETHEUS_URL")
            .args(args)
            .output()
            .unwrap()
    };
    for args in [
        &["fleet", "status"][..],
        &["fleet", "saturation"],
        &["fleet", "tick", "--timeout", "5s"],
    ] {
        let output = fleet(args, None);
        assert_eq!(output.status.code(), Some(3), "{args:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("program OWN"),
            "{args:?}: {output:?}"
        );
    }
    let unreachable = Some("redis://127.0.0.1:1");
    let status = fleet(&["--json", "fleet", "status"], unreachable);
    let report: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(report["defects"][0]["source"], "relay", "{status:?}");
    for args in [
        &["fleet", "saturation"][..],
        &["fleet", "tick", "--timeout", "5s"],
    ] {
        let output = fleet(args, unreachable);
        assert_eq!(output.status.code(), Some(3), "{args:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("programs live in the relay"),
            "{args:?}: {output:?}"
        );
    }
}
