// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use relay_core::{CodexWakeCompletion, CodexWakeRequest, work::WorkBinding};
use serde_json::Value;

#[path = "code_lead_eval/mod.rs"]
mod code_lead_eval;

const DEFAULT_PROGRAM: &str = "AIDLC";

#[derive(Debug, Parser)]
#[command(about = "Evaluate recorded code-lead checks")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Evaluate selected checks against saved lane captures.
    Check {
        /// Program expected in each watcher frame.
        #[arg(long, default_value = DEFAULT_PROGRAM)]
        program: String,
        /// Check to evaluate.
        #[arg(long, value_parser = ["C1", "C6"])]
        only: String,
        /// Repeat for each exact lane and its unmodified watcher JSONL capture.
        #[arg(long = "capture", num_args = 2, value_names = ["LANE", "JSONL"], action = clap::ArgAction::Append)]
        captures: Vec<String>,
        /// Board `lead events --json` capture for C1.
        #[arg(long)]
        board_capture: Option<PathBuf>,
        /// Ticket being evaluated by C1.
        #[arg(long)]
        ticket: Option<String>,
        /// Exact fully-qualified lane being evaluated by C1.
        #[arg(long)]
        lane: Option<String>,
        /// Native Codex session being evaluated by C1.
        #[arg(long)]
        session: Option<String>,
        /// Native Codex rollout JSONL for C1.
        #[arg(long)]
        rollout: Option<PathBuf>,
    },
}

#[derive(Debug, PartialEq, Eq)]
struct CheckResult {
    passed: bool,
    observations: usize,
    reason: Option<String>,
}

fn valid_lane(lane: &str) -> bool {
    let parts: Vec<_> = lane.split(':').collect();
    parts.len() == 3 && parts.iter().all(|part| !part.trim().is_empty())
}

fn inspect_capture(program: &str, lane: &str, path: &Path) -> CheckResult {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            return failure(0, format!("capture read failed: {error}"));
        }
    };

    let mut observations = 0;
    for (line_number, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("ix-board:") {
            continue;
        }
        if !trimmed.starts_with('{') {
            return failure(
                observations,
                format!(
                    "line {} is not a watcher frame or ix-board diagnostic",
                    line_number + 1
                ),
            );
        }

        let row: Value = match serde_json::from_str(trimmed) {
            Ok(row) => row,
            Err(error) => {
                return failure(
                    observations,
                    format!("line {} is malformed JSON: {error}", line_number + 1),
                );
            }
        };

        // `recovery` and `complete` frames are scoped watcher samples. Retry
        // diagnostics emitted by other recovery reads have no lane/program.
        // They still mean the producer could not complete its evidence read.
        if row["status"].as_str() == Some("UNKNOWN") {
            return failure(
                observations,
                format!(
                    "unscoped watcher retry is UNKNOWN: {}",
                    reason(&row, "reason")
                ),
            );
        }
        if row["program"].as_str() != Some(program) {
            return failure(
                observations,
                format!("line {} has missing or different program", line_number + 1),
            );
        }
        let Some(recovery) = row["recovery"].as_array() else {
            return failure(
                observations,
                format!("line {} has no scoped recovery rows", line_number + 1),
            );
        };
        if recovery.len() != 1 || recovery[0]["lane"].as_str() != Some(lane) {
            return failure(
                observations,
                format!(
                    "line {} is not exactly one row for the requested lane",
                    line_number + 1,
                ),
            );
        }
        let lane_result = &recovery[0];
        let outcome = lane_result["outcome"].as_str();
        if outcome == Some("UNKNOWN") {
            return failure(
                observations,
                format!(
                    "watcher returned UNKNOWN: {}",
                    reason(lane_result, "reason")
                ),
            );
        }
        match outcome {
            Some("SKIPPED") if empty_inventory_skip(lane_result) => {}
            Some("WAIT_REGISTERED") if registered_wait(program, lane, lane_result) => {}
            Some("QUEUED" | "DUPLICATE" | "REFUSED")
                if terminal_completion(program, lane, lane_result) => {}
            Some("SKIPPED")
                if lane_result["reason"].as_str()
                    == Some("accepted Stop or current idle delivery unavailable")
                    && terminal_completion(program, lane, lane_result) => {}
            Some("SKIPPED") => {
                return failure(
                    observations,
                    format!(
                        "line {} has unsupported SKIPPED reason: {}",
                        line_number + 1,
                        reason(lane_result, "reason")
                    ),
                );
            }
            Some("WAIT_REGISTERED") => {
                return failure(
                    observations,
                    format!(
                        "line {} lacks matching Codex wake registration evidence",
                        line_number + 1
                    ),
                );
            }
            Some("QUEUED" | "DUPLICATE" | "REFUSED") => {
                return failure(
                    observations,
                    format!(
                        "line {} lacks a matching completed Codex wake envelope",
                        line_number + 1
                    ),
                );
            }
            Some(other) => {
                return failure(
                    observations,
                    format!(
                        "line {} has unrecognized Codex watcher outcome {other:?}",
                        line_number + 1
                    ),
                );
            }
            None => {
                return failure(
                    observations,
                    format!(
                        "line {} has a missing or malformed lane outcome",
                        line_number + 1
                    ),
                );
            }
        }
        if row["complete"].as_bool() != Some(true) {
            return failure(
                observations,
                format!("line {} is incomplete", line_number + 1),
            );
        }
        observations += 1;
    }

    if observations == 0 {
        failure(0, "capture contains no scoped watcher samples".into())
    } else {
        CheckResult {
            passed: true,
            observations,
            reason: None,
        }
    }
}

