// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use relay_core::{CodexWakeCompletion, CodexWakeRequest, work::WorkBinding};
use serde_json::Value;

#[path = "code_lead_eval/mod.rs"]
mod code_lead_eval;

const DEFAULT_PROGRAM: &str = "AIDLC";

#[derive(Debug, Parser)]
#[command(about = "Evaluate recorded code-lead checks")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run a disposable fixture or adopt a real lane's assigned case.
    Fixture {
        /// Fixture operation and its launch configuration or run directory.
        #[arg(value_names = ["OPERATION", "PATH", "ACTION"], num_args = 2..=3)]
        args: Vec<String>,
        /// Verify the real-lane adoption prerequisites without writing a case.
        #[arg(long)]
        preflight: bool,
    },
    /// Drive a named scenario on a disposable configured Herdr code lead.
    Live(code_lead_eval::live::LiveArgs),
    #[command(hide = true)]
    FixtureLiveWorker(code_lead_eval::live::LiveArgs),
    #[command(hide = true)]
    FixtureWait {
        #[arg(long)]
        program: String,
        #[arg(long)]
        lane: String,
        #[arg(long)]
        request: String,
        #[arg(long)]
        queued: bool,
    },
    #[command(hide = true)]
    FixtureQueueCheck {
        #[arg(long)]
        lane: String,
    },
    #[command(hide = true)]
    FixtureHoldSlot { release: PathBuf },
    #[command(hide = true)]
    FixtureNativeWatcher {
        #[arg(long)]
        socket: PathBuf,
        #[arg(long)]
        board: PathBuf,
        #[arg(long)]
        program: String,
        #[arg(long)]
        lane: String,
        #[arg(long)]
        log: PathBuf,
    },
    /// Generate private Board conformance checks from an explicit KB policy file.
    GenerateGuardrailChecks {
        /// Exact lifecycle-lead-stop/1 JSON export.
        #[arg(long)]
        policy: PathBuf,
        /// New path for the private lifecycle-lead-stop-checks/1 fixture file.
        #[arg(long)]
        output: PathBuf,
    },
    /// Read the current evidence for a named Codex role lane.
    Run {
        /// Exact fully-qualified Herdr lane on this host.
        #[arg(long)]
        lane: String,
        /// Program owning the lane.
        #[arg(long, default_value = DEFAULT_PROGRAM)]
        program: String,
        /// Run only these named checks, comma-separated.
        #[arg(long, value_delimiter = ',', value_parser = clap::builder::PossibleValuesParser::new(code_lead_eval::live_table::CHECKS.iter().copied()))]
        only: Vec<String>,
        /// Use this existing watcher log instead of finding the lane's local watcher.
        #[arg(long)]
        watcher_log: Option<PathBuf>,
        /// Retained native Stop series for the three-role B2 check.
        #[arg(long)]
        b2_series: Option<PathBuf>,
        /// Emit the scoped checklist table as JSON.
        #[arg(long)]
        json: bool,
        /// Freeze C1–C3 to this exact ix-build request.
        #[arg(long)]
        wait_request: Option<String>,
        /// Require the native wait to close before exact build admission.
        #[arg(long, requires = "wait_request", hide = true)]
        queued_wait: bool,
        /// Freeze the disposable run's start and the independent enqueue time.
        #[arg(long, num_args = 2, value_names = ["STARTED_MS", "QUEUED_MS"], requires = "wait_request", hide = true)]
        fixture_queue_window: Vec<i64>,
        /// Freeze C2–C3 to this captured relay original ID.
        #[arg(long)]
        wake_original: Option<String>,
        /// Number of fresh C6 samples to collect (1–59).
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u64).range(1..=59))]
        samples: u64,
        /// C6 watcher polling interval in milliseconds (100–10000).
        #[arg(long, default_value_t = 250, value_parser = clap::value_parser!(u64).range(100..=10_000))]
        interval_ms: u64,
        /// C6 collection deadline in milliseconds (1000–300000).
        #[arg(long, default_value_t = 105_000, value_parser = clap::value_parser!(u64).range(1000..=300_000))]
        timeout_ms: u64,
    },
    /// Evaluate selected checks against saved lane captures.
    Check {
        /// Program expected in each watcher frame.
        #[arg(long, default_value = DEFAULT_PROGRAM)]
        program: String,
        /// Check to evaluate.
        #[arg(long, value_parser = ["A1", "A2", "A3", "B1", "B2", "B3", "B4", "C1", "C2", "C3", "C5", "C6", "D1", "D2", "E1", "E2"], value_delimiter = ',')]
        only: Vec<String>,
        /// Repeat for each exact lane and its unmodified watcher JSONL capture.
        #[arg(long = "capture", num_args = 2, value_names = ["LANE", "JSONL"], action = clap::ArgAction::Append)]
        captures: Vec<String>,
        /// Board `lead events --json` capture for native checks.
        #[arg(long)]
        board_capture: Option<PathBuf>,
        /// Exact ticket being evaluated.
        #[arg(long)]
        ticket: Option<String>,
        /// Exact fully-qualified lane being evaluated.
        #[arg(long)]
        lane: Option<String>,
        /// Native Codex session being evaluated.
        #[arg(long)]
        session: Option<String>,
        /// Native Codex rollout JSONL.
        #[arg(long)]
        rollout: Option<PathBuf>,
        /// Native Codex child rollout JSONL(s) eligible for the exact parent session.
        #[arg(long = "child-rollout", action = clap::ArgAction::Append)]
        child_rollouts: Vec<PathBuf>,
        /// Independent full `ix-build status --json` snapshot.
        #[arg(long)]
        build_status_capture: Option<PathBuf>,
        /// Saved lane and program scope evidence for archived C1–C3.
        #[arg(long)]
        scope_capture: Option<PathBuf>,
        /// Exact watcher JSONL for C2/C3.
        #[arg(long)]
        watcher_capture: Option<PathBuf>,
        /// Exact scoped relay receipt export for C2/C3.
        #[arg(long)]
        receipt_capture: Option<PathBuf>,
        /// Structured lifecycle snapshot for C5.
        #[arg(long)]
        c5_capture: Option<PathBuf>,
        /// Tail fresh read-only watcher rows from an existing per-lane JSONL source.
        #[arg(long = "watcher-log", num_args = 2, value_names = ["LANE", "PATH"], action = clap::ArgAction::Append)]
        watcher_logs: Vec<String>,
        /// Number of fresh watcher rows to collect for each --watcher-log.
        #[arg(long)]
        samples: Option<usize>,
        /// Poll interval for --watcher-log, in milliseconds (maximum 10000).
        #[arg(long, default_value_t = 250)]
        interval_ms: u64,
        /// Collection timeout for --watcher-log, in milliseconds.
        #[arg(long, default_value_t = 30_000)]
        timeout_ms: u64,
        #[command(flatten)]
        stop: code_lead_eval::stop_cli::Args,
        /// JSON description of independently captured lifecycle sources for A1–A3 and E1–E2.
        #[arg(long)]
        lifecycle_capture: Option<PathBuf>,
    },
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

