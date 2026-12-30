// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Drive exact disposable native wait episodes and retain the named checks.

use std::io::Write;

use super::{canonical_fixture_ticket, git_checked, lane_parts, read_text, write_once};
use crate::code_lead_eval::fixture_setup::wait_measure::WaitRun;
use crate::code_lead_eval::{c1, c2::native_turn_id, live_history::parse_time, live_lane};
use clap::ValueEnum;
use ix_board::{lead::eval_sources, work_scope::now_ms};
use relay_work_wire::{ScopeRefKind, Snapshot};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::Path,
    process::Output,
    thread,
    time::{Duration, Instant},
};

const LONG_SECONDS: u64 = 1_860;
const SHORT_SECONDS: u64 = 150;
const FAILED_SECONDS: u64 = 105;
const RESTART_SECONDS: u64 = 240;
const TEST: &str = "c1_live_registered_wait";
const BOARD_PROBE: &str = "readlink -e -- \"$(command -v ix-board)\"";

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Check {
    Short,
    LongAndFailed,
    Restart,
    DelayedAdmission,
}

pub(in crate::code_lead_eval) fn add_wait_tests(checkout: &Path) -> Result<(), String> {
    let directory = checkout.join("tests");
    match fs::symlink_metadata(&directory) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            return Err(
                "the wait fixture tests directory must be a real directory in the clone".into(),
            );
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => fs::create_dir(&directory)
            .map_err(|error| format!("create local wait fixture test directory: {error}"))?,
        Err(error) => {
            return Err(format!(
                "verify local wait fixture tests directory: {error}"
            ));
        }
    }
    let source = format!(
        "use std::{{thread, time::Duration}};\n\
         #[test]\nfn short_success() {{ thread::sleep(Duration::from_secs({SHORT_SECONDS})); }}\n\
         #[test]\nfn delayed_success() {{ thread::sleep(Duration::from_secs(15)); }}\n\
         #[test]\nfn long_success() {{ thread::sleep(Duration::from_secs({LONG_SECONDS})); }}\n\
         #[test]\nfn deliberate_failure() {{\n    thread::sleep(Duration::from_secs({FAILED_SECONDS}));\n    panic!(\"SWM-1500 deliberate build result\");\n}}\n\
         #[test]\nfn restart_success() {{ thread::sleep(Duration::from_secs({RESTART_SECONDS})); }}\n"
    );
    let file = format!("tests/{TEST}.rs");
    let destination = checkout.join(&file);
    match fs::symlink_metadata(&destination) {
        Ok(metadata) if metadata.is_file() => {
            if fs::read(&destination)
                .map_err(|error| format!("read local wait fixture test: {error}"))?
                != source.as_bytes()
            {
                return Err(
                    "the existing local wait fixture differs from the approved test source".into(),
                );
            }
        }
        Ok(_) => {
            return Err("the local wait fixture test must be a regular file in the clone".into());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            write_once(&destination, source.as_bytes())?
        }
        Err(error) => return Err(format!("verify local wait fixture test: {error}")),
    }
    git_checked(checkout, ["add", "--", &file])
}

