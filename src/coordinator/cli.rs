// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded command dispatch and Claude's local Stop adapter (FR-054).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::{Command as ProcessCommand, ExitCode, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use clap::Subcommand;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::store::Store;
use super::{GuardError, Inventory, Observation, Program, Report, ResultKind, SCHEMA_VERSION};

const MAX_HOOK_BYTES: u64 = 1024 * 1024;
const MAX_REPORT_BYTES: u64 = 8 * 1024 * 1024;
const HOOK_INPUT_TIMEOUT: Duration = Duration::from_millis(300);

/// Shared coordinator commands; the hook dispatches before normal network initialization.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Explicitly adopt a coordinator-verified complete current ownership roster.
    Adopt {
        #[arg(long)]
        program: String,
        #[arg(
            long,
            required_unless_present_any = ["draft", "request_status"],
            conflicts_with_all = ["draft", "request_status"]
        )]
        roster: Option<std::path::PathBuf>,
        /// Read-only directly editable template; assertions remain false.
        #[arg(long, conflicts_with = "request_status")]
        draft: bool,
        /// Status request to read for this draft besides the recorded ones (repeatable).
        #[arg(long = "status-request", value_name = "ID", requires = "draft")]
        status_requests: Vec<relay_core::StatusRequestId>,
        /// Send a status request from the coordinator to the scoped lanes and record it.
        #[arg(long)]
        request_status: bool,
        /// Ask only the lanes without a fresh reply among recorded requests.
        #[arg(long, requires = "request_status")]
        missing_only: bool,
        #[arg(long, default_value = "30s", value_parser = parse_timeout)]
        timeout: u64,
        #[arg(long, hide = true)]
        deadline_worker: bool,
    },
    /// Refresh scoped evidence and cache the coordinator's current obligations.
    Check {
        /// Program key in the coordinator configuration.
        #[arg(long)]
        program: String,
        /// Total refresh deadline, including source processes and state writes.
        #[arg(long, default_value = "30s", value_parser = parse_timeout)]
        timeout: u64,
        /// Record a status request whose replies may settle unconfirmed orders (repeatable).
        #[arg(long = "status-request", value_name = "ID")]
        status_requests: Vec<relay_core::StatusRequestId>,
        /// Internal process boundary used by the total-deadline supervisor.
        #[arg(long, hide = true)]
        deadline_worker: bool,
    },
    /// Read Claude Stop input and atomically claim at most one cached reminder.
    Hook {
        /// Program key in the coordinator configuration.
        #[arg(long)]
        program: String,
        /// Refresh bounded scoped evidence after exact native caller preflight.
        #[arg(long)]
        refresh: bool,
        /// Total refresh deadline; the Claude hook timeout must be longer.
        #[arg(long, default_value = "30s", value_parser = parse_timeout)]
        timeout: u64,
    },
    /// Explicit operator retry of one unresolved escalated condition.
    Retry {
        /// Program key in the coordinator configuration.
        #[arg(long)]
        program: String,
        /// Stable condition ID from the report.
        #[arg(long)]
        condition: String,
    },
}

#[implements("FR-054-AC-8")]
fn parse_timeout(value: &str) -> Result<u64, String> {
    let seconds = crate::agents::parse_duration(value)?;
    if seconds > 120 {
        return Err("coordinator timeout must be between 1s and 120s".into());
    }
    Ok(seconds)
}