fn inspect_capture(program: &str, lane: &str, path: &Path) -> CheckResult {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            return failure(0, format!("capture read failed: {error}"));
        }
    };
    inspect_text_capture(program, lane, &source)
}

fn inspect_text_capture(program: &str, lane: &str, source: &str) -> CheckResult {
    let mut observations = 0;
    for (line_number, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("ix-board:") {
            continue;
        }
        if !trimmed.starts_with('{') {
            return failure(
                observations,
                format!(
                    "line {} is not a watcher frame or ix-board diagnostic",
                    line_number + 1
                ),
            );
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

        // `recovery` and `complete` frames are scoped watcher samples. Retry
        // diagnostics emitted by other recovery reads have no lane/program.
        // They still mean the producer could not complete its evidence read.
        if row["status"].as_str() == Some("UNKNOWN") {
            return failure(
                observations,
                format!(
                    "unscoped watcher retry is UNKNOWN: {}",
                    reason(&row, "reason")
                ),
            );
        }
        if row["program"].as_str() != Some(program) {
            return failure(
                observations,
                format!("line {} has missing or different program", line_number + 1),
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
                    "line {} is not exactly one row for the requested lane",
                    line_number + 1,
                ),
            );
        }
        let lane_result = &recovery[0];
        let outcome = lane_result["outcome"].as_str();
        if outcome == Some("UNKNOWN") {
            return failure(
                observations,
                format!(
                    "watcher returned UNKNOWN: {}",
                    reason(lane_result, "reason")
                ),
            );
        }
        match outcome {
            Some("SKIPPED") if empty_inventory_skip(lane_result) => {}
            Some("WAIT_REGISTERED") if registered_wait(program, lane, lane_result) => {}
            Some("QUEUED" | "DUPLICATE" | "REFUSED")
                if terminal_completion(program, lane, lane_result) => {}
            Some("SKIPPED")
                if lane_result["reason"].as_str()
                    == Some("accepted Stop or current idle delivery unavailable")
                    && terminal_completion(program, lane, lane_result) => {}
            Some("SKIPPED") => {
                return failure(
                    observations,
                    format!(
                        "line {} has unsupported SKIPPED reason: {}",
                        line_number + 1,
                        reason(lane_result, "reason")
                    ),
                );
            }
            Some("WAIT_REGISTERED") => {
                return failure(
                    observations,
                    format!(
                        "line {} lacks matching Codex wake registration evidence",
                        line_number + 1
                    ),
                );
            }
            Some("QUEUED" | "DUPLICATE" | "REFUSED") => {
                return failure(
                    observations,
                    format!(
                        "line {} lacks a matching completed Codex wake envelope",
                        line_number + 1
                    ),
                );
            }
            Some(other) => {
                return failure(
                    observations,
                    format!(
                        "line {} has unrecognized Codex watcher outcome {other:?}",
                        line_number + 1
                    ),
                );
            }
            None => {
                return failure(
                    observations,
                    format!(
                        "line {} has a missing or malformed lane outcome",
                        line_number + 1
                    ),
                );
            }
        }
        if row["complete"].as_bool() != Some(true) {
            return failure(
                observations,
                format!("line {} is incomplete", line_number + 1),
            );
        }
        observations += 1;
    }

    if observations == 0 {
        failure(0, "capture contains no scoped watcher samples".into())
    } else {
        CheckResult {
            passed: true,
            observations,
            reason: None,
        }
    }
}

fn terminal_completion(program: &str, lane: &str, row: &Value) -> bool {
    let Some(ticket) = row["ticket"].as_str().filter(|ticket| !ticket.is_empty()) else {
        return false;
    };
    let wake = &row["codex_wake"];
    let Some((lease_id, request)) = registered_identity(wake, program, lane, ticket) else {
        return false;
    };
    let Ok(completion) = serde_json::from_value::<CodexWakeCompletion>(wake["completion"].clone())
    else {
        return false;
    };
    let expected_action = match completion.terminal_state.as_str() {
        "succeeded" => "CHECK_WORK",
        "failed" | "timed_out" | "cancelled" | "refused" | "supervisor_lost" => "CHECK_BUILD",
        _ => return false,
    };
    completion.lease_id == lease_id
        && completion.attempt_sha256 == request.attempt_sha256
        && completion.finished_at_ms > 0
        && completion.finished_at_ms >= request.running_at_ms
        && row["action"].as_str() == Some(expected_action)
}

fn registered_wait(program: &str, lane: &str, row: &Value) -> bool {
    let Some(ticket) = row["ticket"].as_str().filter(|ticket| !ticket.is_empty()) else {
        return false;
    };
    let wake = &row["codex_wake"];
    row.get("action") == Some(&Value::Null)
        && registered_identity(wake, program, lane, ticket).is_some()
        && wake.get("completion").is_none()
}

fn registered_identity(
    wake: &Value,
    program: &str,
    lane: &str,
    ticket: &str,
) -> Option<(String, CodexWakeRequest)> {
    let lease_id = lease_id(wake["wake"].as_str()?)?.to_owned();
    let attempt = wake["attempt_sha256"].as_str()?;
    let request: CodexWakeRequest = serde_json::from_value(wake["request"].clone()).ok()?;
    let watcher: WorkBinding = serde_json::from_value(wake["watcher"].clone()).ok()?;
    let recipient: WorkBinding = serde_json::from_value(wake["recipient"].clone()).ok()?;
    (wake.is_object()
        && wake["job"].as_str() == attempt.get(..16)
        && valid_sha256(attempt)
        && wake["expires_at_ms"]
            .as_i64()
            .is_some_and(|expires| expires > 0)
        && request.version == 1
        && request.program == program
        && request.lane == lane
        && request.ticket == ticket
        && request.attempt_sha256 == attempt
        && request.scope_set_at_ms > 0
        && (1..=request.scope_set_at_ms).contains(&request.ticket_epoch_ms)
        && request.ticket_epoch_ms <= request.queued_at_ms
        && request.queued_at_ms <= request.running_at_ms
        && request.running_at_ms <= request.observed_at_ms
        && watcher.process_id > 0
        && recipient.address == lane
        && recipient.process_id > 0
        && recipient.kind == "codex"
        && wake["scope_revision"].as_u64().is_some())
    .then_some((lease_id, request))
}