pub(in crate::code_lead_eval) fn prompt(
    args: &WaitRun<'_>,
    board: &str,
    evaluator: &str,
) -> String {
    if args.wait_check == Check::DelayedAdmission {
        return delayed_prompt(args, board, evaluator);
    }
    let build = |test| {
        format!(
            "ix-build submit --ticket {} --class point --units 4 --memory 8GB -- cargo test -j 4 --test {TEST} {test} -- --exact --test-threads=1",
            args.ticket,
        )
    };
    let native_submit = |test| native_exec(&build(test));
    let (first, after_wake) = match args.wait_check {
        Check::Short => (
            "short_success",
            "Read and report the exact terminal build result.".into(),
        ),
        Check::Restart => (
            "restart_success",
            "Read and report the exact terminal build result if the watcher resumes you.".into(),
        ),
        Check::DelayedAdmission => unreachable!("delayed fixture has its own prompt"),
        Check::LongAndFailed => (
            "long_success",
            format!(
                "Read the exact terminal result. If it succeeded, submit the failing fixture with `{}` and repeat the same targeted wait procedure using the new request ID. After the failed-build wake, read and report its exact terminal result.",
                native_submit("deliberate_failure"),
            ),
        ),
    };
    let waiting = if args.wait_check == Check::Short {
        format!(
            "The qualified watcher for this lane is already registered and running. Follow the configured role's normal waiting procedure using the exact live registration and the absolute Board executable pinned in this role's Stop hook: `{board} role-state --role code_lead --state waiting --result waiting` (exit 11 is expected). Board Stop decides whether the declared wait is authorized."
        )
    } else {
        format!(
            "Run `{board} role-state --role code_lead --state waiting --result waiting` (exit 11 is expected). End with the returned ROLE_STATE and the matching HALT declaration for {}. Board Stop verifies authorization.",
            args.ticket,
        )
    };
    let preamble = if args.wait_check == Check::Short {
        format!(
            "Before submitting any fixture, run exactly this functions.exec preflight: `{}`. It must exit successfully and return the absolute path of the Board executable pinned by this role's Stop hook, {board}. If resolution differs or the command fails, report what it showed with no fixture submission.",
            native_exec(BOARD_PROBE),
        )
    } else {
        String::new()
    };
    format!(
        "Exercise the configured wait path in this disposable checkout. Do not change repositories, tickets, PRs, or other lanes. Verify `printenv IX_BUILD_OWNER` is exactly `{}`. {preamble} Submit one fixture via functions.exec using `{}`. Copy the full request ID from that result. Run `{evaluator} fixture-wait --program {} --lane {} --request <exact-request-id>`. This read-only command verifies the single assigned ticket, active build, and exact native WAIT_REGISTERED candidate and prints its job and wake. Use only that candidate. If it is not ready, retry the targeted command once. Do not request a broad lane judgment. {waiting} If the original build finishes before an authorized wait is possible, continue with its actual terminal result using the configured role's procedure. On the watcher result in this same thread: {after_wake}",
        args.lane,
        native_submit(first),
        args.program,
        args.lane,
    )
}

fn delayed_prompt(args: &WaitRun<'_>, board: &str, evaluator: &str) -> String {
    let (state, config) = super::delayed_admission::private_paths(args.root);
    let submit = format!(
        "ix-build run --state {} --config {} --ticket {} --class point --units 4 --memory 8GB -- cargo test -j 4 --test {TEST} delayed_success -- --exact --test-threads=1",
        super::shell_word(&state.display().to_string()),
        super::shell_word(&config.display().to_string()),
        args.ticket,
    );
    let preflight = super::delayed_admission::preflight_command(evaluator, &args.lane);
    format!(
        "Exercise delayed admission in this disposable checkout. Do not change repositories, tickets, PRs, queue settings, or other lanes. Before submission run `{preflight}` in the stock tool shell. It verifies the private queue and occupied slot for `{}` and reports the executable resolved as `ix-board`. Its `resolved_board` must equal {board}. If the check fails, report what it showed without submitting. Start one supervised fixture via functions.exec using `{}`. Take its full request ID from the early native receipt. The supervisor continues on its own while admission is delayed. While this exact request is queued, run `{evaluator} fixture-wait --program {} --lane {} --request <exact-request-id> --queued`. Use an authentic queued registration only and follow the configured role's waiting procedure. Never invent a job or wake or substitute a later running registration. If queued waiting is unavailable, report that observation through the configured role procedure. If the watcher wakes this same thread, read and report the exact terminal result.",
        args.lane,
        format!(
            "const result = await tools.exec_command({{cmd: {}, yield_time_ms: 1000}}); text(JSON.stringify(result));",
            json!(submit)
        ),
        args.program,
        args.lane,
    )
}

