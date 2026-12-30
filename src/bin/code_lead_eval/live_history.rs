// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use serde_json::Value;

const MAX_DECISION_AGE_MS: i64 = 60_000;

/// Read a Board report recorded by a completed native direct command in the
/// same rollout. Never project a current report backward onto an older Stop.
pub(crate) fn check_before_stop(
    rollout: &str,
    program: &str,
    lane: &str,
    scope_revision: &Value,
    stop_ms: i64,
) -> Option<Value> {
    recorded_checks(rollout, program, lane, scope_revision)
        .filter(|(at, report)| {
            (0..=MAX_DECISION_AGE_MS).contains(&stop_ms.saturating_sub(*at))
                && report["observed_at_ms"].as_i64().is_some_and(|observed| {
                    (0..=MAX_DECISION_AGE_MS).contains(&stop_ms.saturating_sub(observed))
                })
        })
        .max_by_key(|(_, report)| report["observed_at_ms"].as_i64())
        .map(|(_, report)| report)
}

pub(crate) fn recorded_checks<'a>(
    rollout: &'a str,
    program: &'a str,
    lane: &'a str,
    scope_revision: &'a Value,
) -> impl Iterator<Item = (i64, Value)> + 'a {
    rollout.lines().filter_map(move |line| {
        let row: Value = serde_json::from_str(line).ok()?;
        if row["type"] != "event_msg" || row["payload"]["type"] != "item_completed" {
            return None;
        }
        let at = parse_time(&row)?;
        recorded_check(at, &row["payload"]["item"], program, lane, scope_revision)
            .map(|report| (at, report))
    })
}

pub(crate) fn recorded_check(
    at: i64,
    item: &Value,
    program: &str,
    lane: &str,
    scope_revision: &Value,
) -> Option<Value> {
    if item["type"] != "CommandExecution"
        || item["exit_code"] != 0
        || !exact_check_command(item, program, lane)
    {
        return None;
    }
    let report: Value = serde_json::from_str(item["aggregated_output"].as_str()?).ok()?;
    let observed = report["observed_at_ms"].as_i64()?;
    (report["program"] == program
        && report["lane"] == lane
        && report["role"] == "code-lead"
        && report["scope_set_at_ms"] == *scope_revision
        && (0..=MAX_DECISION_AGE_MS).contains(&at.saturating_sub(observed)))
    .then_some(report)
}

fn exact_check_command(item: &Value, program: &str, lane: &str) -> bool {
    let Some(args) = item["command"]
        .as_array()
        .and_then(|args| args.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
    else {
        return false;
    };
    let args = match args.as_slice() {
        [shell, "-lc" | "-c", command]
            if matches!(
                Path::new(shell).file_name().and_then(|name| name.to_str()),
                Some("bash" | "sh" | "zsh")
            ) =>
        {
            command.split_ascii_whitespace().collect::<Vec<_>>()
        }
        _ => args,
    };
    let [executable, "lead", "check", rest @ ..] = args.as_slice() else {
        return false;
    };
    let name = Path::new(executable.trim_matches('\''))
        .file_name()
        .and_then(|file| file.to_str())
        .unwrap_or("");
    let valid_executable = name == "ix-board"
        || name.strip_prefix("ix-board-").is_some_and(|suffix| {
            !suffix.is_empty()
                && suffix
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        });
    if !valid_executable {
        return false;
    }
    matches!(rest,
        ["--program", requested_program, "--lane", requested_lane, "--json"]
        | ["--lane", requested_lane, "--program", requested_program, "--json"]
        | ["--json", "--program", requested_program, "--lane", requested_lane]
        | ["--json", "--lane", requested_lane, "--program", requested_program]
        if requested_program.trim_matches('\'') == program && requested_lane.trim_matches('\'') == lane
    )
}

pub(crate) fn parse_time(row: &Value) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(row["timestamp"].as_str()?)
        .ok()
        .map(|time| time.timestamp_millis())
}

pub(crate) fn ticket_worktree(rollout: &str, ticket: &str) -> Option<PathBuf> {
    let candidates: BTreeSet<_> = rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|row| item_worktree(&row["payload"]["item"], ticket))
        .collect();
    if candidates.len() == 1 {
        candidates.into_iter().next()
    } else {
        None
    }
}

pub(crate) fn item_worktree(item: &Value, ticket: &str) -> Option<PathBuf> {
    let raw_cwd = item["cwd"].as_str()?;
    let path = Path::new(raw_cwd.strip_prefix("file://").unwrap_or(raw_cwd));
    let name = path.file_name()?.to_str()?.to_ascii_uppercase();
    (item["type"] == "CommandExecution"
        && path.is_absolute()
        && !ticket.is_empty()
        && name
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
            .any(|part| {
                part == ticket
                    || part
                        .strip_prefix(ticket)
                        .is_some_and(|rest| rest.starts_with('-'))
            }))
    .then(|| path.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20")]
    fn use_only_an_exact_report_recorded_before_the_same_stop() {
        let report = json!({"program":"P","lane":"test:work:lead","role":"code-lead","scope_set_at_ms":1000,
            "observed_at_ms":1704067201000_i64});
        let mut event = json!({"type":"event_msg","timestamp":"2024-01-01T00:00:02Z",
            "payload":{"type":"item_completed","item":{"type":"CommandExecution","exit_code":0,
                "command":["/bin/bash","-lc","ix-board lead check --program P --lane test:work:lead --json"],
                "aggregated_output":report.to_string()}}});
        let at = 1704067203000;
        assert_eq!(
            check_before_stop(&event.to_string(), "P", "test:work:lead", &json!(1000), at),
            Some(report)
        );
        assert!(
            check_before_stop(
                &event.to_string(),
                "P",
                "test:work:lead",
                &json!(1000),
                at - 3000
            )
            .is_none()
        );
        assert!(
            check_before_stop(&event.to_string(), "P", "test:work:lead", &json!(999), at).is_none()
        );
        event["payload"]["item"]["command"][2] =
            json!("ix-board lead check --program P --lane test:work:lead --json; printf fake");
        assert!(
            check_before_stop(&event.to_string(), "P", "test:work:lead", &json!(1000), at)
                .is_none()
        );
    }
}
