// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use serde_json::Value;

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
        #[arg(long, value_parser = ["C6"])]
        only: String,
        /// Repeat for each exact lane and its unmodified watcher JSONL capture.
        #[arg(long = "capture", num_args = 2, value_names = ["LANE", "JSONL"], action = clap::ArgAction::Append, required = true)]
        captures: Vec<String>,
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
            Some("SKIPPED")
                if lane_result["reason"].as_str() == Some("no attributed running build") => {}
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
    if row["action"].as_str().is_none() {
        return false;
    }
    let wake = &row["codex_wake"];
    wake.is_object()
        && wake["completion"].is_object()
        && wake["request"]["program"].as_str() == Some(program)
        && wake["request"]["lane"].as_str() == Some(lane)
        && wake["request"]["ticket"].as_str() == Some(ticket)
}

fn registered_wait(program: &str, lane: &str, row: &Value) -> bool {
    let Some(ticket) = row["ticket"].as_str().filter(|ticket| !ticket.is_empty()) else {
        return false;
    };
    if row["action"].as_str().is_none() {
        return false;
    }
    let wake = &row["codex_wake"];
    wake["wake"]
        .as_str()
        .is_some_and(|value| value.starts_with("codex-wake-v2:"))
        && wake["request"]["program"].as_str() == Some(program)
        && wake["request"]["lane"].as_str() == Some(lane)
        && wake["request"]["ticket"].as_str() == Some(ticket)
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
    } = cli.command;
    if captures.len() % 2 != 0 {
        eprintln!("each --capture requires a lane and JSONL path");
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
            "recovery": [{"lane": LANE, "outcome": outcome, "reason": reason}]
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
    }

    #[test]
    fn registered_wait_needs_its_registration_evidence() {
        let registered = serde_json::json!({
            "wake": "codex-wake-v2:test",
            "request": {"program": PROGRAM, "lane": LANE, "ticket": "SWM-TEST"}
        });
        let mut valid_frame = serde_json::json!({
            "program": PROGRAM,
            "complete": true,
            "recovery": [{
                "lane": LANE,
                "outcome": "WAIT_REGISTERED",
                "ticket": "SWM-TEST",
                "action": "review",
                "codex_wake": registered
            }]
        });
        let (_directory, path) = capture(&format!("{}\n", valid_frame));
        assert!(inspect_capture(PROGRAM, LANE, &path).passed);
        valid_frame["recovery"][0]["codex_wake"] = Value::Null;
        fs::write(&path, format!("{}\n", valid_frame)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
    }

    #[test]
    fn terminal_delivery_outcomes_need_a_matching_completion_envelope() {
        let completed = |outcome: &str, reason: Option<&str>, request_ticket: &str| {
            let mut row = serde_json::json!({
                "program": PROGRAM,
                "complete": true,
                "recovery": [{
                    "lane": LANE,
                    "outcome": outcome,
                    "ticket": "SWM-TEST",
                    "action": "review",
                    "reason": reason,
                    "codex_wake": {
                        "request": {
                            "program": PROGRAM,
                            "lane": LANE,
                            "ticket": request_ticket
                        },
                        "completion": {"state": "succeeded"}
                    }
                }]
            });
            row.to_string()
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
            let (_directory, path) =
                capture(&format!("{}\n", completed(outcome, reason, "SWM-TEST")));
            assert!(inspect_capture(PROGRAM, LANE, &path).passed, "{outcome}");
        }
        let (_directory, path) = capture(&format!("{}\n", completed("QUEUED", None, "SWM-OTHER")));
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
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
