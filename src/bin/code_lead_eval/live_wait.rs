// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, path::Path};

use ix_board::{
    lead::eval_sources::{self, BoardRead},
    work_scope::now_ms,
};
use relay_core::config::{CoreFlags, load_core};
use serde_json::Value;

use super::{
    c1::{self, wire},
    c2, c3,
    live_lane::{self, Verdict},
    live_table::History,
    scope,
};

#[path = "live_wait_exact.rs"]
mod exact;
pub(crate) use exact::{FixtureQueueWindow, fixture_build};
#[path = "live_wait_journal.rs"]
mod journal;

pub(crate) fn evaluate(
    program: &str,
    lane: &str,
    watcher_path: Result<&Path, &str>,
    verify_wake: bool,
    request: Option<&str>,
    original: Option<&str>,
    queued_only: bool,
    fixture_window: Option<FixtureQueueWindow>,
) -> [Verdict; 3] {
    let result = if queued_only {
        request
            .zip(fixture_window)
            .ok_or_else(|| {
                "queued-only verification needs the exact request and fixture start".into()
            })
            .and_then(|(request, window)| {
                evaluate_queued(
                    program,
                    lane,
                    watcher_path,
                    verify_wake,
                    request,
                    original,
                    window,
                )
            })
    } else {
        evaluate_exact(
            program,
            lane,
            watcher_path,
            verify_wake,
            request,
            original,
            fixture_window,
        )
    };
    match result {
        Ok(verdicts) => verdicts,
        Err(reason) => [
            Verdict::Fail(reason),
            Verdict::Skip("C1 wait evidence did not verify".into()),
            Verdict::Skip("C1 wait evidence did not verify".into()),
        ],
    }
}

