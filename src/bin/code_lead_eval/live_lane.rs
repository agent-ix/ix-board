// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_board::{agents::Probe, lead::eval_sources};
use relay_work_wire::Snapshot;
use serde_json::Value;

/// The native lane incarnation and the current Board decision from the same scope.
pub(crate) struct LaneObservation {
    pub(crate) work: Snapshot,
    pub(crate) board: Result<Value, String>,
    pub(crate) native: Result<Probe, String>,
}

pub(crate) fn observe(program: &str, lane: &str) -> Result<LaneObservation, String> {
    let work = eval_sources::assignment(program, lane)?;
    let (board, native) = std::thread::scope(|scope| {
        let board = scope.spawn(|| eval_sources::check(program, lane));
        let native = eval_sources::native(&work.binding);
        let board = board
            .join()
            .map_err(|_| "Board read failed".to_owned())
            .and_then(|result| result.map_err(str::to_owned));
        (board, native)
    });
    let after = eval_sources::assignment(program, lane)?;
    if after.binding != work.binding || after.scope != work.scope || after.paused != work.paused {
        return Err("lane assignment, pause or native process changed during observation".into());
    }
    let board = board.and_then(|(report, binding)| {
        if binding != work.binding
            || report["program"] != program
            || report["lane"] != lane
            || report["scope_set_at_ms"].as_i64()
                != work.scope.as_ref().map(|scope| scope.set_at_ms)
        {
            return Err("Board report disagrees with the verified lane and scope".into());
        }
        Ok(report)
    });
    Ok(LaneObservation {
        work,
        board,
        native,
    })
}

pub(crate) fn events(program: &str, lane: &str) -> Result<Value, String> {
    let events = eval_sources::read_json(
        "ix-board",
        &[
            "lead",
            "events",
            "--program",
            program,
            "--lane",
            lane,
            "--limit",
            "100",
            "--json",
        ],
    )?;
    if events["program"] != program {
        return Err("Board events program did not match the requested program".into());
    }
    Ok(events)
}

pub(crate) fn build_status() -> Result<Value, String> {
    let status = eval_sources::read_json("ix-build", &["status"])?;
    if !status["source_error"].is_null() || !status["requests"].is_array() {
        return Err("ix-build returned incomplete request inventory".into());
    }
    Ok(status)
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Verdict {
    Pass(String),
    Fail(String),
    Skip(String),
}

impl Verdict {
    pub(crate) fn status(&self) -> &'static str {
        match self {
            Self::Pass(_) => "PASS",
            Self::Fail(_) => "FAIL",
            Self::Skip(_) => "SKIP",
        }
    }

    pub(crate) fn reason(&self) -> &str {
        match self {
            Self::Pass(reason) | Self::Fail(reason) | Self::Skip(reason) => reason,
        }
    }
}