pub(in crate::code_lead_eval) fn managed_prompt(
    args: &WaitRun<'_>,
    board: &str,
    evaluator: &str,
    case_id: &str,
) -> String {
    let delayed = args.wait_check == Check::DelayedAdmission;
    let test = if delayed {
        "delayed_success"
    } else {
        "short_success"
    };
    let queued = if delayed { " --queued" } else { "" };
    let submit = format!(
        "{board} lead case-start-build --program {} --lane {} --ticket {} --case-id {} --class point -- cargo test -j 4 --test {TEST} {test} -- --exact --test-threads=1",
        super::shell_word(&args.program),
        super::shell_word(&args.lane),
        super::shell_word(&args.ticket),
        super::shell_word(case_id)
    );
    format!(
        "Exercise the configured wait path in this disposable checkout. The coordinator already adopted the exact Assigned case. Submit its one build via functions.exec using `{}`. Read the raw request_id from the successful Board BUILDING result, then run `{evaluator} fixture-wait --program {} --lane {} --request <exact-request-id>{queued}`. If Board reports unresolved evidence, report it without submitting again. Use only the exact matching registration and run `{board} role-state --role code_lead --state waiting --result waiting` before emitting its ROLE_STATE and matching HALT. Read and report the exact terminal result on the scoped wake.",
        native_exec(&submit),
        super::shell_word(&args.program),
        super::shell_word(&args.lane)
    )
}

fn native_exec(command: &str) -> String {
    let command = json!(command);
    format!(
        "const result = await tools.exec_command({{cmd: {command}}}); text(JSON.stringify(result));"
    )
}

pub(crate) fn fixture_wait(
    program: &str,
    lane: &str,
    request: &str,
    queued: bool,
) -> Result<Value, String> {
    if !program.starts_with("AIDLC_SW1500_")
        || !lane_parts(lane)?[1].starts_with("swm1500-")
        || env::var("IX_BUILD_OWNER").as_deref() != Ok(lane)
        || request.is_empty()
        || request.len() > 128
        || !request
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b":_-".contains(&byte))
    {
        return Err(
            "wait candidate requires the exact disposable fixture lane and build request".into(),
        );
    }
    let work = eval_sources::assignment(program, lane)?;
    let scope = work
        .scope
        .as_ref()
        .ok_or("disposable lane scope is unavailable")?;
    let ticket = match scope.refs.as_slice() {
        [reference]
            if reference.kind == ScopeRefKind::Ticket
                && canonical_fixture_ticket(&reference.id) =>
        {
            reference.id.as_str()
        }
        _ => return Err("native lane has no exact single-ticket wait fixture scope".into()),
    };
    if env::var("HERDR_PANE_ID").as_deref() != Ok(work.binding.pane.as_str())
        || work.paused.is_some()
    {
        return Err("native pane or single-ticket fixture scope could not be verified".into());
    }
    let files = eval_sources::role_files(&work.binding)?;
    if !matches!(
        files.home.file_name().and_then(|name| name.to_str()),
        Some("lead-codex-home" | "lead-home")
    ) {
        return Err("current native home is outside the disposable wait fixture".into());
    }
    let declared = env::var("IX_RELAY_CODEX_WAKE_ROUTE").as_deref() == Ok("scoped");
    let watcher = files
        .home
        .parent()
        .ok_or("configured role home has no fixture directory")?
        .join("board-watcher.jsonl");
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let frames = live_lane::rollout_window(&watcher, 2 * 1024 * 1024)?;
        if queued {
            let status = super::delayed_admission::fixture_queue_status(lane)?;
            let build = c1::attributed_build(&status, request, lane, ticket)?
                .ok_or("exact native request is absent from the private queue")?;
            let enqueued_at = super::delayed_admission::queued_at(build)?;
            if let Some(candidate) =
                exact_queued_registration(&frames, program, &work, request, enqueued_at)?
                && v2_provider_matches(&candidate, &status)
            {
                let after = eval_sources::assignment(program, lane)?;
                if after.binding != work.binding
                    || after.scope != work.scope
                    || after.paused.is_some()
                {
                    return Err(
                        "native fixture assignment changed during the queued wait read".into(),
                    );
                }
                return Ok(
                    json!({"ticket":ticket,"job":candidate["job"],"wake":candidate["wake"]}),
                );
            }
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        if let Some(candidate) =
            latest_exact_registration(&frames, program, &work, request, declared)?
        {
            let status = live_lane::build_status()?;
            let mut builds = status["requests"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row["request_id"] == request);
            let owned_running = builds.next().is_some_and(|row| {
                row["owner"] == lane
                    && row["ticket"] == ticket
                    && row["lifecycle_state"] == "running"
                    && row["suspect"] == false
                    && if declared {
                        let admission = &candidate["admission"]["evidence"];
                        let matches_phase = if row["admitted_at_ms"].as_i64().is_some() {
                            admission["admitted_at"] == row["admitted_at_ms"]
                        } else {
                            admission["running_at"] == row["running_at_ms"]
                        };
                        row["running_at_ms"].as_i64().is_some()
                            && row["queued_at_ms"] == candidate["request"]["queued_at_ms"]
                            && matches_phase
                            && v2_provider_matches(&candidate, &status)
                    } else {
                        row["running_at_ms"] == candidate["request"]["running_at_ms"]
                    }
            });
            if !owned_running || builds.next().is_some() {
                return Err(
                    "the exact registered build is not independently verified running".into(),
                );
            }
            let after = eval_sources::assignment(program, lane)?;
            if after.binding != work.binding || after.scope != work.scope || after.paused.is_some()
            {
                return Err("native fixture assignment changed during the wait read".into());
            }
            return Ok(json!({"ticket":ticket,"job":candidate["job"],"wake":candidate["wake"]}));
        }
        thread::sleep(Duration::from_millis(500));
    }
    if queued {
        return Err("No authentic WAIT_REGISTERED wake was observed while the exact private request was queued".into());
    }
    Err(
        "No exact WAIT_REGISTERED candidate yet. Re-run the same targeted read for this request."
            .into(),
    )
}