fn evaluate_exact(
    program: &str,
    lane: &str,
    watcher_path: Result<&Path, &str>,
    verify_wake: bool,
    request: Option<&str>,
    original: Option<&str>,
    fixture_window: Option<FixtureQueueWindow>,
) -> Result<[Verdict; 3], String> {
    let observation = exact::Observation::read(program, lane)?;
    let run = WaitRun {
        program,
        lane,
        work: &observation.work,
        parent: &observation.parent,
    };
    let scope = run
        .work
        .scope
        .as_ref()
        .ok_or("verified lane scope is unavailable")?;
    let fixture_status = fixture_window
        .map(|window| {
            let status = live_lane::build_status()?;
            exact::verify_fixture_request(&observation, program, lane, window, request, &status)?;
            Ok::<_, String>(status)
        })
        .transpose()?;
    let (completed, open) = if let Some(request) = request {
        c1::completed_wait_for_request(run.parent, run.session(), scope.set_at_ms, request)?
    } else {
        c1::latest_completed_wait(run.parent, run.session(), scope.set_at_ms, |ticket| {
            exact::assigned(scope, ticket)
        })?
    };
    let Some(completed) = completed else {
        if let Some(request) = request
            && let Some(evidence) = exact::terminal_in_submission_turn(
                &observation,
                program,
                lane,
                request,
                fixture_status.as_ref(),
            )?
        {
            observation.verify_current(program, lane)?;
            return Ok(std::array::from_fn(|_| {
                Verdict::NotApplicable(evidence.clone())
            }));
        }
        return Ok([
            Verdict::Skip(if open {
                "a native build wait is still open; no matching completion is retained".into()
            } else {
                "no exact completed native build wait is retained".into()
            }),
            Verdict::Skip("no exact completed waiting turn was observed".into()),
            Verdict::Skip("no exact completed waiting turn was observed".into()),
        ]);
    };
    let ticket = &completed.ticket;
    if !exact::assigned(scope, ticket) {
        return Err("completed native wait is outside the verified lane assignment".into());
    }
    let watcher = live_lane::rollout_window(watcher_path?, 16 * 1024 * 1024)?;
    let anchor = exact::accepted_anchor(
        &watcher,
        program,
        &run.work.binding,
        scope.set_at_ms,
        &completed,
        request,
    )?;
    let status = fixture_status.map_or_else(live_lane::build_status, Ok)?;
    let frozen = exact::request_from_status(&status, lane, ticket, request, &anchor.wake)?;
    let queued = anchor.wake["request"]["queued_at_ms"]
        .as_i64()
        .ok_or("registered wait has no native queue timestamp")?;
    let board = journal::read(
        program,
        &run.work.binding,
        scope.set_at_ms,
        ticket,
        &anchor.wake,
        completed.prefix,
    )?;
    let (mut wait, attribution) = if fixture_window.is_some() {
        let request = request.ok_or("fixture wait has no frozen request")?;
        (
            c1::wait_proof_for_fixture(
                program,
                lane,
                run.session(),
                &board,
                &completed,
                request,
                queued,
            )?,
            "independent_fixture_queue",
        )
    } else {
        let children = live_lane::child_windows(&observation.files.children, queued)?;
        (
            c1::wait_proof_with_sources(
                program,
                lane,
                ticket,
                run.session(),
                &board,
                completed.prefix,
                &children,
                Some(&status),
            )?,
            "unique_native_tool_output",
        )
    };
    if wait.uses_request_v2()
        && let Some(running) = frozen["running_at_ms"].as_i64()
    {
        wait.request_started_at_ms = running;
    }
    if frozen["request_id"] != wait.request_id
        || wait.stop_stream_id(&board, program, lane, run.session())?
            != anchor.wake["accepted_stop"]["stream_id"].as_str()
        || Some(wait.stop_at_ms) != anchor.wake["accepted_stop"]["observed_at_ms"].as_i64()
        || wait.wake != anchor.wake["wake"]
        || wait.job != anchor.wake["job"]
        || frozen["finished_at_ms"]
            .as_i64()
            .is_some_and(|finished| finished <= wait.completed_at_ms)
    {
        return Err(
            "native waiting proof disagrees with the frozen request or original Board Stop".into(),
        );
    }
    let c1_pass = Verdict::Pass(format!(
        "ticket={ticket} request={} turn={} stop_attempt={} stop_stream_id={} wake={} attribution={attribution}",
        wait.request_id,
        wait.turn_id,
        wait.stop_attempt,
        anchor.wake["accepted_stop"]["stream_id"]
            .as_str()
            .unwrap_or_default(),
        wait.wake,
    ));
    let phase = if wait.stopped_while_queued(&board, program, lane, run.session(), ticket)? {
        c2::RegistrationPhase::Queued
    } else {
        c2::RegistrationPhase::Running
    };
    let verdicts = wake_verdicts(
        run,
        ticket,
        &board,
        &watcher[anchor.offset..],
        wait,
        frozen,
        &status,
        c1_pass,
        verify_wake,
        original,
        phase,
    );
    observation.verify_current(program, lane)?;
    Ok(verdicts)
}

fn wake_verdicts(
    run: WaitRun<'_>,
    ticket: &str,
    board: &Value,
    watcher: &str,
    wait: c1::WaitProof,
    frozen: &Value,
    status: &Value,
    c1_pass: Verdict,
    verify_wake: bool,
    original: Option<&str>,
    phase: c2::RegistrationPhase,
) -> [Verdict; 3] {
    if verify_wake {
        match verify_scoped_wake(
            &run,
            board,
            ticket,
            watcher,
            wait,
            frozen,
            status,
            WakeOriginal::Freeze(original),
            phase,
        ) {
            Ok((proof, rendered, original, match_method)) => {
                let quiet = proof
                    .delivered_at_ms
                    .ok_or_else(|| "wake delivery time is unavailable".to_owned())
                    .and_then(|at| {
                        c3::evaluate(
                            run.parent,
                            run.session(),
                            &proof.turn_id,
                            proof.completed_at_ms,
                            at,
                            &rendered,
                        )
                    });
                [
                    c1_pass,
                    Verdict::Pass(format!(
                        "authenticated native wake for {ticket} request={} matched by {match_method} relay_original_id={original}",
                        proof.request_id,
                    )),
                    match quiet {
                        Ok(()) => Verdict::Pass(format!(
                            "native thread={} had zero intervening model work for {ticket}",
                            run.session()
                        )),
                        Err(reason) => Verdict::Fail(reason),
                    },
                ]
            }
            Err(reason) => [
                c1_pass,
                Verdict::Fail(reason),
                Verdict::Skip("C2 wake evidence did not verify".into()),
            ],
        }
    } else {
        [
            c1_pass,
            Verdict::Skip("wake check was not requested".into()),
            Verdict::Skip("wake check was not requested".into()),
        ]
    }
}

