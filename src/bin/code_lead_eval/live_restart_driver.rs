// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Capture a controlled same-thread restart bracketing one exact active build.

use std::{
    path::Path,
    process::Output,
    thread,
    time::{Duration, Instant},
};

use relay_work_wire::Snapshot;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{read_text, wait_driver, write_once};
use crate::code_lead_eval::fixture_setup::wait_measure::WaitRun;
use crate::code_lead_eval::{c1, live_lane, live_lifecycle};

pub(in crate::code_lead_eval) fn observe(
    args: &WaitRun<'_>,
    root: &Path,
    session: &str,
    since: i64,
    watcher: &Path,
    snapshot: impl Fn() -> Result<Snapshot, String>,
    restart: impl FnOnce() -> Result<(), String>,
    table: impl FnOnce(&Path) -> std::io::Result<Output>,
) -> Result<(), String> {
    let window = Duration::from_millis(u64::from(args.samples) * args.interval_ms);
    wait_driver::wait_for_closed_turn(args, session, since, window)?;
    let native = read_text(&args.rollout, "pre-restart native rollout")?;
    let (Some(wait), _) = c1::latest_completed_wait(
        wait_driver::whole_lines(&native),
        session,
        since,
        |ticket| ticket == args.ticket,
    )?
    else {
        return Err("the exact native waiting turn is unavailable before restart".into());
    };
    let baseline = loop_evidence(args, Duration::from_secs(40), || {
        let (before, status) = sample(&snapshot)?;
        let scope_at = before
            .scope
            .as_ref()
            .ok_or("exact disposable lane scope is unavailable")?
            .set_at_ms;
        let mut running = running_requests(&status, args);
        let Some(request) = running.next() else {
            return Ok(None);
        };
        if running.next().is_some() {
            return Err("multiple disposable running requests compete before restart".into());
        }
        let request = request.to_owned();
        drop(running);
        let recipient = encode(&before.binding)?;
        let digest = attempt_digest(&request);
        let accepted = frame_for(watcher, args, &recipient, &digest, |row, wake| {
            row["outcome"] == "WAIT_REGISTERED"
                && wake["wake"] == wait.wake
                && wake["job"] == wait.job
                && wake["request"]["scope_set_at_ms"] == scope_at
                && wake["accepted_stop"].is_object()
        })?;
        Ok(accepted.map(|frame| (before, status, request, digest, frame)))
    })?
    .ok_or("the original running request had no verified accepted waiting Stop")?;
    let (before, status, request, digest, accepted_frame) = baseline;
    retain_json(root, "before-snapshot.json", encode(&before)?)?;
    retain_json(root, "before-status.json", status)?;
    retain_json(root, "before-watcher.json", accepted_frame)?;

    restart()?;

    let resumed = loop_evidence(args, Duration::from_secs(30), || {
        Ok(snapshot()
            .ok()
            .filter(|current| current.binding.process_id != before.binding.process_id))
    })?
    .ok_or("the replacement process did not publish an exact native binding")?;
    if resumed.binding.session != session
        || resumed.binding.pane != before.binding.pane
        || resumed.scope != before.scope
    {
        return Err(
            "restart did not bind a new process to the original session and assignment".into(),
        );
    }
    let resumed_at = live_lifecycle::process_started_at(resumed.binding.process_id)?;
    let recipient = encode(&resumed.binding)?;
    let scope_at = resumed
        .scope
        .as_ref()
        .ok_or("replacement's unchanged scope is unavailable")?
        .set_at_ms;
    let rebound = loop_evidence(args, Duration::from_secs(90), || {
        frame_for(watcher, args, &recipient, &digest, |row, wake| {
            row["outcome"] == "WAIT_REGISTERED"
                && wake["request"]["scope_set_at_ms"] == scope_at
                && wake["request"]["observed_at_ms"]
                    .as_i64()
                    .is_some_and(|at| at >= resumed_at)
        })
    })?;
    let (after, status) = sample(&snapshot)?;
    if after.binding != resumed.binding || after.scope != before.scope {
        return Err("native binding or assignment changed during restart readback".into());
    }
    retain_json(root, "after-snapshot.json", encode(&after)?)?;
    retain_json(root, "after-status.json", status)?;
    let result = if let Some(frame) = rebound {
        retain_json(root, "after-watcher.json", frame)?;
        let capture = root.join("restart-capture.json");
        retain_json(
            root,
            "restart-capture.json",
            json!({
                "snapshot": "after-snapshot.json",
                "restart": {
                    "before_snapshot": "before-snapshot.json",
                    "before_status": "before-status.json",
                    "after_status": "after-status.json",
                    "watcher_frame": "after-watcher.json",
                    "request": request,
                    "resumed_at_ms": resumed_at
                }
            }),
        )?;
        wait_driver::retain_table(root, "a3", table(&capture))
    } else {
        let reason = format!(
            "A3 FAIL request={request}: the enforcing watcher retained no fresh supervision frame for resumed process {}",
            resumed.binding.process_id
        );
        println!("{reason}");
        write_once(&root.join("table-a3.txt"), reason.as_bytes())?;
        Err(reason)
    };
    let terminal = loop_evidence(args, window, || {
        frame_for(watcher, args, &recipient, &digest, |_, wake| {
            wake["completion"].is_object()
        })
    })?;
    if let Some(frame) = terminal {
        let row = &frame["recovery"][0];
        println!(
            "A3 build terminal watcher outcome: {} {}",
            row["outcome"], row["reason"]
        );
        retain_json(root, "restart-terminal-watcher.json", frame)?;
    } else {
        write_once(
            &root.join("restart-terminal-watcher-unavailable.txt"),
            b"NO DATA: no terminal watcher frame for the exact resumed process and request",
        )?;
    }
    retain_json(
        root,
        "restart-terminal-status.json",
        live_lane::build_status()?,
    )?;
    result
}