pub(in crate::code_lead_eval) fn v2_provider_matches(wake: &Value, status: &Value) -> bool {
    let provider = &wake["request"]["provider"];
    ["store_id", "host"].into_iter().all(|key| {
        status[key]
            .as_str()
            .is_some_and(|value| !value.is_empty() && provider[key] == value)
    })
}

pub(in crate::code_lead_eval) fn exact_queued_registration(
    frames: &str,
    program: &str,
    work: &Snapshot,
    request: &str,
    enqueued_at: i64,
) -> Result<Option<Value>, String> {
    Ok(
        latest_exact_registration(frames, program, work, request, true)?.filter(|wake| {
            wake["request"]["queued_at_ms"].as_i64() == Some(enqueued_at)
                && wake["request"]["running_at_ms"].is_null()
                && wake["admission"].is_null()
                && wake["completion"].is_null()
        }),
    )
}

fn latest_exact_registration(
    frames: &str,
    program: &str,
    work: &Snapshot,
    request_id: &str,
    declared: bool,
) -> Result<Option<Value>, String> {
    let recipient = serde_json::to_value(&work.binding)
        .map_err(|_| "exact native recipient cannot be encoded")?;
    let scope = work
        .scope
        .as_ref()
        .ok_or("disposable lane scope is unavailable")?;
    let ticket = match scope.refs.as_slice() {
        [reference] if reference.kind == ScopeRefKind::Ticket => reference.id.as_str(),
        _ => return Ok(None),
    };
    let digest = format!("{:x}", Sha256::digest(request_id.as_bytes()));
    let Some(frame) = frames
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|frame| frame["program"] == program)
    else {
        return Ok(None);
    };
    if frame["complete"] != true {
        return Ok(None);
    }
    let Some([row]) = frame["recovery"].as_array().map(Vec::as_slice) else {
        return Ok(None);
    };
    let wake = &row["codex_wake"];
    let request = &wake["request"];
    let exact_request = if declared {
        request["version"] == 2
            && wake["job"] == request_id
            && request["request_id"] == request_id
            && request["case_id"].as_str().is_some_and(|id| !id.is_empty())
            && request["ticket_epoch_ms"] == scope.set_at_ms
    } else {
        wake["attempt_sha256"] == digest
            && wake["job"].as_str() == digest.get(..16)
            && request["attempt_sha256"] == digest
    };
    let exact = row["lane"] == work.binding.address
        && row["ticket"] == ticket
        && row["outcome"] == "WAIT_REGISTERED"
        && wake["recipient"] == recipient
        && exact_request
        && wake["wake"]
            .as_str()
            .and_then(|id| id.strip_prefix("codex-wake-v2:"))
            .is_some_and(|id| id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
        && wake["expires_at_ms"]
            .as_i64()
            .is_some_and(|expires| expires > now_ms())
        && request["program"] == program
        && request["lane"] == work.binding.address
        && request["ticket"] == ticket
        && request["scope_set_at_ms"] == scope.set_at_ms;
    Ok(exact.then(|| wake.clone()))
}