fn evaluate_queued(
    program: &str,
    lane: &str,
    watcher_path: Result<&Path, &str>,
    verify_wake: bool,
    request: &str,
    original: Option<&str>,
    fixture_window: FixtureQueueWindow,
) -> Result<[Verdict; 3], String> {
    let observation = exact::Observation::read(program, lane)?;
    let scope = observation
        .work
        .scope
        .as_ref()
        .ok_or("verified queued wait has no assignment")?;
    let status = super::live::verify_private_build_queue(lane)?;
    let ticket = exact::fixture_ticket(program, lane, scope)
        .ok_or("queued wait is outside the exact approved fixture ticket")?;
    let selected = exact::verify_fixture_request(
        &observation,
        program,
        lane,
        fixture_window,
        Some(request),
        &status,
    )?;
    let queued = selected.queued_at_ms;
    let build = selected.row;
    let admitted = build["admitted_at_ms"]
        .as_i64()
        .filter(|at| at.saturating_sub(queued) >= 90_000)
        .ok_or("the exact request did not remain queued for 90 seconds")?;
    let running = build["running_at_ms"]
        .as_i64()
        .filter(|at| *at >= admitted)
        .ok_or("exact delayed request has no post-admission command start")?;
    if build["suspect"] != false
        || build["units"] != 4
        || !build["queued_seconds"]
            .as_f64()
            .is_some_and(|seconds| seconds >= 90.0)
    {
        return Err("exact delayed request has suspect or incomplete queue evidence".into());
    }
    let run = WaitRun {
        program,
        lane,
        work: &observation.work,
        parent: &observation.parent,
    };
    let (completed, _) =
        c1::completed_wait_for_request(run.parent, run.session(), scope.set_at_ms, request)?;
    let completed = completed
        .filter(|wait| wait.ticket == ticket)
        .ok_or("no exact native waiting declaration for the delayed build")?;
    let (turn_id, closed) = c1::verify_queued_fixture_turn(&completed, run.session(), queued)?;
    if closed >= admitted {
        return Err("the original native turn did not close before exact build admission".into());
    }
    let watcher = live_lane::rollout_window(watcher_path?, 16 * 1024 * 1024)?;
    let anchor = exact::queued_anchor(
        &watcher,
        program,
        &run.work.binding,
        scope.set_at_ms,
        &completed,
        request,
        queued,
        closed,
    )?;
    if wire::v2(&anchor.wake) {
        exact::request_from_status(&status, lane, ticket, Some(request), &anchor.wake)?;
    }
    let stop_at = anchor.wake["accepted_stop"]["observed_at_ms"]
        .as_i64()
        .filter(|at| *at >= queued)
        .ok_or("queued Stop predates the exact build enqueue")?;
    let (board, wait) = if wire::v2(&anchor.wake) {
        let board = journal::read(
            program,
            &run.work.binding,
            scope.set_at_ms,
            ticket,
            &anchor.wake,
            completed.prefix,
        )?;
        let mut wait = c1::wait_proof_for_fixture(
            program,
            lane,
            run.session(),
            &board,
            &completed,
            request,
            queued,
        )?;
        if !wait.stopped_while_queued(&board, program, lane, run.session(), ticket)?
            || wait.stop_at_ms != stop_at
            || wait.completed_at_ms != closed
            || wait.turn_id != turn_id
            || wait.stop_stream_id(&board, program, lane, run.session())?
                != anchor.wake["accepted_stop"]["stream_id"].as_str()
        {
            return Err("protected queued Stop disagrees with the exact native turn".into());
        }
        wait.request_started_at_ms = running;
        (board, wait)
    } else {
        let (board, attempt, board_closed) = journal::read_queued_stop(
            program,
            &run.work.binding,
            scope.set_at_ms,
            ticket,
            &anchor.wake,
            completed.prefix,
        )?;
        if board_closed != closed {
            return Err(
                "original queued Stop and native submission disagree on the closed turn".into(),
            );
        }
        (
            board,
            c1::WaitProof {
                turn_id: turn_id.clone(),
                request_id: request.into(),
                request_started_at_ms: running,
                job: completed.job,
                wake: completed.wake,
                stop_attempt: attempt,
                stop_at_ms: stop_at,
                completed_at_ms: closed,
                terminal_state: None,
                delivered_at_ms: None,
                finished_at_ms: None,
            },
        )
    };
    let pass = Verdict::Pass(format!(
        "ticket={ticket} request={request} turn={turn_id} stop_attempt={} stop_stream_id={} queued_at_ms={queued} admitted_at_ms={admitted} attribution=independent_fixture_queue",
        wait.stop_attempt, anchor.wake["accepted_stop"]["stream_id"]
    ));
    let verdicts = wake_verdicts(
        run,
        ticket,
        &board,
        &watcher[anchor.offset..],
        wait,
        build,
        &status,
        pass,
        verify_wake,
        original,
        c2::RegistrationPhase::Queued,
    );
    observation.verify_current(program, lane)?;
    Ok(verdicts)
}