fn terminal_completion(program: &str, lane: &str, row: &Value) -> bool {
    let Some(ticket) = row["ticket"].as_str().filter(|ticket| !ticket.is_empty()) else {
        return false;
    };
    let wake = &row["codex_wake"];
    let Some((lease_id, request)) = registered_identity(wake, program, lane, ticket) else {
        return false;
    };
    let Ok(completion) = serde_json::from_value::<CodexWakeCompletion>(wake["completion"].clone())
    else {
        return false;
    };
    let expected_action = match completion.terminal_state.as_str() {
        "succeeded" => "CHECK_WORK",
        "failed" | "timed_out" | "cancelled" | "refused" | "supervisor_lost" => "CHECK_BUILD",
        _ => return false,
    };
    completion.lease_id == lease_id
        && completion.attempt_sha256 == request.attempt_sha256
        && completion.finished_at_ms > 0
        && completion.finished_at_ms >= request.running_at_ms
        && row["action"].as_str() == Some(expected_action)
}

fn registered_wait(program: &str, lane: &str, row: &Value) -> bool {
    let Some(ticket) = row["ticket"].as_str().filter(|ticket| !ticket.is_empty()) else {
        return false;
    };
    let wake = &row["codex_wake"];
    row.get("action") == Some(&Value::Null)
        && registered_identity(wake, program, lane, ticket).is_some()
        && wake.get("completion").is_none()
}

fn registered_identity(
    wake: &Value,
    program: &str,
    lane: &str,
    ticket: &str,
) -> Option<(String, CodexWakeRequest)> {
    let lease_id = lease_id(wake["wake"].as_str()?)?.to_owned();
    let attempt = wake["attempt_sha256"].as_str()?;
    let request: CodexWakeRequest = serde_json::from_value(wake["request"].clone()).ok()?;
    let watcher: WorkBinding = serde_json::from_value(wake["watcher"].clone()).ok()?;
    let recipient: WorkBinding = serde_json::from_value(wake["recipient"].clone()).ok()?;
    (wake.is_object()
        && wake["job"].as_str() == attempt.get(..16)
        && valid_sha256(attempt)
        && wake["expires_at_ms"]
            .as_i64()
            .is_some_and(|expires| expires > 0)
        && request.version == 1
        && request.program == program
        && request.lane == lane
        && request.ticket == ticket
        && request.attempt_sha256 == attempt
        && request.scope_set_at_ms > 0
        && (1..=request.scope_set_at_ms).contains(&request.ticket_epoch_ms)
        && request.ticket_epoch_ms <= request.queued_at_ms
        && request.queued_at_ms <= request.running_at_ms
        && request.running_at_ms <= request.observed_at_ms
        && watcher.process_id > 0
        && recipient.address == lane
        && recipient.process_id > 0
        && recipient.kind == "codex"
        && wake["scope_revision"].as_u64().is_some())
    .then_some((lease_id, request))
}

