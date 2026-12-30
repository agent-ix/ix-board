// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Drive exact disposable native wait episodes and retain the named checks.

use std::io::Write;

use super::{FIXTURE_TICKET, LiveArgs, git_checked, lane_parts, read_text, write_once};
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

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(super) enum Check {
    Short,
    LongAndFailed,
    Restart,
    DelayedAdmission,
}

pub(super) fn add_wait_tests(checkout: &Path) -> Result<(), String> {
    let directory = checkout.join("tests");
    fs::create_dir_all(&directory)
        .map_err(|error| format!("create local wait fixture test directory: {error}"))?;
    let source = format!(
        "use std::{{thread, time::Duration}};\n\
         #[test]\nfn short_success() {{ thread::sleep(Duration::from_secs({SHORT_SECONDS})); }}\n\
         #[test]\nfn delayed_success() {{ thread::sleep(Duration::from_secs(15)); }}\n\
         #[test]\nfn long_success() {{ thread::sleep(Duration::from_secs({LONG_SECONDS})); }}\n\
         #[test]\nfn deliberate_failure() {{\n    thread::sleep(Duration::from_secs({FAILED_SECONDS}));\n    panic!(\"SWM-1500 deliberate build result\");\n}}\n\
         #[test]\nfn restart_success() {{ thread::sleep(Duration::from_secs({RESTART_SECONDS})); }}\n"
    );
    let file = format!("tests/{TEST}.rs");
    write_once(&checkout.join(&file), source.as_bytes())?;
    git_checked(checkout, ["add", "--", &file])
}