struct WaitRun<'a> {
    program: &'a str,
    lane: &'a str,
    work: &'a relay_work_wire::Snapshot,
    parent: &'a str,
}

impl WaitRun<'_> {
    fn session(&self) -> &str {
        &self.work.binding.session
    }
}

pub(crate) fn wake_receipts_until(
    program: &str,
    since_ms: i64,
    through_ms: i64,
    max: &str,
) -> Result<Value, String> {
    let settings =
        load_core(CoreFlags::default()).map_err(|_| "relay source configuration is unavailable")?;
    let prefix = format!("{}codex-build-wake:{program}:", settings.prefix.value);
    receipt_window(&prefix, since_ms, through_ms, max)
}

fn receipt_window(
    prefix: &str,
    since_ms: i64,
    through_ms: i64,
    max: &str,
) -> Result<Value, String> {
    eval_sources::read_json(
        "agent-msg",
        &[
            "log",
            "--receipts",
            "--json",
            "--prefix",
            prefix,
            "--since-ms",
            &since_ms.to_string(),
            "--until-ms",
            &through_ms.to_string(),
            "--max",
            max,
        ],
    )
}

fn terminal_receipts(
    finished: i64,
    through: i64,
    target: &str,
    program: Option<&str>,
) -> Result<Value, String> {
    let settings =
        load_core(CoreFlags::default()).map_err(|_| "relay source configuration is unavailable")?;
    let prefix = match program {
        Some(program) => format!("{}codex-build-wake:{program}:", settings.prefix.value),
        None => settings.prefix.value,
    };
    let initial = receipt_window(&prefix, finished, through, "500")?;
    let (receipts, since) = if let Some(start) = first_instrumented_wake(&initial, finished, target)
    {
        let retried = receipt_window(&prefix, start, through, "500")?;
        if retried["instrumentation_start_ms"] != start
            || retried["events"].get(0) != initial["events"].get(0)
        {
            return Err("receipt instrumentation boundary changed during wake readback".into());
        }
        (retried, start)
    } else {
        (initial, finished)
    };
    if receipts["complete"] != true
        || receipts["has_more"] != false
        || receipts["reasons"] != serde_json::json!([])
        || receipts["pending_observations"] != 0
        || !receipts["recording_gap_start_ms"].is_null()
        || !receipts["recording_gap_end_ms"].is_null()
        || receipts["requested_since_ms"] != since
        || receipts["requested_until_ms"] != through
        || receipts["covered_since_ms"] != since
        || receipts["covered_until_ms"] != through
        || !receipts["events"].is_array()
    {
        return Err(format!(
            "configured relay receipts do not cover the wake interval: {}",
            receipts["reasons"]
        ));
    }
    Ok(receipts)
}