fn empty_inventory_skip(row: &Value) -> bool {
    row["reason"].as_str() == Some("no attributed running build")
        && row.get("ticket") == Some(&Value::Null)
        && row.get("action") == Some(&Value::Null)
        && row.get("codex_wake").is_none()
}

fn lease_id(wake: &str) -> Option<&str> {
    let id = wake.strip_prefix("codex-wake-v2:")?;
    (id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
    .then_some(id)
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn reason(row: &Value, field: &str) -> String {
    row[field]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| "no reason recorded".into())
}

fn failure(observations: usize, reason: String) -> CheckResult {
    CheckResult {
        passed: false,
        observations,
        reason: Some(reason),
    }
}

fn run(cli: Cli) -> ExitCode {
    let Command::Check {
        program,
        only,
        captures,
        lane,
        board_capture,
        ticket,
        session,
        rollout,
    } = cli.command;
    if only == "C1" {
        let (Some(lane), Some(ticket), Some(session), Some(board_path), Some(rollout_path)) =
            (lane, ticket, session, board_capture, rollout)
        else {
            eprintln!("C1 requires --lane, --ticket, --session, --board-capture and --rollout");
            return ExitCode::from(2);
        };
        if !valid_lane(&lane) || !captures.is_empty() {
            eprintln!("C1 requires one fully-qualified --lane and no C6 --capture inputs");
            return ExitCode::from(2);
        }
        let board = match fs::read(&board_path).and_then(|bytes| {
            serde_json::from_slice::<Value>(&bytes).map_err(std::io::Error::other)
        }) {
            Ok(board) => board,
            Err(error) => {
                println!(
                    "FAIL C1 program={program} lane={lane} reason={:?}",
                    format!("Board capture read failed: {error}")
                );
                return ExitCode::FAILURE;
            }
        };
        let result = code_lead_eval::c1::evaluate_file(
            &program,
            &lane,
            &ticket,
            &session,
            &board,
            &rollout_path,
        );
        match result {
            Ok(()) => {
                println!("PASS C1 program={program} lane={lane} ticket={ticket} session={session}")
            }
            Err(reason) => {
                println!(
                    "FAIL C1 program={program} lane={lane} ticket={ticket} session={session} reason={reason:?}"
                );
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    if captures.len() % 2 != 0 {
        eprintln!("each --capture requires a lane and JSONL path");
        return ExitCode::from(2);
    }
    if captures.is_empty() {
        eprintln!("C6 requires at least one --capture LANE JSONL pair");
        return ExitCode::from(2);
    }
    let captures: Vec<_> = captures
        .chunks_exact(2)
        .map(|pair| (pair[0].clone(), PathBuf::from(&pair[1])))
        .collect();
    if captures.iter().any(|(lane, _)| !valid_lane(lane)) {
        eprintln!("each capture lane must be a fully-qualified server:workspace:tab");
        return ExitCode::from(2);
    }
    let mut lanes = BTreeSet::new();
    if captures.iter().any(|(lane, _)| !lanes.insert(lane)) {
        eprintln!("each lane may be supplied once");
        return ExitCode::from(2);
    }

    let mut failed = false;
    for (lane, path) in captures {
        let result = inspect_capture(&program, &lane, &path);
        let status = if result.passed { "PASS" } else { "FAIL" };
        failed |= !result.passed;
        println!(
            "{status} {only} program={} lane={} samples={} window=full-capture{}",
            program,
            lane,
            result.observations,
            result
                .reason
                .map(|reason| format!(" reason={reason:?}"))
                .unwrap_or_default()
        );
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    match Cli::try_parse() {
        Ok(cli) => run(cli),
        Err(error) => {
            let exit_code = error.exit_code();
            let _ = error.print();
            ExitCode::from(exit_code as u8)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "TEST";
    const LANE: &str = "test:workspace:lead";
    const LEASE_ID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const ATTEMPT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn capture(text: &str) -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("watch.jsonl");
        fs::write(&path, text).unwrap();
        (directory, path)
    }

    fn row(outcome: &str, reason: &str, complete: bool) -> String {
        serde_json::json!({
            "program": PROGRAM,
            "complete": complete,
            "recovery": [{
                "lane": LANE,
                "outcome": outcome,
                "ticket": null,
                "action": null,
                "reason": reason
            }]
        })
        .to_string()
    }

    #[test]
    fn healthy_unknown_healthy_fails_with_the_producer_reason() {
        let healthy = row("SKIPPED", "no attributed running build", true);
        let unknown = row("UNKNOWN", "bounded tracker refresh failed", false);
        let (_directory, path) = capture(&format!(
            "ix-board: periodic check\n{healthy}\n{unknown}\n{healthy}\n"
        ));
        let result = inspect_capture(PROGRAM, LANE, &path);
        assert!(!result.passed);
        assert_eq!(result.observations, 1);
        assert_eq!(
            result.reason.as_deref(),
            Some("watcher returned UNKNOWN: bounded tracker refresh failed")
        );
    }

    #[test]
    fn one_healthy_empty_inventory_sample_passes() {
        let line = row("SKIPPED", "no attributed running build", true);
        let (_directory, path) = capture(&format!("{line}\n"));
        assert_eq!(
            inspect_capture(PROGRAM, LANE, &path),
            CheckResult {
                passed: true,
                observations: 1,
                reason: None,
            }
        );
        let mut assigned = serde_json::from_str::<Value>(&line).unwrap();
        assigned["recovery"][0]["ticket"] = serde_json::json!("SWM-TEST");
        let (_directory, path) = capture(&format!("{assigned}\n"));
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        let mut with_wake = serde_json::from_str::<Value>(&line).unwrap();
        with_wake["recovery"][0]["codex_wake"] = Value::Null;
        let (_directory, path) = capture(&format!("{with_wake}\n"));
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
    }

    #[test]
    fn registered_wait_needs_its_registration_evidence() {
        let valid_frame = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        let (_directory, path) = capture(&format!("{}\n", valid_frame));
        assert!(inspect_capture(PROGRAM, LANE, &path).passed);
        let mut invalid_frame = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        invalid_frame["recovery"][0]["codex_wake"]["request"]["lane"] =
            serde_json::json!("other:workspace:lead");
        fs::write(&path, format!("{}\n", invalid_frame)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        let mut incomplete_binding = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        incomplete_binding["recovery"][0]["codex_wake"]["recipient"] =
            serde_json::json!({"address": LANE});
        fs::write(&path, format!("{}\n", incomplete_binding)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        let mut incomplete_request = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        incomplete_request["recovery"][0]["codex_wake"]["request"] =
            serde_json::json!({"program": PROGRAM, "lane": LANE, "ticket": "SWM-TEST"});
        fs::write(&path, format!("{}\n", incomplete_request)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
    }

    #[test]
    fn terminal_delivery_outcomes_need_a_matching_completion_envelope() {
        let completed = |outcome: &str, reason: Option<&str>| {
            let mut row = watcher_row(
                outcome,
                "SWM-TEST",
                serde_json::json!({
                    "lease_id": LEASE_ID,
                    "attempt_sha256": ATTEMPT,
                    "finished_at_ms": 1234,
                    "terminal_state": "succeeded"
                }),
                reason,
            );
            row["recovery"][0]["action"] = serde_json::json!("CHECK_WORK");
            row
        };
        for (outcome, reason) in [
            ("QUEUED", None),
            ("DUPLICATE", None),
            ("REFUSED", None),
            (
                "SKIPPED",
                Some("accepted Stop or current idle delivery unavailable"),
            ),
        ] {
            let (_directory, path) = capture(&format!("{}\n", completed(outcome, reason)));
            assert!(inspect_capture(PROGRAM, LANE, &path).passed, "{outcome}");
        }
        let mut bad_lease = completed("QUEUED", None);
        bad_lease["recovery"][0]["codex_wake"]["completion"]["lease_id"] =
            serde_json::json!("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc");
        let mut bad_finished = completed("QUEUED", None);
        bad_finished["recovery"][0]["codex_wake"]["completion"]["finished_at_ms"] =
            serde_json::json!(0);
        let mut before_running = completed("QUEUED", None);
        before_running["recovery"][0]["codex_wake"]["completion"]["finished_at_ms"] =
            serde_json::json!(1232);
        let mut bad_action = completed("QUEUED", None);
        bad_action["recovery"][0]["action"] = serde_json::json!("CHECK_BUILD");
        let mut unsupported_terminal = completed("QUEUED", None);
        unsupported_terminal["recovery"][0]["codex_wake"]["completion"]["terminal_state"] =
            serde_json::json!("running");
        for invalid in [
            bad_lease,
            bad_finished,
            before_running,
            bad_action,
            unsupported_terminal,
        ] {
            let (_directory, path) = capture(&format!("{}\n", invalid));
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    fn watcher_row(outcome: &str, ticket: &str, completion: Value, reason: Option<&str>) -> Value {
        let mut row = serde_json::json!({
            "program": PROGRAM,
            "complete": true,
            "recovery": [{
                "lane": LANE,
                "outcome": outcome,
                "ticket": ticket,
                "action": null,
                "reason": reason,
                "codex_wake": {
                    "wake": format!("codex-wake-v2:{LEASE_ID}"),
                    "job": &ATTEMPT[..16],
                    "attempt_sha256": ATTEMPT,
                    "expires_at_ms": 9999,
                    "request": {
                        "version": 1,
                        "program": PROGRAM,
                        "program_revision": 1,
                        "lane": LANE,
                        "scope_set_at_ms": 1100,
                        "ticket": ticket,
                        "attempt_sha256": ATTEMPT,
                        "ticket_epoch_ms": 1000,
                        "queued_at_ms": 1100,
                        "running_at_ms": 1233,
                        "observed_at_ms": 1234
                    },
                    "watcher": {
                        "machine": "test-machine",
                        "pane": "w1:p2",
                        "session": "watcher-session",
                        "process_id": 2,
                        "kind": "codex",
                        "address": "test:workspace:watcher"
                    },
                    "recipient": {
                        "machine": "test-machine",
                        "pane": "w1:p1",
                        "session": "lead-session",
                        "process_id": 1,
                        "kind": "codex",
                        "address": LANE
                    },
                    "scope_revision": 1,
                    "completion": completion
                }
            }]
        });
        if completion.is_null() {
            row["recovery"][0]["codex_wake"]
                .as_object_mut()
                .unwrap()
                .remove("completion");
        }
        row
    }

    #[test]
    fn capture_without_samples_fails() {
        let (_directory, path) = capture("\nix-board: routine diagnostic\n");
        assert_eq!(
            inspect_capture(PROGRAM, LANE, &path).reason.as_deref(),
            Some("capture contains no scoped watcher samples")
        );
    }

    #[test]
    fn unsupported_outcomes_or_skipped_reasons_fail() {
        for line in [
            row("UNASSIGNED", "no explicit assignment", true),
            row("SKIPPED", "tracker unavailable", true),
        ] {
            let (_directory, path) = capture(&format!("{line}\n"));
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn unscoped_retry_frame_and_malformed_relevant_line_fail() {
        for text in [
            "{\"status\":\"UNKNOWN\",\"reason\":\"retry failed\"}\n",
            "{ this is a malformed watcher line }\n",
            "unexpected output\n",
        ] {
            let (_directory, path) = capture(text);
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn lane_program_and_completeness_must_match() {
        let wrong_lane = row("SKIPPED", "no attributed running build", true)
            .replace(LANE, "test:workspace:other");
        let wrong_program =
            row("SKIPPED", "no attributed running build", true).replace(PROGRAM, "OTHER");
        let incomplete = row("SKIPPED", "no attributed running build", false);
        for text in [wrong_lane, wrong_program, incomplete] {
            let (_directory, path) = capture(&text);
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn clap_requires_c6_and_unique_qualified_lanes() {
        assert!(
            Cli::try_parse_from([
                "ix-board-lead-eval",
                "check",
                "--only",
                "C6",
                "--capture",
                LANE,
                "capture.jsonl"
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from([
                "ix-board-lead-eval",
                "check",
                "--only",
                "C5",
                "--capture",
                LANE,
                "capture.jsonl"
            ])
            .is_err()
        );
        assert!(
            Cli::try_parse_from([
                "ix-board-lead-eval",
                "check",
                "--only",
                "C6",
                "--capture",
                "bad",
                "capture.jsonl"
            ])
            .is_ok()
        );
    }
}
