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

#[cfg(target_os = "linux")]
#[test]
#[trace("FR-057-AC-18")]
fn flow_audit_scoped_stop_cli_reaps_its_worker_when_stdin_stalls() {
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Stdio};
    use std::time::{Duration, Instant};

    struct Unrelated(Child);
    impl Drop for Unrelated {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut unrelated = Unrelated(
        Command::new("/bin/sleep")
            .arg("30")
            .process_group(0)
            .spawn()
            .unwrap(),
    );
    let relay = TestRelay::isolated([ProgramScope::new(PROGRAM)]);
    let mut command = Command::new(env!("CARGO_BIN_EXE_ix-board"));
    relay.env(&mut command);
    let started = Instant::now();
    let mut cli = command
        .args([
            "lead",
            "stop",
            "--program",
            PROGRAM,
            "--lane",
            "titan:dev:code",
            "--enforce",
            "--require-halt",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let open_stdin = cli.stdin.take().unwrap();
    let cli_pid = cli.id();
    let children = format!("/proc/{cli_pid}/task/{cli_pid}/children");
    let worker = loop {
        let child = std::fs::read_to_string(&children).ok().and_then(|text| {
            text.split_ascii_whitespace().find_map(|pid| {
                let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
                let (_, fields) = stat.rsplit_once(')')?;
                (fields.split_ascii_whitespace().nth(2) == Some(pid)).then(|| pid.to_owned())
            })
        });
        if child.is_some() || started.elapsed() >= Duration::from_secs(3) {
            break child;
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let output = cli.wait_with_output().unwrap();
    drop(open_stdin);
    let worker = worker.expect("the CLI started a worker in its own group");
    assert!(
        (Duration::from_millis(3500)..Duration::from_secs(8)).contains(&started.elapsed()),
        "{output:?}"
    );
    assert!(
        matches!(std::fs::metadata(format!("/proc/{worker}")), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
    );
    assert!(unrelated.0.try_wait().unwrap().is_none());
    assert!(output.status.success(), "{output:?}");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["decision"], "block");
    let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
    assert_eq!(diagnostic["reason"], "guard deadline");

    let mut connection = redis::Client::open(relay.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let records: StreamRangeReply = redis::cmd("XRANGE")
        .arg(format!(
            "{}board:halt:events:v1:{}",
            relay.prefix,
            PROGRAM.to_ascii_lowercase()
        ))
        .arg("-")
        .arg("+")
        .query(&mut connection)
        .unwrap();
    let [row] = records.ids.as_slice() else {
        panic!("expected only the supervisor refusal")
    };
    let row: Value = serde_json::from_str(&row.get::<String>("data").unwrap()).unwrap();
    assert_eq!(row["event"]["stage"], "supervisor_refusal");
    assert_eq!(row["event"]["reason"], "verification_deadline");
}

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
    judgement_records_for(relay, PROGRAM)
}

fn judgement_records_for(relay: &TestRelay, program: &str) -> Vec<Value> {
    let mut redis = redis::Client::open(relay.url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let rows: StreamRangeReply = redis::cmd("XRANGE")
        .arg(format!(
            "{}board:snapshot:judgements:v1:{}",
            relay.prefix,
            program.to_ascii_lowercase()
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
            assert_eq!(record["program"], program);
            record["event"].clone()
        })
        .collect()
}

fn assert_failed_judgement(output: &Output, record: &Value, code: &str, detail: &str) {
    let status = if matches!(code, "pack" | "evaluator") {
        3
    } else {
        4
    };
    assert_eq!(output.status.code(), Some(status), "{output:?}");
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
#[trace("FR-071-AC-1", "FR-073-AC-5")]
fn flow_audit_live_preserves_preflight_errors_with_and_without_a_resolved_destination() {
    let relay = TestRelay::isolated([ProgramScope::new(PROGRAM)]);
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    fixture(root);
    for (index, (code, flag, name)) in [
        ("pack", "--pack", "missing-pack"),
        ("evaluator", "--fsl", "missing-evaluator"),
    ]
    .into_iter()
    .enumerate()
    {
        let argument = root.join(name);
        let original = command(&relay, root)
            .args(["check", "--program", PROGRAM, flag])
            .arg(&argument)
            .output()
            .unwrap();
        let unknown = command(&relay, root)
            .args(["check", "--program", "UNKNOWN", "--audit", flag])
            .arg(&argument)
            .output()
            .unwrap();
        assert_eq!(unknown.status.code(), Some(3), "{unknown:?}");
        assert_eq!(unknown.stdout, original.stdout);
        assert_eq!(judgement_records(&relay).len(), index);
        assert!(judgement_records_for(&relay, "UNKNOWN").is_empty());

        let known = command(&relay, root)
            .args(["check", "--program", PROGRAM, "--audit", flag])
            .arg(&argument)
            .output()
            .unwrap();
        assert_eq!(known.stdout, original.stdout);
        let records = judgement_records(&relay);
        assert_eq!(records.len(), index + 1);
        assert_failed_judgement(&known, &records[index], code, name);
    }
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
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let native = checkins.with_file_name(std::ffi::OsStr::from_bytes(b"checkins.md\xff"));
        std::fs::rename(&checkins, &native).unwrap();
        std::os::unix::fs::symlink(native, &checkins).unwrap();
    }
    std::fs::write(&actions, "").unwrap();
    std::fs::write(
        root.join("obligations.md"),
        "# Ops\n\n## Obligations\n\n| Id | Title | Role | Every | At | Zone | Window |\n\
         |---|---|---|---|---|---|---|\n| wake | Wake | coordinator | PT30M | | | |\n",
    )
    .unwrap();
    #[cfg(unix)]
    let extract = {
        use std::os::unix::ffi::OsStrExt;
        root.join(std::ffi::OsStr::from_bytes(b"trace.json\xff"))
    };
    #[cfg(not(unix))]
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
    #[cfg(unix)]
    {
        let canonical = checkins.canonicalize().unwrap();
        assert_eq!(
            valid["provenance"]["sources"]["checkins"],
            json!({"unix_bytes":canonical.as_os_str().as_encoded_bytes()})
        );
    }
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
    let extract_path = &audit["traces"][0]["file"];
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(&report["files"][0], extract_path);
    #[cfg(unix)]
    assert_eq!(
        extract_path,
        &json!({"unix_bytes":extract.as_os_str().as_encoded_bytes()})
    );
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
    let mut wrong_program = valid.clone();
    wrong_program["program"] = json!("OTHER");
    let mut wrong_timestamp = valid.clone();
    wrong_timestamp["extracted_at"] = json!("yesterday");
    let mut malformed_timestamp = valid.clone();
    malformed_timestamp["extracted_at"] = json!(42);
    let mut label_only = valid;
    label_only["provenance"] = json!({"checkins_program":PROGRAM,"actions_program":PROGRAM});
    let refusals = [
        (
            wrong_source,
            "do not match the configured program sources",
            true,
        ),
        (
            wrong_facts,
            "facts differ from the configured program inputs",
            true,
        ),
        (wrong_program, "belongs to program OTHER", true),
        (wrong_timestamp, "not an RFC 3339 time", true),
        (malformed_timestamp, "expected a string", true),
        (label_only, "trace input provenance", false),
    ];
    let total_with_unreadable = refusals.len() + 2;
    for (count, (invalid, detail, has_provenance)) in refusals.into_iter().enumerate() {
        std::fs::write(&extract, invalid.to_string()).unwrap();
        let output = check();
        let records = judgement_records(&relay);
        assert_eq!(records.len(), count + 2, "{records:?}, {output:?}");
        let record = records.last().unwrap();
        assert_failed_judgement(&output, record, "source", detail);
        let rejected = &record["input_provenance"]["traces"][0];
        assert_eq!(rejected["verified"], false);
        if has_provenance {
            assert_eq!(rejected["provenance"], invalid["provenance"]);
        }
    }

    std::fs::remove_file(&extract).unwrap();
    let output = check();
    let records = judgement_records(&relay);
    assert_eq!(
        records.len(),
        total_with_unreadable,
        "{records:?}, {output:?}"
    );
    let record = records.last().unwrap();
    assert_failed_judgement(&output, record, "source", "trace.json");
    assert_eq!(
        &record["input_provenance"]["traces"][0]["file"],
        extract_path
    );
}

/// One ticket that was worked on from three days ago and landed two days ago, in a plan that is
/// ten days old.
fn landed_plan(now_ms: i64) -> Value {
    const DAY: i64 = 86_400_000;
    let moved = |days: i64, to: &str| json!({"at_ms": now_ms - days * DAY, "by": "t", "command": "plan move", "item": "T-1", "to": to});
    let status = json!({"lifecycle": "EXAMPLE-JOB", "state": "Done", "since_ms": 0, "ended": true});
    json!({
        "changes": [{"ticket": "T-1", "repository": "o/r", "status": status}],
        "batches": [{"name": "B", "repository": "o/r", "members": ["T-1"], "status": status}],
        "history": [moved(10, "Listed"), moved(4, "Cleared"), moved(3, "Taken"), moved(2, "Done")],
    })
}

#[test]
#[trace("FR-095-AC-3")]
#[trace("FR-095-AC-6")]
#[trace("FR-095-AC-7")]
#[trace("FR-095-AC-12")]
fn flow_metrics_records_a_reading_only_when_told_and_reports_by_exit_status() {
    let now_ms = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    let mut scope = ProgramScope::new(PROGRAM);
    scope.plan = serde_json::from_value(landed_plan(now_ms)).unwrap();
    let relay = TestRelay::isolated([scope]);
    let directory = tempfile::tempdir().unwrap();
    let pack = directory.path().join("change");
    std::fs::create_dir(&pack).unwrap();
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change");
    for file in std::fs::read_dir(example).unwrap() {
        let file = file.unwrap();
        if file.file_type().unwrap().is_file() {
            std::fs::copy(file.path(), pack.join(file.file_name())).unwrap();
        }
    }
    std::fs::write(directory.path().join("config.toml"), "").unwrap();
    // The host's first record is older than the work, except in the second file.
    let build = |id: &str, host: &str, ticket: &str, at_ms: i64| {
        json!({"store_id": "s", "request_id": id, "host": host, "ticket": ticket,
            "queue_wait_seconds": 0.0, "run_seconds": 1.0, "ended_at_ms": at_ms})
        .to_string()
            + "\n"
    };
    let day = 86_400_000;
    let whole = directory.path().join("whole.jsonl");
    std::fs::write(
        &whole,
        [
            build("1", "host-a", "Z-1", now_ms - 9 * day),
            build("2", "host-a", "T-1", now_ms - 2 * day),
            build("3", "host-a", "T-1", now_ms - 2 * day),
        ]
        .concat(),
    )
    .unwrap();
    let late = directory.path().join("late.jsonl");
    std::fs::write(&late, build("4", "host-b", "T-1", now_ms - 2 * day)).unwrap();
    let store = directory.path().join("state/metrics.jsonl");
    let run = |extra: &[&str]| {
        let mut run = command(&relay, directory.path());
        run.args(["metrics", "--program", PROGRAM, "--store"])
            .arg(&store)
            .arg("--change-pack")
            .arg(&pack)
            .args(extra)
            .env_remove("LINEAR_API_KEY");
        run.output().unwrap()
    };
    let whole = whole.to_str().unwrap();

    // The pack declares no metrics.
    assert_eq!(run(&[]).status.code(), Some(3));
    std::fs::write(
        pack.join("metrics.json"),
        json!({
            "format": "flow-general-metrics/1", "landed_state": "Done", "window_seconds": 604_800,
            "hold_seconds": 604_800, "minimum": 1,
            "metrics": [
                {"id": "M-1", "title": "landed", "reading": "landed_tickets", "tolerance": 0.25},
                {"id": "M-2", "title": "builds", "reading": "builds", "tolerance": 0.25},
                {"id": "M-3", "title": "rounds", "reading": "review_rounds", "tolerance": 0.25},
                {"id": "M-4", "title": "defects", "reading": "escaped_defects", "tolerance": 0.25}
            ]
        })
        .to_string(),
    )
    .unwrap();

    let printed = run(&["--builds", whole]);
    // The tracker has no credential, so the review records were not read.
    assert_eq!(printed.status.code(), Some(1), "{printed:?}");
    assert!(!store.exists());
    let reading: Value = serde_json::from_slice(&printed.stdout).unwrap();
    let figure = |reading: &Value, index: usize| reading["metrics"][index]["figure"].clone();
    assert_eq!(figure(&reading, 0)["value"]["value"], 1.0, "{reading}");
    assert_eq!(figure(&reading, 1)["value"]["value"], 2.0, "{reading}");
    assert_eq!(figure(&reading, 2)["status"], "not_recorded");
    let defects = figure(&reading, 3)["reason"].to_string();
    assert!(defects.contains("defect issues not read"), "{reading}");

    let recorded = run(&["--builds", whole, "--record"]);
    assert_eq!(recorded.status.code(), Some(1));
    let lines = std::fs::read_to_string(&store).unwrap();
    assert_eq!(lines.lines().count(), 1);
    let recorded: Value = serde_json::from_slice(&recorded.stdout).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(lines.trim()).unwrap(),
        recorded
    );

    // The second host's records began after the work did.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let partial = run(&["--builds", whole, "--builds", late.to_str().unwrap()]);
    let partial: Value = serde_json::from_slice(&partial.stdout).unwrap();
    assert_eq!(figure(&partial, 1)["status"], "not_recorded", "{partial}");
    assert_eq!(partial["metrics"][1]["baseline"]["value"], 2.0);

    assert_eq!(
        run(&["--at", "2020-01-01T00:00:00Z"]).status.code(),
        Some(4)
    );
    std::fs::write(&store, "{}\n").unwrap();
    assert_eq!(run(&[]).status.code(), Some(4));
}