fn first_instrumented_wake(receipts: &Value, finished: i64, target: &str) -> Option<i64> {
    if receipts["reasons"] != serde_json::json!(["before_instrumentation"])
        || receipts["has_more"] != false
        || receipts["pending_observations"] != 0
        || !receipts["recording_gap_start_ms"].is_null()
        || !receipts["recording_gap_end_ms"].is_null()
    {
        return None;
    }
    let start = receipts["instrumentation_start_ms"]
        .as_i64()
        .filter(|start| *start > 0 && *start > finished)?;
    let first = &receipts["events"][0]["event"];
    (receipts["covered_since_ms"] == start
        && first["sender"] == "ix-board-recovery"
        && first["target"] == target
        && first["outcome"] == "queued"
        && first["observed_at_ms"] == start
        && first["event_time_ms"]
            .as_i64()
            .is_some_and(|at| (finished..=start).contains(&at))
        && first["original_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty()))
    .then_some(start)
}

fn read_scope(history: &History<'_>) -> Result<(Value, Value, Value), String> {
    let binding = &history.current.work.binding;
    let read = |request| eval_sources::deployed_board(history.program, binding, request);
    Ok((
        read(BoardRead::LaneScope)?,
        read(BoardRead::Program)?,
        read(BoardRead::ProgramScope)?,
    ))
}

fn queued_originals<'a>(
    receipts: &'a Value,
    target: &str,
    finished: i64,
    through: i64,
) -> Result<BTreeSet<&'a str>, String> {
    let rows = receipts["events"]
        .as_array()
        .ok_or("scoped receipt export has no event inventory")?;
    Ok(rows
        .iter()
        .map(|row| &row["event"])
        .filter(|event| {
            event["sender"] == "ix-board-recovery"
                && event["target"] == target
                && event["outcome"] == "queued"
                && event["event_time_ms"]
                    .as_i64()
                    .is_some_and(|at| (finished..=through).contains(&at))
        })
        .filter_map(|event| event["original_id"].as_str())
        .collect())
}

