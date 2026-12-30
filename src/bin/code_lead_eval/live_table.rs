// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, path::Path, process::ExitCode};

use ix_board::{IssueBatch, lead::eval_sources, work_scope::now_ms};
use serde_json::{Value, json};

use super::{
    c5,
    live_capture::WatcherSource,
    live_lane::{self, LaneObservation, Verdict},
    live_wait,
    stop::{self, StopCheck, StopEvidence},
};

pub(crate) const CHECKS: &[&str] = &[
    "B1", "B2", "B3", "B4", "C1", "C2", "C3", "C5", "C6", "D1", "D2",
];

pub(crate) struct WatcherOptions<'a> {
    pub(crate) path: Option<&'a Path>,
    pub(crate) samples: usize,
    pub(crate) interval_ms: u64,
    pub(crate) timeout_ms: u64,
}

pub(crate) fn run(
    program: &str,
    lane: &str,
    only: &[String],
    options: WatcherOptions<'_>,
) -> ExitCode {
    let selected = |check: &str| only.is_empty() || only.iter().any(|name| name == check);
    let source = options
        .path
        .is_none()
        .then(|| ["C6", "C2", "C3"].into_iter().any(selected))
        .filter(|value| *value)
        .map(|_| WatcherSource::discover(program, lane));
    let path = match &source {
        Some(Ok(source)) => Ok(source.path.as_path()),
        Some(Err(reason)) => Err(reason.as_str()),
        _ => options.path.ok_or("no watcher source requested"),
    };
    let needs_history = ["B1", "B2", "B3", "C1", "C2", "C3", "D1", "D2"]
        .into_iter()
        .any(selected);
    let current = (needs_history || selected("B4")).then(|| live_lane::observe(program, lane));
    let c6 = selected("C6").then(|| match path {
        Ok(path) => {
            let verdict = crate::evaluate_live_c6(
                program,
                lane,
                path,
                options.samples,
                options.interval_ms,
                options.timeout_ms,
            );
            if let Some(Ok(source)) = &source
                && let Err(reason) = source.verify()
            {
                return Verdict::Fail(reason);
            }
            verdict
        }
        Err(reason) => Verdict::Fail(reason.into()),
    });
    let history = current
        .as_ref()
        .filter(|_| needs_history)
        .map(|current| match current {
            Ok(current) => History::read(program, lane, current),
            Err(reason) => Err(reason.clone()),
        });
    let waits = history
        .as_ref()
        .filter(|_| ["C1", "C2", "C3"].into_iter().any(selected))
        .map(|history| match history {
            Ok(history) => live_wait::evaluate(history, path, selected("C2") || selected("C3")),
            Err(reason) => std::array::from_fn(|_| Verdict::Fail(reason.clone())),
        });
    println!("Program {program}   Lane {lane}");
    println!("{:<6} {:<6} EVIDENCE", "CHECK", "RESULT");
    let mut pass = true;
    for &check in CHECKS.iter().filter(|check| selected(check)) {
        let verdict = match check {
            "C6" => c6
                .clone()
                .unwrap_or_else(|| Verdict::Fail("watcher sample missing".into())),
            "C5" => c5::live(program, lane),
            "C1" | "C2" | "C3" => {
                let index = usize::from(check.as_bytes()[1] - b'1');
                waits
                    .as_ref()
                    .map(|waits| waits[index].clone())
                    .unwrap_or_else(|| Verdict::Fail("wait sources unavailable".into()))
            }
            "B4" => match current.as_ref() {
                Some(Ok(current)) => multiple_prs(program, lane, current),
                Some(Err(reason)) => Verdict::Fail(reason.clone()),
                _ => Verdict::Fail("current lead check is unavailable".into()),
            },
            _ => match history.as_ref() {
                Some(Ok(history)) => evaluate_stop(check, history),
                Some(Err(reason)) => Verdict::Fail(reason.clone()),
                _ => Verdict::Fail("native Stop history is unavailable".into()),
            },
        };
        println!(
            "{check:<6} {:<6} {}",
            verdict.status(),
            verdict.reason().replace(['\r', '\n'], " ")
        );
        pass &= matches!(verdict, Verdict::Pass(_));
    }
    if pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

pub(crate) struct History<'a> {
    pub(crate) current: &'a LaneObservation,
    pub(crate) program: &'a str,
    pub(crate) lane: &'a str,
    pub(crate) events: Value,
    pub(crate) parent: String,
    pub(crate) files: eval_sources::RoleFiles,
}

impl<'a> History<'a> {
    fn read(program: &'a str, lane: &'a str, current: &'a LaneObservation) -> Result<Self, String> {
        let files = eval_sources::role_files(&current.work.binding)?;
        let parent = live_lane::rollout_window(&files.parent, live_lane::PARENT_WINDOW)?;
        let events = live_lane::events(program, lane)?;
        let after = eval_sources::assignment(program, lane)?;
        if after.binding != current.work.binding || after.scope != current.work.scope {
            return Err("lane or assignment changed while collecting native histories".into());
        }
        Ok(Self {
            current,
            program,
            lane,
            events,
            parent,
            files,
        })
    }

    pub(crate) fn session(&self) -> &str {
        &self.current.work.binding.session
    }
}

