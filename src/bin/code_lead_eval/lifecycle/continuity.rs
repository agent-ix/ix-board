// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, path::Path};

use ix_board::work_scope::{Scope, ScopeRefKind};
use ix_trace_rs::implements;
use relay_core::{AgentName, MachineName, Message, SessionId};
use relay_work_wire::Binding;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::super::stop;

use super::native::{Native, Text, safe_absolute};

const MAX_IDLE_MS: i64 = 600_000;
const FOUR_HOURS_MS: i64 = 14_400_000;

/// Original recovery message and its optional terminal build-watcher frame.
pub(crate) struct Wake<'a> {
    pub(crate) original_id: &'a str,
    pub(crate) message: &'a Message,
    pub(crate) terminal_frame: Option<&'a Value>,
}

/// Coverage from original native, Board and scoped relay records for one lead.
pub(crate) struct Continuity<'a> {
    pub(crate) program: &'a str,
    pub(crate) binding: &'a Binding,
    pub(crate) rollout: &'a str,
    pub(crate) board: &'a Value,
    pub(crate) receipts: &'a Value,
    pub(crate) wakes: &'a [Wake<'a>],
}

/// The exact ordered handoff and its independent post-completion duty readback.
pub(crate) struct Progress<'a> {
    pub(crate) scope: &'a Scope,
    pub(crate) completed_ticket: &'a str,
    pub(crate) next_ticket: &'a str,
    pub(crate) next_report: &'a Value,
    pub(crate) next_worktree: &'a Path,
}

/// E1 proves verified completion followed by work on the next scoped ticket.
#[implements("FR-057-AC-5", "FR-057-AC-18", "FR-058-AC-2")]
pub(crate) fn evaluate_handoff(
    evidence: &Continuity<'_>,
    progress: &Progress<'_>,
) -> Result<(), String> {
    let native = Native::read(evidence.rollout, &evidence.binding.session)?;
    verify_handoff(evidence, progress, &native)
}