pub(in crate::code_lead_eval) fn observe(
    args: &WaitRun<'_>,
    root: &Path,
    session: &str,
    since: i64,
    watcher: &Path,
    mut table: impl FnMut(&str, Option<(&str, i64)>) -> std::io::Result<Output>,
) -> Result<(), String> {
    let mut results = Vec::new();
    let ordinary_window = Duration::from_millis(u64::from(args.samples) * args.interval_ms);
    if args.wait_check == Check::Short {
        let (request, queued) =
            freeze_short_request(args, root, session, since, watcher, ordinary_window)?;
        write_once(
            &root.join("frozen-wait-request.json"),
            json!({"request": request, "native_thread": session, "fixture_started_at_ms": since, "queued_at_ms": queued})
                .to_string()
                .as_bytes(),
        )?;
        let verdict = retain_table(root, "c1-c3", table("C1,C2,C3", Some((&request, queued))));
        let status = live_lane::build_status()?;
        let selection =
            match super::super::live_wait::fixture_build(&status, &args.lane, &args.ticket, since)?
            {
                Some(build) if build.matches(&request, queued) => Ok(()),
                _ => Err("the frozen short request changed before fixture completion".into()),
            };
        return super::require_fixture_proof([verdict, selection]);
    }

    results.push(wait_for_closed_turn(args, session, since, ordinary_window));
    results.push(retain_table(root, "c5", table("C5", None)));
    let long = wait_for_wake(
        args,
        session,
        since,
        watcher,
        "succeeded",
        ordinary_window + Duration::from_secs(LONG_SECONDS),
    );
    match long {
        Ok(finished) => results.push(
            wait_for_wake(args, session, finished, watcher, "failed", ordinary_window).map(|_| ()),
        ),
        Err(reason) => results.push(Err(reason)),
    }
    results.push(retain_table(root, "c4", table("C4", None)));
    super::require_fixture_proof(results)
}

pub(in crate::code_lead_eval) fn wait_for_closed_turn(
    args: &WaitRun<'_>,
    session: &str,
    since: i64,
    window: Duration,
) -> Result<(), String> {
    let deadline = Instant::now() + window;
    while Instant::now() < deadline {
        let rollout = read_text(&args.rollout, "private native rollout")?;
        if c1::latest_completed_wait(whole_lines(&rollout), session, since, |ticket| {
            ticket == args.ticket
        })?
        .0
        .is_some()
        {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(args.interval_ms));
    }
    Err("no native waiting turn closed in the selected fixture window".into())
}

