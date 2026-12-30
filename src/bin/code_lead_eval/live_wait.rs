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

pub(crate) fn wake_receipts_until(program: &str, since_ms: i64, through_ms: i64, max: &str) -> Result<Value, String> {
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