/// Find a proven historical handoff without re-reading the native rollout per candidate.
pub(crate) fn evaluate_recorded_handoffs(
    evidence: &Continuity<'_>,
    candidates: &[Progress<'_>],
    native: &Native,
) -> Result<usize, String> {
    let mut last_error = "no historical next-duty decision is available".to_owned();
    for (index, progress) in candidates.iter().enumerate() {
        match verify_handoff(evidence, progress, native) {
            Ok(()) => return Ok(index),
            Err(reason) => last_error = reason,
        }
    }
    Err(last_error)
}

fn verify_handoff(
    evidence: &Continuity<'_>,
    progress: &Progress<'_>,
    native: &Native,
) -> Result<(), String> {
    if !progress.scope.refs.windows(2).any(|pair| {
        pair[0].kind == ScopeRefKind::Ticket
            && pair[1].kind == ScopeRefKind::Ticket
            && pair[0].id == progress.completed_ticket
            && pair[1].id == progress.next_ticket
    }) || !safe_absolute(progress.next_worktree)
    {
        return Err("next checkout does not correspond to the next ordered scoped ticket".into());
    }
    let report = progress.next_report;
    let observed = report["observed_at_ms"]
        .as_i64()
        .ok_or("next duty has no observation time")?;
    let named_next = report["next"] == progress.next_ticket
        && report["status"] == "CONTINUE"
        && report["action"]
            .as_str()
            .is_some_and(|action| !action.is_empty());
    let prompted_next = report["status"] == "ALREADY_PROMPTED"
        && report["next"].is_null()
        && report["candidates"].as_array().is_some_and(|items| {
            items.iter().any(|item| {
                item["ticket"] == progress.next_ticket
                    && item["already_prompted"] == true
                    && item["action"]
                        .as_str()
                        .is_some_and(|action| !action.is_empty())
            })
        });
    if report["program"] != evidence.program
        || report["lane"] != evidence.binding.address
        || report["role"] != "code-lead"
        || report["native_complete"] != true
        || report["scope_set_at_ms"] != progress.scope.set_at_ms
        || !(named_next || prompted_next)
    {
        return Err(format!(
            "{}: no current next-duty decision after the prior completion",
            progress.next_ticket
        ));
    }
    let end = tracker_completion(evidence, progress, observed)?
        .or_else(|| {
            native
                .turns
                .iter()
                .filter(|turn| turn.completed)
                .filter_map(|turn| turn.end.zip(turn.final_message.as_ref()))
                .filter(|(end, final_message)| {
                    *end <= observed && accepted_completion(evidence, progress, final_message, *end)
                })
                .map(|(end, _)| end)
                .max()
        })
        .filter(|end| native.first_ms <= *end && *end <= observed)
        .ok_or_else(|| {
            format!(
                "{}: no recorded completion before the next-duty decision",
                progress.completed_ticket
            )
        })?;
    let candidate = stop::exact_candidate(report, progress.next_ticket)?;
    let work_at = native
        .turns
        .iter()
        .find_map(|turn| {
            stop::recorded_continuation(
                turn.work
                    .iter()
                    .filter(|work| work.at_ms >= observed)
                    .map(|work| (work.at_ms, &work.item)),
                progress.next_worktree,
                progress.next_ticket,
                candidate,
            )
            .ok()
        })
        .ok_or_else(|| {
            format!(
                "{}: no native work in a verified ticket and candidate checkout after the next-duty decision",
                progress.next_ticket
            )
        })?;
    if native
        .uncertain_turns
        .iter()
        .any(|at| (end..=work_at).contains(at))
    {
        return Err("native turn lifecycle is incomplete between completion and next work".into());
    }
    verified_inputs(evidence, native, end, work_at)?;
    Ok(())
}

fn tracker_completion(
    evidence: &Continuity<'_>,
    progress: &Progress<'_>,
    before: i64,
) -> Result<Option<i64>, String> {
    if evidence.board["program"] != evidence.program {
        return Err("completion journal belongs to a different program".into());
    }
    let Some(observations) = evidence.board["observations"].as_array() else {
        return Ok(None);
    };
    let matching = || {
        observations.iter().filter_map(|row| {
            let data = &row["data"];
            let at = row["observed_ms"].as_i64()?;
            if row["lane"] != evidence.binding.address
                || data["scope_set_at_ms"] != progress.scope.set_at_ms
                || !(progress.scope.set_at_ms..=before).contains(&at)
            {
                return None;
            }
            let state = data["tickets"][progress.completed_ticket]["tracker"].as_str()?;
            Some((at, state))
        })
    };
    let Some((_, state)) = matching().max_by_key(|(at, _)| *at) else {
        return Ok(None);
    };
    if state != "completed" {
        return Err(format!(
            "{}: current Board tracker evidence does not show completion",
            progress.completed_ticket
        ));
    }
    // Repeated snapshots may retain the terminal state. The latest nonterminal
    // snapshot fences this completion to the current attempt.
    let Some((preceding, "started")) = matching()
        .filter(|(_, state)| *state != "completed")
        .max_by_key(|(at, _)| *at)
    else {
        return Ok(None);
    };
    Ok(matching()
        .filter(|(at, state)| *at > preceding && *state == "completed")
        .map(|(at, _)| at)
        .min())
}

fn accepted_completion(
    evidence: &Continuity<'_>,
    progress: &Progress<'_>,
    final_message: &Text,
    end: i64,
) -> bool {
    let Some(rows) = journal(evidence) else {
        return false;
    };
    let mut decisions = rows.iter().filter(|row| {
        main_stop(evidence, row)
            && row["data"]["event"]["decision_point"] == "stop_legitimacy"
            && row["data"]["event"]["stage"] == "computed"
            && row["data"]["observed_ms"]
                .as_i64()
                .is_some_and(|at| (final_message.at_ms..=end).contains(&at))
    });
    let Some(decision) = decisions.next() else {
        return false;
    };
    if decisions.next().is_some() {
        return false;
    }
    let event = &decision["data"]["event"];
    let scoped = &event["facts"]["assignment"];
    if event["answer"] != "allow"
        || event["action"] != "allow"
        || event["outcome"] != "allowed"
        || scoped["since_ms"] != progress.scope.set_at_ms
        || scoped["tickets"].get(progress.next_ticket).is_none()
    {
        return false;
    }
    let Some(attempt) = decision["data"]["attempt"]
        .as_str()
        .filter(|attempt| !attempt.is_empty())
    else {
        return false;
    };
    rows.iter().any(|row| {
        let data = &row["data"];
        let declaration = &data["event"];
        let halt = &declaration["declaration"];
        let reference = &halt["evidence"];
        main_stop(evidence, row)
            && data["attempt"] == attempt
            && halt["ticket"] == progress.completed_ticket
            && halt["state"] == "done"
            && declaration["outcome"] == "accepted"
            && declaration["source_evidence"]["kind"] == "completion"
            && declaration["source_evidence"]["current"] == true
            && declaration["source_evidence"]["reference"] == *reference
            && scoped["tickets"][progress.completed_ticket]["done"]
                .as_array()
                .is_some_and(|done| done.contains(reference))
            && final_message
                .value
                .lines()
                .filter_map(|line| line.strip_prefix("HALT "))
                .any(|line| {
                    declaration["digest"] == format!("{:x}", Sha256::digest(line))
                        && serde_json::from_str::<Value>(line).is_ok_and(|decl| decl == *halt)
                })
    })
}

/// E2 covers an actual four-hour window, allowing only independently proven waits.
#[implements("FR-053-AC-6", "FR-058-AC-2", "FR-062-AC-2")]
pub(crate) fn evaluate_run(
    evidence: &Continuity<'_>,
    start: i64,
    through: i64,
) -> Result<(), String> {
    let native = Native::read(evidence.rollout, &evidence.binding.session)?;
    evaluate_run_native(evidence, start, through, &native)
}

pub(crate) fn evaluate_run_native(
    evidence: &Continuity<'_>,
    start: i64,
    through: i64,
    native: &Native,
) -> Result<(), String> {
    if start <= 0 || through.saturating_sub(start) < FOUR_HOURS_MS {
        return Err("requested window is shorter than four hours".into());
    }
    if native.first_ms > start || native.last_ms < through {
        return Err("native rollout does not cover the complete observation window".into());
    }
    if native
        .uncertain_turns
        .iter()
        .any(|at| (start..=through).contains(at))
    {
        return Err("native turn lifecycle is incomplete inside the observation window".into());
    }
    if native
        .approvals
        .iter()
        .any(|at| (start..=through).contains(at))
    {
        return Err("native approval interrupted unattended operation".into());
    }

    let inputs = verified_inputs(evidence, native, start, through)?;
    let mut coverage: Vec<_> = native
        .activity
        .iter()
        .map(|&at_ms| (at_ms, at_ms))
        .collect();
    coverage.extend(
        inputs
            .iter()
            .filter_map(|(input, wake)| verified_wait(evidence, native, input, wake)),
    );
    coverage.sort_unstable();
    let mut cursor = start;
    for (began, ended) in coverage {
        if ended < start || began > through {
            continue;
        }
        if began.saturating_sub(cursor) > MAX_IDLE_MS {
            return Err(format!("unexplained idle gap of {} ms", began - cursor));
        }
        cursor = cursor.max(ended.min(through));
    }
    if through.saturating_sub(cursor) > MAX_IDLE_MS {
        return Err(format!(
            "unexplained idle gap of {} ms at window end",
            through - cursor
        ));
    }
    Ok(())
}

fn verified_inputs<'a, 'b>(
    evidence: &'a Continuity<'a>,
    native: &'b Native,
    since: i64,
    through: i64,
) -> Result<Vec<(&'b Text, &'a Wake<'a>)>, String> {
    let inputs = native
        .inputs
        .iter()
        .filter(|input| (since..=through).contains(&input.at_ms));
    let receipts = evidence.receipts;
    if receipts["complete"] != true
        || receipts["has_more"] != false
        || receipts["covered_since_ms"]
            .as_i64()
            .is_none_or(|at| at > since)
        || receipts["covered_until_ms"]
            .as_i64()
            .is_none_or(|at| at < through)
    {
        return Err("relay receipt coverage is incomplete for the unattended window".into());
    }
    let machine =
        MachineName::new(&evidence.binding.machine).map_err(|_| "invalid native machine")?;
    let session: SessionId = evidence
        .binding
        .session
        .parse()
        .map_err(|_| "invalid native session")?;
    let target = AgentName::for_session(&machine, &session);
    let mut used = BTreeSet::new();
    let mut resolved = Vec::new();
    for input in inputs {
        let mut matches = evidence.wakes.iter().filter(|wake| {
            let message = wake.message;
            message.from.as_str() == "ix-board-recovery"
                && message.to.to_string() == evidence.binding.address
                && !message.forwarded
                && message.sent_at_ms <= input.at_ms
                && input.at_ms.saturating_sub(message.sent_at_ms) <= MAX_IDLE_MS
                && input.value.trim() == message.render_from("unverified").trim()
                && delivery_covers(receipts, wake, &target, input.at_ms)
        });
        let wake = matches.next().filter(|wake| !used.contains(wake.original_id))
            .ok_or("native operator input or unverified recovery message entered the unattended window")?;
        if matches.next().is_some() {
            return Err("native recovery input matches ambiguous relay evidence".into());
        }
        used.insert(wake.original_id);
        resolved.push((input, wake));
    }
    Ok(resolved)
}

fn delivery_covers(receipts: &Value, wake: &Wake<'_>, target: &AgentName, at_ms: i64) -> bool {
    let Some(rows) = receipts["events"].as_array() else {
        return false;
    };
    let matching = || {
        rows.iter().map(|row| &row["event"]).filter(|event| {
            event["original_id"] == wake.original_id
                && event["target"] == target.as_str()
                && event["sender"] == "ix-board-recovery"
        })
    };
    let delivered = matching().find(|event| {
        event["outcome"] == "delivered"
            && event["evidence"] == "codex_queued"
            && event["observed_at_ms"].as_i64().is_some_and(|at| {
                at >= wake.message.sent_at_ms && at <= at_ms.saturating_add(5_000)
            })
    });
    let Some(delivered) = delivered else {
        return false;
    };
    let Some(attempt) = delivered["attempt_id"]
        .as_str()
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    matching().any(|event| {
        event["outcome"] == "acknowledged"
            && event["attempt_id"] == attempt
            && event["observed_at_ms"].as_i64().is_some_and(|at| {
                delivered["observed_at_ms"]
                    .as_i64()
                    .is_some_and(|sent| at >= sent)
            })
    })
}

fn verified_wait(
    evidence: &Continuity<'_>,
    native: &Native,
    input: &Text,
    wake: &Wake<'_>,
) -> Option<(i64, i64)> {
    let frame = wake.terminal_frame?;
    if frame["program"] != evidence.program {
        return None;
    }
    let selected = frame["recovery"].as_array()?.iter().find(|row| {
        row["outcome"] == "QUEUED"
            && row["lane"] == evidence.binding.address
            && row["codex_wake"]["recipient"]
                == serde_json::to_value(evidence.binding).unwrap_or(Value::Null)
    })?;
    let wake_record = &selected["codex_wake"];
    let completion = serde_json::from_value::<relay_core::CodexWakeCompletion>(
        wake_record["completion"].clone(),
    )
    .ok()?;
    let request =
        serde_json::from_value::<relay_core::CodexWakeRequest>(wake_record["request"].clone())
            .ok()?;
    let ticket = selected["ticket"].as_str()?;
    if request.program != evidence.program
        || request.lane != evidence.binding.address
        || request.ticket != ticket
        || request.version != 1
        || request.attempt_sha256 != completion.attempt_sha256
        || wake_record["attempt_sha256"] != completion.attempt_sha256
        || wake_record["wake"].as_str().and_then(|id| {
            id.strip_prefix("codex-wake-v2:")
                .or_else(|| id.strip_prefix("codex-wake:"))
        }) != Some(completion.lease_id.as_str())
        || !matches!(
            completion.terminal_state.as_str(),
            "succeeded" | "failed" | "cancelled" | "timed_out" | "refused" | "supervisor_lost"
        )
        || completion.finished_at_ms > wake.message.sent_at_ms
        || !wake.message.text.contains(ticket)
    {
        return None;
    }
    let stop_id = wake_record["accepted_stop"]["stream_id"].as_str()?;
    let stop_at = wake_record["accepted_stop"]["observed_at_ms"].as_i64()?;
    let accepted = journal(evidence)?.iter().find(|row| {
        row["id"] == stop_id
            && main_stop(evidence, row)
            && row["data"]["observed_ms"] == stop_at
            && row["data"]["event"]["answer"] == "allow"
            && row["data"]["event"]["stage"] == "computed"
    })?;
    let event = &accepted["data"]["event"];
    if event["facts"]["assignment"]["since_ms"] != request.scope_set_at_ms
        || !event["facts"]["source_evidence"]
            .as_array()?
            .iter()
            .any(|source| {
                let detail = &source["source_evidence"];
                source["ticket"] == ticket
                    && detail["kind"] == "wake"
                    && detail["verified"] == true
                    && detail["registry"]["requested_id"] == wake_record["wake"]
                    && detail["registry"]["codex"]["attempt_sha256"] == request.attempt_sha256
            })
        || request.running_at_ms > stop_at
        || completion.finished_at_ms <= stop_at
    {
        return None;
    }
    let turn = native.turns.iter().find(|turn| {
        turn.completed
            && turn.start <= stop_at
            && turn
                .end
                .is_some_and(|end| stop_at <= end && end < completion.finished_at_ms)
    })?;
    let end = turn.end?;
    // Any intervening native turn is work or an unrelated wake, not this wait.
    let resumed = native.turns.iter().find(|turn| turn.start > end)?;
    if resumed.start < completion.finished_at_ms
        || resumed.start > input.at_ms
        || resumed.end.is_some_and(|end| end < input.at_ms)
    {
        return None;
    }
    Some((end, completion.finished_at_ms))
}

fn journal<'a>(evidence: &'a Continuity<'_>) -> Option<&'a [Value]> {
    if evidence.board["program"] != evidence.program {
        return None;
    }
    evidence.board["halt_declarations"]
        .as_array()
        .map(Vec::as_slice)
}

fn main_stop(evidence: &Continuity<'_>, row: &Value) -> bool {
    let data = &row["data"];
    data["program"] == evidence.program
        && data["lane"] == evidence.binding.address
        && data["session"] == evidence.binding.session
        && data.get("child") == Some(&Value::Null)
}
