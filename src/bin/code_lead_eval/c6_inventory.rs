// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Independent ix-build evidence for C6's otherwise successful empty samples.

use std::{
    collections::BTreeMap,
    io::{Read, Seek, SeekFrom},
    net::SocketAddrV4,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use ix_trace_rs::implements;
use serde_json::{Value, json};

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

/// One queue-status result and the bounds of the command that obtained it.
pub(crate) struct QueueRead {
    started_ms: u64,
    finished_ms: u64,
    report: Value,
    stdout: String,
}

impl QueueRead {
    /// Parsed stock status used for the independent host and job join.
    pub(super) fn report(&self) -> &Value {
        &self.report
    }

    /// Preserve the unprojected stock status and its command bounds.
    pub(super) fn evidence(&self) -> Value {
        json!({"started_ms":self.started_ms,"finished_ms":self.finished_ms,"stdout":self.stdout})
    }
    /// Use the latest possible observation time to bound a subsequent capture.
    pub(crate) fn before(&self) -> QueueSample<'_> {
        QueueSample {
            observed_ms: self.finished_ms,
            report: &self.report,
        }
    }

    /// Use the earliest possible observation time to bound a preceding capture.
    pub(crate) fn after(&self) -> QueueSample<'_> {
        QueueSample {
            observed_ms: self.started_ms,
            report: &self.report,
        }
    }
}

const QUEUE_READ_LIMIT: Duration = Duration::from_secs(4);
const QUEUE_OUTPUT_LIMIT: u64 = 16 * 1024 * 1024;

/// Read the selected ix-build central queue without submitting or changing a job.
#[implements("FR-062-AC-2")]
pub(crate) fn read_queue() -> Result<QueueRead, String> {
    let mut command = Command::new("ix-build");
    command.arg("queue-status");
    read_queue_command(command, QUEUE_READ_LIMIT)
}

/// Read the admitted private endpoint without consulting caller queue defaults.
#[implements("FR-057-AC-38", "FR-062-AC-2")]
pub(super) fn read_private_queue(
    binary: &Path,
    address: SocketAddrV4,
    fake_auth: &Path,
) -> Result<QueueRead, String> {
    ix_board::fixture_network::verify()?;
    if !address.ip().is_loopback() || address.port() == 0 {
        return Err("C6 queue must be a private loopback endpoint".into());
    }
    let mut command = Command::new(binary);
    command
        .env_clear()
        .env("IX_BUILD_QUEUE_TOKEN_FILE", fake_auth)
        .args(["queue-status", "--queue", &address.to_string()]);
    read_queue_command(command, QUEUE_READ_LIMIT)
}

fn read_queue_command(mut command: Command, limit: Duration) -> Result<QueueRead, String> {
    read_status_command(&mut command, limit, "jobs")
}

/// Read the exact private host store using the same pinned executable as the agent.
#[implements("FR-057-AC-38", "FR-062-AC-2")]
pub(super) fn read_private_host(
    binary: &Path,
    state: &Path,
    policy: &Path,
    home: &Path,
) -> Result<QueueRead, String> {
    ix_board::fixture_network::verify()?;
    let mut command = Command::new(binary);
    command
        .env_clear()
        .env("HOME", home)
        .arg("status")
        .arg("--state")
        .arg(state)
        .arg("--config")
        .arg(policy);
    read_status_command(&mut command, QUEUE_READ_LIMIT, "requests")
}

