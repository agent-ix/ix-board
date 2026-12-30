// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, fs, path::PathBuf, process::ExitCode};

use serde_json::Value;

const PROGRAM: &str = "AIDLC";
const CHECK: &str = "C6";
const MINIMUM_SAMPLES: usize = 3;

#[derive(Debug)]
struct Capture {
    lane: String,
    path: PathBuf,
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

fn inspect_capture(program: &str, lane: &str, path: &PathBuf) -> CheckResult {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            return CheckResult {
                passed: false,
                observations: 0,
                reason: Some(format!("capture read failed: {error}")),
            };
        }
    };

    let mut observations = 0;
    for (line_number, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if !trimmed.starts_with('{') {
            continue;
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
        if row["program"].as_str() != Some(program) {
            return failure(
                observations,
                format!("line {} has missing or different program", line_number + 1),
            );
        }
        if row["complete"].as_bool() != Some(true) {
            return failure(
                observations,
                format!("line {} is incomplete", line_number + 1),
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
                    "line {} is not one row for the requested lane",
                    line_number + 1,
                ),
            );
        }
        let lane_result = &recovery[0];
        let outcome = lane_result["outcome"].as_str();
        if outcome == Some("UNKNOWN") {
            let reason = lane_result["reason"]
                .as_str()
                .unwrap_or("no reason recorded");
            return failure(observations, format!("watcher returned UNKNOWN: {reason}"));
        }
        if outcome.is_none() {
            return failure(
                observations,
                format!(
                    "line {} has a missing or malformed lane outcome",
                    line_number + 1
                ),
            );
        }
        observations += 1;
    }

    if observations < MINIMUM_SAMPLES {
        failure(
            observations,
            format!("capture has {observations} scoped samples, needs {MINIMUM_SAMPLES}"),
        )
    } else {
        CheckResult {
            passed: true,
            observations,
            reason: None,
        }
    }
}

fn failure(observations: usize, reason: String) -> CheckResult {
    CheckResult {
        passed: false,
        observations,
        reason: Some(reason),
    }
}

fn usage() -> &'static str {
    "usage: ix-board-lead-eval check --only C6 --capture <server:workspace:tab> <jsonl-path> [--capture <lane> <jsonl-path> ...]"
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Vec<Capture>, String> {
    let mut args = args.into_iter();
    let mut captures = Vec::new();
    if args.next().as_deref() != Some("check") {
        return Err(usage().into());
    }
    let mut check_selected = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--only" => {
                if args.next().as_deref() != Some(CHECK) || check_selected {
                    return Err(format!("expected one --only {CHECK}"));
                }
                check_selected = true;
            }
            "--capture" => {
                let lane = args.next().ok_or("--capture needs a lane")?;
                let path = args.next().ok_or("--capture needs a JSONL path")?;
                if !valid_lane(&lane) {
                    return Err(format!("invalid fully-qualified lane {lane:?}"));
                }
                captures.push(Capture {
                    lane,
                    path: PathBuf::from(path),
                });
            }
            _ => return Err(format!("unknown argument {arg:?}")),
        }
    }
    if !check_selected || captures.is_empty() {
        return Err(usage().into());
    }
    let mut lanes = BTreeSet::new();
    if captures
        .iter()
        .any(|capture| !lanes.insert(capture.lane.as_str()))
    {
        return Err("each lane may be supplied once".into());
    }
    Ok(captures)
}

fn run(args: impl IntoIterator<Item = String>) -> ExitCode {
    let captures = match parse_args(args) {
        Ok(captures) => captures,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };

    let mut failed = false;
    for capture in captures {
        let result = inspect_capture(PROGRAM, &capture.lane, &capture.path);
        let status = if result.passed { "PASS" } else { "FAIL" };
        if !result.passed {
            failed = true;
        }
        println!(
            "{status} {CHECK} lane={} observations={}{}",
            capture.lane,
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
    run(std::env::args().skip(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    const LANE: &str = "titan:dev:aidlc-session";

    fn capture(text: &str) -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("watch.jsonl");
        fs::write(&path, text).unwrap();
        (directory, path)
    }

    fn row(outcome: &str, reason: &str) -> String {
        serde_json::json!({
            "program": PROGRAM,
            "complete": true,
            "recovery": [{"lane": LANE, "outcome": outcome, "reason": reason}]
        })
        .to_string()
    }

    #[test]
    fn healthy_empty_inventory_passes_while_interleaved_unknown_fails() {
        let healthy = row("SKIPPED", "no attributed running build");
        let unknown = row("UNKNOWN", "attributed build inventory unavailable");
        let (directory, path) = capture(&format!(
            "ix-board: periodic check\n{healthy}\n{healthy}\n{healthy}\n{unknown}\n{healthy}\n"
        ));
        let result = inspect_capture(PROGRAM, LANE, &path);
        assert!(!result.passed);
        assert_eq!(result.observations, 1);
        assert!(
            result
                .reason
                .as_deref()
                .unwrap()
                .contains("attributed build inventory unavailable")
        );
        drop(directory);
    }

    #[test]
    fn healthy_empty_inventory_is_a_scoped_observation() {
        let line = row("SKIPPED", "no attributed running build");
        let (_directory, path) = capture(&format!("{line}\n{line}\n{line}\n"));
        assert_eq!(
            inspect_capture(PROGRAM, LANE, &path),
            CheckResult {
                passed: true,
                observations: 3,
                reason: None,
            }
        );
    }

    #[test]
    fn insufficient_sample_coverage_fails() {
        let line = row("SKIPPED", "no attributed running build");
        let (_directory, path) = capture(&format!("{line}\n{line}\n"));
        let result = inspect_capture(PROGRAM, LANE, &path);
        assert!(!result.passed);
        assert_eq!(result.observations, 2);
        assert!(result.reason.unwrap().contains("needs 3"));
    }

    #[test]
    fn unscoped_retry_frame_and_malformed_relevant_line_fail() {
        for text in [
            "{\"status\":\"UNKNOWN\",\"reason\":\"retry\"}\n",
            "{ this is a malformed watcher line }\n",
        ] {
            let (_directory, path) = capture(text);
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn lane_program_and_completeness_must_match() {
        let wrong_lane =
            row("SKIPPED", "no attributed running build").replace(LANE, "titan:dev:aidlc-core");
        let wrong_program = row("SKIPPED", "no attributed running build").replace(PROGRAM, "OTHER");
        let incomplete = row("SKIPPED", "no attributed running build").replace("true", "false");
        for text in [wrong_lane, wrong_program, incomplete] {
            let (_directory, path) = capture(&text);
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn command_requires_explicit_check_and_unique_qualified_lanes() {
        assert!(
            parse_args(["check", "--only", "C6", "--capture", LANE, "x"].map(str::to_owned))
                .is_ok()
        );
        assert!(
            parse_args(["check", "--only", "C5", "--capture", LANE, "x"].map(str::to_owned))
                .is_err()
        );
        assert!(
            parse_args(["check", "--only", "C6", "--capture", "bad", "x"].map(str::to_owned))
                .is_err()
        );
        assert!(
            parse_args(
                [
                    "check",
                    "--only",
                    "C6",
                    "--capture",
                    LANE,
                    "x",
                    "--capture",
                    LANE,
                    "y"
                ]
                .map(str::to_owned)
            )
            .is_err()
        );
    }
}