fn empty_inventory_skip(row: &Value) -> bool {
    row["reason"].as_str() == Some("no attributed running build")
        && row.get("ticket") == Some(&Value::Null)
        && row.get("action") == Some(&Value::Null)
        && row.get("codex_wake").is_none()
}

fn lease_id(wake: &str) -> Option<&str> {
    let id = wake.strip_prefix("codex-wake-v2:")?;
    (id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()))
    .then_some(id)
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn reason(row: &Value, field: &str) -> String {
    row[field]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| "no reason recorded".into())
}

fn failure(observations: usize, reason: String) -> CheckResult {
    CheckResult {
        passed: false,
        observations,
        reason: Some(reason),
    }
}

fn evaluate_live_c6(
    program: &str,
    lane: &str,
    path: &Path,
    samples: usize,
    interval_ms: u64,
    timeout_ms: u64,
) -> code_lead_eval::live_lane::Verdict {
    use code_lead_eval::live_lane::Verdict;
    if !(1..=59).contains(&samples) {
        return Verdict::Fail(
            "independent inventory bracket needs 1 through 59 requested samples".into(),
        );
    }
    retry_c6_inventory_change(|| {
        collect_live_c6(program, lane, path, samples, interval_ms, timeout_ms)
    })
}

fn retry_c6_inventory_change(
    mut attempt: impl FnMut() -> (code_lead_eval::live_lane::Verdict, bool),
) -> code_lead_eval::live_lane::Verdict {
    let (verdict, inventory_changed) = attempt();
    if inventory_changed {
        attempt().0
    } else {
        verdict
    }
}

fn collect_live_c6(
    program: &str,
    lane: &str,
    path: &Path,
    samples: usize,
    interval_ms: u64,
    timeout_ms: u64,
) -> (code_lead_eval::live_lane::Verdict, bool) {
    use code_lead_eval::{c6_inventory, live_capture, live_lane::Verdict};
    let before = c6_inventory::read_queue();
    let capture =
        match live_capture::collect(path, program, lane, samples + 1, interval_ms, timeout_ms) {
            Ok(capture) => capture,
            Err(reason) => {
                return (
                    Verdict::Fail(format!("samples=0/{samples} reason={reason:?}")),
                    false,
                );
            }
        };
    let after = c6_inventory::read_queue();
    let window = c6_inventory::SampleWindow {
        since_ms: capture.started_unix_ms,
        through_ms: capture.started_unix_ms.saturating_add(capture.elapsed_ms),
    };
    score_c6_capture(
        &capture,
        samples,
        window,
        before.as_ref().ok().map(|read| read.before()),
        after.as_ref().ok().map(|read| read.after()),
    )
}

