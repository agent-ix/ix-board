// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{fs, path::Path};

use ix_board::{agents::parse_agents, lead::eval_sources, work_scope::Scope};
use relay_work_wire::Snapshot;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    lifecycle::{
        self, Continuity, InitialAssignment, Launch, Native, Progress, RestartSample, Wake,
    },
    live_history::{item_worktree, parse_time, recorded_check},
    live_lane::{self, Verdict},
    live_table::History,
};

const FOUR_HOURS_MS: i64 = 14_400_000;

pub(crate) fn streamed(history: &History<'_>) -> Result<Native, String> {
    let work = &history.current.work;
    let start = process_started_at(work.binding.process_id)?;
    let latest = history
        .parent
        .lines()
        .rev()
        .find_map(|line| {
            serde_json::from_str::<Value>(line)
                .ok()
                .and_then(|row| parse_time(&row))
        })
        .ok_or("native rollout has no trustworthy observation times")?;
    let retain_from = start
        .min(latest.saturating_sub(FOUR_HOURS_MS))
        .min(work.scope.as_ref().map_or(start, |scope| scope.set_at_ms));
    let native = Native::read_file(&history.files.parent, history.session(), retain_from)?;
    let after = eval_sources::assignment(history.program, history.lane)?;
    if after.binding != work.binding || after.scope != work.scope {
        return Err("native process or scope changed while streaming the rollout".into());
    }
    Ok(native)
}

pub(crate) fn launch(check: &str, history: &History<'_>, native: &Native) -> Verdict {
    let result = (|| {
        let files = &history.files;
        let work = &history.current.work;
        let binding = &work.binding;
        let role = small_json(&files.home.join(".codex-role-lane.json"))?;
        let server = eval_sources::read_json("herdr", &["status", "server", "--json"])?;
        if server["socket"].as_str().map(Path::new) != Some(files.socket.as_path()) {
            return Err("current Herdr socket does not match the verified role home".into());
        }
        let process =
            eval_sources::read_json("herdr", &["pane", "process-info", "--pane", &binding.pane])?;
        let agents = eval_sources::read_json("herdr", &["agent", "list"])?;
        let agents =
            parse_agents(&agents.to_string()).map_err(|_| "Herdr agent inventory is malformed")?;
        let mut agents = agents.iter().filter(|agent| agent.pane_id == binding.pane);
        let agent = agents
            .next()
            .ok_or("verified Codex pane has no native Herdr agent")?;
        if agents.next().is_some() {
            return Err("verified Codex pane has multiple native Herdr agents".into());
        }
        let (_, tail) = history.lane.split_once(':').ok_or("invalid Herdr lane")?;
        let (workspace, tab) = tail.split_once(':').ok_or("invalid Herdr tab")?;
        let started = process_started_at(binding.process_id)?;
        let observed = eval_sources::assignment(history.program, history.lane)?;
        if observed.binding != *binding {
            return Err("native process changed during launch evidence read".into());
        }
        let evidence = Launch {
            program: history.program,
            binding,
            role: &role,
            process: &process,
            agent,
            workspace,
            tab,
            codex_home: &files.home,
            herdr_socket: &files.socket,
            started_ms: started,
            observed_ms: observed.observed_at_ms,
            rollout: "",
        };
        lifecycle::evaluate_launch_native(&evidence, native)?;
        if check == "A2" {
            let configured = small_json(&files.home.join("hooks.json"))?;
            if role["hooks"] != json!(["board_stop", "herdr_session", "relay"])
                || !configured["hooks"].is_object()
            {
                return Err(
                    "generated role home does not have the expected three hook facilities".into(),
                );
            }
            return Ok(Verdict::Skip("configured hooks were read; the loaded terminal thread has no retained native hooks/list observation".into()));
        }
        Ok(Verdict::Pass(format!(
            "verified generated role, native permissions and loaded session {}",
            binding.session
        )))
    })();
    result.unwrap_or_else(Verdict::Fail)
}

fn small_json(path: &Path) -> Result<Value, String> {
    let metadata = fs::symlink_metadata(path).map_err(|_| "configured role file is unavailable")?;
    if !metadata.is_file() || metadata.len() > 64 * 1024 {
        return Err("configured role file is not a bounded regular file".into());
    }
    serde_json::from_slice(&fs::read(path).map_err(|_| "configured role file could not be read")?)
        .map_err(|_| "configured role file contains malformed JSON".into())
}

#[cfg(target_os = "linux")]
pub(crate) fn process_generation(pid: u32) -> Result<u64, String> {
    let process = fs::read_to_string(format!("/proc/{pid}/stat"))
        .map_err(|_| "current process start is unavailable")?;
    process
        .rsplit_once(") ")
        .and_then(|(_, fields)| fields.split_whitespace().nth(19))
        .and_then(|ticks| ticks.parse().ok())
        .ok_or_else(|| "native start counter is unavailable".into())
}