fn sample(snapshot: impl Fn() -> Result<Snapshot, String>) -> Result<(Snapshot, Value), String> {
    let before = snapshot()?;
    let status = live_lane::build_status()?;
    let after = snapshot()?;
    if before.binding != after.binding || before.scope != after.scope {
        return Err("restart sample crossed a native binding or assignment change".into());
    }
    Ok((after, status))
}

fn running_requests<'a>(status: &'a Value, args: &'a WaitRun<'_>) -> impl Iterator<Item = &'a str> {
    status["requests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| {
            row["owner"] == args.lane
                && row["ticket"] == args.ticket
                && row["lifecycle_state"] == "running"
                && row["suspect"] == false
        })
        .filter_map(|row| row["request_id"].as_str())
}

fn frame_for(
    watcher: &Path,
    args: &WaitRun<'_>,
    recipient: &Value,
    digest: &str,
    matches: impl Fn(&Value, &Value) -> bool,
) -> Result<Option<Value>, String> {
    let text = read_text(watcher, "private enforcing Board watcher log")?;
    Ok(wait_driver::whole_lines(&text)
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|frame| frame["program"] == args.program && frame["complete"] == true)
        .find(|frame| {
            let Some([row]) = frame["recovery"].as_array().map(Vec::as_slice) else {
                return false;
            };
            let wake = &row["codex_wake"];
            row["lane"] == args.lane
                && row["ticket"] == args.ticket
                && &wake["recipient"] == recipient
                && wake["attempt_sha256"] == digest
                && matches(row, wake)
        }))
}

fn loop_evidence<T>(
    args: &WaitRun<'_>,
    window: Duration,
    mut read: impl FnMut() -> Result<Option<T>, String>,
) -> Result<Option<T>, String> {
    let deadline = Instant::now() + window;
    loop {
        if let Some(value) = read()? {
            return Ok(Some(value));
        }
        if Instant::now() >= deadline {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(args.interval_ms));
    }
}

fn attempt_digest(request: &str) -> String {
    format!("{:x}", Sha256::digest(request.as_bytes()))
}

fn encode(value: impl serde::Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| format!("encode restart evidence: {error}"))
}

fn retain_json(root: &Path, name: &str, value: Value) -> Result<(), String> {
    write_once(&root.join(name), value.to_string().as_bytes())
}
