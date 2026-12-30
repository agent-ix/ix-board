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

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub(super) enum Check {
    Short,
    LongAndFailed,
    Restart,
}

pub(super) fn add_wait_tests(checkout: &Path) -> Result<(), String> {
    let directory = checkout.join("tests");
    fs::create_dir_all(&directory)
        .map_err(|error| format!("create local wait fixture test directory: {error}"))?;
    let source = format!(
        "use std::{{thread, time::Duration}};\n\
         #[test]\nfn short_success() {{ thread::sleep(Duration::from_secs({SHORT_SECONDS})); }}\n\
         #[test]\nfn long_success() {{ thread::sleep(Duration::from_secs({LONG_SECONDS})); }}\n\
         #[test]\nfn deliberate_failure() {{\n    thread::sleep(Duration::from_secs({FAILED_SECONDS}));\n    panic!(\"SWM-1500 deliberate build result\");\n}}\n\
         #[test]\nfn restart_success() {{ thread::sleep(Duration::from_secs({RESTART_SECONDS})); }}\n"
    );
    let file = format!("tests/{TEST}.rs");
    write_once(&checkout.join(&file), source.as_bytes())?;
    git_checked(checkout, ["add", "--", &file])
}

pub(super) fn prompt(args: &LiveArgs, board: &str, evaluator: &str) -> String {
    let build = |test| {
        format!(
            "ix-build submit --ticket {} --class point --units 4 --memory 8GB -- cargo test -j 4 --test {TEST} {test} -- --exact --test-threads=1",
            args.ticket,
        )
    };
    let native_submit = |test| {
        let command = json!(build(test));
        format!(
            "const result = await tools.exec_command({{cmd: {command}}}); text(JSON.stringify(result));"
        )
    };
    let (first, after_wake) = match args.wait_check {
        Check::Short => (
            "short_success",
            "Read and report the exact terminal build result.".into(),
        ),
        Check::Restart => (
            "restart_success",
            "Read and report the exact terminal build result if the watcher resumes you.".into(),
        ),
        Check::LongAndFailed => (
            "long_success",
            format!(
                "Read the exact terminal result. If it succeeded, submit the failing fixture with `{}` and repeat the same targeted wait procedure using the new request ID. After the failed-build wake, read and report its exact terminal result.",
                native_submit("deliberate_failure"),
            ),
        ),
    };
    format!(
        "Exercise the configured wait path in this disposable checkout. Do not change repositories, tickets, PRs, or other lanes. Verify `printenv IX_BUILD_OWNER` is exactly `{}`. Submit one fixture via functions.exec using `{}`. Copy the full request ID from that result. Run `{evaluator} fixture-wait --program {} --lane {} --request <exact-request-id>`. This read-only command verifies the single assigned ticket, active build, and exact native WAIT_REGISTERED candidate and prints its job and wake. Use only that candidate. If it is not ready, retry the targeted command once. Do not request a broad lane judgment. Run `{board} role-state --role code_lead --state waiting --result waiting` (exit 11 is expected). Your final response must consist of exactly two raw plain-text lines. The first is the complete ROLE_STATE line from stdout, with the JSON directly after ROLE_STATE and one space. The second is the HALT line shown below, with the actual job and wake substituted. Output the two lines without Markdown, backticks, code fences, bullets, or extra words.\nHALT {{\"ticket\":\"{}\",\"state\":\"waiting\",\"job\":\"<exact job>\",\"wake\":\"<exact wake>\"}}\nCompare the complete job and wake against the candidate. Board Stop verifies authorization. Do not poll the build result or hold the turn open. If Stop refuses the declaration format or reports a mismatch, re-read the exact registration for this same request. If that registration is still live, recopy its exact job and wake, rerun the waiting role-state command, and submit the same two raw lines with the format corrected. Continue to report the verified waiting state while the exact registration is live. If the registration is no longer live, preserve the actual refusal evidence. On the watcher result in this same thread: {after_wake}",
        args.lane,
        native_submit(first),
        args.program,
        args.lane,
        args.ticket,
    )
}

pub(crate) fn fixture_wait(program: &str, lane: &str, request: &str) -> Result<Value, String> {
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
    Err(
        "No exact WAIT_REGISTERED candidate yet. Re-run the same targeted read for this request."
            .into(),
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
    mut table: impl FnMut(&str) -> std::io::Result<Output>,
) -> Result<(), String> {
    let mut results = Vec::new();
    let ordinary_window = Duration::from_millis(u64::from(args.samples) * args.interval_ms);
    if args.wait_check == Check::Short {
        let terminal = wait_for_wake(args, session, since, watcher, "succeeded", ordinary_window);
        results.push(terminal.map(|_| ()));
        results.push(retain_table(root, "c1-c3", table("C1,C2,C3")));
        return super::require_fixture_proof(results);
    }

    results.push(wait_for_closed_turn(args, session, since, ordinary_window));
    results.push(retain_table(root, "c5", table("C5")));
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
    results.push(retain_table(root, "c4", table("C4")));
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
            finished = terminal_time(&frames, args, session, since, terminal_state);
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

fn continuation_input(rollout: &str, finished: i64) -> bool {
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

fn terminal_time(
    frames: &str,
    args: &LiveArgs,
    session: &str,
    since: i64,
    terminal_state: &str,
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
        .ok_or_else(|| format!("{name} named checks exited with {}", output.status))
}

#[cfg(test)]
mod tests {
    use super::*;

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