fn read_status_command(
    command: &mut Command,
    limit: Duration,
    inventory: &str,
) -> Result<QueueRead, String> {
    // File-backed stdout lets the source make progress without filling a pipe.
    // tempfile owns the capture and removes it when this function returns.
    let mut output =
        tempfile::tempfile().map_err(|_| "cannot open central queue output capture")?;
    let writer = output
        .try_clone()
        .map_err(|_| "cannot duplicate central queue output capture")?;
    command
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let started_ms = queue_clock_ms()?;
    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot start ix-build queue-status: {error}"))?;
    let status = loop {
        let remaining = limit.saturating_sub(started.elapsed());
        if remaining.is_zero() {
            stop_queue_command(&mut child);
            return Err("ix-build queue-status exceeded the central queue read deadline".into());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(_) => {
                stop_queue_command(&mut child);
                return Err("cannot observe ix-build queue-status exit".into());
            }
        }
        if !output
            .metadata()
            .is_ok_and(|metadata| metadata.len() <= QUEUE_OUTPUT_LIMIT)
        {
            stop_queue_command(&mut child);
            return Err("central queue output is unavailable or exceeds the size limit".into());
        }
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    };
    if !status.success() {
        return Err(format!(
            "ix-build queue-status exited unsuccessfully ({status})"
        ));
    }
    let finished_ms = queue_clock_ms()?;
    if finished_ms < started_ms {
        return Err("wall clock moved backwards during the central queue observation".into());
    }
    output
        .seek(SeekFrom::Start(0))
        .map_err(|_| "cannot rewind central queue output")?;
    let mut bytes = Vec::new();
    output
        .take(QUEUE_OUTPUT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read central queue output")?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > QUEUE_OUTPUT_LIMIT {
        return Err("central queue output exceeds the size limit".into());
    }
    let report: Value = serde_json::from_slice(&bytes)
        .map_err(|_| "ix-build queue-status did not return valid JSON")?;
    if !report[inventory].is_array() {
        return Err(format!("ix-build status has no {inventory} inventory"));
    }
    if started.elapsed() >= limit {
        return Err("ix-build queue-status exceeded the central queue read deadline".into());
    }
    Ok(QueueRead {
        started_ms,
        finished_ms,
        report,
        stdout: String::from_utf8(bytes).map_err(|_| "central queue output is not UTF-8")?,
    })
}

pub(super) fn queue_clock_ms() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| u64::try_from(duration.as_millis()).ok())
        .ok_or_else(|| "central queue observation clock is unavailable".into())
}

/// Require both real reads to lie strictly outside the fresh capture bounds.
#[implements("FR-057-AC-38", "FR-062-AC-2")]
pub(super) fn require_private_bracket(
    window: SampleWindow,
    before: &QueueRead,
    after: &QueueRead,
) -> Result<(), String> {
    if !valid_window(window)
        || before.finished_ms >= window.since_ms
        || after.started_ms <= window.through_ms
    {
        return Err("private queue reads do not strictly bracket the C6 watcher capture".into());
    }
    Ok(())
}

