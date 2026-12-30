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
    c1, c2, c3,
    live_lane::{self, Verdict},
    live_table::History,
    scope,
};

#[path = "live_wait_journal.rs"]
mod journal;

pub(crate) fn evaluate(
    history: &History<'_>,
    watcher_path: Result<&Path, &str>,
    verify_wake: bool,
) -> [Verdict; 3] {
    let Some(scope) = history.current.work.scope.as_ref() else {
        return std::array::from_fn(|_| {
            Verdict::Skip("no verified lane assignment is available".into())
        });
    };
    let observed = c1::latest_completed_wait(
        &history.parent,
        history.session(),
        scope.set_at_ms,
        |ticket| {
            scope.refs.iter().any(|reference| {
                reference.kind == relay_work_wire::ScopeRefKind::Ticket && reference.id == ticket
            })
        },
    );
    let completed = match observed {
        Ok((Some(completed), _)) => completed,
        Ok((None, open)) => return [
            Verdict::Skip(
                if open {
                    "a native build wait is still in progress; no prior completed wait is retained"
                } else {
                    "no completed native build wait is retained"
                }
                .into(),
            ),
            Verdict::Skip("no exact completed waiting turn was observed".into()),
            Verdict::Skip("no exact completed waiting turn was observed".into()),
        ],
        Err(reason) => {
            return [
                Verdict::Fail(reason),
                Verdict::Skip("C1 wait evidence did not verify".into()),
                Verdict::Skip("C1 wait evidence did not verify".into()),
            ];
        }
    };
    let candidate = history.events["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| {
            row["lane"] == history.lane
                && row["data"]["outcome"] == "WAIT_REGISTERED"
                && row["data"]["codex_wake"]["recipient"]["session"] == history.session()
                && row["data"]["scope_set_at_ms"] == scope.set_at_ms
                && row["data"]["next"] == completed.ticket
                && row["data"]["codex_wake"]["job"] == completed.job
                && row["data"]["codex_wake"]["wake"] == completed.wake
        });
    let Some(candidate) = candidate else {
        return [
            Verdict::Fail(format!(
                "{}: completed native waiting turn has no matching retained Board registration",
                completed.ticket
            )),
            Verdict::Skip("C1 wait evidence did not verify".into()),
            Verdict::Skip("C1 wait evidence did not verify".into()),
        ];
    };
    let result = (|| {
        let ticket = candidate["data"]["next"]
            .as_str()
            .ok_or("registered wait has no ticket")?;
        let since = candidate["data"]["codex_wake"]["request"]["queued_at_ms"]
            .as_i64()
            .ok_or("registered wait has no native queue timestamp")?;
        let status = live_lane::build_status()?;
        let children = live_lane::child_windows(&history.files.children, since)?;
        let proof = c1::wait_proof_with_sources(
            history.program,
            history.lane,
            ticket,
            history.session(),
            &history.events,
            completed.prefix,
            &children,
            Some(&status),
        )?;
        let (lane_scope, program_scope, expanded) = read_scope(history)?;
        scope::validate(
            history.lane,
            ticket,
            proof.request_started_at_ms,
            &lane_scope,
            &program_scope,
            &expanded,
        )?;
        Ok::<_, String>((ticket, proof))
    })();
    let (ticket, wait) = match result {
        Ok(result) => result,
        Err(reason) => {
            return [
                Verdict::Fail(reason),
                Verdict::Skip("C1 wait evidence did not verify".into()),
                Verdict::Skip("C1 wait evidence did not verify".into()),
            ];
        }
    };
    let c1_pass = Verdict::Pass(format!(
        "ticket={ticket} request={} turn={}",
        wait.request_id, wait.turn_id
    ));
    if !verify_wake {
        return [
            c1_pass,
            Verdict::Skip("wake check was not requested".into()),
            Verdict::Skip("wake check was not requested".into()),
        ];
    }
    let wake = (|| {
        let watcher = live_lane::rollout_window(watcher_path?, 16 * 1024 * 1024)?;
        let first = watcher
            .lines()
            .find(|line| {
                serde_json::from_str::<Value>(line).is_ok_and(|frame| {
                    frame["program"] == history.program
                        && frame["recovery"].as_array().is_some_and(|rows| {
                            rows.iter().any(|row| {
                                row["lane"] == history.lane
                                    && row["ticket"] == ticket
                                    && row["outcome"] == "WAIT_REGISTERED"
                                    && row["codex_wake"]["job"] == wait.job
                                    && row["codex_wake"]["wake"] == wait.wake
                            })
                        })
                })
            })
            .ok_or("active watcher retention has no corresponding wait registration")?;
        let offset = first.as_ptr() as usize - watcher.as_ptr() as usize;
        verify_scoped_wake(history, &history.events, ticket, &watcher[offset..], wait)
    })();
    match wake {
        Ok((proof, rendered)) => {
            let c3 = proof
                .delivered_at_ms
                .ok_or_else(|| "wake delivery time is unavailable".into())
                .and_then(|at| {
                    c3::evaluate(
                        &history.parent,
                        history.session(),
                        &proof.turn_id,
                        proof.completed_at_ms,
                        at,
                        &rendered,
                    )
                });
            [
                c1_pass,
                Verdict::Pass(format!(
                    "authenticated native wake for {ticket} request={}",
                    proof.request_id
                )),
                match c3 {
                    Ok(()) => Verdict::Pass(format!(
                        "same native session with zero intervening model work for {ticket}"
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

fn terminal_receipts(finished: i64, through: i64, target: &str) -> Result<Value, String> {
    let settings =
        load_core(CoreFlags::default()).map_err(|_| "relay source configuration is unavailable")?;
    let prefix = settings.prefix.value;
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
    history: &History<'_>,
    board: &Value,
    ticket: &str,
    watcher: &str,
    wait: c1::WaitProof,
) -> Result<(c1::WaitProof, String), String> {
    let terminal = c2::exact_terminal(history.program, history.lane, ticket, &wait, watcher)?;
    let wake = &terminal["codex_wake"];
    let request = &wake["request"];
    let recipient = &wake["recipient"];
    let binding = &history.current.work.binding;
    let scope = history
        .current
        .work
        .scope
        .as_ref()
        .ok_or("current lane scope is unavailable")?;
    if request["program"] != history.program
        || request["lane"] != history.lane
        || request["ticket"] != ticket
        || request["scope_set_at_ms"] != scope.set_at_ms
        || request["running_at_ms"] != wait.request_started_at_ms
        || recipient["address"] != binding.address
        || recipient["machine"] != binding.machine
        || recipient["session"] != binding.session
        || recipient["kind"] != "codex"
    {
        return Err(
            "terminal watcher receipt is outside the verified native recipient and lane assignment"
                .into(),
        );
    }
    let finished = wake["completion"]["finished_at_ms"]
        .as_i64()
        .ok_or("terminal build time is missing")?;
    let target = c2::session_target(&binding.machine, &binding.session);
    let receipts = terminal_receipts(finished, now_ms(), &target)?;
    let through = receipts["covered_until_ms"]
        .as_i64()
        .ok_or("scoped receipt export has no upper observation bound")?;
    if receipts["complete"] != true || receipts["has_more"] != false {
        return Err("scoped wake receipt coverage is incomplete for this wait".into());
    }
    let originals = queued_originals(&receipts, &target, finished, through)?;
    let mut joined = None;
    let mut last_error = None;
    for original in originals {
        let message = c2::read_wake_message(history.program, original)?;
        if message.1.from.as_str() != "ix-board-recovery"
            || message.1.to.to_string() != history.lane
            || message.1.forwarded
            || !(finished..=through).contains(&message.1.sent_at_ms)
        {
            continue;
        }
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
            &history.parent,
            &exact_receipts,
            &message,
            wait.clone(),
        ) {
            Ok(proof) => {
                if joined
                    .replace((proof, message.1.render_from("unverified")))
                    .is_some()
                {
                    return Err(
                        "multiple originals independently verify the same native build wake".into(),
                    );
                }
            }
            Err(reason) => last_error = Some(reason),
        }
    }
    joined.ok_or_else(|| {
        last_error.unwrap_or_else(|| {
            "no authenticated recovery original matched the exact wait and native session".into()
        })
    })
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
            if wait.stop_at_ms != stop || wait.wake != wake["wake"] || wait.job != wake["job"] {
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
            let (proof, rendered) =
                verify_scoped_wake(history, &board, ticket, &frame.to_string(), wait)?;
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
                return Err("long and failed wakes must identify two distinct build requests".into());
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
    #[trace("FR-058-AC-2", "FR-067-AC-5")]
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