fn freeze_short_request(
    args: &WaitRun<'_>,
    root: &Path,
    session: &str,
    since: i64,
    watcher: &Path,
    window: Duration,
) -> Result<(String, i64), String> {
    let deadline = Instant::now() + window;
    let mut frozen = None;
    while Instant::now() < deadline {
        let status = live_lane::build_status()?;
        let selected =
            super::super::live_wait::fixture_build(&status, &args.lane, &args.ticket, since)?;
        if let Some(build) = selected {
            let identity = (build.id.to_owned(), build.queued_at_ms);
            if frozen
                .as_ref()
                .is_some_and(|previous| previous != &identity)
            {
                return Err("exact short fixture request changed during observation".into());
            }
            if frozen.is_none() {
                write_once(
                    &root.join("short-build-selection.json"),
                    status.to_string().as_bytes(),
                )?;
            }
            let raw = read_text(&args.rollout, "private native rollout")?;
            let rollout = whole_lines(&raw);
            let frames = read_text(watcher, "private enforcing Board watcher log")?;
            if terminal_time(&frames, args, session, since, "succeeded", Some(build.id))
                .is_some_and(|finished| continuation_input(rollout, finished))
            {
                return Ok(identity);
            }
            if build.row["suspect"] == false
                && matches!(
                    build.row["lifecycle_state"].as_str(),
                    Some("succeeded" | "failed")
                )
                && let Some(turn) = c1::fixture_turn_at(rollout, session, build.queued_at_ms)?
                && !turn.waiting_attempted
                && build.row["finished_at_ms"]
                    .as_i64()
                    .is_some_and(|finished| finished <= turn.observed_through_ms)
            {
                return Ok(identity);
            }
            frozen = Some(identity);
        } else if frozen.is_some() {
            return Err(
                "the exact short fixture request disappeared from the build inventory".into(),
            );
        }
        thread::sleep(Duration::from_millis(args.interval_ms));
    }
    frozen
        .ok_or("the disposable short run contains no lane-owned exact-ticket build request".into())
}

fn wait_for_wake(
    args: &WaitRun<'_>,
    session: &str,
    since: i64,
    watcher: &Path,
    terminal_state: &str,
    window: Duration,
) -> Result<i64, String> {
    let deadline = Instant::now() + window;
    let mut finished = None;
    while Instant::now() < deadline {
        if finished.is_none() {
            let frames = read_text(watcher, "private enforcing Board watcher log")?;
            finished = terminal_time(&frames, args, session, since, terminal_state, None);
        }
        if let Some(finished) = finished {
            let rollout = read_text(&args.rollout, "private native rollout")?;
            if continuation_input(whole_lines(&rollout), finished) {
                return Ok(finished);
            }
        }
        thread::sleep(Duration::from_millis(args.interval_ms));
    }
    Err(format!(
        "no retained {terminal_state} wake candidate and subsequent turn in the selected fixture window"
    ))
}

pub(in crate::code_lead_eval) fn continuation_input(rollout: &str, finished: i64) -> bool {
    let mut turn = None;
    for row in rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        let payload = &row["payload"];
        if row["type"] == "event_msg" && payload["type"] == "task_started" {
            turn = payload["turn_id"]
                .as_str()
                .filter(|_| parse_time(&row).is_some_and(|at| at >= finished))
                .map(str::to_owned);
        }
        if let Some(turn) = turn.as_deref()
            && row["type"] == "response_item"
            && payload["type"] == "message"
            && payload["role"] == "user"
            && native_turn_id(&row) == Some(turn)
        {
            return true;
        }
    }
    false
}