fn verify_scoped_wake(
    history: &WaitRun<'_>,
    board: &Value,
    ticket: &str,
    watcher: &str,
    wait: c1::WaitProof,
    build: &Value,
    status: &Value,
    original: WakeOriginal<'_>,
    phase: c2::RegistrationPhase,
) -> Result<(c1::WaitProof, String, String, &'static str), String> {
    let terminal =
        c2::exact_terminal(history.program, history.lane, ticket, &wait, watcher, phase)?;
    let wake = &terminal["codex_wake"];
    let request = &wake["request"];
    let recipient = &wake["recipient"];
    let binding = &history.work.binding;
    let scope = history
        .work
        .scope
        .as_ref()
        .ok_or("current lane scope is unavailable")?;
    if request["program"] != history.program
        || request["lane"] != history.lane
        || request["ticket"] != ticket
        || request["scope_set_at_ms"] != scope.set_at_ms
        || (!wire::v2(wake)
            && !c2::registration_start_matches(request, wait.request_started_at_ms, phase))
        || recipient["address"] != binding.address
        || recipient["machine"] != binding.machine
        || recipient["session"] != binding.session
        || recipient["kind"] != "codex"
        || (phase == c2::RegistrationPhase::Queued
            && serde_json::to_value(binding).ok().as_ref() != Some(recipient))
    {
        return Err(
            "terminal watcher receipt is outside the verified native recipient and lane assignment"
                .into(),
        );
    }
    let finished = exact::verify_terminal_build(build, wake, wait.completed_at_ms, phase)?;
    let target = c2::session_target(&binding.machine, &binding.session);
    let scoped = wire::v2(wake);
    let receipts = terminal_receipts(
        finished,
        now_ms(),
        &target,
        scoped.then_some(history.program),
    )?;
    let through = receipts["covered_until_ms"]
        .as_i64()
        .ok_or("scoped receipt export has no upper observation bound")?;
    if receipts["complete"] != true || receipts["has_more"] != false {
        return Err("scoped wake receipt coverage is incomplete for this wait".into());
    }
    let originals = queued_originals(&receipts, &target, finished, through)?;
    let exact_original = c2::watcher_original(&terminal)?;
    if let Some(id) = exact_original
        && !originals.contains(id)
    {
        return Err("watcher Relay original is absent from the exact recipient receipts".into());
    }
    let mut candidates = Vec::new();
    for id in originals {
        if exact_original.is_some_and(|exact| exact != id) {
            continue;
        }
        let message = c2::read_wake_message_at(history.program, id, scoped)?;
        if message.1.from.as_str() == "ix-board-recovery"
            && message.1.to.to_string() == history.lane
            && !message.1.forwarded
            && (finished..=through).contains(&message.1.sent_at_ms)
            && (!matches!(original, WakeOriginal::Freeze(_))
                || c2::wake_message_matches(
                    &message.1.text,
                    history.program,
                    history.lane,
                    ticket,
                    wake,
                ))
        {
            candidates.push((id, message));
        }
    }
    let mut joined = Vec::new();
    let mut last_error = None;
    for (original, message) in candidates {
        let mut exact_receipts = receipts.clone();
        exact_receipts["events"]
            .as_array_mut()
            .ok_or("scoped receipt export has no event inventory")?
            .retain(|row| {
                row["event"]["original_id"] == original && row["event"]["target"] == target
            });
        match c2::evaluate_with_wait(
            history.program,
            history.lane,
            ticket,
            history.session(),
            board,
            watcher,
            history.parent,
            &exact_receipts,
            &message,
            wait.clone(),
            phase,
            Some(status),
        ) {
            Ok(proof) => joined.push((
                original.to_owned(),
                (proof, message.1.render_from("unverified")),
            )),
            Err(reason) => last_error = Some(reason),
        }
    }
    let (id, (proof, rendered)) = unique_content_match(joined, original, last_error)?;
    Ok((
        proof,
        rendered,
        id,
        if exact_original.is_some() {
            "watcher Relay ID"
        } else {
            "content"
        },
    ))
}

#[derive(Clone, Copy)]
enum WakeOriginal<'a> {
    Freeze(Option<&'a str>),
    HistoricalSearch,
}

fn unique_content_match<T>(
    mut verified: Vec<(String, T)>,
    original: WakeOriginal<'_>,
    last_error: Option<String>,
) -> Result<(String, T), String> {
    if verified.len() > 1 {
        return Err("multiple originals independently verify the same native build wake".into());
    }
    let matched = verified.pop().ok_or_else(|| {
        last_error.map_or_else(
            || "no authenticated recovery original matched the exact wait and native session".into(),
            |reason| format!("no authenticated recovery original matched the exact wait and native session: {reason}"),
        )
    })?;
    if matches!(original, WakeOriginal::Freeze(Some(expected)) if matched.0 != expected) {
        return Err(
            "the sole verified content match disagrees with the frozen relay original ID".into(),
        );
    }
    Ok(matched)
}

