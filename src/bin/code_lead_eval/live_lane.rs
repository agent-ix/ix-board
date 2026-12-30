// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_board::{agents::Probe, lead::eval_sources};
use relay_work_wire::Snapshot;
use serde_json::Value;
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::Path,
};

const HEADER_LIMIT: u64 = 4 * 1024 * 1024;
pub(crate) const PARENT_WINDOW: u64 = 32 * 1024 * 1024;
const CHILD_WINDOW: u64 = 4 * 1024 * 1024;

pub(crate) struct RolloutWindow {
    pub(crate) text: String,
    pub(crate) prefix_omitted: bool,
}

pub(crate) fn rollout_window(path: &Path, limit: u64) -> Result<String, String> {
    capture_rollout_window(path, limit).map(|window| window.text)
}

/// Read a bounded prefix of the newest native records from an existing rollout.
/// Preserve each original row and the mandatory session header. Drop only a
/// partial initial or final record at a capture boundary.
pub(crate) fn capture_rollout_window(path: &Path, limit: u64) -> Result<RolloutWindow, String> {
    let mut file = File::open(path).map_err(|_| "native rollout could not be opened")?;
    let metadata = file
        .metadata()
        .map_err(|_| "native rollout metadata is unavailable")?;
    if !metadata.is_file() {
        return Err("native rollout is not a regular file".into());
    }
    let len = metadata.len();
    let offset = len.saturating_sub(limit);
    let mut header = Vec::new();
    if offset > 0 {
        BufReader::new((&mut file).take(HEADER_LIMIT))
            .read_until(b'\n', &mut header)
            .map_err(|_| "native rollout header could not be read")?;
        if header.last() != Some(&b'\n') {
            return Err("native rollout header exceeds the bounded read".into());
        }
    }
    file.seek(SeekFrom::Start(offset))
        .map_err(|_| "native rollout cannot be positioned")?;
    let mut bytes = Vec::new();
    file.take(len - offset)
        .read_to_end(&mut bytes)
        .map_err(|_| "native rollout window could not be read")?;
    if u64::try_from(bytes.len()).ok() != Some(len - offset) {
        return Err("native rollout changed during the bounded read".into());
    }
    let after = fs::metadata(path).map_err(|_| "native rollout disappeared during the read")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (metadata.dev(), metadata.ino()) != (after.dev(), after.ino()) {
            return Err("native rollout was replaced during the read".into());
        }
    }
    if after.len() < len {
        return Err("native rollout was truncated during the read".into());
    }
    let end = bytes
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map(|at| at + 1)
        .ok_or("native rollout window has no complete rows")?;
    let start = if offset == 0 {
        0
    } else {
        bytes.iter().position(|byte| *byte == b'\n').unwrap_or(end) + 1
    };
    if start >= end {
        return Err("native rollout has no complete rows in the bounded window".into());
    }
    header.extend_from_slice(&bytes[start..end]);
    let text = String::from_utf8(header).map_err(|_| "native rollout contains malformed UTF-8")?;
    Ok(RolloutWindow {
        text,
        prefix_omitted: offset > 0,
    })
}

pub(crate) fn child_windows(
    paths: &[std::path::PathBuf],
    since_ms: i64,
) -> Result<Vec<String>, String> {
    let mut active = Vec::new();
    for path in paths {
        let mtime = fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .map_err(|_| "native child rollout timestamp unavailable")?;
        let mtime_ms = mtime
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|time| i64::try_from(time.as_millis()).ok())
            .ok_or("native child rollout timestamp is invalid")?;
        if mtime_ms >= since_ms {
            if active.len() == 32 {
                return Err("native child rollout window exceeds its candidate limit".into());
            }
            active.push(rollout_window(path, CHILD_WINDOW)?);
        }
    }
    Ok(active)
}

/// The native lane incarnation and the current Board decision from the same scope.
pub(crate) struct LaneObservation {
    pub(crate) work: Snapshot,
    pub(crate) board: Result<Value, String>,
    pub(crate) native: Result<Probe, String>,
}

pub(crate) fn observe(
    program: &str,
    lane: &str,
    collect_interval: bool,
) -> Result<LaneObservation, String> {
    let work = eval_sources::assignment(program, lane)?;
    let board = eval_sources::check(program, lane)
        .map_err(str::to_owned)
        .and_then(|(report, binding)| {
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
    // C5 alone needs a separate native interval. Read it after Board so the
    // two collectors for this lane do not compete for the same rollout.
    let native = if collect_interval
        && work.paused.is_none()
        && board
            .as_ref()
            .is_ok_and(|report| report["native_complete"] == true && report["status"] != "UNKNOWN")
    {
        eval_sources::native(&work.binding)
    } else {
        Err("independent native interval was not collected".into())
    };
    let after = eval_sources::assignment(program, lane)?;
    if after.binding != work.binding || after.scope != work.scope || after.paused != work.paused {
        return Err("lane assignment, pause or native process changed during observation".into());
    }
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

#[derive(Clone, Debug, Eq, PartialEq)]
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
            Self::Skip(_) => "NO DATA",
        }
    }

    pub(crate) fn reason(&self) -> &str {
        match self {
            Self::Pass(reason) | Self::Fail(reason) | Self::Skip(reason) => reason,
        }
    }
}