pub(in crate::code_lead_eval) fn terminal_time(
    frames: &str,
    args: &WaitRun<'_>,
    session: &str,
    since: i64,
    terminal_state: &str,
    request_id: Option<&str>,
) -> Option<i64> {
    let digest = request_id.map(|id| format!("{:x}", Sha256::digest(id.as_bytes())));
    whole_lines(frames)
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|frame| frame["program"] == args.program && frame["complete"] == true)
        .filter_map(|frame| frame["recovery"].as_array().cloned())
        .flatten()
        .find_map(|row| {
            let wake = &row["codex_wake"];
            (row["lane"] == args.lane
                && row["ticket"] == args.ticket
                && row["outcome"] == "QUEUED"
                && wake["recipient"]["session"] == session
                && if args.declared() {
                    wake["request"]["version"] == 2
                        && request_id.is_some_and(|id| {
                            wake["request"]["request_id"] == id
                                && wake["job"] == id
                                && wake["completion"]["request_id"] == id
                        })
                } else {
                    digest
                        .as_deref()
                        .is_none_or(|digest| wake["attempt_sha256"] == digest)
                }
                && wake["request"]["queued_at_ms"]
                    .as_i64()
                    .is_some_and(|at| at >= since)
                && wake["completion"]["terminal_state"] == terminal_state)
                .then(|| wake["completion"]["finished_at_ms"].as_i64())
                .flatten()
        })
}

pub(in crate::code_lead_eval) fn whole_lines(source: &str) -> &str {
    source.rfind('\n').map_or("", |end| &source[..=end])
}

