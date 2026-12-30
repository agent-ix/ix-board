// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::Path;

use ix_board::{lead::eval_sources, work_scope::now_ms};
use relay_core::config::{CoreFlags, load_core};
use serde_json::Value;

use super::{
    c1, c2, c3,
    live_lane::{self, Verdict},
    live_table::History,
    scope,
};

pub(crate) fn evaluate(
    history: &History<'_>,
    watcher_path: Result<&Path, &str>,
    verify_wake: bool,
) -> [Verdict; 3] {
    let candidate = history.events["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| {
            row["lane"] == history.lane
                && row["data"]["outcome"] == "WAIT_REGISTERED"
                && row["data"]["codex_wake"]["recipient"]["session"] == history.session()
        });
    let Some(candidate) = candidate else {
        return [
            Verdict::Skip(
                "no registered build wait is retained for the current native session".into(),
            ),
            Verdict::Skip("no exact waiting turn was observed".into()),
            Verdict::Skip("no exact waiting turn was observed".into()),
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
            &history.parent,
            &children,
            Some(&status),
        )?;
        let lane_scope = eval_sources::read_json(
            "ix-board",
            &["scope", "show", "--lane", history.lane, "--json"],
        )?;
        let program_scope =
            eval_sources::read_json("ix-board", &["program", "show", history.program, "--json"])?;
        let expanded = eval_sources::read_json(
            "ix-board",
            &["scope", "expand", "--program", history.program, "--json"],
        )?;
        scope::validate(
            history.lane,
            ticket,
            proof.request_started_at_ms,
            &lane_scope,
            &program_scope,
            &expanded,
        )?;
        Ok::<_, String>((ticket, proof, children, status))
    })();
    let (ticket, wait, children, status) = match result {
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
        let receipts = wake_receipts(history.program, wait.request_started_at_ms)?;
        let original = c2::recovery_original_id(&receipts)?;
        let message = c2::read_wake_message(history.program, original)?;
        let proof = c2::evaluate(
            history.program,
            history.lane,
            ticket,
            history.session(),
            &history.events,
            &watcher[offset..],
            &history.parent,
            &receipts,
            &message,
            &children,
            &status,
        )?;
        Ok::<_, String>((proof, message.1.render_from("unverified")))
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

pub(crate) fn wake_receipts(program: &str, since_ms: i64) -> Result<Value, String> {
    wake_receipts_until(program, since_ms, now_ms(), "100")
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
    eval_sources::read_json(
        "agent-msg",
        &[
            "log",
            "--receipts",
            "--json",
            "--prefix",
            &prefix,
            "--since-ms",
            &since_ms.to_string(),
            "--until-ms",
            &through_ms.to_string(),
            "--max",
            max,
        ],
    )
}

/// C4 checks the two additional wait scenarios through the same C1 and C2 joins.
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
                if interval.is_some_and(|(finished, running)| {
                    finished.saturating_sub(running) >= 1_800_000
                }) {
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
        let lane_scope = eval_sources::read_json(
            "ix-board",
            &["scope", "show", "--lane", history.lane, "--json"],
        )?;
        let program_scope =
            eval_sources::read_json("ix-board", &["program", "show", history.program, "--json"])?;
        let expanded = eval_sources::read_json(
            "ix-board",
            &["scope", "expand", "--program", history.program, "--json"],
        )?;
        let mut verified = Vec::new();
        for row in [long, failed].into_iter().flatten() {
            let wake = &row["codex_wake"];
            let ticket = row["ticket"]
                .as_str()
                .ok_or("terminal build record has no ticket")?;
            let stop = wake["accepted_stop"]["observed_at_ms"]
                .as_i64()
                .ok_or("terminal watcher record has no accepted Stop")?;
            let finish = wake["completion"]["finished_at_ms"]
                .as_i64()
                .ok_or("terminal build time is missing")?;
            let since = wake["request"]["queued_at_ms"]
                .as_i64()
                .ok_or("terminal build queue time is missing")?;
            let prefix = through_wait_close(&history.parent, stop)?;
            let children = live_lane::child_windows(&history.files.children, since)?;
            let wait = c1::wait_proof_with_sources(
                history.program,
                history.lane,
                ticket,
                history.session(),
                &history.events,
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
            let mut receipts = wake_receipts_until(
                history.program,
                wait.request_started_at_ms,
                now_ms().min(finish.saturating_add(600_000)),
                "500",
            )?;
            let original_ids: std::collections::BTreeSet<_> = receipts["events"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| &r["event"])
                .filter(|event| {
                    event["sender"] == "ix-board-recovery" && event["outcome"] == "queued"
                })
                .filter_map(|event| event["original_id"].as_str())
                .collect();
            let messages: Vec<_> = original_ids
                .into_iter()
                .filter_map(|id| c2::read_wake_message(history.program, id).ok())
                .filter(|(_, message)| {
                    message.to.to_string() == history.lane
                        && message.text.contains(ticket)
                        && finish <= message.sent_at_ms
                })
                .collect();
            let [message] = messages.as_slice() else {
                return Err(
                    "terminal build does not have one unambiguous same-lane recovery message"
                        .into(),
                );
            };
            receipts["events"]
                .as_array_mut()
                .ok_or("scoped receipt export has no event inventory")?
                .retain(|event| event["event"]["original_id"] == message.0);
            let frame =
                serde_json::json!({"program":history.program,"complete":true,"recovery":[row]});
            let proof = c2::evaluate_with_wait(
                history.program,
                history.lane,
                ticket,
                history.session(),
                &history.events,
                &frame.to_string(),
                &history.parent,
                &receipts,
                message,
                wait,
            )?;
            verified.push(proof.request_id);
        }
        Ok(Verdict::Pass(format!(
            "exact long and failed build wakes verified for {}",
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