#[cfg(target_os = "linux")]
pub(crate) fn process_started_at(pid: u32) -> Result<i64, String> {
    let ticks = process_generation(pid)?;
    let stat = fs::read_to_string("/proc/stat").map_err(|_| "host boot time is unavailable")?;
    let boot: u64 = stat
        .lines()
        .find_map(|line| {
            line.strip_prefix("btime ")
                .and_then(|value| value.parse().ok())
        })
        .ok_or("host boot time is missing")?;
    let rate = rustix::param::clock_ticks_per_second();
    boot.checked_mul(1000)
        .zip(
            ticks
                .checked_mul(1000)
                .and_then(|ticks| ticks.checked_div(rate)),
        )
        .and_then(|(boot, process)| boot.checked_add(process))
        .and_then(|time| i64::try_from(time).ok())
        .ok_or_else(|| "native start time is invalid".into())
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn process_started_at(_: u32) -> Result<i64, String> {
    Err("native process start requires the matching Linux Herdr host".into())
}

pub(crate) struct RestartBaseline {
    work: Snapshot,
    status: Value,
}

pub(crate) fn restart_baseline(program: &str, lane: &str) -> Result<RestartBaseline, String> {
    let before = eval_sources::assignment(program, lane)?;
    let status = live_lane::build_status()?;
    let work = eval_sources::assignment(program, lane)?;
    if before.binding != work.binding || before.scope != work.scope {
        return Err("pre-restart sample crossed a native process or assignment change".into());
    }
    Ok(RestartBaseline { work, status })
}

pub(crate) fn restart(
    program: &str,
    lane: &str,
    baseline: &RestartBaseline,
    watcher: Result<&Path, &str>,
) -> Verdict {
    let result = (|| {
        let after = eval_sources::assignment(program, lane)?;
        if baseline.work.binding == after.binding {
            return Ok(Verdict::Skip(
                "no native process restart occurred inside the live observation window".into(),
            ));
        }
        if baseline.work.scope != after.scope {
            return Err("the lane assignment changed across the native restart".into());
        }
        let scope = after
            .scope
            .as_ref()
            .ok_or("original lane assignment is unavailable")?;
        let candidates: Vec<_> = baseline.status["requests"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| {
                row["owner"] == lane
                    && row["lifecycle_state"] == "running"
                    && row["suspect"] == false
            })
            .collect();
        let [candidate] = candidates.as_slice() else {
            return Ok(Verdict::Skip(
                "no unique pre-restart running lane-owned build was observed".into(),
            ));
        };
        let ticket = candidate["ticket"]
            .as_str()
            .ok_or("pre-restart build has no ticket")?;
        if !scope.refs.iter().any(|reference| {
            reference.kind == relay_work_wire::ScopeRefKind::Ticket && reference.id == ticket
        }) {
            return Err("the pre-restart build is outside the unchanged lane assignment".into());
        }
        let request = candidate["request_id"]
            .as_str()
            .ok_or("pre-restart build has no request ID")?;
        let resumed = process_started_at(after.binding.process_id)?;
        let status = live_lane::build_status()?;
        let watcher = live_lane::rollout_window(watcher?, 16 * 1024 * 1024)?;
        let digest = format!("{:x}", Sha256::digest(request.as_bytes()));
        let frame = watcher.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|frame| frame["program"] == program)
            .filter(|frame| frame["recovery"].as_array().is_some_and(|rows| rows.iter().any(|row| {
                row["lane"] == lane && row["outcome"] == "WAIT_REGISTERED"
                    && row["codex_wake"]["attempt_sha256"] == digest
                    && row["codex_wake"]["recipient"]["process_id"] == after.binding.process_id
                    && row["codex_wake"]["request"]["scope_set_at_ms"] == scope.set_at_ms
                    && row["codex_wake"]["request"]["ticket_epoch_ms"].as_i64().is_some_and(|epoch| {
                        0 < epoch && epoch <= scope.set_at_ms
                            && row["codex_wake"]["request"]["running_at_ms"].as_i64().is_some_and(|running| {
                                epoch <= running && running <= baseline.work.observed_at_ms
                            })
                    })
            }))).last().ok_or("no verified watcher registration rebounded the original running build after restart")?;
        lifecycle::evaluate_restart(
            program,
            ticket,
            request,
            &RestartSample {
                binding: Some(&baseline.work.binding),
                ix_build: &baseline.status,
                at_ms: baseline.work.observed_at_ms,
            },
            &RestartSample {
                binding: Some(&after.binding),
                ix_build: &status,
                at_ms: after.observed_at_ms,
            },
            resumed,
            &frame,
        )?;
        Ok(Verdict::Pass(format!(
            "native session resumed and original build {request} stayed supervised"
        )))
    })();
    result.unwrap_or_else(Verdict::Fail)
}