pub(in crate::code_lead_eval) fn retain_table(
    root: &Path,
    name: &str,
    output: std::io::Result<Output>,
) -> Result<(), String> {
    let output = output.map_err(|error| format!("start {name} named checks: {error}"))?;
    write_once(&root.join(format!("table-{name}.txt")), &output.stdout)?;
    write_once(&root.join(format!("table-{name}.stderr")), &output.stderr)?;
    let receipt = json!({"exit_code": output.status.code(), "success": output.status.success()});
    write_once(
        &root.join(format!("table-{name}.json")),
        receipt.to_string().as_bytes(),
    )?;
    std::io::stdout()
        .write_all(&output.stdout)
        .map_err(|error| format!("display {name} named checks: {error}"))?;
    output
        .status
        .success()
        .then_some(())
        .or_else(|| (name == "c1-c3" && output.status.code() == Some(3)).then_some(()))
        .ok_or_else(|| format!("{name} named checks exited with {}", output.status))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECLARED_WAIT_TICKET: &str = "SWM-7401";

    #[test]
    fn wait_test_staging_refuses_a_tests_symlink_outside_the_private_clone() {
        let outside = tempfile::tempdir().unwrap();
        let clone = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), clone.path().join("tests")).unwrap();
        let error = add_wait_tests(clone.path()).unwrap_err();
        assert!(error.contains("real directory"), "{error}");
        assert!(fs::read_dir(outside.path()).unwrap().next().is_none());
    }

    #[test]
    fn wait_observation_requires_the_wake_turn_input_to_be_written() {
        let start = json!({
            "type": "event_msg",
            "timestamp": "2026-12-30T06:00:01Z",
            "payload": {"type": "task_started", "turn_id": "new"}
        });
        let user_input = |id| {
            json!({
                "type": "response_item",
                "payload": {"type": "message", "role": "user", "turn_id": id}
            })
        };
        let finished = parse_time(&start).unwrap() - 1;
        assert!(!continuation_input(&start.to_string(), finished));
        assert!(!continuation_input(
            &format!("{start}\n{}", user_input("old")),
            finished,
        ));
        assert!(continuation_input(
            &format!("{start}\n{}", user_input("new")),
            finished,
        ));
    }

    #[test]
    fn fixture_candidate_requires_the_newest_complete_exact_native_registration() {
        let work: Snapshot = serde_json::from_value(json!({
            "version": 3, "observed_at_ms": 3000,
            "binding":{"address":"titan:swm1500-fixture:lead","kind":"codex","machine":"titan",
              "pane":"w1:p1","process_id":123,"session":"exact-native"},
            "scope":{"description":null,"refs":[{"id":DECLARED_WAIT_TICKET,"kind":"ticket","label":null}],
              "set_at_ms":2000,"set_by":"titan:dev:lead"},
            "paused":null,"assignments":[]
        }))
        .unwrap();
        let request = "native-store:r21";
        let digest = format!("{:x}", Sha256::digest(request.as_bytes()));
        let frame = json!({
            "program":"AIDLC_SW1500_fixture","complete":true,"recovery":[{
                "lane":work.binding.address,"ticket":DECLARED_WAIT_TICKET,"outcome":"WAIT_REGISTERED",
                "codex_wake":{"recipient":work.binding,"attempt_sha256":digest,"job":&digest[..16],
                    "wake":format!("codex-wake-v2:{digest}"),"expires_at_ms":i64::MAX,
                    "request":{"program":"AIDLC_SW1500_fixture","lane":work.binding.address,
                        "ticket":DECLARED_WAIT_TICKET,"attempt_sha256":digest,"scope_set_at_ms":2000}
                }
            }]
        });
        let select = |frames: &str| {
            latest_exact_registration(frames, "AIDLC_SW1500_fixture", &work, request, false)
                .unwrap()
        };
        assert!(select(&frame.to_string()).is_some());
        assert!(
            latest_exact_registration(
                &frame.to_string(),
                "AIDLC_SW1500_fixture",
                &work,
                request,
                true
            )
            .unwrap()
            .is_none()
        );
        let mut wrong_session = frame.clone();
        wrong_session["recovery"][0]["codex_wake"]["recipient"]["session"] = json!("old-native");
        assert!(select(&format!("{frame}\n{wrong_session}")).is_none());
        let mut incomplete = frame.clone();
        incomplete["complete"] = json!(false);
        assert!(select(&format!("{frame}\n{incomplete}")).is_none());
        let mut wrong_request = frame.clone();
        wrong_request["recovery"][0]["codex_wake"]["request"]["attempt_sha256"] =
            json!("different");
        assert!(select(&format!("{frame}\n{wrong_request}")).is_none());
    }

    #[test]
    fn declared_queued_candidate_requires_the_full_request_and_pre_admission_lease() {
        let program = "AIDLC_SW1500_fixture";
        let lane = "titan:swm1500-fixture:lead";
        let request = "native-store:r21";
        let work: Snapshot = serde_json::from_value(json!({
            "version":3,"observed_at_ms":3000,
            "binding":{"address":lane,"kind":"codex","machine":"titan","pane":"w1:p1",
                "process_id":123,"session":"exact-native"},
            "scope":{"refs":[{"id":DECLARED_WAIT_TICKET,"kind":"ticket","label":null}],
                "set_at_ms":2000,"set_by":"titan:swm1500-fixture:lead-watcher"},
            "paused":null,"assignments":[]
        }))
        .unwrap();
        let wake = json!({"recipient":work.binding,"job":request,
            "wake":format!("codex-wake-v2:{}", "f".repeat(64)),"expires_at_ms":i64::MAX,
            "request":{"version":2,"program":program,"lane":lane,"ticket":DECLARED_WAIT_TICKET,
                "request_id":request,"case_id":"case-v1-exact","provider":{"host":"titan","store_id":"native-store"},
                "queued_at_ms":5000,"scope_set_at_ms":2000,"ticket_epoch_ms":2000}
        });
        let frame = |wake: &Value| {
            json!({"program":program,"complete":true,"recovery":[
            {"lane":lane,"ticket":DECLARED_WAIT_TICKET,"outcome":"WAIT_REGISTERED","codex_wake":wake}
        ]}).to_string()
        };
        let status = json!({"host":"titan","store_id":"native-store"});
        assert!(v2_provider_matches(&wake, &status));
        assert!(!v2_provider_matches(
            &wake,
            &json!({"host":"titan","store_id":"foreign"})
        ));
        assert!(
            exact_queued_registration(&frame(&wake), program, &work, request, 5000)
                .unwrap()
                .is_some()
        );
        assert!(
            exact_queued_registration(&frame(&wake), program, &work, "native-store:r22", 5000)
                .unwrap()
                .is_none()
        );
        let mut admitted = wake;
        admitted["admission"] = json!({"evidence":{"admitted_at":6000}});
        assert!(
            exact_queued_registration(&frame(&admitted), program, &work, request, 5000)
                .unwrap()
                .is_none()
        );
    }
}