fn score_c6_capture(
    capture: &code_lead_eval::live_capture::Capture,
    samples: usize,
    window: code_lead_eval::c6_inventory::SampleWindow,
    before: Option<code_lead_eval::c6_inventory::QueueSample<'_>>,
    after: Option<code_lead_eval::c6_inventory::QueueSample<'_>>,
) -> (code_lead_eval::live_lane::Verdict, bool) {
    use code_lead_eval::{c6_inventory, live_lane::Verdict};
    let captured = capture.samples.saturating_sub(1);
    let detail = format!(
        "samples={captured}/{samples} elapsed_ms={}",
        capture.elapsed_ms
    );
    if !capture.complete() {
        return (
            Verdict::Fail(format!(
                "{detail} reason={:?}",
                capture
                    .diagnostic
                    .as_deref()
                    .or(capture.scope_issues.first().map(String::as_str))
                    .unwrap_or("watcher sample collection was incomplete")
            )),
            false,
        );
    }
    let text = capture
        .lines
        .iter()
        .skip(1)
        .map(|line| line.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let verdict = inspect_text_capture(&capture.program, &capture.lane, &text);
    if !verdict.passed || verdict.observations < samples {
        return (
            Verdict::Fail(format!(
                "{detail} reason={:?}",
                verdict
                    .reason
                    .as_deref()
                    .unwrap_or("watcher returned fewer valid rows than requested")
            )),
            false,
        );
    }
    match c6_inventory::evaluate_empty(
        &capture.program,
        &capture.lane,
        &text,
        window,
        before,
        after,
    ) {
        Ok(()) => (Verdict::Pass(detail), false),
        Err(error) => {
            let changed = matches!(error, c6_inventory::InventoryFailure::Changed(_));
            (
                Verdict::Fail(format!("{detail} reason={:?}", error.reason())),
                changed,
            )
        }
    }
}

fn run(cli: Cli) -> ExitCode {
    let command = match cli.command {
        Command::Fixture { args, preflight } => {
            return match code_lead_eval::fixture_setup::dispatch(&args, preflight) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Disposable fixture incomplete: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::Live(args) => {
            return match code_lead_eval::live::run(args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Disposable live run incomplete: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::FixtureLiveWorker(args) => {
            return match code_lead_eval::live::run_worker(args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Disposable fixture worker: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::FixtureWait {
            program,
            lane,
            request,
            queued,
        } => {
            return match code_lead_eval::live::fixture_wait(&program, &lane, &request, queued) {
                Ok(candidate) => {
                    println!("{candidate}");
                    ExitCode::SUCCESS
                }
                Err(reason) => {
                    eprintln!("{reason}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::FixtureQueueCheck { lane } => {
            return match code_lead_eval::live::fixture_queue_check(&lane) {
                Ok(evidence) => {
                    println!("{evidence}");
                    ExitCode::SUCCESS
                }
                Err(reason) => {
                    eprintln!("{reason}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::FixtureHoldSlot { release } => {
            return match code_lead_eval::live::hold_slot(&release) {
                Ok(()) => ExitCode::SUCCESS,
                Err(reason) => {
                    eprintln!("{reason}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::FixtureNativeWatcher {
            socket,
            board,
            program,
            lane,
            log,
        } => {
            return match code_lead_eval::live::run_native_watcher(
                &socket, &board, &program, &lane, &log,
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(reason) => {
                    eprintln!("{reason}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::GenerateGuardrailChecks { policy, output } => {
            return match ix_board::lead::eval_sources::guardrail_checks::write_checks(
                &policy, &output,
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(reason) => {
                    eprintln!("generate guardrail checks: {reason}");
                    ExitCode::FAILURE
                }
            };
        }
        command => command,
    };
    let Command::Check {
        program,
        only,
        captures,
        lane,
        board_capture,
        ticket,
        session,
        rollout,
        child_rollouts,
        build_status_capture,
        scope_capture,
        watcher_capture,
        receipt_capture,
        c5_capture,
        watcher_logs,
        samples,
        interval_ms,
        timeout_ms,
        stop,
        lifecycle_capture,
    } = command
    else {
        let Command::Run {
            lane,
            program,
            only,
            watcher_log,
            b2_series,
            json,
            wait_request,
            queued_wait,
            fixture_queue_window,
            wake_original,
            samples,
            interval_ms,
            timeout_ms,
        } = command
        else {
            unreachable!("all Check commands are handled above");
        };
        if !valid_lane(&lane) {
            eprintln!("lane requires a fully-qualified server:workspace:tab address");
            return ExitCode::from(2);
        }
        let fixture_window = match fixture_queue_window.as_slice() {
            [] => None,
            [start, queued] if start <= queued => {
                Some(code_lead_eval::live_wait::FixtureQueueWindow {
                    started_at_ms: *start,
                    queued_at_ms: *queued,
                })
            }
            _ => {
                eprintln!("fixture queue window requires one ordered start and enqueue time");
                return ExitCode::from(2);
            }
        };
        return code_lead_eval::live_table::run(
            &program,
            &lane,
            &only,
            code_lead_eval::live_table::WatcherOptions {
                path: watcher_log.as_deref(),
                b2_series: b2_series.as_deref(),
                json,
                samples: usize::try_from(samples).unwrap_or(1),
                interval_ms,
                timeout_ms,
                wait_request: wait_request.as_deref(),
                queued_wait,
                fixture_window,
                wake_original: wake_original.as_deref(),
            },
        );
    };
    if only
        .iter()
        .any(|check| code_lead_eval::lifecycle_cli::includes(check))
    {
        if !captures.is_empty() || !watcher_logs.is_empty() || samples.is_some() {
            eprintln!("Lifecycle checks require saved sources without watcher acquisition inputs");
            return ExitCode::from(2);
        }
        return code_lead_eval::lifecycle_cli::run(
            &program,
            &only,
            code_lead_eval::lifecycle_cli::Inputs {
                lane: lane.as_deref(),
                ticket: ticket.as_deref(),
                session: session.as_deref(),
                capture: lifecycle_capture.as_deref(),
                rollout: rollout.as_deref(),
                board: board_capture.as_deref(),
                receipts: receipt_capture.as_deref(),
            },
        );
    }
    if only
        .iter()
        .any(|check| code_lead_eval::stop_cli::includes(check))
    {
        if !captures.is_empty() || !watcher_logs.is_empty() || samples.is_some() {
            eprintln!("Stop checks require saved Stop sources without watcher acquisition inputs");
            return ExitCode::from(2);
        }
        return code_lead_eval::stop_cli::run(
            &program,
            &only,
            code_lead_eval::stop_cli::Inputs {
                lane: lane.as_deref(),
                ticket: ticket.as_deref(),
                session: session.as_deref(),
                board: board_capture.as_deref(),
                rollout: rollout.as_deref(),
            },
            &stop,
        );
    }
    let selected = |name: &str| only.iter().any(|value| value == name);
    let mut any_failed = false;
    let mut verified_wait = None;
    let mut verified_wake = false;
    if selected("C1") {
        if only.len() != 1 {
            eprintln!("C1 must run alone");
            return ExitCode::from(2);
        }
        let (Some(lane), Some(ticket), Some(session), Some(board_path), Some(rollout_path)) =
            (lane, ticket, session, board_capture, rollout)
        else {
            eprintln!("C1 requires --lane, --ticket, --session, --board-capture and --rollout");
            return ExitCode::from(2);
        };
        if !valid_lane(&lane) || !captures.is_empty() {
            eprintln!("C1 requires one fully-qualified --lane and no C6 --capture inputs");
            return ExitCode::from(2);
        }
        let board = match fs::read(&board_path).and_then(|bytes| {
            serde_json::from_slice::<Value>(&bytes).map_err(std::io::Error::other)
        }) {
            Ok(board) => board,
            Err(error) => {
                println!(
                    "FAIL C1 program={program} lane={lane} reason={:?}",
                    format!("Board capture read failed: {error}")
                );
                return ExitCode::FAILURE;
            }
        };
        let rollout = match fs::read_to_string(&rollout_path) {
            Ok(rollout) => rollout,
            Err(error) => {
                println!("FAIL C1 program={program} lane={lane} ticket={ticket} reason={error:?}");
                return ExitCode::FAILURE;
            }
        };
        let status = build_status_capture
            .map(|path| {
                fs::read(&path)
                    .map_err(std::io::Error::other)
                    .and_then(|bytes| {
                        serde_json::from_slice::<Value>(&bytes).map_err(std::io::Error::other)
                    })
            })
            .transpose();
        let child_texts = child_rollouts
            .iter()
            .map(|path| fs::read_to_string(path).map_err(std::io::Error::other))
            .collect::<Result<Vec<_>, _>>();
        let proof = match (status, child_texts) {
            (Ok(Some(status)), Ok(children)) => code_lead_eval::c1::wait_proof_with_sources(
                &program,
                &lane,
                &ticket,
                &session,
                &board,
                &rollout,
                &children,
                Some(&status),
            ),
            (Ok(None), Ok(children)) => code_lead_eval::c1::wait_proof_with_sources(
                &program, &lane, &ticket, &session, &board, &rollout, &children, None,
            ),
            (Err(error), _) => Err(format!("ix-build status capture read failed: {error}")),
            (_, Err(error)) => Err(format!("child rollout read failed: {error}")),
        };
        let proof = proof.and_then(|proof| {
            validate_archived_wait_scope(
                &program,
                &lane,
                &ticket,
                &session,
                &board,
                &proof,
                scope_capture.as_deref(),
            )
        });
        match proof {
            Ok(_) => {
                println!("PASS C1 program={program} lane={lane} ticket={ticket} session={session}")
            }
            Err(reason) => {
                println!(
                    "FAIL C1 program={program} lane={lane} ticket={ticket} session={session} reason={reason:?}"
                );
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    if selected("C2") || selected("C3") {
        let report_lane = lane.clone();
        let result = (|| -> Result<(String, String, code_lead_eval::c1::WaitProof, Option<String>, &'static str), String> {
            let (
                Some(lane),
                Some(ticket),
                Some(session),
                Some(board_path),
                Some(rollout_path),
                Some(status_path),
                Some(watcher_path),
                Some(receipt_path),
            ) = (
                lane,
                ticket,
                session,
                board_capture,
                rollout,
                build_status_capture,
                watcher_capture,
                receipt_capture,
            )
            else {
                return Err("requires --lane, --ticket, --session, --board-capture, --rollout, --build-status-capture, --watcher-capture and --receipt-capture".into());
            };
            if !valid_lane(&lane) || !captures.is_empty() || !watcher_logs.is_empty() {
                return Err(
                    "requires one fully-qualified lane and structured wait source inputs".into(),
                );
            }
            let board: Value = serde_json::from_slice(
                &fs::read(&board_path).map_err(|e| format!("Board capture read failed: {e}"))?,
            )
            .map_err(|e| format!("Board capture JSON: {e}"))?;
            let rollout = fs::read_to_string(&rollout_path)
                .map_err(|e| format!("native rollout read failed: {e}"))?;
            let status: Value = serde_json::from_slice(
                &fs::read(&status_path)
                    .map_err(|e| format!("ix-build status read failed: {e}"))?,
            )
            .map_err(|e| format!("ix-build status JSON: {e}"))?;
            let child_rollouts = child_rollouts
                .iter()
                .map(|path| fs::read_to_string(path).map_err(|e| format!("child rollout read failed: {e}")))
                .collect::<Result<Vec<_>, _>>()?;
            let watcher = fs::read_to_string(&watcher_path)
                .map_err(|e| format!("watcher capture read failed: {e}"))?;
            let receipts: Value = serde_json::from_slice(
                &fs::read(&receipt_path)
                    .map_err(|e| format!("receipt capture read failed: {e}"))?,
            )
            .map_err(|e| format!("receipt capture JSON: {e}"))?;
            let wait = code_lead_eval::c1::wait_proof_with_sources(
                &program,
                &lane,
                &ticket,
                &session,
                &board,
                &rollout,
                &child_rollouts,
                Some(&status),
            )?;
            validate_archived_wait_scope(
                &program,
                &lane,
                &ticket,
                &session,
                &board,
                &wait,
                scope_capture.as_deref(),
            )?;
            let original_id = code_lead_eval::c2::recovery_original_id(&receipts)?;
            let wake_message =
                code_lead_eval::c2::read_wake_message_at(&program, original_id, wait.uses_request_v2())?;
            let phase = if wait.stopped_while_queued(&board, &program, &lane, &session, &ticket)? {
                code_lead_eval::c2::RegistrationPhase::Queued
            } else {
                code_lead_eval::c2::RegistrationPhase::Running
            };
            let (proof, method) = code_lead_eval::c2::evaluate_with_wait(
                &program,
                &lane,
                &ticket,
                &session,
                &board,
                &watcher,
                &rollout,
                &receipts,
                &wake_message,
                wait,
                phase,
                Some(&status),
            )?;
            let c3_result = if selected("C3") {
                let rendered = wake_message.1.render_from("unverified");
                let delivered_at = proof
                    .delivered_at_ms
                    .ok_or("C2 did not retain authenticated wake delivery time")?;
                code_lead_eval::c3::evaluate(
                    &rollout,
                    &session,
                    &proof.turn_id,
                    proof.completed_at_ms,
                    delivered_at,
                    &rendered,
                ).err()
            } else {
                None
            };
            Ok((lane, session, proof, c3_result, method))
        })();
        match result {
            Ok((lane, session, proof, c3_error, method)) => {
                verified_wake = true;
                verified_wait = Some(proof);
                if selected("C2") {
                    println!(
                        "PASS C2 program={program} lane={lane} session={session} matched by {method}"
                    );
                }
                if selected("C3") {
                    if let Some(reason) = c3_error {
                        println!("FAIL C3 program={program} lane={lane} reason={reason:?}");
                        any_failed = true;
                    } else {
                        println!("PASS C3 program={program} lane={lane} session={session}");
                    }
                }
            }
            Err(reason) => {
                if selected("C2") {
                    println!(
                        "FAIL C2 program={program} lane={} reason={reason:?}",
                        report_lane.as_deref().unwrap_or("unknown")
                    );
                }
                if selected("C3") {
                    println!(
                        "FAIL C3 program={program} lane={} reason={reason:?}",
                        report_lane.as_deref().unwrap_or("unknown")
                    );
                }
                any_failed = true;
            }
        }
    }
    if selected("C5") {
        if !captures.is_empty() || !watcher_logs.is_empty() || samples.is_some() {
            eprintln!("C5 accepts no watcher acquisition inputs");
            return ExitCode::from(2);
        }
        let snapshot = c5_capture.as_ref().and_then(|path| {
            match fs::read(&path)
                .map_err(std::io::Error::other)
                .and_then(|bytes| {
                    let value: Value =
                        serde_json::from_slice(&bytes).map_err(std::io::Error::other)?;
                    serde_json::from_value::<code_lead_eval::c5::Snapshot>(
                        value.get("C5").cloned().unwrap_or(value),
                    )
                    .map_err(std::io::Error::other)
                }) {
                Ok(snapshot) => Some(snapshot),
                Err(error) => {
                    println!("FAIL C5 program={program} reason={error:?}");
                    any_failed = true;
                    None
                }
            }
        });
        if snapshot.is_none() && c5_capture.is_none() {
            println!(
                "FAIL C5 program={program} reason=requires --c5-capture with measured open-turn and independent-duty observations"
            );
            any_failed = true;
        }
        if let Some(snapshot) = snapshot {
            match code_lead_eval::c5::evaluate(&snapshot, verified_wait.as_ref(), verified_wake) {
                Ok(()) => {
                    println!(
                        "PASS C5 program={program} open_for_ms={:?} independent_duty={:?}",
                        snapshot.open_for_ms, snapshot.independent_duty
                    );
                }
                Err(reason) => {
                    println!("FAIL C5 program={program} reason={reason:?}");
                    any_failed = true;
                }
            }
        }
    }
    if selected("C6") && !watcher_logs.is_empty() {
        if !captures.is_empty() || selected("C1") || selected("C2") || selected("C3") {
            eprintln!(
                "C6 watcher collection cannot be combined with offline watcher captures or C1-C3"
            );
            return ExitCode::from(2);
        }
        let Some(samples) = samples else {
            eprintln!("C6 --watcher-log requires explicit --samples");
            return ExitCode::from(2);
        };
        if watcher_logs.len() % 2 != 0 {
            eprintln!("each --watcher-log requires a lane and path");
            return ExitCode::from(2);
        }
        let mut failed = false;
        for pair in watcher_logs.chunks_exact(2) {
            let lane = &pair[0];
            let path = Path::new(&pair[1]);
            let verdict = evaluate_live_c6(&program, lane, path, samples, interval_ms, timeout_ms);
            failed |= !matches!(verdict, code_lead_eval::live_lane::Verdict::Pass(_));
            println!(
                "{} C6 program={program} lane={lane} {}",
                verdict.status(),
                verdict.reason()
            );
        }
        return if failed || any_failed {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        };
    }
    if !selected("C6") {
        return if any_failed {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        };
    }
    if captures.len() % 2 != 0 {
        eprintln!("each --capture requires a lane and JSONL path");
        return ExitCode::from(2);
    }
    if captures.is_empty() {
        eprintln!("C6 requires at least one --capture LANE JSONL pair");
        return ExitCode::from(2);
    }
    let captures: Vec<_> = captures
        .chunks_exact(2)
        .map(|pair| (pair[0].clone(), PathBuf::from(&pair[1])))
        .collect();
    if captures.iter().any(|(lane, _)| !valid_lane(lane)) {
        eprintln!("each capture lane must be a fully-qualified server:workspace:tab");
        return ExitCode::from(2);
    }
    let mut lanes = BTreeSet::new();
    if captures.iter().any(|(lane, _)| !lanes.insert(lane)) {
        eprintln!("each lane may be supplied once");
        return ExitCode::from(2);
    }

    let mut failed = false;
    for (lane, path) in captures {
        let result = inspect_capture(&program, &lane, &path);
        let inventory = if result.passed {
            fs::read_to_string(&path)
                .map_err(|error| format!("capture read failed: {error}"))
                .and_then(|source| {
                    code_lead_eval::c6_inventory::evaluate_empty(
                        &program,
                        &lane,
                        &source,
                        code_lead_eval::c6_inventory::SampleWindow {
                            since_ms: 0,
                            through_ms: 0,
                        },
                        None,
                        None,
                    )
                    .map_err(code_lead_eval::c6_inventory::InventoryFailure::reason)
                })
        } else {
            Ok(())
        };
        let passed = result.passed && inventory.is_ok();
        let status = if passed { "PASS" } else { "FAIL" };
        failed |= !passed;
        println!(
            "{status} {} program={} lane={} samples={} window=full-capture{}",
            only.join(","),
            program,
            lane,
            result.observations,
            result
                .reason
                .or_else(|| inventory.err())
                .map(|reason| format!(" reason={reason:?}"))
                .unwrap_or_default()
        );
    }
    if failed || any_failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn validate_archived_wait_scope(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    proof: &code_lead_eval::c1::WaitProof,
    capture: Option<&Path>,
) -> Result<(), String> {
    let archive = capture
        .map(|path| {
            let bytes =
                fs::read(path).map_err(|error| format!("scope capture read failed: {error}"))?;
            serde_json::from_slice(&bytes).map_err(|error| format!("scope capture JSON: {error}"))
        })
        .transpose()?;
    let assignment = proof.accepted_assignment(board, program, lane, session)?;
    code_lead_eval::scope::validate_archived(
        lane,
        ticket,
        proof.request_started_at_ms,
        assignment,
        archive.as_ref(),
    )
}

fn main() -> ExitCode {
    let mut args = std::env::args_os();
    if let Some(executable) = args.next()
        && let Some(name @ ("gh" | "linear")) = Path::new(&executable)
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
    {
        let args = args
            .map(|arg| arg.into_string())
            .collect::<Result<Vec<_>, _>>();
        return match args {
            Ok(args) => match code_lead_eval::fixture_setup::fake_cli(name, &args) {
                Ok(()) => ExitCode::SUCCESS,
                Err(reason) => {
                    eprintln!("fake {name} request failed: {reason}");
                    ExitCode::FAILURE
                }
            },
            Err(_) => ExitCode::from(2),
        };
    }
    match Cli::try_parse() {
        Ok(cli) => run(cli),
        Err(error) => {
            let exit_code = error.exit_code();
            let _ = error.print();
            ExitCode::from(exit_code as u8)
        }
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    const PROGRAM: &str = "TEST";
    const LANE: &str = "test:workspace:lead";
    const LEASE_ID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const ATTEMPT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn capture(text: &str) -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("watch.jsonl");
        fs::write(&path, text).unwrap();
        (directory, path)
    }

    fn row(outcome: &str, reason: &str, complete: bool) -> String {
        serde_json::json!({
            "program": PROGRAM,
            "complete": complete,
            "recovery": [{
                "lane": LANE,
                "outcome": outcome,
                "ticket": null,
                "action": null,
                "reason": reason
            }]
        })
        .to_string()
    }

    #[test]
    fn healthy_unknown_healthy_fails_with_the_producer_reason() {
        let healthy = row("SKIPPED", "no attributed running build", true);
        let unknown = row("UNKNOWN", "bounded tracker refresh failed", false);
        let (_directory, path) = capture(&format!(
            "ix-board: periodic check\n{healthy}\n{unknown}\n{healthy}\n"
        ));
        let result = inspect_capture(PROGRAM, LANE, &path);
        assert!(!result.passed);
        assert_eq!(result.observations, 1);
        assert_eq!(
            result.reason.as_deref(),
            Some("watcher returned UNKNOWN: bounded tracker refresh failed")
        );
    }

    #[test]
    fn one_healthy_empty_inventory_sample_passes() {
        let line = row("SKIPPED", "no attributed running build", true);
        let (_directory, path) = capture(&format!("{line}\n"));
        assert_eq!(
            inspect_capture(PROGRAM, LANE, &path),
            CheckResult {
                passed: true,
                observations: 1,
                reason: None,
            }
        );
        let mut assigned = serde_json::from_str::<Value>(&line).unwrap();
        assigned["recovery"][0]["ticket"] = serde_json::json!("SWM-TEST");
        let (_directory, path) = capture(&format!("{assigned}\n"));
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        let mut with_wake = serde_json::from_str::<Value>(&line).unwrap();
        with_wake["recovery"][0]["codex_wake"] = Value::Null;
        let (_directory, path) = capture(&format!("{with_wake}\n"));
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
    }

    #[test]
    fn registered_wait_needs_its_registration_evidence() {
        let valid_frame = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        let (_directory, path) = capture(&format!("{}\n", valid_frame));
        assert!(inspect_capture(PROGRAM, LANE, &path).passed);
        let mut invalid_frame = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        invalid_frame["recovery"][0]["codex_wake"]["request"]["lane"] =
            serde_json::json!("other:workspace:lead");
        fs::write(&path, format!("{}\n", invalid_frame)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        let mut incomplete_binding = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        incomplete_binding["recovery"][0]["codex_wake"]["recipient"] =
            serde_json::json!({"address": LANE});
        fs::write(&path, format!("{}\n", incomplete_binding)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        let mut incomplete_request = watcher_row("WAIT_REGISTERED", "SWM-TEST", Value::Null, None);
        incomplete_request["recovery"][0]["codex_wake"]["request"] =
            serde_json::json!({"program": PROGRAM, "lane": LANE, "ticket": "SWM-TEST"});
        fs::write(&path, format!("{}\n", incomplete_request)).unwrap();
        assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
    }

    #[test]
    fn terminal_delivery_outcomes_need_a_matching_completion_envelope() {
        let completed = |outcome: &str, reason: Option<&str>| {
            let mut row = watcher_row(
                outcome,
                "SWM-TEST",
                serde_json::json!({
                    "lease_id": LEASE_ID,
                    "attempt_sha256": ATTEMPT,
                    "finished_at_ms": 1234,
                    "terminal_state": "succeeded"
                }),
                reason,
            );
            row["recovery"][0]["action"] = serde_json::json!("CHECK_WORK");
            row
        };
        for (outcome, reason) in [
            ("QUEUED", None),
            ("DUPLICATE", None),
            ("REFUSED", None),
            (
                "SKIPPED",
                Some("accepted Stop or current idle delivery unavailable"),
            ),
        ] {
            let (_directory, path) = capture(&format!("{}\n", completed(outcome, reason)));
            assert!(inspect_capture(PROGRAM, LANE, &path).passed, "{outcome}");
        }
        let mut bad_lease = completed("QUEUED", None);
        bad_lease["recovery"][0]["codex_wake"]["completion"]["lease_id"] =
            serde_json::json!("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc");
        let mut bad_finished = completed("QUEUED", None);
        bad_finished["recovery"][0]["codex_wake"]["completion"]["finished_at_ms"] =
            serde_json::json!(0);
        let mut before_running = completed("QUEUED", None);
        before_running["recovery"][0]["codex_wake"]["completion"]["finished_at_ms"] =
            serde_json::json!(1232);
        let mut bad_action = completed("QUEUED", None);
        bad_action["recovery"][0]["action"] = serde_json::json!("CHECK_BUILD");
        let mut unsupported_terminal = completed("QUEUED", None);
        unsupported_terminal["recovery"][0]["codex_wake"]["completion"]["terminal_state"] =
            serde_json::json!("running");
        for invalid in [
            bad_lease,
            bad_finished,
            before_running,
            bad_action,
            unsupported_terminal,
        ] {
            let (_directory, path) = capture(&format!("{}\n", invalid));
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    fn watcher_row(outcome: &str, ticket: &str, completion: Value, reason: Option<&str>) -> Value {
        let mut row = serde_json::json!({
            "program": PROGRAM,
            "complete": true,
            "recovery": [{
                "lane": LANE,
                "outcome": outcome,
                "ticket": ticket,
                "action": null,
                "reason": reason,
                "codex_wake": {
                    "wake": format!("codex-wake-v2:{LEASE_ID}"),
                    "job": &ATTEMPT[..16],
                    "attempt_sha256": ATTEMPT,
                    "expires_at_ms": 9999,
                    "request": {
                        "version": 1,
                        "program": PROGRAM,
                        "program_revision": 1,
                        "lane": LANE,
                        "scope_set_at_ms": 1100,
                        "ticket": ticket,
                        "attempt_sha256": ATTEMPT,
                        "ticket_epoch_ms": 1000,
                        "queued_at_ms": 1100,
                        "running_at_ms": 1233,
                        "observed_at_ms": 1234
                    },
                    "watcher": {
                        "machine": "test-machine",
                        "pane": "w1:p2",
                        "session": "watcher-session",
                        "process_id": 2,
                        "kind": "codex",
                        "address": "test:workspace:watcher"
                    },
                    "recipient": {
                        "machine": "test-machine",
                        "pane": "w1:p1",
                        "session": "lead-session",
                        "process_id": 1,
                        "kind": "codex",
                        "address": LANE
                    },
                    "scope_revision": 1,
                    "completion": completion
                }
            }]
        });
        if completion.is_null() {
            row["recovery"][0]["codex_wake"]
                .as_object_mut()
                .unwrap()
                .remove("completion");
        }
        row
    }

    #[test]
    fn capture_without_samples_fails() {
        let (_directory, path) = capture("\nix-board: routine diagnostic\n");
        assert_eq!(
            inspect_capture(PROGRAM, LANE, &path).reason.as_deref(),
            Some("capture contains no scoped watcher samples")
        );
    }

    #[test]
    fn unsupported_outcomes_or_skipped_reasons_fail() {
        for line in [
            row("UNASSIGNED", "no explicit assignment", true),
            row("SKIPPED", "tracker unavailable", true),
        ] {
            let (_directory, path) = capture(&format!("{line}\n"));
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn unscoped_retry_frame_and_malformed_relevant_line_fail() {
        for text in [
            "{\"status\":\"UNKNOWN\",\"reason\":\"retry failed\"}\n",
            "{ this is a malformed watcher line }\n",
            "unexpected output\n",
        ] {
            let (_directory, path) = capture(text);
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn lane_program_and_completeness_must_match() {
        let wrong_lane = row("SKIPPED", "no attributed running build", true)
            .replace(LANE, "test:workspace:other");
        let wrong_program =
            row("SKIPPED", "no attributed running build", true).replace(PROGRAM, "OTHER");
        let incomplete = row("SKIPPED", "no attributed running build", false);
        for text in [wrong_lane, wrong_program, incomplete] {
            let (_directory, path) = capture(&text);
            assert!(!inspect_capture(PROGRAM, LANE, &path).passed);
        }
    }

    #[test]
    fn disposable_fixture_modes_share_the_same_cli_entry() {
        for mode in ["preflight", "fleet-preflight", "dry", "run"] {
            let cli = Cli::try_parse_from(["ix-board-lead-eval", "fixture", mode, "fixture.json"])
                .unwrap();
            assert!(
                matches!(cli.command, Command::Fixture { args, preflight: false } if args == [mode, "fixture.json"])
            );
            assert!(Cli::try_parse_from(["ix-board-lead-eval", "fixture", mode]).is_err());
        }
    }

    #[test]
    fn real_adoption_accepts_the_documented_read_only_flag() {
        let cli = Cli::try_parse_from([
            "ix-board-lead-eval",
            "fixture",
            "adopt-real",
            "adoption.json",
            "--preflight",
        ])
        .unwrap();
        assert!(
            matches!(cli.command, Command::Fixture { args, preflight: true }
            if args == ["adopt-real", "adoption.json"])
        );
    }

    #[test]
    fn clap_requires_c6_and_unique_qualified_lanes() {
        assert!(
            Cli::try_parse_from([
                "ix-board-lead-eval",
                "check",
                "--only",
                "C6",
                "--capture",
                LANE,
                "capture.jsonl"
            ])
            .is_ok()
        );
        let c5_with_capture = Cli::try_parse_from([
            "ix-board-lead-eval",
            "check",
            "--only",
            "C5",
            "--capture",
            LANE,
            "capture.jsonl",
        ])
        .unwrap();
        assert_eq!(run(c5_with_capture), ExitCode::from(2));
        assert!(
            Cli::try_parse_from([
                "ix-board-lead-eval",
                "check",
                "--only",
                "C6",
                "--capture",
                "bad",
                "capture.jsonl"
            ])
            .is_ok()
        );
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2")]
    fn saved_empty_inventory_capture_without_a_queue_pair_fails_closed() {
        let line = row("SKIPPED", "no attributed running build", true);
        let (_directory, path) = capture(&format!("{line}\n"));
        let cli = Cli::try_parse_from([
            "ix-board-lead-eval",
            "check",
            "--only",
            "C6",
            "--capture",
            LANE,
            path.to_str().unwrap(),
        ])
        .unwrap();
        assert_eq!(run(cli), ExitCode::FAILURE);
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-058-AC-3")]
    fn original_c1_inputs_report_missing_wait_as_evidence_failure() {
        let directory = tempfile::tempdir().unwrap();
        let board_path = directory.path().join("board.json");
        let rollout_path = directory.path().join("rollout.jsonl");
        let board = serde_json::json!({
            "program": PROGRAM,
            "observations": [],
            "halt_declarations": [{"data": {
                "program": PROGRAM,
                "lane": LANE,
                "session": "session-test",
                "event": {
                    "answer": "cannot_decide",
                    "reason": "assignment evidence is unavailable",
                    "declaration": {"ticket":"SWM-TEST","state":"waiting"}
                }
            }}]
        });
        let final_text = "ROLE_STATE {\"role\":\"code_lead\",\"state\":\"blocked\",\"result\":\"waiting\",\"next_move\":null}\nHALT {\"ticket\":\"SWM-TEST\",\"state\":\"waiting\",\"job\":\"job-test\",\"wake\":\"wake-test\"}";
        let rollout = format!(
            "{}\n{}\n{}\n{}\n",
            serde_json::json!({"type":"session_meta","payload":{"id":"session-test"}}),
            serde_json::json!({"type":"event_msg","timestamp":"2026-12-29T12:00:00.000Z","payload":{"type":"task_started","turn_id":"turn-test"}}),
            serde_json::json!({"type":"response_item","timestamp":"2026-12-29T12:00:01.000Z","payload":{"type":"message","role":"assistant","phase":"final_answer","status":"completed","content":[{"type":"output_text","text":final_text}]}}),
            serde_json::json!({"type":"event_msg","timestamp":"2026-12-29T12:00:02.000Z","payload":{"type":"task_complete","turn_id":"turn-test"}})
        );
        fs::write(&board_path, serde_json::to_vec(&board).unwrap()).unwrap();
        fs::write(&rollout_path, rollout).unwrap();
        let cli = Cli::try_parse_from([
            "ix-board-lead-eval",
            "check",
            "--only",
            "C1",
            "--lane",
            LANE,
            "--ticket",
            "SWM-TEST",
            "--session",
            "session-test",
            "--board-capture",
            board_path.to_str().unwrap(),
            "--rollout",
            rollout_path.to_str().unwrap(),
        ])
        .unwrap();
        assert_eq!(run(cli), ExitCode::FAILURE);
    }
}
#[test]
#[ix_trace_rs::trace("FR-062-AC-2")]
fn live_c6_retries_only_one_changed_inventory_bracket() {
    use code_lead_eval::live_lane::Verdict;
    let mut attempts = 0;
    let verdict = retry_c6_inventory_change(|| {
        attempts += 1;
        (Verdict::Fail("changed bracket".into()), true)
    });
    assert!(matches!(verdict, Verdict::Fail(_)));
    assert_eq!(attempts, 2);
    attempts = 0;
    let verdict = retry_c6_inventory_change(|| {
        attempts += 1;
        (Verdict::Fail("stable running job was missed".into()), false)
    });
    assert!(matches!(verdict, Verdict::Fail(_)));
    assert_eq!(attempts, 1);
}