pub(crate) fn continuity(
    check: &str,
    history: &History<'_>,
    watcher: Result<&Path, &str>,
    native: &Native,
) -> Verdict {
    let result = (|| {
        let earliest = native.first_ms;
        let latest = native.last_ms;
        let (start, handoff) = if check == "E2" {
            let start = latest.saturating_sub(FOUR_HOURS_MS);
            if start < earliest
                || start < process_started_at(history.current.work.binding.process_id)?
                || !history
                    .current
                    .work
                    .scope
                    .as_ref()
                    .is_some_and(|scope| scope.set_at_ms <= start)
            {
                return Ok(Verdict::Skip(
                    "the current native incarnation has no retained four-hour window".into(),
                ));
            }
            (start, None)
        } else {
            let scope: Scope = serde_json::from_value(
                serde_json::to_value(&history.current.work.scope)
                    .map_err(|_| "verified lane scope is unavailable")?,
            )
            .map_err(|_| "verified lane scope is invalid")?;
            let scope_revision = json!(scope.set_at_ms);
            let mut worktrees = std::collections::BTreeMap::new();
            let candidates: Vec<_> = native
                .work_items()
                .filter_map(|(at, item)| {
                    recorded_check(at, item, history.program, history.lane, &scope_revision)
                        .map(|report| (at, report))
                })
                .filter(|(at, report)| *at < latest && report["native_complete"] == true)
                .filter_map(|(_, report)| {
                    let next = recorded_next_ticket(&report)?;
                    let action =
                        super::stop::exact_candidate(&report, next).ok()?["action"].as_str()?;
                    let [previous, next] = scope.refs.windows(2).find(|pair| pair[1].id == next)?
                    else {
                        return None;
                    };
                    if action == "START" {
                        return Some((previous.id.clone(), next.id.clone(), None, report));
                    }
                    let path = worktrees
                        .entry(next.id.clone())
                        .or_insert_with(|| {
                            let mut candidates: std::collections::BTreeSet<_> = native
                                .work_items()
                                .filter_map(|(_, item)| item_worktree(item, &next.id))
                                .collect();
                            if candidates.len() == 1 {
                                candidates.pop_first()
                            } else {
                                None
                            }
                        })
                        .clone()?;
                    Some((previous.id.clone(), next.id.clone(), Some(path), report))
                })
                .collect();
            if candidates.is_empty() {
                return Ok(Verdict::Skip(
                    "no historical exact next-duty decision with a dispatch or recorded worktree was retained for this assignment".into(),
                ));
            }
            let start = scope.set_at_ms;
            (start, Some((scope, candidates)))
        };
        let receipts = exact_receipts(history.program, start, latest, handoff.is_some())?;
        let watcher_text = watcher
            .ok()
            .and_then(|path| live_lane::rollout_window(path, 16 * 1024 * 1024).ok());
        let frames: Vec<Value> = watcher_text
            .as_deref()
            .unwrap_or("")
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        let ids: std::collections::BTreeSet<_> = receipts["events"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| &row["event"])
            .filter(|event| event["sender"] == "ix-board-recovery" && event["outcome"] == "queued")
            .filter_map(|event| event["original_id"].as_str())
            .collect();
        let records: Vec<_> = ids
            .into_iter()
            .filter_map(|id| {
                let (_, message) = super::c2::read_wake_message(history.program, id).ok()?;
                let frame = frames.iter().find(|frame| {
                    frame["program"] == history.program
                        && frame["recovery"].as_array().is_some_and(|rows| {
                            rows.iter().any(|row| {
                                row["lane"] == history.lane
                                    && row["outcome"] == "QUEUED"
                                    && row["ticket"]
                                        .as_str()
                                        .is_some_and(|ticket| message.text.contains(ticket))
                                    && row["codex_wake"]["completion"]["finished_at_ms"]
                                        .as_i64()
                                        .is_some_and(|at| {
                                            at <= message.sent_at_ms
                                                && message.sent_at_ms.saturating_sub(at) <= 60000
                                        })
                            })
                        })
                });
                Some((id, message, frame))
            })
            .collect();
        let wakes: Vec<_> = records
            .iter()
            .map(|(id, message, frame)| Wake {
                original_id: id,
                message,
                terminal_frame: *frame,
            })
            .collect();
        let evidence = Continuity {
            program: history.program,
            binding: &history.current.work.binding,
            rollout: "",
            board: &history.events,
            receipts: &receipts,
            wakes: &wakes,
        };
        if let Some((scope, candidates)) = handoff {
            let ids: std::collections::BTreeSet<_> = receipts["events"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|row| &row["event"])
                .filter(|event| event["sender"] == scope.set_by && event["outcome"] == "queued")
                .filter_map(|event| event["original_id"].as_str())
                .collect();
            let assignments: Vec<_> = ids
                .into_iter()
                .filter_map(|id| super::c2::read_wake_message(history.program, id).ok())
                .filter(|(id, message)| {
                    lifecycle::verify_assignment(
                        &evidence,
                        &scope,
                        &InitialAssignment {
                            original_id: id,
                            message,
                        },
                    )
                    .is_ok()
                })
                .collect();
            let (id, message) = match assignments.as_slice() {
                [] => {
                    return Ok(Verdict::Skip(
                        "original Fleet assignment is unavailable for this native session".into(),
                    ));
                }
                [assignment] => assignment,
                _ => {
                    return Err(
                        "original Fleet assignment evidence is ambiguous for this native session"
                            .into(),
                    );
                }
            };
            let progress: Vec<_> = candidates
                .iter()
                .map(|(previous, next, worktree, report)| Progress {
                    scope: &scope,
                    completed_ticket: previous,
                    next_ticket: next,
                    next_report: report,
                    next_worktree: worktree.as_deref(),
                })
                .collect();
            let index = lifecycle::evaluate_recorded_handoffs(
                &evidence,
                &progress,
                &InitialAssignment {
                    original_id: id,
                    message,
                },
                native,
            )?;
            let (previous, next, _, _) = &candidates[index];
            return Ok(Verdict::Pass(format!(
                "observed verified work advance from {previous} to {next} after Fleet assignment {id}"
            )));
        }
        lifecycle::evaluate_run_native(&evidence, start, latest, native)?;
        Ok(Verdict::Pass(
            "verified four-hour native supervision with no operator steer".into(),
        ))
    })();
    result.unwrap_or_else(Verdict::Fail)
}