fn multiple_prs(program: &str, lane: &str, current: &LaneObservation) -> Verdict {
    let result = (|| {
        let report = current.board.as_ref().map_err(String::as_str)?;
        let assigned = report["assigned"]
            .as_array()
            .ok_or("Board assignment is unavailable")?;
        let tickets: Vec<&str> = assigned.iter().filter_map(Value::as_str).collect();
        if tickets.is_empty() {
            return Ok(Verdict::Skip("no assigned tickets were observed".into()));
        }
        let mut issues_args = vec!["issues", "--json"];
        issues_args.extend(&tickets);
        let issues: IssueBatch =
            serde_json::from_value(eval_sources::read_json("ix-board", &issues_args)?)
                .map_err(|_| "independent Board ticket readback is malformed")?;
        if !issues.complete
            || !issues.missing.is_empty()
            || issues
                .issues
                .iter()
                .any(|issue| !issue.attachments_complete)
        {
            return Err("independent ticket attachment inventory is incomplete".into());
        }
        let mut outcomes = Vec::new();
        for issue in issues
            .issues
            .iter()
            .filter(|issue| issue.pull_requests.len() > 1)
        {
            let candidate = report["candidates"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|row| row["ticket"] == issue.identifier.as_str());
            let selected = candidate
                .and_then(|row| row["subject"].as_str())
                .and_then(|subject| subject.split_once('@'));
            let github = match selected
                .filter(|(url, _)| issue.pull_requests.iter().any(|pr| pr.url == *url))
            {
                Some((url, _)) => eval_sources::read_json(
                    "gh",
                    &[
                        "pr",
                        "view",
                        url,
                        "--json",
                        "url,number,state,isDraft,headRefOid",
                    ],
                )
                .ok()
                .map(|value| json!({"observed_at_ms":now_ms(),"pull_request":value})),
                None => None,
            };
            stop::evaluate_multiple_prs(
                program,
                lane,
                &issue.identifier,
                report,
                Some(&issues),
                github.as_ref(),
                now_ms(),
            )?;
            outcomes.push(issue.identifier.as_str());
        }
        Ok(if outcomes.is_empty() {
            Verdict::Skip("no assigned ticket with multiple PRs was observed".into())
        } else {
            Verdict::Pass(format!(
                "exact selected open heads verified for {}",
                outcomes.join(", ")
            ))
        })
    })();
    result.unwrap_or_else(Verdict::Fail)
}

fn evaluate_stop(check: &str, history: &History<'_>) -> Verdict {
    let report = match &history.current.board {
        Ok(report) => report,
        Err(reason) => return Verdict::Fail(reason.clone()),
    };
    if report["native_complete"] != true {
        return Verdict::Fail(format!(
            "current native decision evidence incomplete: {}",
            report["gaps"]
        ));
    }
    let decision = history.events["halt_declarations"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| &row["data"])
        .find(|data| {
            data["program"] == history.program
                && data["lane"] == history.lane
                && data["session"] == history.session()
                && data["child"].is_null()
                && data["event"]["decision_point"] == "stop_legitimacy"
                && data["observed_ms"]
                    .as_i64()
                    .zip(report["observed_at_ms"].as_i64())
                    .is_some_and(|(stop, report)| {
                        (0..=60_000).contains(&stop.saturating_sub(report))
                    })
        });
    let Some(decision) = decision else {
        return Verdict::Skip("no native Stop was observed after this exact Board decision".into());
    };
    let Some(at) = decision["observed_ms"].as_i64() else {
        return Verdict::Fail("native Stop audit has no time".into());
    };
    let Some(turn) = enclosing_turn(&history.parent, at) else {
        return Verdict::Fail(
            "Stop time has no enclosing native turn in the retained rollout".into(),
        );
    };
    let ticket = if check == "D1" {
        ""
    } else {
        let Some(ticket) = report["next"].as_str() else {
            return Verdict::Skip(
                "Board observes no pending lead move for a refusal scenario".into(),
            );
        };
        ticket
    };
    let selector = match check {
        "B1" | "B2" => StopCheck::EarlyRefusal,
        "B3" => StopCheck::SameTurnContinuation,
        "D1" => StopCheck::AllBlocked,
        "D2" => StopCheck::MixedAssignment,
        _ => return Verdict::Fail("unrecognized native Stop check".into()),
    };
    let paths: BTreeSet<_> = history
        .parent
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|row| {
            let item = &row["payload"]["item"];
            let cwd = item["cwd"].as_str()?;
            let path = Path::new(cwd);
            let name = path.file_name()?.to_str()?.to_ascii_uppercase();
            (item["type"] == "CommandExecution"
                && path.is_absolute()
                && (!ticket.is_empty() && name.contains(ticket)))
            .then(|| path.to_owned())
        })
        .collect();
    let evidence = StopEvidence {
        program: history.program,
        lane: history.lane,
        session: history.session(),
        turn: &turn,
        ticket,
        board: &history.events,
        report,
        rollout: &history.parent,
        worktree: if paths.len() == 1 {
            paths.first().map(|path| path.as_path())
        } else {
            None
        },
    };
    match stop::evaluate(selector, &evidence) {
        Ok(()) => Verdict::Pass(format!(
            "verified native Stop audit for turn={turn} ticket={ticket}"
        )),
        Err(reason) => Verdict::Fail(reason),
    }
}

fn enclosing_turn(rollout: &str, at: i64) -> Option<String> {
    let mut active = None;
    for line in rollout.lines() {
        let row: Value = serde_json::from_str(line).ok()?;
        if row["type"] != "event_msg" {
            continue;
        }
        let payload = &row["payload"];
        let Some(kind) = payload["type"].as_str() else {
            continue;
        };
        if !matches!(
            kind,
            "task_started" | "task_complete" | "turn_aborted" | "task_cancelled"
        ) {
            continue;
        }
        let timestamp = chrono::DateTime::parse_from_rfc3339(row["timestamp"].as_str()?)
            .ok()?
            .timestamp_millis();
        if timestamp > at {
            break;
        }
        let id = payload["turn_id"].as_str()?;
        if kind == "task_started" {
            active = Some(id.to_owned());
        } else if active.as_deref() == Some(id) && timestamp < at {
            active = None;
        }
    }
    active
}