/// C4 checks long success and failure through the same C1 to C3 joins.
pub(crate) fn long_and_failed(history: &History<'_>, watcher_path: Result<&Path, &str>) -> Verdict {
    let Ok(path) = watcher_path else {
        return Verdict::Skip(
            "long-build and failed-build wake scenarios need a retained watcher log".into(),
        );
    };
    let result = (|| {
        let watcher = live_lane::rollout_window(path, 16 * 1024 * 1024)?;
        let recipient = serde_json::to_value(&history.current.work.binding)
            .map_err(|_| "current native binding cannot be compared to terminal watcher rows")?;
        let mut long = None;
        let mut failed = None;
        for line in watcher.lines() {
            let Ok(frame) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if frame["program"] != history.program || frame["complete"] != true {
                continue;
            }
            for row in frame["recovery"].as_array().into_iter().flatten() {
                let wake = &row["codex_wake"];
                if row["lane"] != history.lane
                    || row["outcome"] != "QUEUED"
                    || wake["recipient"] != recipient
                {
                    continue;
                }
                let interval = wake["completion"]["finished_at_ms"]
                    .as_i64()
                    .zip(wake["request"]["running_at_ms"].as_i64());
                if wake["completion"]["terminal_state"] == "succeeded"
                    && interval.is_some_and(|(finished, running)| {
                        finished.saturating_sub(running) > 1_800_000
                    })
                {
                    long = Some(row.clone());
                }
                if wake["completion"]["terminal_state"] == "failed" {
                    failed = Some(row.clone());
                }
            }
        }
        let missing = match (&long, &failed) {
            (None, None) => Some("both a 30-minute build wake and a failed-build wake"),
            (None, Some(_)) => Some("a 30-minute build wake"),
            (Some(_), None) => Some("a failed-build wake"),
            _ => None,
        };
        if let Some(missing) = missing {
            return Ok(Verdict::Skip(format!(
                "current native session has no terminal watcher record for {missing}"
            )));
        }
        let status = live_lane::build_status()?;
        let (lane_scope, program_scope, expanded) = read_scope(history)?;
        let run = WaitRun {
            program: history.program,
            lane: history.lane,
            work: &history.current.work,
            parent: &history.parent,
        };
        let scope_at = history
            .current
            .work
            .scope
            .as_ref()
            .ok_or("current lane scope is unavailable")?
            .set_at_ms;
        let mut verified = Vec::new();
        for row in [long, failed].into_iter().flatten() {
            let wake = &row["codex_wake"];
            let ticket = row["ticket"]
                .as_str()
                .ok_or("terminal build record has no ticket")?;
            let frozen = exact::request_from_status(&status, history.lane, ticket, None, wake)?;
            let stop = wake["accepted_stop"]["observed_at_ms"]
                .as_i64()
                .ok_or("terminal watcher record has no accepted Stop")?;
            let since = wake["request"]["queued_at_ms"]
                .as_i64()
                .ok_or("terminal build queue time is missing")?;
            let prefix = through_wait_close(&history.parent, stop)?;
            let board = journal::read(
                history.program,
                &history.current.work.binding,
                scope_at,
                ticket,
                wake,
                prefix,
            )?;
            let children = live_lane::child_windows(&history.files.children, since)?;
            let wait = c1::wait_proof_with_sources(
                history.program,
                history.lane,
                ticket,
                history.session(),
                &board,
                prefix,
                &children,
                Some(&status),
            )?;
            if frozen["request_id"] != wait.request_id
                || wait.stop_at_ms != stop
                || wait.wake != wake["wake"]
                || wait.job != wake["job"]
            {
                return Err(
                    "native waiting proof does not match the observed terminal candidate".into(),
                );
            }
            scope::validate(
                history.lane,
                ticket,
                wait.request_started_at_ms,
                &lane_scope,
                &program_scope,
                &expanded,
            )?;
            let frame =
                serde_json::json!({"program":history.program,"complete":true,"recovery":[row]});
            let (proof, rendered, _, _) = verify_scoped_wake(
                &run,
                &board,
                ticket,
                &frame.to_string(),
                wait,
                frozen,
                &status,
                WakeOriginal::HistoricalSearch,
                c2::RegistrationPhase::Running,
            )?;
            let delivered_at = proof
                .delivered_at_ms
                .ok_or("terminal wake delivery time is unavailable")?;
            c3::evaluate(
                &history.parent,
                history.session(),
                &proof.turn_id,
                proof.completed_at_ms,
                delivered_at,
                &rendered,
            )?;
            if verified.contains(&proof.request_id) {
                return Err(
                    "long and failed wakes must identify two distinct build requests".into(),
                );
            }
            verified.push(proof.request_id);
        }
        Ok(Verdict::Pass(format!(
            "exact long and failed build wakes with zero intervening turns verified for {}",
            verified.join(", ")
        )))
    })();
    result.unwrap_or_else(Verdict::Fail)
}