fn recorded_next_ticket(report: &Value) -> Option<&str> {
    match report["status"].as_str() {
        Some("CONTINUE") => report["next"].as_str(),
        Some("ALREADY_PROMPTED") => {
            let [candidate] = report["candidates"].as_array()?.as_slice() else {
                return None;
            };
            (candidate["already_prompted"] == true)
                .then(|| candidate["ticket"].as_str())
                .flatten()
        }
        _ => None,
    }
}

fn exact_receipts(
    program: &str,
    since: i64,
    through: i64,
    assignment: bool,
) -> Result<Value, String> {
    let read = |since: i64| -> Result<[Value; 2], String> {
        Ok([
            eval_sources::read_json(
                "agent-msg",
                &[
                    "log",
                    "--receipts",
                    "--json",
                    "--since-ms",
                    &since.to_string(),
                    "--until-ms",
                    &through.to_string(),
                    "--max",
                    "500",
                ],
            )?,
            super::live_wait::wake_receipts_until(program, since, through, "500")?,
        ])
    };
    let mut reports = read(since)?;
    let mut since = since;
    if assignment {
        let starts = reports
            .iter()
            .map(|report| {
                if report["complete"] == true {
                    Some(since)
                } else if report["reasons"] == json!(["before_instrumentation"])
                    && report["has_more"] == false
                    && report["pending_observations"] == 0
                    && report["recording_gap_start_ms"].is_null()
                    && report["recording_gap_end_ms"].is_null()
                {
                    report["instrumentation_start_ms"].as_i64().filter(|start| {
                        since < *start && *start <= through && report["covered_since_ms"] == *start
                    })
                } else {
                    None
                }
            })
            .collect::<Option<Vec<_>>>();
        if let Some(start) = starts
            .and_then(|starts| starts.into_iter().max())
            .filter(|start| *start > since)
        {
            // E1 still requires the original queued record within the resulting
            // complete interval. E2 always needs its original full window.
            reports = read(start)?;
            since = start;
        }
    }
    let covering = |report: &Value| {
        report["complete"] == true
            && report["has_more"] == false
            && report["events"].is_array()
            && report["covered_since_ms"]
                .as_i64()
                .is_some_and(|start| start <= since)
            && report["covered_until_ms"]
                .as_i64()
                .is_some_and(|end| end >= through)
    };
    if !reports.iter().all(covering) {
        return Err(
            "ordinary relay and scoped recovery receipts do not cover the complete interval".into(),
        );
    }
    let events = reports
        .into_iter()
        .flat_map(|mut report| {
            report["events"]
                .take()
                .as_array_mut()
                .map(std::mem::take)
                .unwrap_or_default()
        })
        .collect::<Vec<_>>();
    Ok(
        json!({"complete":true,"has_more":false,"covered_since_ms":since,"covered_until_ms":through,
        "events":events}),
    )
}
