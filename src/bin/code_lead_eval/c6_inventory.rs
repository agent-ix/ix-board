// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Independent ix-build evidence for C6's otherwise successful empty samples.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde_json::Value;

/// Bounds on when the retained watcher frames were produced, not copied.
#[derive(Clone, Copy)]
pub(crate) struct SampleWindow {
    pub(crate) since_ms: u64,
    pub(crate) through_ms: u64,
}

/// One independently read ix-build queue-status response.
#[derive(Clone, Copy)]
pub(crate) struct QueueSample<'a> {
    /// For the before sample use read completion, for after use read start.
    pub(crate) observed_ms: u64,
    pub(crate) report: &'a Value,
}

#[derive(Debug, Eq, PartialEq)]
struct Running<'a> {
    id: u64,
    admission: &'a str,
    ticket: &'a str,
    host: &'a str,
}

/// Reconcile a normal C6 verdict against independently bracketed central inventory.
///
/// Call after the regular watcher evaluator accepts the capture. This check
/// does not classify malformed or unknown watcher rows as healthy.
#[implements("FR-062-AC-2")]
pub(crate) fn evaluate_empty(
    program: &str,
    lane: &str,
    watcher_jsonl: &str,
    window: SampleWindow,
    before: Option<QueueSample<'_>>,
    after: Option<QueueSample<'_>>,
) -> Result<(), String> {
    if !has_empty_sample(program, lane, watcher_jsonl) {
        return Ok(());
    }
    let (before, after) = before.zip(after).ok_or(
        "empty watcher inventory has no independent before-and-after central queue observations",
    )?;
    if !valid_window(window)
        || before.observed_ms == 0
        || before.observed_ms > window.since_ms
        || after.observed_ms < window.through_ms
        || before.observed_ms >= after.observed_ms
    {
        return Err("central queue observations do not bracket this watcher sample window".into());
    }
    let first = lane_running(before.report, lane)?;
    let last = lane_running(after.report, lane)?;
    if let Some(job) = first.values().find(|job| last.get(&job.id) == Some(job)) {
        return Err(format!(
            "watcher reported no attributed running build while {} central job {} was running for {lane} across the sample window",
            job.ticket, job.id
        ));
    }
    if !first.is_empty() || !last.is_empty() {
        return Err("lane-owned running inventory changed across the watcher window; empty result is unverified".into());
    }
    Ok(())
}

/// Exact ix-build host request retained with its durable lifecycle timestamps.
pub(crate) struct HostAttempt<'a> {
    pub(crate) host: &'a str,
    pub(crate) request: &'a str,
    pub(crate) report: &'a Value,
}

/// Recheck a historical watcher window against a contemporaneous running queue
/// read and the independently retained host execution interval.
#[implements("FR-062-AC-2")]
pub(crate) fn evaluate_archived_empty(
    program: &str,
    lane: &str,
    watcher_jsonl: &str,
    window: SampleWindow,
    queue: QueueSample<'_>,
    job_id: u64,
    host: HostAttempt<'_>,
) -> Result<(), String> {
    if !has_empty_sample(program, lane, watcher_jsonl) {
        return Ok(());
    }
    if !valid_window(window) || queue.observed_ms > window.since_ms {
        return Err("archived queue read does not precede this watcher sample window".into());
    }
    let queue_jobs = lane_running(queue.report, lane)?;
    let central = queue_jobs
        .get(&job_id)
        .filter(|job| job.host == host.host)
        .ok_or("archived queue has no exact running job for this lane and host")?;
    let (store, _) = host
        .request
        .split_once(":r")
        .ok_or("invalid host request identity")?;
    if host.report["store_id"] != store {
        return Err("archived request does not belong to the supplied ix-build store".into());
    }
    let mut attempts = host.report["requests"]
        .as_array()
        .ok_or("archived ix-build host request inventory is unavailable")?
        .iter()
        .filter(|row| row["request_id"] == host.request);
    let attempt = attempts
        .next()
        .filter(|row| row["owner"] == lane && row["ticket"] == central.ticket)
        .ok_or("archived host has no exact request for this lane and ticket")?;
    if attempts.next().is_some()
        || !attempt["running_at_ms"]
            .as_u64()
            .zip(attempt["finished_at_ms"].as_u64())
            .is_some_and(|(running, finished)| {
                running > 0 && running <= queue.observed_ms && window.through_ms < finished
            })
        || !matches!(
            attempt["lifecycle_state"].as_str(),
            Some("succeeded" | "failed" | "cancelled" | "timed_out" | "supervisor_lost")
        )
    {
        return Err("archived host interval does not establish that the request ran throughout the watcher window".into());
    }
    Err(format!(
        "watcher reported no attributed running build while {} host request {} was running for {lane} across the sample window; contemporaneous central running job {}",
        central.ticket, host.request, central.id
    ))
}

fn valid_window(window: SampleWindow) -> bool {
    window.since_ms > 0 && window.since_ms <= window.through_ms
}

fn has_empty_sample(program: &str, lane: &str, source: &str) -> bool {
    source
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .any(|frame| {
            let Some([row]) = frame["recovery"].as_array().map(Vec::as_slice) else {
                return false;
            };
            frame["program"] == program
                && row["lane"] == lane
                && row["outcome"] == "SKIPPED"
                && row["reason"] == "no attributed running build"
        })
}

fn lane_running<'a>(report: &'a Value, lane: &str) -> Result<BTreeMap<u64, Running<'a>>, String> {
    let rows = report["jobs"]
        .as_array()
        .ok_or("central queue did not return a job inventory")?;
    let mut running = BTreeMap::new();
    for row in rows {
        let state = row["state"]
            .as_str()
            .ok_or("central queue returned a job with no state")?;
        if state != "running" {
            continue;
        }
        let owner = row["owner"]
            .as_str()
            .filter(|owner| !owner.is_empty())
            .ok_or("central queue returned a running job without owner evidence")?;
        if owner != lane {
            continue;
        }
        if row["cancelling"] != false {
            return Err(
                "central queue has a cancelling or unverified lane-owned running job".into(),
            );
        }
        let id = row["id"]
            .as_u64()
            .filter(|id| *id > 0)
            .ok_or("central running job has no immutable id")?;
        let field = |key: &str| row[key].as_str().filter(|value| !value.is_empty());
        let job = Running {
            id,
            admission: field("admission_id")
                .ok_or("central running job has no admission identity")?,
            ticket: field("ticket").ok_or("central running job has no ticket")?,
            host: field("host").ok_or("central running job has no placement host")?,
        };
        if running.insert(id, job).is_some() {
            return Err("central running job identity is ambiguous".into());
        }
    }
    Ok(running)
}