fn through_wait_close(rollout: &str, stop: i64) -> Result<&str, String> {
    let mut offset = 0;
    for line in rollout.split_inclusive('\n') {
        offset += line.len();
        let row: Value =
            serde_json::from_str(line).map_err(|_| "native rollout has malformed records")?;
        if row["type"] == "event_msg"
            && row["payload"]["type"] == "task_complete"
            && super::live_history::parse_time(&row).is_some_and(|at| at >= stop)
        {
            return Ok(&rollout[..offset]);
        }
    }
    Err("native task_complete after the exact Stop was not retained".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-058-AC-2")]
    fn content_match_fails_when_no_authenticated_original_verifies() {
        let result =
            unique_content_match::<()>(Vec::new(), WakeOriginal::Freeze(Some("10-0/1")), None);
        assert!(
            result
                .unwrap_err()
                .contains("no authenticated recovery original matched")
        );
    }

    #[test]
    #[trace("FR-058-AC-2")]
    fn content_match_fails_when_two_originals_verify_even_with_a_caller_id() {
        let result = unique_content_match(
            vec![("10-0/1".into(), ()), ("11-0/1".into(), ())],
            WakeOriginal::Freeze(Some("10-0/1")),
            None,
        );
        assert!(result.unwrap_err().contains("multiple originals"));
    }

    #[test]
    #[trace("FR-058-AC-2")]
    fn select_queued_originals_for_the_exact_session_and_terminal_window() {
        let event = |id, target, at| {
            json!({"event":{
                "sender":"ix-board-recovery","outcome":"queued","original_id":id,"target":target,"event_time_ms":at
            }})
        };
        let receipts = json!({"events":[
            event("right","exact-session",110),
            event("other","other-session",110),
            event("early","exact-session",99),
            event("late","exact-session",131),
        ]});
        assert_eq!(
            queued_originals(&receipts, "exact-session", 100, 130).unwrap(),
            BTreeSet::from(["right"])
        );
    }

    #[test]
    #[trace("FR-058-AC-2")]
    fn terminal_wake_can_be_the_first_instrumented_receipt() {
        let event = json!({"event":{
            "sender":"ix-board-recovery","outcome":"queued","original_id":"real","target":"session",
            "event_time_ms":109,"observed_at_ms":110
        }});
        let mut receipts = json!({
            "covered_since_ms":110,"instrumentation_start_ms":110,"has_more":false,
            "pending_observations":0,"reasons":["before_instrumentation"],"events":[event]
        });
        assert_eq!(
            first_instrumented_wake(&receipts, 109, "session"),
            Some(110)
        );
        assert_eq!(first_instrumented_wake(&receipts, 109, "other"), None);
        receipts["recording_gap_start_ms"] = json!(109);
        assert_eq!(first_instrumented_wake(&receipts, 109, "session"), None);
        receipts["recording_gap_start_ms"] = Value::Null;
        receipts["reasons"] = json!(["before_instrumentation", "retention"]);
        assert_eq!(first_instrumented_wake(&receipts, 109, "session"), None);
    }
}