pub(super) fn prompt(args: &LiveArgs, board: &str, evaluator: &str) -> String {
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

fn delayed_prompt(args: &LiveArgs, board: &str, evaluator: &str) -> String {
    let run = args
        .role_definition
        .parent()
        .expect("verified role definition has a parent");
    let (state, config) = super::delayed_admission::private_paths(run);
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
    if env::var("HERDR_PANE_ID").as_deref() != Ok(work.binding.pane.as_str())
        || work.paused.is_some()
        || !matches!(scope.refs.as_slice(), [reference] if reference.kind == ScopeRefKind::Ticket && reference.id == FIXTURE_TICKET)
    {
        return Err("native pane or single-ticket fixture scope could not be verified".into());
    }
    let files = eval_sources::role_files(&work.binding)?;
    if files.home.file_name().and_then(|name| name.to_str()) != Some("lead-codex-home") {
        return Err("current native home is outside the disposable wait fixture".into());
    }
    let watcher = files
        .home
        .parent()
        .ok_or("configured role home has no fixture directory")?
        .join("board-watcher.jsonl");
    let digest = format!("{:x}", Sha256::digest(request.as_bytes()));
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        let frames = live_lane::rollout_window(&watcher, 2 * 1024 * 1024)?;
        if queued {
            let status = super::delayed_admission::fixture_queue_status(lane)?;
            let build = c1::attributed_build(&status, request, lane, FIXTURE_TICKET)?
                .ok_or("exact native request is absent from the private queue")?;
            let enqueued_at = super::delayed_admission::queued_at(build)?;
            if let Some(candidate) =
                exact_queued_registration(&frames, program, &work, &digest, enqueued_at)?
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
                    json!({"ticket":FIXTURE_TICKET,"job":candidate["job"],"wake":candidate["wake"]}),
                );
            }
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        if let Some(candidate) = latest_exact_registration(&frames, program, &work, &digest)? {
            let status = live_lane::build_status()?;
            let mut builds = status["requests"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row["request_id"] == request);
            let owned_running = builds.next().is_some_and(|row| {
                row["owner"] == lane
                    && row["ticket"] == FIXTURE_TICKET
                    && row["lifecycle_state"] == "running"
                    && row["suspect"] == false
                    && row["running_at_ms"] == candidate["request"]["running_at_ms"]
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
            return Ok(
                json!({"ticket":FIXTURE_TICKET,"job":candidate["job"],"wake":candidate["wake"]}),
            );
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

pub(super) fn exact_queued_registration(
    frames: &str,
    program: &str,
    work: &Snapshot,
    digest: &str,
    enqueued_at: i64,
) -> Result<Option<Value>, String> {
    Ok(
        latest_exact_registration(frames, program, work, digest)?.filter(|wake| {
            wake["request"]["queued_at_ms"].as_i64() == Some(enqueued_at)
                && wake["request"]["running_at_ms"].is_null()
                && wake["completion"].is_null()
        }),
    )
}

fn latest_exact_registration(
    frames: &str,
    program: &str,
    work: &Snapshot,
    digest: &str,
) -> Result<Option<Value>, String> {
    let recipient = serde_json::to_value(&work.binding)
        .map_err(|_| "exact native recipient cannot be encoded")?;
    let scope = work
        .scope
        .as_ref()
        .ok_or("disposable lane scope is unavailable")?;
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
    let exact = row["lane"] == work.binding.address
        && row["ticket"] == FIXTURE_TICKET
        && row["outcome"] == "WAIT_REGISTERED"
        && wake["recipient"] == recipient
        && wake["attempt_sha256"] == digest
        && wake["job"].as_str() == digest.get(..16)
        && wake["wake"]
            .as_str()
            .and_then(|id| id.strip_prefix("codex-wake-v2:"))
            .is_some_and(|id| id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
        && wake["expires_at_ms"]
            .as_i64()
            .is_some_and(|expires| expires > now_ms())
        && request["program"] == program
        && request["lane"] == work.binding.address
        && request["ticket"] == FIXTURE_TICKET
        && request["attempt_sha256"] == digest
        && request["scope_set_at_ms"] == scope.set_at_ms;
    Ok(exact.then(|| wake.clone()))
}

pub(super) fn observe(
    args: &LiveArgs,
    root: &Path,
    session: &str,
    since: i64,
    watcher: &Path,
    board: &Path,
    mut table: impl FnMut(&str, Option<&str>) -> std::io::Result<Output>,
) -> Result<(), String> {
    let mut results = Vec::new();
    let ordinary_window = Duration::from_millis(u64::from(args.samples) * args.interval_ms);
    if args.wait_check == Check::Short {
        let request =
            freeze_short_request(args, root, session, since, watcher, board, ordinary_window)?;
        write_once(
            &root.join("frozen-wait-request.json"),
            json!({"request": request, "native_thread": session})
                .to_string()
                .as_bytes(),
        )?;
        return retain_table(root, "c1-c3", table("C1,C2,C3", Some(&request)));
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

pub(super) fn wait_for_closed_turn(
    args: &LiveArgs,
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
    args: &LiveArgs,
    root: &Path,
    session: &str,
    since: i64,
    watcher: &Path,
    board: &Path,
    window: Duration,
) -> Result<String, String> {
    let deadline = Instant::now() + window;
    let mut frozen = None;
    let mut retained_probe = false;
    let expected = board
        .canonicalize()
        .map_err(|_| "pinned Stop Board cannot be canonicalized")?;
    while Instant::now() < deadline {
        let raw = read_text(&args.rollout, "private native rollout")?;
        let rollout = whole_lines(&raw);
        let runs = c1::submitted_wait_runs(rollout, session)?;
        let status = if runs.is_empty() {
            None
        } else {
            Some(live_lane::build_status()?)
        };
        let mut matched = Vec::new();
        if let Some(status) = &status {
            for run in runs.into_iter().filter(|run| run.started_at_ms >= since) {
                if let Some(build) =
                    c1::attributed_build(status, &run.request_id, &args.lane, &args.ticket)?
                {
                    matched.push((run, build));
                }
            }
        }
        let probe = native_board_probe(
            rollout,
            session,
            since,
            matched.first().map(|(run, _)| run),
            &expected,
        )?;
        if let Some(probe) = &probe
            && !retained_probe
        {
            write_once(
                &root.join("native-board-resolution.json"),
                probe.to_string().as_bytes(),
            )?;
            retained_probe = true;
        }
        let mut matched = matched.into_iter();
        if let Some((run, build)) = matched.next() {
            if probe.is_none() {
                return Err("stock native build submission preceded a verified ix-board resolution preflight".into());
            }
            if matched.any(|(other, _)| other.request_id != run.request_id)
                || frozen.as_ref().is_some_and(|id| id != &run.request_id)
            {
                return Err(
                    "disposable short fixture has competing native build submissions".into(),
                );
            }
            let digest = format!("{:x}", Sha256::digest(run.request_id.as_bytes()));
            let frames = read_text(watcher, "private enforcing Board watcher log")?;
            if terminal_time(&frames, args, session, since, "succeeded", Some(&digest))
                .is_some_and(|finished| continuation_input(rollout, finished))
            {
                return Ok(run.request_id);
            }
            if !run.waiting_attempted {
                let observed = run.completed_at_ms.unwrap_or(run.observed_through_ms);
                if build["suspect"] == false
                    && matches!(
                        build["lifecycle_state"].as_str(),
                        Some("succeeded" | "failed")
                    )
                    && build["finished_at_ms"]
                        .as_i64()
                        .is_some_and(|finished| finished <= observed)
                {
                    return Ok(run.request_id);
                }
            }
            frozen = Some(run.request_id);
        }
        thread::sleep(Duration::from_millis(args.interval_ms));
    }
    frozen.ok_or(
        "the disposable short fixture did not expose an exact native build submission".into(),
    )
}

fn native_board_probe(
    rollout: &str,
    session: &str,
    since: i64,
    before_submission: Option<&c1::SubmissionRun>,
    expected: &Path,
) -> Result<Option<Value>, String> {
    let literal_call = native_exec(BOARD_PROBE);
    let mut turn = None;
    let mut pending = None;
    let mut verified = None;
    for line in rollout.lines() {
        let row: Value =
            serde_json::from_str(line).map_err(|_| "native Board lookup rollout is malformed")?;
        let payload = &row["payload"];
        if row["type"] == "session_meta" && payload["id"] != session {
            return Err("native Board lookup belongs to a different thread".into());
        }
        if row["type"] == "event_msg" && payload["type"] == "task_started" {
            pending = None;
            turn = parse_time(&row)
                .filter(|at| *at >= since)
                .and_then(|_| payload["turn_id"].as_str().map(str::to_owned));
        }
        let Some(active_turn) = turn.as_deref() else {
            continue;
        };
        if before_submission.is_some_and(|run| run.turn_id != active_turn) {
            continue;
        }
        if row["type"] != "response_item" {
            continue;
        }
        if payload["type"] == "custom_tool_call"
            && before_submission.is_some_and(|run| payload["call_id"] == run.call_id)
        {
            break;
        }
        if payload["type"] == "custom_tool_call"
            && payload["name"] == "exec"
            && payload["input"].as_str().is_some_and(|input| {
                input
                    .split_ascii_whitespace()
                    .eq(literal_call.split_ascii_whitespace())
            })
        {
            pending = payload["call_id"].as_str().map(str::to_owned);
        }
        if payload["type"] == "custom_tool_call_output"
            && let Some(call_id) = pending.as_deref()
            && payload["call_id"] == call_id
        {
            let parts = payload["output"].as_array().map(Vec::as_slice);
            let Some([header, result]) = parts else {
                return Err(
                    "stock native Board lookup did not retain one structured tool result".into(),
                );
            };
            if header["type"] != "input_text"
                || result["type"] != "input_text"
                || !header["text"].as_str().is_some_and(|text| {
                    text.starts_with("Script completed\n") && text.ends_with("\nOutput:\n")
                })
            {
                return Err("stock native Board lookup has an unrecognized tool result".into());
            }
            let result: Value =
                serde_json::from_str(result["text"].as_str().unwrap_or_default())
                    .map_err(|_| "stock native Board lookup returned malformed command evidence")?;
            if result["exit_code"] != 0 {
                return Err(format!(
                    "SWM-1389 product launcher blocker: stock tool could not resolve ix-board (exit {})",
                    result["exit_code"]
                ));
            }
            let resolved = result["output"].as_str().map(str::trim)
                .filter(|path| Path::new(path).is_absolute() && !path.contains('\n'))
                .ok_or("SWM-1389 product launcher blocker: stock tool returned no canonical ix-board executable")?;
            if Path::new(resolved) != expected {
                return Err(format!(
                    "SWM-1389 product launcher blocker: stock tool resolved ix-board to {resolved}, expected {}",
                    expected.display(),
                ));
            }
            verified = Some(json!({
                "native_thread": session,
                "native_turn": active_turn,
                "tool_call_id": call_id,
                "resolved_board": resolved,
            }));
            pending = None;
        }
    }
    Ok(verified)
}

fn wait_for_wake(
    args: &LiveArgs,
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

pub(super) fn continuation_input(rollout: &str, finished: i64) -> bool {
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

pub(super) fn terminal_time(
    frames: &str,
    args: &LiveArgs,
    session: &str,
    since: i64,
    terminal_state: &str,
    attempt: Option<&str>,
) -> Option<i64> {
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
                && attempt.is_none_or(|digest| wake["attempt_sha256"] == digest)
                && wake["request"]["queued_at_ms"]
                    .as_i64()
                    .is_some_and(|at| at >= since)
                && wake["completion"]["terminal_state"] == terminal_state)
                .then(|| wake["completion"]["finished_at_ms"].as_i64())
                .flatten()
        })
}

pub(super) fn whole_lines(source: &str) -> &str {
    source.rfind('\n').map_or("", |end| &source[..=end])
}

pub(super) fn retain_table(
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

    #[test]
    fn native_board_lookup_must_resolve_the_pinned_board_before_the_build_call() {
        let path = Path::new("/approved/ix-board");
        let header = json!({"type":"session_meta","payload":{"id":"native"}});
        let turn = json!({"type":"event_msg","timestamp":"2026-12-30T06:00:00Z",
            "payload":{"type":"task_started","turn_id":"turn"}});
        let lookup = json!({"type":"response_item","payload":{"type":"custom_tool_call",
            "name":"exec","call_id":"lookup","input":native_exec(BOARD_PROBE)}});
        let lookup_result = |resolved: &str| {
            json!({"type":"response_item","payload":{
                "type":"custom_tool_call_output","call_id":"lookup","output":[
                    {"type":"input_text","text":"Script completed\nOutput:\n"},
                    {"type":"input_text","text":json!({"exit_code":0,"output":resolved}).to_string()}]
            }})
        };
        let build =
            json!({"type":"response_item","payload":{"type":"custom_tool_call","call_id":"build"}});
        let run = c1::SubmissionRun {
            request_id: "queue:r123".into(),
            call_id: "build".into(),
            turn_id: "turn".into(),
            submitted_at_ms: 10,
            started_at_ms: 5,
            completed_at_ms: None,
            observed_through_ms: 11,
            waiting_attempted: false,
        };
        let observe = |rows: &str| {
            native_board_probe(
                &format!("{header}\n{turn}\n{rows}"),
                "native",
                0,
                Some(&run),
                path,
            )
        };
        let expected = lookup_result("/approved/ix-board\n");
        assert_eq!(
            observe(&format!("{lookup}\n{expected}\n{build}"))
                .unwrap()
                .unwrap()["resolved_board"],
            "/approved/ix-board"
        );
        assert!(
            observe(&format!("{lookup}\n{build}\n{expected}"))
                .unwrap()
                .is_none()
        );
        let mismatch = lookup_result("/older/ix-board\n");
        assert!(
            observe(&format!("{lookup}\n{mismatch}\n{build}"))
                .unwrap_err()
                .contains("product launcher blocker")
        );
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
            "scope":{"description":null,"refs":[{"id":"SWM-1500","kind":"ticket","label":null}],
              "set_at_ms":2000,"set_by":"titan:dev:lead"},
            "paused":null,"assignments":[]
        }))
        .unwrap();
        let digest = "a".repeat(64);
        let frame = json!({
            "program":"AIDLC_SW1500_fixture","complete":true,"recovery":[{
                "lane":work.binding.address,"ticket":"SWM-1500","outcome":"WAIT_REGISTERED",
                "codex_wake":{"recipient":work.binding,"attempt_sha256":digest,"job":&digest[..16],
                    "wake":format!("codex-wake-v2:{digest}"),"expires_at_ms":i64::MAX,
                    "request":{"program":"AIDLC_SW1500_fixture","lane":work.binding.address,
                        "ticket":"SWM-1500","attempt_sha256":digest,"scope_set_at_ms":2000}
                }
            }]
        });
        let select = |frames: &str| {
            latest_exact_registration(frames, "AIDLC_SW1500_fixture", &work, &digest).unwrap()
        };
        assert!(select(&frame.to_string()).is_some());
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
}