/// Run an already parsed coordinator command with stable JSON and exit semantics.
#[implements("FR-054-AC-1", "FR-054-AC-7", "FR-054-AC-8")]
pub fn run(command: Command, json: bool) -> ExitCode {
    match command {
        Command::Adopt {
            program,
            roster,
            draft,
            status_requests,
            request_status,
            missing_only,
            timeout,
            deadline_worker,
        } => {
            let timeout = Duration::from_secs(timeout);
            if request_status {
                return match super::adoption::request_status(&program, missing_only, timeout) {
                    Ok(report) => {
                        if json {
                            let _ = serde_json::to_writer(std::io::stdout().lock(), &report);
                            println!();
                        } else {
                            match &report.request_id {
                                Some(id) => println!(
                                    "{}: request {id} asked {}",
                                    report.program,
                                    report.asked.join(", ")
                                ),
                                None => println!(
                                    "{}: every lane has a fresh reply; nothing asked",
                                    report.program
                                ),
                            }
                            for line in report.undelivered.iter().chain(&report.unbound) {
                                eprintln!("not asked: {line}");
                            }
                        }
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::from(1)
                    }
                };
            }
            if draft {
                let outcome = if deadline_worker {
                    super::adoption::draft(&program, &status_requests, timeout)
                } else {
                    supervise_draft(&program, &status_requests, timeout)
                };
                match outcome {
                    Ok(roster) => {
                        let _ = serde_json::to_writer(std::io::stdout().lock(), &roster);
                        println!();
                        return ExitCode::SUCCESS;
                    }
                    Err(error) => {
                        let report = super::roster::AdoptionReport {
                            schema_version: 1,
                            adopted: false,
                            program,
                            baseline: None,
                            written_lanes: Vec::new(),
                            errors: vec![error.to_string()],
                        };
                        let _ = serde_json::to_writer(std::io::stdout().lock(), &report);
                        println!();
                        return ExitCode::from(1);
                    }
                }
            }
            let Some(roster) = roster else {
                eprintln!("explicit --roster or --draft is required");
                return ExitCode::from(1);
            };
            let report = if deadline_worker {
                super::adoption::adopt(&program, &roster, timeout)
            } else {
                supervise_adoption(&program, &roster, timeout).unwrap_or_else(|error| super::roster::AdoptionReport {
                    schema_version: 1, adopted: false, program: program.to_lowercase(), baseline: None, written_lanes: Vec::new(), errors: vec![format!("{error}; writes may be partial; no successful baseline can be assumed, inspect per-lane plans before retry")],
                })
            };
            if json {
                let _ = serde_json::to_writer(std::io::stdout().lock(), &report);
                println!();
            } else {
                println!(
                    "{}: adopted={} written_lanes={:?}",
                    report.program, report.adopted, report.written_lanes
                );
                for error in &report.errors {
                    eprintln!("{error}");
                }
            }
            ExitCode::from(u8::from(!report.adopted))
        }
        Command::Hook {
            program,
            refresh,
            timeout,
        } => {
            let output = match hook(&program, refresh, Duration::from_secs(timeout)) {
                Ok(output) => output,
                Err(error) => {
                    eprintln!("{error}");
                    HookOutput::default()
                }
            };
            let _ = serde_json::to_writer(std::io::stdout().lock(), &output);
            println!();
            ExitCode::SUCCESS
        }
        Command::Check {
            program,
            timeout,
            status_requests,
            deadline_worker,
        } => {
            let timeout = Duration::from_secs(timeout);
            let report = if deadline_worker {
                refresh(&program, timeout)
                    .unwrap_or_else(|error| failure_report(&program, &error.to_string()))
            } else {
                let started = Instant::now();
                record_status_requests(&program, &status_requests, timeout)
                    .and_then(|()| supervise(&program, timeout.saturating_sub(started.elapsed())))
                    .unwrap_or_else(|error| failure_report(&program, &error.to_string()))
            };
            emit_report(&report, json);
            ExitCode::from(report.exit_code())
        }
        Command::Retry { program, condition } => match retry(&program, &condition) {
            Ok(report) => {
                emit_report(&report, json);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                let report = failure_report(&program, &error.to_string());
                emit_report(&report, json);
                ExitCode::from(1)
            }
        },
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-2", "FR-054-AC-8")]
fn refresh(program: &str, timeout: Duration) -> Result<Report, GuardError> {
    let (config, name, entry) = super::load(program)?;
    let attempt = std::env::var("IX_BOARD_COORDINATOR_ATTEMPT")
        .map_err(|_| GuardError::Source("check worker has no refresh generation".into()))?;
    let status_requests =
        Store::open(&config.state_path)?.status_requests(&entry.coordinator, &name)?;
    let observation = super::live::collect(&name, &entry, timeout, &status_requests)?;
    Store::open(&config.state_path)?.observe_attempt(&name, &entry, observation, &attempt)
}

/// Records each given request with its relay creation time. An unknown or expired request is
/// refused and nothing is recorded.
#[implements("FR-054-AC-14")]
fn record_status_requests(
    program: &str,
    requests: &[relay_core::StatusRequestId],
    timeout: Duration,
) -> Result<(), GuardError> {
    if requests.is_empty() {
        return Ok(());
    }
    let (config, name, entry) = super::load(program)?;
    let deadline = super::adoption::Deadline::new(timeout);
    let mut relay = super::live::connect(timeout)?;
    let mut known = Vec::with_capacity(requests.len());
    for id in requests {
        deadline.step(&mut relay)?;
        let (request, _) = relay
            .status_snapshot(id)
            .map_err(|error| GuardError::Source(error.to_string()))?
            .ok_or_else(|| {
                GuardError::Configuration(format!(
                    "status request {id} is unknown or expired; nothing recorded"
                ))
            })?;
        let created_at_ms = i64::try_from(request.created_at_ms)
            .map_err(|_| GuardError::Source("status request time out of range".into()))?;
        known.push((request.id, created_at_ms));
    }
    Store::open(&config.state_path)?.record_status_requests(&entry.coordinator, &name, &known)
}

#[implements("FR-054-AC-6")]
fn retry(program: &str, condition: &str) -> Result<Report, GuardError> {
    let (config, name, entry) = super::load(program)?;
    let mut store = Store::open(&config.state_path)?;
    store.retry(&entry.coordinator, &name, condition)?;
    store
        .read(&entry.coordinator, &name)?
        .ok_or_else(|| GuardError::State("retry report unavailable".into()))
}

#[implements("FR-054-AC-1", "FR-054-AC-8")]
fn failure_observation(reason: &str) -> Observation {
    let observed_ms = super::now_ms();
    Observation {
        observed_ms,
        scope_revision: "unavailable".into(),
        binding: None,
        lanes: Vec::new(),
        inventory: Inventory {
            historical_ownership_gaps: Vec::new(),
            ownership_baseline_epoch_ms: None,
            ownership_baseline_proof_hash: None,
            observed_ms,
            member_tickets: std::collections::BTreeSet::new(),
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            terminal_tickets: BTreeMap::new(),
            complete: false,
            unavailable: vec![reason.to_owned()],
        },
        faults: BTreeMap::from([("check_deadline_or_source".into(), reason.to_owned())]),
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-6", "FR-054-AC-8")]
fn failure_report(program: &str, reason: &str) -> Report {
    eprintln!("coordinator check: {reason}");
    let observation = failure_observation(reason);
    if let Ok((config, name, entry)) = super::load(program) {
        match Store::open(&config.state_path).and_then(|mut store| {
            match std::env::var("IX_BOARD_COORDINATOR_ATTEMPT") {
                Ok(attempt) => store.observe_attempt(&name, &entry, observation.clone(), &attempt),
                Err(_) => store.observe(&name, &entry, observation.clone()),
            }
        }) {
            Ok(mut report) => {
                report.result = ResultKind::Unknown;
                return report;
            }
            Err(error) => eprintln!("coordinator cache invalidation failed: {error}"),
        }
    }
    Report {
        schema_version: SCHEMA_VERSION,
        generation: None,
        program: program.to_lowercase(),
        coordinator: String::new(),
        scope_revision: observation.scope_revision,
        observed_ms: observation.observed_ms,
        complete: false,
        result: ResultKind::Unknown,
        binding: None,
        lanes: Vec::new(),
        inventory: observation.inventory,
        findings: Vec::new(),
        parked: Vec::new(),
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-16", "FR-054-AC-17")]
fn emit_report(report: &Report, json: bool) {
    if json {
        let _ = serde_json::to_writer(std::io::stdout().lock(), report);
        println!();
    } else {
        println!(
            "{}: {:?} (complete={})",
            report.program, report.result, report.complete
        );
        for finding in &report.findings {
            println!(
                "{} [{}]: {} (suppressed={:?}, escalated={})",
                finding.lane, finding.id, finding.action, finding.suppressed, finding.escalated
            );
        }
        for pause in &report.parked {
            println!(
                "parked {} until_ms={} by={}: {}",
                pause.lane,
                pause
                    .until_ms
                    .map_or_else(|| "-".to_owned(), |until| until.to_string()),
                pause.by,
                pause.reason.as_deref().unwrap_or("-")
            );
        }
        for lane in &report.lanes {
            if let Some(check) = &lane.focus_check {
                println!("focus {}: {check}", lane.lane);
            }
        }
        for reason in &report.inventory.unavailable {
            eprintln!("coordinator source unavailable: {reason}");
        }
    }
}

#[derive(Deserialize)]
struct HookInput {
    hook_event_name: String,
    session_id: String,
    #[serde(default)]
    stop_hook_active: bool,
    #[serde(default)]
    agent_id: Option<String>,
}

#[derive(Default, Serialize)]
struct HookOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    decision: Option<HookDecision>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum HookDecision {
    Block,
}

#[implements("FR-054-AC-7", "FR-054-AC-8")]
fn read_hook_input(reader: impl Read + Send + 'static) -> Result<HookInput, GuardError> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = reader
            .take(MAX_HOOK_BYTES + 1)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = sender.send(result);
    });
    let bytes = receiver
        .recv_timeout(HOOK_INPUT_TIMEOUT)
        .map_err(|_| GuardError::Input("stdin deadline exceeded".into()))?
        .map_err(|error| GuardError::Input(error.to_string()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_HOOK_BYTES {
        return Err(GuardError::Input("stdin exceeds 1 MiB".into()));
    }
    serde_json::from_slice(&bytes).map_err(|error| GuardError::Input(error.to_string()))
}

#[implements("FR-054-AC-7", "FR-054-AC-8")]
fn local_revision(entry: &Program) -> Result<String, GuardError> {
    let metadata = std::fs::metadata(&entry.scope)
        .map_err(|error| GuardError::Configuration(error.to_string()))?;
    if !metadata.is_file() || metadata.len() > MAX_HOOK_BYTES {
        return Err(GuardError::Configuration(
            "scope must be a regular file no larger than 1 MiB".into(),
        ));
    }
    super::report_revision(&entry.scope)
}

#[implements("FR-054-AC-7")]
fn is_main_stop(input: &HookInput) -> bool {
    input.hook_event_name == "Stop"
        && !input.stop_hook_active
        && input
            .agent_id
            .as_deref()
            .is_none_or(|id| id.trim().is_empty())
}

#[implements("FR-054-AC-5", "FR-054-AC-7")]
fn hook(program: &str, refresh: bool, timeout: Duration) -> Result<HookOutput, GuardError> {
    let input = read_hook_input(std::io::stdin())?;
    if !is_main_stop(&input) {
        return Ok(HookOutput::default());
    }
    let (config, name, entry) = super::load(program)?;
    if !entry.enforce {
        return Ok(HookOutput::default());
    }
    let local_machine =
        relay_core::machine_name().map_err(|error| GuardError::Configuration(error.to_string()))?;
    if entry.coordinator.split(':').next() != Some(local_machine.as_str()) {
        return Err(GuardError::Configuration(
            "coordinator is not on this verified local host".into(),
        ));
    }
    let pane = std::env::var("HERDR_PANE_ID")
        .map_err(|_| GuardError::Configuration("HERDR_PANE_ID unavailable".into()))?;
    let revision = local_revision(&entry)?;
    let caller = HookCaller {
        session_id: &input.session_id,
        pane: &pane,
        revision: &revision,
    };
    claim_for_caller(
        &name,
        &config,
        &entry,
        &caller,
        refresh.then_some(timeout),
        &HookReads {
            refresh: &supervise,
            verify: &super::live::verified_coordinator_binding,
        },
        &super::now_ms,
    )
}

struct HookCaller<'a> {
    session_id: &'a str,
    pane: &'a str,
    revision: &'a str,
}

struct HookReads<'a, R, V> {
    refresh: &'a R,
    verify: &'a V,
}

#[implements("FR-054-AC-7", "FR-054-AC-8", "FR-054-AC-12")]
fn claim_for_caller(
    name: &str,
    config: &super::Config,
    entry: &Program,
    caller: &HookCaller<'_>,
    refresh_timeout: Option<Duration>,
    reads: &HookReads<
        '_,
        impl Fn(&str, Duration) -> Result<Report, GuardError>,
        impl Fn(&Program, Duration) -> Result<Option<super::Binding>, GuardError>,
    >,
    clock: &impl Fn() -> i64,
) -> Result<HookOutput, GuardError> {
    let mut store = Store::open(&config.state_path)?;
    if let Some(timeout) = refresh_timeout {
        let started = Instant::now();
        let hint_matches = store
            .binding_hint(&entry.coordinator, name)?
            .is_some_and(|hint| hint.session_id == caller.session_id && hint.pane == caller.pane);
        let fresh = store.read(&entry.coordinator, name)?.is_some_and(|report| {
            report.scope_revision == caller.revision
                && report.binding.as_ref().is_some_and(|binding| {
                    binding.session_id == caller.session_id
                        && binding.pane == caller.pane
                        && clock() >= binding.verified_at_ms
                        && clock().saturating_sub(binding.verified_at_ms) <= super::CACHE_MAX_AGE_MS
                })
                && clock() >= report.observed_ms
                && clock().saturating_sub(report.observed_ms) <= super::CACHE_MAX_AGE_MS
        });
        if !fresh {
            if store.refresh_recent(&entry.coordinator, name, clock())? {
                return Ok(HookOutput::default());
            }
            if !hint_matches {
                let verified = (reads.verify)(entry, timeout.min(Duration::from_secs(3)))?;
                if !verified.is_some_and(|binding| {
                    binding.session_id == caller.session_id
                        && binding.pane == caller.pane
                        && clock() >= binding.verified_at_ms
                        && clock().saturating_sub(binding.verified_at_ms) <= super::CACHE_MAX_AGE_MS
                }) {
                    return Ok(HookOutput::default());
                }
            }
            let remaining = timeout.saturating_sub(started.elapsed());
            if remaining < Duration::from_secs(1) {
                return Ok(HookOutput::default());
            }
            drop(store);
            if let Err(error) = (reads.refresh)(name, remaining) {
                let _ = failure_report(name, &error.to_string());
                return Ok(HookOutput::default());
            }
            store = Store::open(&config.state_path)?;
        }
    }
    let Some(report) = store.read(&entry.coordinator, name)? else {
        return Ok(HookOutput::default());
    };
    let Some(binding) = report.binding else {
        return Ok(HookOutput::default());
    };
    let now = clock();
    if binding.session_id != caller.session_id
        || binding.pane != caller.pane
        || now < binding.verified_at_ms
        || now.saturating_sub(binding.verified_at_ms) > super::CACHE_MAX_AGE_MS
    {
        return Ok(HookOutput::default());
    }
    let Some(reason) = store.claim(name, entry, &binding, caller.revision, now)? else {
        return Ok(HookOutput::default());
    };
    Ok(HookOutput {
        decision: Some(HookDecision::Block),
        reason: Some(reason),
    })
}

#[implements("FR-054-AC-8")]
fn capture(reader: impl Read + Send + 'static) -> mpsc::Receiver<Result<Vec<u8>, String>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = reader
            .take(MAX_REPORT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())
            .and_then(|_| {
                if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_REPORT_BYTES {
                    Err("coordinator worker output exceeds 8 MiB".into())
                } else {
                    Ok(bytes)
                }
            });
        let _ = sender.send(result);
    });
    receiver
}

#[implements("FR-054-AC-8")]
fn supervise(program: &str, timeout: Duration) -> Result<Report, GuardError> {
    let (config, name, entry) = super::load(program)?;
    let attempt = Store::begin_refresh(&config.state_path, &entry.coordinator, &name)?;
    let executable =
        std::env::current_exe().map_err(|error| GuardError::Source(error.to_string()))?;
    let mut command = ProcessCommand::new(executable);
    command.args([
        "coordinator",
        "check",
        "--program",
        program,
        "--timeout",
        &format!("{}s", timeout.as_secs()),
        "--deadline-worker",
        "--json",
    ]);
    command.env("IX_BOARD_COORDINATOR_ATTEMPT", attempt);
    supervise_command(command, timeout)
}

#[implements("FR-054-AC-8")]
fn supervise_command(command: ProcessCommand, timeout: Duration) -> Result<Report, GuardError> {
    let output = supervise_output(command, timeout)?;
    let report: Report = serde_json::from_slice(&output.stdout)
        .map_err(|error| GuardError::Source(format!("worker report invalid: {error}")))?;
    if report.schema_version != SCHEMA_VERSION || output.code != Some(i32::from(report.exit_code()))
    {
        return Err(GuardError::Source(
            "worker report schema or exit contract mismatch".into(),
        ));
    }
    Ok(report)
}

#[implements("FR-054-AC-11", "FR-054-AC-8")]
fn supervise_adoption(
    program: &str,
    roster: &std::path::Path,
    timeout: Duration,
) -> Result<super::roster::AdoptionReport, GuardError> {
    let executable =
        std::env::current_exe().map_err(|error| GuardError::Source(error.to_string()))?;
    let mut command = ProcessCommand::new(executable);
    command
        .args([
            "coordinator",
            "adopt",
            "--program",
            program,
            "--timeout",
            &format!("{}s", timeout.as_secs()),
            "--roster",
        ])
        .arg(roster)
        .args(["--deadline-worker", "--json"]);
    let output = supervise_output(command, timeout)?;
    let report: super::roster::AdoptionReport = serde_json::from_slice(&output.stdout)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    if report.schema_version != 1 || output.code != Some(i32::from(!report.adopted)) {
        return Err(GuardError::Source(
            "adoption worker exit contract mismatch".into(),
        ));
    }
    Ok(report)
}

#[implements("FR-054-AC-8", "FR-054-AC-11")]
fn supervise_draft(
    program: &str,
    requests: &[relay_core::StatusRequestId],
    timeout: Duration,
) -> Result<super::roster::Roster, GuardError> {
    let executable =
        std::env::current_exe().map_err(|error| GuardError::Source(error.to_string()))?;
    let mut command = ProcessCommand::new(executable);
    command.args([
        "coordinator",
        "adopt",
        "--program",
        program,
        "--draft",
        "--timeout",
        &format!("{}s", timeout.as_secs()),
        "--deadline-worker",
        "--json",
    ]);
    for request in requests {
        command.args(["--status-request", request.as_str()]);
    }
    let output = supervise_output(command, timeout)?;
    if output.code != Some(0) {
        return Err(GuardError::Source(
            "read-only roster draft failed; check configured sources and status request".into(),
        ));
    }
    let roster: super::roster::Roster = serde_json::from_slice(&output.stdout)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    if roster.complete_held_and_queued || roster.staffing_paused {
        return Err(GuardError::Source(
            "draft must not assert verified ownership or paused staffing".into(),
        ));
    }
    Ok(roster)
}

struct WorkerOutput {
    code: Option<i32>,
    stdout: Vec<u8>,
}

#[implements("FR-054-AC-8", "FR-054-AC-11")]
fn supervise_output(
    mut command: ProcessCommand,
    timeout: Duration,
) -> Result<WorkerOutput, GuardError> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or_else(|| GuardError::Source("deadline outside supported clock range".into()))?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .spawn()
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let stdout = capture(
        child
            .stdout
            .take()
            .ok_or_else(|| GuardError::Source("worker stdout unavailable".into()))?,
    );
    let stderr = capture(
        child
            .stderr
            .take()
            .ok_or_else(|| GuardError::Source("worker stderr unavailable".into()))?,
    );
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                kill_group(child.id());
                let out = stdout.recv_timeout(deadline.saturating_duration_since(Instant::now()));
                let err = stderr.recv_timeout(deadline.saturating_duration_since(Instant::now()));
                let stderr = err
                    .map_err(|_| {
                        GuardError::Source("worker diagnostics incomplete before deadline".into())
                    })?
                    .map_err(GuardError::Source)?;
                let _ = std::io::stderr().write_all(&stderr);
                let stdout = match out {
                    Ok(Ok(stdout)) => stdout,
                    _ => {
                        return Err(GuardError::Source(
                            "worker output incomplete before deadline".into(),
                        ));
                    }
                };
                return Ok(WorkerOutput {
                    code: status.code(),
                    stdout,
                });
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => break,
        }
    }
    kill_group(child.id());
    let _ = child.kill();
    let _ = child.wait();
    if let Ok(Ok(stderr)) = stderr.recv_timeout(Duration::from_millis(250)) {
        let _ = std::io::stderr().write_all(&stderr);
    }
    Err(GuardError::Source(
        "check deadline exceeded; sources incomplete".into(),
    ))
}