fn stop_queue_command(child: &mut Child) {
    #[cfg(unix)]
    if let Ok(pid) = i32::try_from(child.id())
        && let Some(group) = rustix::process::Pid::from_raw(pid)
    {
        let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[derive(Debug, Eq, PartialEq)]
struct QueueJob<'a> {
    id: u64,
    ticket: &'a str,
    state: &'a str,
    admission: Option<&'a str>,
    host: Option<&'a str>,
}

#[derive(Debug)]
pub(crate) enum InventoryFailure {
    Unverified(String),
    Changed(String),
}

impl From<String> for InventoryFailure {
    fn from(reason: String) -> Self {
        Self::Unverified(reason)
    }
}

impl From<&str> for InventoryFailure {
    fn from(reason: &str) -> Self {
        Self::Unverified(reason.into())
    }
}

impl InventoryFailure {
    pub(crate) fn reason(self) -> String {
        match self {
            Self::Unverified(reason) | Self::Changed(reason) => reason,
        }
    }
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
) -> Result<(), InventoryFailure> {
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
    let first = lane_jobs(before.report, lane)?;
    let last = lane_jobs(after.report, lane)?;
    if let Some(job) = first
        .values()
        .find(|job| job.state == "running" && last.get(&job.id) == Some(job))
    {
        return Err(InventoryFailure::Unverified(format!(
            "watcher reported no attributed running build while {} central job {} was running for {lane} across the sample window",
            job.ticket, job.id
        )));
    }
    // A job can run and finish between the two queue reads. A changed job
    // record does not establish which individual watcher frames it overlapped.
    let change = last
        .values()
        .find(|job| first.get(&job.id) != Some(job))
        .or_else(|| first.values().find(|job| !last.contains_key(&job.id)));
    if let Some(job) = change {
        return Err(InventoryFailure::Changed(format!(
            "lane-owned inventory changed for {} central job {} across the watcher window; empty result is unverified",
            job.ticket, job.id
        )));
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
    let queue_jobs = lane_jobs(queue.report, lane)?;
    let central = queue_jobs
        .get(&job_id)
        .filter(|job| job.state == "running" && job.host == Some(host.host))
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

fn lane_jobs<'a>(report: &'a Value, lane: &str) -> Result<BTreeMap<u64, QueueJob<'a>>, String> {
    let rows = report["jobs"]
        .as_array()
        .ok_or("central queue did not return a job inventory")?;
    let mut jobs = BTreeMap::new();
    for row in rows {
        let state = row["state"]
            .as_str()
            .ok_or("central queue returned a job with no state")?;
        let owner = row["owner"]
            .as_str()
            .filter(|owner| !owner.is_empty())
            .ok_or("central queue returned a job without owner evidence")?;
        if owner != lane {
            continue;
        }
        let id = row["id"]
            .as_u64()
            .filter(|id| *id > 0)
            .ok_or("central job has no immutable id")?;
        let field = |key: &str| row[key].as_str().filter(|value| !value.is_empty());
        let job = QueueJob {
            id,
            ticket: field("ticket").ok_or("central job has no ticket")?,
            state,
            admission: field("admission_id"),
            host: field("host"),
        };
        if state == "running"
            && (row["cancelling"] != false || job.admission.is_none() || job.host.is_none())
        {
            return Err(format!(
                "central queue has a cancelling or unverified lane-owned running job {} ({})",
                job.id, job.ticket
            ));
        }
        if jobs.insert(id, job).is_some() {
            return Err("central job identity is ambiguous".into());
        }
    }
    Ok(jobs)
}

#[cfg(all(test, unix))]
mod queue_read_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-062-AC-2")]
    fn central_queue_read_bounds_the_child_and_keeps_diagnostics_content_free() {
        let mut valid = Command::new("printf");
        valid.args(["%s", r#"{"jobs":[]}"#]);
        let read = read_queue_command(valid, Duration::from_secs(2)).unwrap();
        assert!(read.after().observed_ms <= read.before().observed_ms);
        assert_eq!(read.before().report["jobs"], serde_json::json!([]));

        let mut slow = Command::new("sleep");
        slow.arg("2");
        assert!(
            matches!(read_queue_command(slow, Duration::from_millis(30)),
            Err(error) if error.contains("read deadline"))
        );

        let mut malformed = Command::new("printf");
        malformed.args(["%s", "fixture credential diagnostic"]);
        assert!(
            matches!(read_queue_command(malformed, Duration::from_secs(2)),
            Err(error) if error.contains("valid JSON") && !error.contains("credential"))
        );
    }

    #[test]
    #[trace("FR-057-AC-38", "FR-062-AC-2")]
    fn private_c6_needs_strict_bounds_and_rejects_unattributed_running_job() {
        let read = |at, report| QueueRead {
            started_ms: at,
            finished_ms: at,
            report,
            stdout: String::new(),
        };
        let empty = json!({"jobs":[]});
        let before = read(9, empty.clone());
        let after = read(21, empty.clone());
        let window = SampleWindow {
            since_ms: 10,
            through_ms: 20,
        };
        assert!(require_private_bracket(window, &before, &after).is_ok());
        assert!(require_private_bracket(window, &read(10, empty.clone()), &after).is_err());
        assert!(require_private_bracket(window, &before, &read(20, empty)).is_err());

        let lane = "titan:test:lead";
        let frame = json!({"program":"TEST","recovery":[{"lane":lane,"outcome":"SKIPPED","reason":"no attributed running build"}]}).to_string();
        let inventory = json!({"jobs":[{"id":1,"owner":lane,"ticket":"SWM-99001","host":"titan","state":"running","admission_id":"local","cancelling":false}]});
        let running_before = read(9, inventory.clone());
        let running_after = read(21, inventory);
        assert!(matches!(
            evaluate_empty(
                "TEST",
                lane,
                &frame,
                window,
                Some(running_before.before()),
                Some(running_after.after())
            ),
            Err(InventoryFailure::Unverified(_))
        ));
        assert!(matches!(
            evaluate_empty(
                "TEST",
                lane,
                &frame,
                window,
                Some(before.before()),
                Some(running_after.after())
            ),
            Err(InventoryFailure::Changed(_))
        ));
        assert!(evaluate_empty("TEST", lane, &frame, window, None, Some(after.after())).is_err());
    }
}
