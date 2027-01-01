// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use ix_board::{IssueBatch, work_scope::is_ticket_identifier};
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::stop::{self, StopCheck, StopEvidence};

#[path = "stop_series.rs"]
mod series;

pub(super) fn b2_for_live(program: &str, path: &Path) -> Result<(), String> {
    series::b2_for_live(program, path)
}

pub(super) fn b2_for_fixture(runs: &[PathBuf], provenance: &Path) -> Result<(), String> {
    series::b2_for_fixture(runs, provenance)
}

#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    /// Saved native series for B2, B3, and D2 with exact producer artifacts.
    #[arg(long)]
    stop_series: Option<PathBuf>,
    /// Saved `ix-board lead check --json` decision, or a fleet capture for a historical B4 failure.
    #[arg(long)]
    lead_check: Option<PathBuf>,
    /// Exact main turn ID in the native rollout for B1–B3 and D1–D2.
    #[arg(long)]
    turn: Option<String>,
    /// Pinned absolute checkout of the due ticket for B3 and D2.
    #[arg(long)]
    worktree: Option<PathBuf>,
    /// Independently pinned owner/repository for starting work in the checkout.
    #[arg(long)]
    work_repository: Option<String>,
    /// Independent `ix-board issues --json` response for D1/D2 blocker and B4 evidence.
    #[arg(long)]
    issues_capture: Option<PathBuf>,
    /// Independent `gh pr view --json` response for the selected B4 head.
    #[arg(long)]
    pr_capture: Option<PathBuf>,
}

pub(crate) struct Inputs<'a> {
    pub(crate) lane: Option<&'a str>,
    pub(crate) ticket: Option<&'a str>,
    pub(crate) session: Option<&'a str>,
    pub(crate) board: Option<&'a Path>,
    pub(crate) rollout: Option<&'a Path>,
}

pub(crate) fn includes(check: &str) -> bool {
    matches!(check, "B2" | "B4") || native_check(check).is_some()
}

fn native_check(check: &str) -> Option<StopCheck> {
    match check {
        "B1" => Some(StopCheck::EarlyRefusal),
        "B3" => Some(StopCheck::SameTurnContinuation),
        "D1" => Some(StopCheck::AllBlocked),
        "D2" => Some(StopCheck::MixedAssignment),
        _ => None,
    }
}

pub(crate) fn run(program: &str, checks: &[String], inputs: Inputs<'_>, args: &Args) -> ExitCode {
    if checks.iter().any(|check| !includes(check)) {
        eprintln!("Stop checks cannot share an invocation with wait and watcher checks");
        return ExitCode::from(2);
    }
    if let Some(path) = &args.stop_series {
        if checks
            .iter()
            .any(|check| !matches!(check.as_str(), "B2" | "B3" | "D2"))
            || inputs.lane.is_some()
            || inputs.ticket.is_some()
            || inputs.session.is_some()
            || inputs.board.is_some()
            || inputs.rollout.is_some()
            || args.lead_check.is_some()
            || args.turn.is_some()
            || args.worktree.is_some()
            || args.issues_capture.is_some()
            || args.pr_capture.is_some()
        {
            eprintln!("--stop-series accepts only B2, B3, and D2 and supplies their exact inputs");
            return ExitCode::from(2);
        }
        return series::run(program, checks, path);
    }
    if checks.iter().any(|check| check == "B2") {
        eprintln!("B2 requires --stop-series with Core, Sandbox and Process evidence");
        return ExitCode::from(2);
    }
    let Some(lane) = inputs.lane.filter(|lane| crate::valid_lane(lane)) else {
        eprintln!("Stop checks require one fully-qualified --lane");
        return ExitCode::from(2);
    };
    let report = read_json::<Value>(args.lead_check.as_deref(), "--lead-check");
    let native = checks
        .iter()
        .any(|check| native_check(check).is_some())
        .then(|| {
            let board = read_json::<Value>(inputs.board, "--board-capture")?;
            let path = inputs.rollout.ok_or("missing --rollout")?;
            let rollout = fs::read_to_string(path)
                .map_err(|error| format!("--rollout read failed: {error}"))?;
            Ok::<_, String>((board, rollout))
        });
    let mut failed = false;
    for check in checks {
        let ticket_label = if check == "D1" {
            "all-assigned"
        } else {
            inputs.ticket.unwrap_or("unknown")
        };
        let result = (|| {
            let report = report.as_ref().map_err(String::as_str)?;
            let ticket = if check == "D1" {
                ""
            } else {
                inputs
                    .ticket
                    .filter(|ticket| is_ticket_identifier(ticket))
                    .ok_or("requires an exact --ticket")?
            };
            if check == "B4" {
                let issues = optional_json::<IssueBatch>(
                    args.issues_capture.as_deref(),
                    "--issues-capture",
                )?;
                let pr = optional_json::<Value>(args.pr_capture.as_deref(), "--pr-capture")?;
                if let Some(provider) = pr
                    .as_ref()
                    .filter(|value| value.get("pull_requests").is_some())
                {
                    return super::live_b4::evaluate_fixture(
                        program,
                        lane,
                        ticket,
                        report,
                        issues.as_ref().ok_or(
                            "B4 fixture requires an independent ticket attachment capture",
                        )?,
                        provider,
                        ix_board::work_scope::now_ms(),
                    );
                }
                return stop::evaluate_multiple_prs(
                    program,
                    lane,
                    ticket,
                    report,
                    issues.as_ref(),
                    pr.as_ref(),
                    ix_board::work_scope::now_ms(),
                );
            }
            let (board, rollout) = native
                .as_ref()
                .ok_or("no native Stop sources selected")?
                .as_ref()
                .map_err(String::as_str)?;
            let session = inputs
                .session
                .filter(|session| !session.is_empty())
                .ok_or("missing --session")?;
            let turn = args
                .turn
                .as_deref()
                .filter(|turn| !turn.is_empty())
                .ok_or("missing --turn")?;
            let selector = native_check(check).ok_or("unrecognized native Stop check")?;
            let issues = if matches!(check.as_str(), "D1" | "D2") {
                optional_json::<IssueBatch>(args.issues_capture.as_deref(), "--issues-capture")?
            } else {
                None
            };
            if matches!(check.as_str(), "D1" | "D2") && issues.is_none() {
                return Err(
                    "D1/D2 require an independent --issues-capture for the exact open blocker"
                        .into(),
                );
            }
            stop::evaluate(
                selector,
                &StopEvidence {
                    program,
                    lane,
                    session,
                    turn,
                    ticket,
                    board,
                    report,
                    issues: issues.as_ref(),
                    rollout,
                    worktree: args.worktree.as_deref(),
                    work_repository: args.work_repository.as_deref(),
                },
            )
        })();
        match result {
            Ok(()) => println!("PASS {check} program={program} lane={lane} ticket={ticket_label}"),
            Err(reason) => {
                failed = true;
                println!(
                    "FAIL {check} program={program} lane={lane} ticket={ticket_label} reason={reason:?}"
                );
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn read_json<T: DeserializeOwned>(path: Option<&Path>, input: &str) -> Result<T, String> {
    let path = path.ok_or_else(|| format!("missing {input}"))?;
    let bytes = fs::read(path).map_err(|error| format!("{input} read failed: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("{input} JSON: {error}"))
}

fn optional_json<T: DeserializeOwned>(
    path: Option<&Path>,
    input: &str,
) -> Result<Option<T>, String> {
    path.map(|path| read_json(Some(path), input)).transpose()
}