#[implements("FR-054-AC-8")]
fn kill_group(id: u32) {
    #[cfg(unix)]
    if let Ok(raw) = i32::try_from(id)
        && let Some(pid) = rustix::process::Pid::from_raw(raw)
    {
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-054-AC-7", "FR-054-AC-8")]
    fn hook_accepts_additive_common_fields_but_refuses_bad_input() {
        let input = br#"{"hook_event_name":"Stop","session_id":"session","stop_hook_active":true,"cwd":"/scope","permission_mode":"default","future_field":{}}"#;
        let parsed = read_hook_input(std::io::Cursor::new(input.to_vec()))
            .expect("additive Claude envelope");
        assert!(parsed.stop_hook_active);
        assert_eq!(parsed.session_id, "session");
        assert!(read_hook_input(std::io::Cursor::new(b"{not-json}".to_vec())).is_err());
        assert!(
            read_hook_input(std::io::Cursor::new(vec![
                b'x';
                usize::try_from(
                    MAX_HOOK_BYTES + 1
                )
                .expect("small input bound")
            ]))
            .is_err()
        );
    }

    #[test]
    #[trace("FR-054-AC-8")]
    fn supervisor_cancels_a_nonresponsive_source_process() {
        let mut command = ProcessCommand::new("sleep");
        command.arg("30");
        assert!(matches!(
            supervise_command(command, Duration::from_millis(40)),
            Err(GuardError::Source(_))
        ));
    }

    #[test]
    #[trace("FR-054-AC-7", "FR-054-AC-8")]
    fn an_open_stdin_pipe_cannot_hold_the_stop_hook() {
        struct OpenPipe(mpsc::Receiver<()>);
        impl Read for OpenPipe {
            fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
                let _ = self.0.recv();
                Ok(0)
            }
        }
        let (release, blocked) = mpsc::sync_channel(1);
        let result = read_hook_input(OpenPipe(blocked));
        drop(release);
        assert!(matches!(result, Err(GuardError::Input(_))));
    }

    #[test]
    #[trace("FR-054-AC-7")]
    fn a_main_custom_agent_reaches_identity_checks_but_a_subagent_does_not() {
        for agent_id in [None, Some("")] {
            let input = serde_json::json!({
                "hook_event_name": "Stop",
                "session_id": "coordinator-session",
                "agent_type": "program-manager",
                "agent_id": agent_id,
                "stop_hook_active": false,
            });
            let parsed = read_hook_input(std::io::Cursor::new(input.to_string().into_bytes()))
                .expect("main --agent hook envelope");
            assert!(
                is_main_stop(&parsed),
                "agent_type labels a main custom agent too"
            );
        }
        let input = br#"{"hook_event_name":"Stop","session_id":"coordinator-session","agent_type":"worker","agent_id":"child-session"}"#;
        let parsed =
            read_hook_input(std::io::Cursor::new(input.to_vec())).expect("subagent envelope");
        assert!(
            !is_main_stop(&parsed),
            "child identity cannot claim the coordinator reminder"
        );
    }
}

#[cfg(test)]
#[path = "refresh_tests.rs"]
mod refresh_tests;
