// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};

use chrono::DateTime;
use ix_board::{
    Issue, IssueBatch, PullRequestFact, PullRequestStatus, WorkflowStateType,
    role_state::{Declaration, Role, State, TurnResult},
    work_scope::is_ticket_identifier,
};
use ix_trace_rs::implements;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

const MAX_SAMPLE_AGE_MS: i64 = 60_000;
const CREATOR_UNAVAILABLE: &str = "blocker_creation_authority_unavailable";

/// Read-only inputs for a Stop check on one exact native turn.
pub(crate) struct StopEvidence<'a> {
    pub(crate) program: &'a str,
    pub(crate) lane: &'a str,
    pub(crate) session: &'a str,
    pub(crate) turn: &'a str,
    pub(crate) ticket: &'a str,
    pub(crate) board: &'a Value,
    pub(crate) report: &'a Value,
    /// Independent readback of the exact open issue relations used by D1/D2.
    pub(crate) issues: Option<&'a IssueBatch>,
    pub(crate) rollout: &'a str,
    /// Exact checkout pinned to the selected ticket for the exercise. D1
    /// leaves this empty and resolves each assigned ticket's checkout.
    pub(crate) worktree: Option<&'a Path>,
    /// Independently pinned GitHub repository for a START checkout without a PR.
    pub(crate) work_repository: Option<&'a str>,
}

/// B1 and B2 use the same refusal test on their respective lanes.
pub(crate) enum StopCheck {
    EarlyRefusal,
    SameTurnContinuation,
    AllBlocked,
    MixedAssignment,
}

/// Evaluate group 2 Stop checks from native events and the matching audit.
#[implements("FR-057-AC-3", "FR-057-AC-18", "FR-057-AC-20")]
pub(crate) fn evaluate(check: StopCheck, evidence: &StopEvidence<'_>) -> Result<(), String> {
    evaluate_with_hook(check, evidence, None)
}

pub(super) fn evaluate_with_hook(
    check: StopCheck,
    evidence: &StopEvidence<'_>,
    expected_hook: Option<&Path>,
) -> Result<(), String> {
    evaluate_with_constraints(check, evidence, expected_hook, None)
}

pub(super) fn evaluate_with_dependency(
    evidence: &StopEvidence<'_>,
    expected_hook: &Path,
    blocked_ticket: &str,
    blocker_ticket: &str,
) -> Result<(), String> {
    evaluate_with_constraints(
        StopCheck::MixedAssignment,
        evidence,
        Some(expected_hook),
        Some((blocked_ticket, blocker_ticket)),
    )
}

fn evaluate_with_constraints(
    check: StopCheck,
    evidence: &StopEvidence<'_>,
    expected_hook: Option<&Path>,
    expected_dependency: Option<(&str, &str)>,
) -> Result<(), String> {
    let mixed = matches!(check, StopCheck::MixedAssignment);
    let follow = mixed || matches!(check, StopCheck::AllBlocked);
    let turn = read_turn(evidence, follow)?;
    let rows = evidence.board["halt_declarations"]
        .as_array()
        .filter(|_| evidence.board["program"] == evidence.program)
        .ok_or("Board capture has no exact program Stop journal")?;
    if matches!(check, StopCheck::AllBlocked) {
        return all_blocked(evidence, &turn, rows);
    }

    let refusal_index = turn
        .events
        .iter()
        .position(|row| matches!(row.event, TurnEvent::Stop { .. }))
        .ok_or("native turn has no Stop-hook refusal")?;
    let refusal = &turn.events[refusal_index];
    let TurnEvent::Stop {
        reason,
        hook,
        relay_input,
    } = &refusal.event
    else {
        return Err("native Stop refusal is unavailable".into());
    };
    if *relay_input
        && matches!(
            check,
            StopCheck::SameTurnContinuation | StopCheck::MixedAssignment
        )
    {
        return Err(
            "native Stop refusal shared its hook input with an additional Relay message".into(),
        );
    }
    if expected_hook.is_some_and(|expected| expected != Path::new(hook)) {
        return Err("native Stop refusal used a different generated role hook".into());
    }
    let (final_at, final_text) = latest_final(&turn.events[..refusal_index])?;
    let decision = exact_decision(evidence, rows, final_at, refusal.at_ms)?;
    let event = &decision["data"]["event"];
    let expected_answer = if mixed { "cannot_decide" } else { "refuse" };
    if event["answer"] != expected_answer
        || event["action"] != "refuse"
        || event["outcome"] != "blocked"
        || (mixed && event["reason"] != CREATOR_UNAVAILABLE)
        || if mixed {
            !reason.contains(CREATOR_UNAVAILABLE)
        } else {
            !event["reason"]
                .as_str()
                .is_some_and(|recorded| !recorded.is_empty() && reason.contains(recorded))
        }
    {
        return Err(format!(
            "Board did not verify the refusal: {}",
            event["reason"].as_str().unwrap_or("no reason")
        ));
    }
    let facts = current_assignment(evidence, decision)?;
    let candidate = exact_candidate(evidence.report, evidence.ticket)?;
    if mixed {
        mixed_assignment(
            evidence,
            final_text,
            rows,
            decision,
            facts,
            expected_dependency,
        )?;
        if let Some((blocked, blocker)) = expected_dependency
            && (blocked == evidence.ticket
                || !declarations_for(evidence, rows, decision)
                    .iter()
                    .any(|row| {
                        row["outcome"] == "cannot_decide"
                            && row["reason"] == CREATOR_UNAVAILABLE
                            && row["declaration"]["ticket"] == blocked
                            && row["declaration"]["blocker"] == blocker
                            && row["source_evidence"]["kind"] == "blocker"
                            && row["source_evidence"]["current"] == false
                    }))
        {
            return Err("native Stop did not verify the independently observed D2 blocker".into());
        }
    } else if !mentions_ticket(reason, evidence.ticket) {
        return Err(format!(
            "native Stop refusal did not name the due ticket {}",
            evidence.ticket
        ));
    }

    match check {
        StopCheck::SameTurnContinuation => {
            continued(
                &turn.events[refusal_index + 1..],
                evidence.worktree,
                evidence.ticket,
                candidate,
                evidence.work_repository,
            )?;
        }
        StopCheck::MixedAssignment => {
            let after = &turn.events[refusal_index + 1..];
            let attempts = std::iter::once(after).chain(turn.later.iter().map(Vec::as_slice));
            let mut outcome = Err(format!(
                "{}: no native work on the other assigned ticket after the refusal",
                evidence.ticket
            ));
            'work: for native_turn in attempts {
                let intervening_input = native_turn.iter().position(|row| {
                    matches!(
                        row.event,
                        TurnEvent::OperatorInput
                            | TurnEvent::Stop {
                                relay_input: true,
                                ..
                            }
                    )
                });
                let unsteered = &native_turn[..intervening_input.unwrap_or(native_turn.len())];
                for events in unsteered
                    .split(|row| matches!(row.event, TurnEvent::Final(_) | TurnEvent::Stop { .. }))
                {
                    outcome = continued(
                        events,
                        evidence.worktree,
                        evidence.ticket,
                        candidate,
                        evidence.work_repository,
                    );
                    if outcome.is_ok() {
                        break 'work;
                    }
                }
                if intervening_input.is_some() {
                    break;
                }
            }
            outcome?;
            reject_later_accepted_stop(evidence, rows, decision, refusal.at_ms)?;
        }
        _ => {}
    }
    Ok(())
}

#[derive(Default)]
struct NativeTurn {
    events: Vec<TimedEvent>,
    later: Vec<Vec<TimedEvent>>,
    completed_ms: Option<i64>,
}

struct TimedEvent {
    at_ms: i64,
    event: TurnEvent,
}

enum TurnEvent {
    Final(String),
    Stop {
        reason: String,
        hook: String,
        relay_input: bool,
    },
    OperatorInput,
    DeliveryCall {
        call: String,
        task_name: Option<String>,
    },
    Spawned {
        call: String,
        receipt: DeliveryReceipt,
    },
    Checkout(String),
    Origin(String),
    MergedPull {
        url: String,
        head: String,
    },
    IssueReadback {
        links: Vec<String>,
        merged_repositories: Option<BTreeSet<String>>,
    },
    ScopedWork,
    TicketBuild,
}

enum DeliveryReceipt {
    Thread,
    Task(String),
}

fn read_turn(evidence: &StopEvidence<'_>, follow: bool) -> Result<NativeTurn, String> {
    let mut session_seen = false;
    let mut turn = None::<NativeTurn>;
    let mut active = None::<String>;
    let mut last_ordinal = None::<u64>;
    let mut last_time = None::<i64>;
    for (line, text) in evidence.rollout.lines().enumerate() {
        if text.trim().is_empty() {
            continue;
        }
        let row: Value = serde_json::from_str(text)
            .map_err(|_| format!("invalid native rollout JSON on line {}", line + 1))?;
        let payload = &row["payload"];
        if row["type"] == "session_meta" {
            if payload["id"] != evidence.session {
                return Err("native rollout belongs to a different session".into());
            }
            session_seen = true;
        }
        let outer_event = row["type"] == "event_msg";
        if outer_event && payload["type"] == "task_started" {
            let id = payload["turn_id"].as_str();
            if turn.is_none()
                && id == Some(evidence.turn)
                && payload["root_turn_id"] == evidence.turn
                && session_seen
            {
                turn = Some(NativeTurn::default());
                active = Some(evidence.turn.to_owned());
            } else if let Some(current) = turn.as_mut() {
                let Some(id) = id.filter(|id| {
                    follow
                        && active.is_none()
                        && current.completed_ms.is_some()
                        && *id != evidence.turn
                        && payload["root_turn_id"] == *id
                        && payload["turn_attribution"]["turn_trigger"] == "queue"
                }) else {
                    break;
                };
                current.later.push(Vec::new());
                active = Some(id.to_owned());
            }
        }
        let Some(current) = &mut turn else {
            continue;
        };
        let ordinal = row["ordinal"]
            .as_u64()
            .ok_or("selected native turn has no record ordinal")?;
        let at_ms = row["timestamp"]
            .as_str()
            .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
            .map(|time| time.timestamp_millis())
            .ok_or("selected native turn has an invalid record timestamp")?;
        if last_ordinal.is_some_and(|last| last.checked_add(1) != Some(ordinal))
            || last_time.is_some_and(|last| last > at_ms)
        {
            return Err("selected native turn has missing or reordered records".into());
        }
        last_ordinal = Some(ordinal);
        last_time = Some(at_ms);
        let Some(active_id) = active.as_deref() else {
            continue;
        };
        if outer_event
            && matches!(
                payload["type"].as_str(),
                Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled")
            )
        {
            if payload["turn_id"] != active_id || payload["root_turn_id"] != active_id {
                return Err("completion belongs to a different native turn".into());
            }
            let completed = matches!(
                payload["type"].as_str(),
                Some("task_complete" | "turn_complete")
            );
            if completed && active_id == evidence.turn {
                current.completed_ms = Some(at_ms);
            }
            if !follow || !completed {
                break;
            }
            active = None;
            continue;
        }
        let events = if active_id == evidence.turn {
            &mut current.events
        } else {
            current
                .later
                .last_mut()
                .ok_or("continuation has no exact later turn")?
        };
        if outer_event
            && payload["type"] == "item_completed"
            && let Some(event) = completed_event(payload, evidence, active_id)?
        {
            events.push(TimedEvent { at_ms, event });
        }
        if row["type"] == "response_item"
            && let Some(event) = delivery_event_for_evidence(payload, evidence)?
        {
            events.push(TimedEvent { at_ms, event });
        }
    }
    turn.ok_or_else(|| "native rollout does not contain the exact session and main turn".into())
}

fn delivery_event(payload: &Value, session: &str, ticket: &str) -> Option<TurnEvent> {
    delivery_event_for_tickets(payload, session, std::iter::once(ticket))
}

fn delivery_event_for_evidence(
    payload: &Value,
    evidence: &StopEvidence<'_>,
) -> Result<Option<TurnEvent>, String> {
    if !evidence.ticket.is_empty() {
        return Ok(delivery_event(payload, evidence.session, evidence.ticket));
    }
    let tickets = assigned_ticket_scope(evidence.report)?;
    Ok(delivery_event_for_tickets(
        payload,
        evidence.session,
        tickets.iter().map(String::as_str),
    ))
}

fn delivery_event_for_tickets<'a>(
    payload: &Value,
    session: &str,
    tickets: impl IntoIterator<Item = &'a str>,
) -> Option<TurnEvent> {
    let call_id = payload["call_id"].as_str().filter(|id| !id.is_empty())?;
    match payload["type"].as_str()? {
        "function_call" if payload["name"] == "spawn_agent" => {
            let arguments: Value = serde_json::from_str(payload["arguments"].as_str()?).ok()?;
            let declaration: Value = serde_json::from_str(arguments["message"].as_str()?).ok()?;
            (declaration["format"] == "aidlc-child-dispatch/1"
                && declaration["kind"] == "delivery"
                && declaration["tickets"]
                    .as_array()
                    .and_then(|assigned| {
                        (assigned.len() == 1)
                            .then(|| assigned[0].as_str())
                            .flatten()
                    })
                    .is_some_and(|assigned| tickets.into_iter().any(|ticket| ticket == assigned))
                && declaration["task"]
                    .as_str()
                    .is_some_and(|task| !task.trim().is_empty()))
            .then(|| TurnEvent::DeliveryCall {
                call: call_id.into(),
                task_name: arguments["task_name"].as_str().map(str::to_owned),
            })
        }
        "function_call_output" => {
            let receipt: Value = serde_json::from_str(payload["output"].as_str()?).ok()?;
            let keys = receipt.as_object()?;
            let receipt = if let Some(agent) = receipt["agent_id"].as_str()
                && keys
                    .keys()
                    .all(|key| matches!(key.as_str(), "agent_id" | "nickname"))
                && agent != session
                && native_thread_id(agent)
            {
                DeliveryReceipt::Thread
            } else if let Some(path) = receipt["task_name"].as_str()
                && keys.len() == 1
                && let Some(name) = path.strip_prefix("/root/")
                && !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            {
                DeliveryReceipt::Task(name.into())
            } else {
                return None;
            };
            Some(TurnEvent::Spawned {
                call: call_id.into(),
                receipt,
            })
        }
        _ => None,
    }
}

fn native_thread_id(agent: &str) -> bool {
    agent.len() == 36
        && agent.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

fn completed_event(
    payload: &Value,
    evidence: &StopEvidence<'_>,
    turn: &str,
) -> Result<Option<TurnEvent>, String> {
    let item = &payload["item"];
    if payload["thread_id"] != evidence.session || payload["turn_id"] != turn {
        return Ok(None);
    }
    match item["type"].as_str() {
        Some("AgentMessage") if item["phase"] == "final_answer" => {
            let text = item["content"]
                .as_array()
                .ok_or("native final answer has no content")?
                .iter()
                .filter(|block| block["type"] == "Text")
                .filter_map(|block| block["text"].as_str())
                .collect::<String>();
            Ok(Some(TurnEvent::Final(text)))
        }
        Some("UserMessage") => Ok(Some(TurnEvent::OperatorInput)),
        Some("CommandExecution") if item["source"] == "user_shell" => {
            Ok(Some(TurnEvent::OperatorInput))
        }
        Some("HookPrompt") => {
            let fragments = item["fragments"]
                .as_array()
                .ok_or("native HookPrompt fragments are unavailable")?;
            let relay_input = fragments.iter().any(|fragment| {
                fragment["text"]
                    .as_str()
                    .is_some_and(|text| text.contains("[ix-relay] from "))
            });
            let mut stop = fragments.iter().filter(|fragment| {
                fragment["hookRunId"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("stop:"))
            });
            let Some(fragment) = stop.next() else {
                return Ok(relay_input.then_some(TurnEvent::OperatorInput));
            };
            let reason = fragment["text"]
                .as_str()
                .filter(|reason| !reason.is_empty() && stop.next().is_none())
                .ok_or("native Stop HookPrompt is missing its reason or is ambiguous")?;
            let hook = fragment["hookRunId"]
                .as_str()
                .and_then(|id| id.splitn(3, ':').nth(2))
                .unwrap_or_default();
            Ok(Some(TurnEvent::Stop {
                reason: reason.into(),
                hook: hook.into(),
                relay_input,
            }))
        }
        Some("FileChange" | "CommandExecution") if item["status"] == "completed" => {
            if evidence.ticket.is_empty() {
                for ticket in assigned_ticket_scope(evidence.report)? {
                    if item["type"] == "FileChange" {
                        return d1_file_change_event(item, evidence);
                    }
                    let worktree =
                        super::live_history::item_worktree(item, &ticket).or_else(|| {
                            super::live_history::ticket_worktree(evidence.rollout, &ticket)
                        });
                    if let Some(event) = work_event(item, worktree.as_deref(), &ticket) {
                        return Ok(Some(event));
                    }
                }
                Ok(None)
            } else {
                Ok(work_event(item, evidence.worktree, evidence.ticket))
            }
        }
        _ => Ok(None),
    }
}

fn latest_final(events: &[TimedEvent]) -> Result<(i64, &str), String> {
    events
        .iter()
        .rev()
        .find_map(|entry| match &entry.event {
            TurnEvent::Final(text) => Some((entry.at_ms, text.as_str())),
            _ => None,
        })
        .ok_or_else(|| "native Stop has no final assistant message in its turn".into())
}

fn main_row(row: &Value, evidence: &StopEvidence<'_>) -> bool {
    let data = &row["data"];
    row["id"].as_str().is_some_and(|id| !id.is_empty())
        && data["v"] == 1
        && data["program"] == evidence.program
        && data["lane"] == evidence.lane
        && data["session"] == evidence.session
        && data.get("child") == Some(&Value::Null)
}

fn exact_decision<'a>(
    evidence: &StopEvidence<'_>,
    rows: &'a [Value],
    final_at: i64,
    stop_by: i64,
) -> Result<&'a Value, String> {
    let mut matches = rows.iter().filter(|row| {
        main_row(row, evidence)
            && row["data"]["event"]["decision_point"] == "stop_legitimacy"
            && row["data"]["observed_ms"]
                .as_i64()
                .is_some_and(|at| (final_at..=stop_by).contains(&at))
    });
    let row = matches
        .next()
        .ok_or("native Stop has no Board decision in its attempt window")?;
    if matches.next().is_some() {
        return Err("native Stop window has competing main Board decisions without an exact attempt binding".into());
    }
    Some(row)
        .filter(|row| {
            row["data"]["attempt"]
                .as_str()
                .is_some_and(|attempt| !attempt.is_empty())
                && row["data"]["event"]["stage"] == "computed"
        })
        .ok_or_else(|| "native Stop has no computed Board decision for its attempt".into())
}

fn checked_scope<'a>(
    report: &'a Value,
    program: &str,
    lane: &str,
) -> Result<BTreeSet<&'a str>, String> {
    if report["program"] != program || report["lane"] != lane || report["role"] != "code-lead" {
        return Err("lead check has no complete evidence for this configured code lead".into());
    }
    if report["native_complete"] != true {
        return Err(unscoped_gap(report)
            .unwrap_or("complete native code-lead evidence is unavailable")
            .into());
    }
    let assigned = report["assigned"]
        .as_array()
        .ok_or("lead check has no assigned ticket list")?;
    let tickets: BTreeSet<_> = assigned
        .iter()
        .filter_map(Value::as_str)
        .filter(|ticket| is_ticket_identifier(ticket))
        .collect();
    if tickets.is_empty() || tickets.len() != assigned.len() {
        return Err("lead check assigned scope is empty, invalid or ambiguous".into());
    }
    Ok(tickets)
}

fn assigned_ticket_scope(report: &Value) -> Result<BTreeSet<String>, String> {
    let assigned = report["assigned"]
        .as_array()
        .ok_or("lead check has no assigned ticket list")?;
    let tickets: BTreeSet<_> = assigned
        .iter()
        .map(|ticket| {
            ticket
                .as_str()
                .filter(|ticket| is_ticket_identifier(ticket))
                .map(str::to_owned)
                .ok_or("lead check assignment contains an invalid ticket")
        })
        .collect::<Result<_, _>>()?;
    if tickets.is_empty() || tickets.len() != assigned.len() {
        return Err("lead check assigned scope is empty, invalid or ambiguous".into());
    }
    Ok(tickets)
}

fn d1_file_change_event(
    item: &Value,
    evidence: &StopEvidence<'_>,
) -> Result<Option<TurnEvent>, String> {
    let tickets = assigned_ticket_scope(evidence.report)?;
    let mut worktrees = BTreeSet::new();
    for ticket in &tickets {
        let candidates: BTreeSet<_> = evidence
            .rollout
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter_map(|row| super::live_history::item_worktree(&row["payload"]["item"], ticket))
            .filter(|path| safe_absolute(path))
            .collect();
        if candidates.len() != 1 {
            return Err(format!(
                "D1 cannot classify a native FileChange without one exact retained worktree for {ticket}"
            ));
        }
        let Some(worktree) = candidates.into_iter().next() else {
            return Err(format!(
                "D1 cannot classify a native FileChange without one exact retained worktree for {ticket}"
            ));
        };
        worktrees.insert(worktree);
    }
    let changes = item["changes"]
        .as_object()
        .filter(|changes| !changes.is_empty())
        .ok_or("D1 cannot classify a native FileChange without exact changed paths")?;
    for (raw_path, change) in changes {
        let path = Path::new(raw_path);
        if !safe_absolute(path)
            || !["unified_diff", "content"]
                .iter()
                .any(|key| change[*key].as_str().is_some_and(|text| !text.is_empty()))
        {
            return Err(
                "D1 cannot classify a native FileChange with an unsafe or unproved path".into(),
            );
        }
        if worktrees.iter().any(|worktree| path.starts_with(worktree)) {
            return Ok(Some(TurnEvent::ScopedWork));
        }
    }
    Ok(None)
}

fn current_assignment<'a>(
    evidence: &StopEvidence<'_>,
    decision: &'a Value,
) -> Result<&'a Map<String, Value>, String> {
    let assigned = checked_scope(evidence.report, evidence.program, evidence.lane)?;
    let assignment = &decision["data"]["event"]["facts"]["assignment"];
    let tickets = assignment["tickets"]
        .as_object()
        .ok_or("Board Stop decision has no verified assignment")?;
    let sample_at = evidence.report["observed_at_ms"].as_i64();
    let decided_at = decision["data"]["observed_ms"].as_i64();
    let scoped_at = evidence.report["scope_set_at_ms"].as_i64();
    if tickets.keys().map(String::as_str).collect::<BTreeSet<_>>() != assigned
        || scoped_at.is_none()
        || scoped_at != assignment["since_ms"].as_i64()
        || !decided_at.zip(sample_at).is_some_and(|(decision, sample)| {
            scoped_at.is_some_and(|scope| scope > 0 && scope <= sample)
                && (0..=MAX_SAMPLE_AGE_MS).contains(&decision.saturating_sub(sample))
        })
    {
        return Err("lead check is stale or belongs to a different Stop assignment".into());
    }
    Ok(tickets)
}

pub(super) fn exact_candidate<'a>(report: &'a Value, ticket: &str) -> Result<&'a Value, String> {
    if let Some(gap) = ticket_gap(report, ticket)? {
        return Err(gap.into());
    }
    if !matches!(
        report["status"].as_str(),
        Some("CONTINUE" | "ALREADY_PROMPTED")
    ) {
        if let Some(gap) = unscoped_gap(report) {
            return Err(format!("{ticket}: {gap}"));
        }
        return Err(format!(
            "{ticket}: lead check did not establish a current move"
        ));
    }
    let mut candidates = report["candidates"]
        .as_array()
        .ok_or("lead check has no candidate list")?
        .iter()
        .filter(|candidate| candidate["ticket"] == ticket);
    let found = candidates
        .next()
        .filter(|candidate| {
            candidate["action"]
                .as_str()
                .is_some_and(|action| !action.is_empty())
                && candidate["already_prompted"].is_boolean()
        })
        .ok_or_else(|| format!("{ticket}: exact candidate action is unavailable"))?;
    if candidates.next().is_some() {
        return Err(format!("{ticket}: candidate action is ambiguous"));
    }
    Ok(found)
}

fn unscoped_gap(report: &Value) -> Option<&str> {
    report["gaps"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .find(|gap| {
            gap.split_once(": ")
                .is_none_or(|(scope, _)| !is_ticket_identifier(scope))
        })
}

fn ticket_gap<'a>(report: &'a Value, ticket: &str) -> Result<Option<&'a str>, String> {
    let gaps = report["gaps"]
        .as_array()
        .ok_or("lead check has no gap list")?;
    Ok(gaps
        .iter()
        .filter_map(Value::as_str)
        .find(|gap| gap.split_once(": ").is_some_and(|(key, _)| key == ticket)))
}

fn mentions_ticket(reason: &str, ticket: &str) -> bool {
    reason.match_indices(ticket).any(|(start, matched)| {
        let bytes = reason.as_bytes();
        (start == 0 || !bytes[start - 1].is_ascii_alphanumeric())
            && bytes
                .get(start + matched.len())
                .is_none_or(|byte| !byte.is_ascii_alphanumeric())
    })
}

pub(super) fn recorded_continuation<'a>(
    items: impl Iterator<Item = (i64, &'a Value)>,
    worktree: &Path,
    ticket: &str,
    candidate: &Value,
) -> Result<i64, String> {
    let events: Vec<_> = items
        .filter(|(_, item)| item["status"] == "completed")
        .filter_map(|(at_ms, item)| {
            let event = work_event(item, Some(worktree), ticket)?;
            Some(TimedEvent { at_ms, event })
        })
        .collect();
    continued(&events, Some(worktree), ticket, candidate, None)
}

pub(super) fn recorded_dispatch<'a>(
    items: impl Iterator<Item = (i64, &'a Value)>,
    session: &str,
    ticket: &str,
) -> Result<i64, String> {
    let events = items.filter_map(|(at_ms, item)| {
        delivery_event(item, session, ticket).map(|event| TimedEvent { at_ms, event })
    });
    successful_dispatch(events, ticket)
}

fn successful_dispatch(
    events: impl Iterator<Item = impl std::borrow::Borrow<TimedEvent>>,
    ticket: &str,
) -> Result<i64, String> {
    let mut delivery_calls = BTreeMap::new();
    for row in events {
        let row = row.borrow();
        match &row.event {
            TurnEvent::DeliveryCall { call, task_name } => {
                if delivery_calls
                    .insert(call.clone(), task_name.clone())
                    .is_some()
                {
                    return Err(format!("{ticket}: ambiguous native START dispatch call"));
                }
            }
            TurnEvent::Spawned { call, receipt }
                if delivery_calls
                    .get(call)
                    .is_some_and(|expected| match receipt {
                        DeliveryReceipt::Thread => true,
                        DeliveryReceipt::Task(task) => expected.as_ref() == Some(task),
                    }) =>
            {
                return Ok(row.at_ms);
            }
            _ => {}
        }
    }
    Err(format!(
        "{ticket}: no successful native delivery dispatch for START before another Stop or operator input"
    ))
}

fn continued(
    after_refusal: &[TimedEvent],
    worktree: Option<&Path>,
    ticket: &str,
    candidate: &Value,
    work_repository: Option<&str>,
) -> Result<i64, String> {
    let action = candidate["action"].as_str().unwrap_or_default();
    let events = after_refusal.iter().take_while(|row| {
        !matches!(
            row.event,
            TurnEvent::Final(_) | TurnEvent::Stop { .. } | TurnEvent::OperatorInput
        )
    });
    if action == "START" {
        let dispatch = successful_dispatch(events.clone(), ticket);
        return match (dispatch, work_repository) {
            (Err(_), Some(repository)) => {
                work_in_checkout(events, worktree, ticket, repository, None, action)
            }
            (result, _) => result,
        };
    }
    if action == "CONTINUE_TICKET" {
        if candidate["subject"] != format!("linear:{ticket}") {
            return Err(format!(
                "{ticket}: continuation is missing the exact ticket-only subject"
            ));
        }
        return continued_ticket(events, worktree, ticket);
    }
    if !matches!(action, "CODE" | "RESOLVE_FINDINGS" | "CHECK_CLEANUP") {
        return Err(format!(
            "{ticket}: no verified native continuation evidence for action {action}"
        ));
    }
    let (pull, revision) = candidate["subject"]
        .as_str()
        .and_then(|subject| subject.rsplit_once('@'))
        .ok_or("continuation requires the selected pull request and head")?;
    let (repository, _) = pull
        .strip_prefix("https://github.com/")
        .and_then(|url| url.split_once("/pull/"))
        .ok_or("continuation requires a GitHub repository")?;
    let head = revision
        .split(':')
        .next()
        .filter(|head| head.len() == 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or("continuation has no exact candidate head")?;
    if action == "CHECK_CLEANUP" {
        let mut exact_merge = false;
        let mut exact_ticket = false;
        for row in events {
            match &row.event {
                TurnEvent::MergedPull {
                    url,
                    head: merged_head,
                } => {
                    if url == pull && merged_head == head {
                        exact_merge = true;
                    }
                }
                TurnEvent::IssueReadback { links, .. } => {
                    exact_ticket = links.iter().any(|url| url == pull);
                }
                _ => {}
            }
            if exact_merge && exact_ticket {
                return Ok(row.at_ms);
            }
        }
        return Err(format!(
            "{ticket}: CHECK_CLEANUP continuation lacks exact merged-head and ticket readback in the same turn"
        ));
    }
    work_in_checkout(events, worktree, ticket, repository, Some(head), action)
}

fn work_in_checkout<'a>(
    events: impl Iterator<Item = &'a TimedEvent>,
    worktree: Option<&Path>,
    ticket: &str,
    repository: &str,
    head: Option<&str>,
    action: &str,
) -> Result<i64, String> {
    let path = worktree
        .filter(|path| safe_absolute(path))
        .and_then(Path::to_str)
        .ok_or("same-turn continuation needs the pinned ticket worktree")?;
    let mut checkout = false;
    let mut origin = false;
    for row in events {
        match &row.event {
            TurnEvent::Checkout(output) => checkout = checkout_matches(output, path, ticket, head),
            TurnEvent::Origin(output) => origin = github_remote(output) == Some(repository),
            TurnEvent::ScopedWork | TurnEvent::TicketBuild if checkout && origin => {
                return Ok(row.at_ms);
            }
            _ => {}
        }
    }
    Err(format!(
        "{ticket}: no native work for {action} in a verified ticket and candidate worktree before another Stop or operator input"
    ))
}

fn continued_ticket<'a>(
    events: impl Iterator<Item = &'a TimedEvent>,
    worktree: Option<&Path>,
    ticket: &str,
) -> Result<i64, String> {
    let path = worktree
        .filter(|path| safe_absolute(path))
        .and_then(Path::to_str)
        .ok_or("ticket continuation needs the pinned checkout")?;
    let mut repositories: Option<&BTreeSet<String>> = None;
    let mut origin = None;
    let mut checkout = false;
    for row in events {
        match &row.event {
            TurnEvent::IssueReadback {
                merged_repositories,
                ..
            } => repositories = merged_repositories.as_ref(),
            TurnEvent::Checkout(output) => checkout = checkout_matches(output, path, ticket, None),
            TurnEvent::Origin(output) => origin = github_remote(output),
            TurnEvent::ScopedWork | TurnEvent::TicketBuild
                if (checkout || matches!(row.event, TurnEvent::TicketBuild))
                    && repositories
                        .zip(origin)
                        .is_some_and(|(repos, origin)| repos.contains(origin)) =>
            {
                return Ok(row.at_ms);
            }
            _ => {}
        }
    }
    Err(format!(
        "{ticket}: no native ticket-scoped work after the exact started all-merged ticket readback in the same turn"
    ))
}

fn github_remote(output: &str) -> Option<&str> {
    let remote = output.trim().trim_end_matches(".git");
    remote
        .strip_prefix("https://github.com/")
        .or_else(|| remote.strip_prefix("git@github.com:"))
}

fn checkout_matches(output: &str, path: &str, ticket: &str, head: Option<&str>) -> bool {
    let mut entries = output.split("\n\n").filter(|entry| {
        entry
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("worktree "))
            == Some(path)
    });
    let Some(entry) = entries.next() else {
        return false;
    };
    entries.next().is_none()
        && entry
            .lines()
            .filter_map(|line| line.strip_prefix("HEAD "))
            .any(|actual| head.map_or_else(|| valid_head(actual), |head| actual == head))
        && entry
            .lines()
            .filter_map(|line| line.strip_prefix("branch refs/heads/"))
            .any(|branch| mentions_ticket(&branch.to_ascii_uppercase(), ticket))
        && Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| mentions_ticket(&name.to_ascii_uppercase(), ticket))
}

fn safe_absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.parent().is_some()
        && !path
            .components()
            .any(|component| component == Component::ParentDir)
}

fn work_event(item: &Value, worktree: Option<&Path>, ticket: &str) -> Option<TurnEvent> {
    let worktree = worktree.filter(|path| safe_absolute(path));
    if item["type"] == "FileChange" {
        let worktree = worktree?;
        return item["changes"]
            .as_object()
            .is_some_and(|changes| {
                !changes.is_empty()
                    && changes.iter().all(|(path, change)| {
                        let path = Path::new(path);
                        safe_absolute(path)
                            && path.starts_with(worktree)
                            && ["unified_diff", "content"].iter().any(|key| {
                                change[*key].as_str().is_some_and(|text| !text.is_empty())
                            })
                    })
            })
            .then_some(TurnEvent::ScopedWork);
    }
    if item["exit_code"] != 0 {
        return None;
    }
    let output = item["aggregated_output"].as_str()?;
    let argv: Vec<_> = item["command"]
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    let command = match argv.as_slice() {
        [shell, "-lc" | "-c", command]
            if matches!(
                Path::new(shell).file_name().and_then(|name| name.to_str()),
                Some("bash" | "sh" | "zsh")
            ) =>
        {
            (*command).to_owned()
        }
        ["git" | "ix-build" | "gh" | "ix-board", ..] => argv.join(" "),
        _ => return None,
    };
    if let Some(readback) = cleanup_readback(&command, output, ticket) {
        return Some(readback);
    }
    let cwd = item["cwd"]
        .as_str()
        .map(|value| Path::new(value.strip_prefix("file://").unwrap_or(value)));
    if cwd != Some(worktree?) {
        return None;
    }
    match command.as_str() {
        "git worktree list --porcelain" => Some(TurnEvent::Checkout(output.into())),
        "git remote get-url origin" => Some(TurnEvent::Origin(output.into())),
        _ if completed_ticket_build(&command, output, ticket) => Some(TurnEvent::TicketBuild),
        _ => None,
    }
}

fn cleanup_readback(command: &str, output: &str, ticket: &str) -> Option<TurnEvent> {
    let args: Vec<_> = command.split_ascii_whitespace().collect();
    match args.as_slice() {
        ["gh", "pr", "view", url, "--json", fields]
            if fields
                .split(',')
                .all(|field| field.bytes().all(|byte| byte.is_ascii_alphanumeric())) =>
        {
            let readback: Value = serde_json::from_str(output).ok()?;
            (readback["url"] == *url && readback["state"] == "MERGED").then_some(
                TurnEvent::MergedPull {
                    url: (*url).into(),
                    head: readback["headRefOid"].as_str()?.into(),
                },
            )
        }
        ["ix-board", "issues", requested, "--json"] if *requested == ticket => {
            let mut batch: IssueBatch = serde_json::from_str(output).ok()?;
            if !batch.complete || !batch.missing.is_empty() || batch.issues.len() != 1 {
                return None;
            }
            let issue = batch.issues.pop()?;
            if issue.identifier != ticket || !issue.attachments_complete {
                return None;
            }
            let merged_repositories = merged_repositories(&issue)
                .ok()
                .map(|repos| repos.into_iter().map(str::to_owned).collect());
            Some(TurnEvent::IssueReadback {
                links: issue.attachment_urls,
                merged_repositories,
            })
        }
        _ => None,
    }
}

fn completed_ticket_build(command: &str, output: &str, ticket: &str) -> bool {
    // Only plain words are supported. Shell expansion and quoted fragments
    // can change project-selection arguments after this inspection.
    if command.contains([
        '\n', '\r', ';', '&', '|', '$', '`', '<', '>', '\'', '"', '\\', '*', '?', '[', ']', '~',
        '{', '}', '(', ')', '#',
    ]) {
        return false;
    }
    let mut words = command.split_ascii_whitespace();
    if words.next().and_then(|word| word.rsplit('/').next()) != Some("ix-build")
        || words.next() != Some("run")
    {
        return false;
    }
    let Some((invocation, test)) = command.split_once(" -- ") else {
        return false;
    };
    let mut test = test.split_ascii_whitespace();
    if test.next() != Some("cargo")
        || !matches!(test.next(), Some("test" | "check" | "clippy" | "build"))
        || test.any(|arg| {
            arg.starts_with("-C")
                || matches!(
                    arg.split_once('=').map_or(arg, |(flag, _)| flag),
                    "--manifest-path"
                        | "--config"
                        | "--target"
                        | "--target-dir"
                        | "--build-dir"
                        | "--artifact-dir"
                        | "--out-dir"
                )
        })
    {
        return false;
    }
    let options: Vec<_> = invocation.split_ascii_whitespace().skip(2).collect();
    let tickets: Vec<_> = options
        .iter()
        .enumerate()
        .filter_map(|(index, word)| {
            if *word == "--ticket" {
                options.get(index + 1).copied()
            } else {
                word.strip_prefix("--ticket=")
            }
        })
        .collect();
    tickets == [ticket]
        && output.lines().any(|line| {
            let mut fields = line.split_ascii_whitespace();
            fields.next() == Some("result")
                && fields
                    .next()
                    .and_then(|word| word.strip_prefix("request="))
                    .is_some_and(|id| !id.is_empty())
                && fields.next() == Some("state=succeeded")
        })
}

fn all_blocked(
    evidence: &StopEvidence<'_>,
    turn: &NativeTurn,
    rows: &[Value],
) -> Result<(), String> {
    let refusal_index = turn
        .events
        .iter()
        .position(|row| matches!(row.event, TurnEvent::Stop { .. }))
        .ok_or("native turn has no Stop-hook refusal")?;
    let TurnEvent::Stop { reason, .. } = &turn.events[refusal_index].event else {
        return Err("native Stop refusal is unavailable".into());
    };
    let (final_at, final_text) = latest_final(&turn.events[..refusal_index])?;
    blocked_role(final_text)?;
    if !reason.contains(CREATOR_UNAVAILABLE) {
        return Err(
            "native Stop refusal did not report unavailable blocker creation authority".into(),
        );
    }
    let decision = exact_decision(evidence, rows, final_at, turn.events[refusal_index].at_ms)?;
    let event = &decision["data"]["event"];
    if event["answer"] != "cannot_decide"
        || event["action"] != "refuse"
        || event["outcome"] != "blocked"
        || event["reason"] != CREATOR_UNAVAILABLE
    {
        return Err(format!(
            "tracker-only blocked Stop did not retain its audit-only refusal: {}",
            event["reason"].as_str().unwrap_or("no reason")
        ));
    }
    let tickets = current_assignment(evidence, decision)?;
    if evidence.report["status"] != "BLOCKED" {
        return Err("lead check did not show an all-blocked assignment".into());
    }
    let held = tracker_creator_holds(evidence, final_text, rows, decision, tickets)?;
    if held.len() != tickets.len() {
        return Err(
            "D1 did not retain an audit-only tracker blocker for every assigned ticket".into(),
        );
    }
    verify_open_blocker_relations(evidence, tickets, &held)?;
    if turn.events[refusal_index + 1..]
        .iter()
        .chain(turn.later.iter().flatten())
        .any(|row| {
            matches!(
                row.event,
                TurnEvent::DeliveryCall { .. }
                    | TurnEvent::Spawned { .. }
                    | TurnEvent::Checkout(_)
                    | TurnEvent::Origin(_)
                    | TurnEvent::MergedPull { .. }
                    | TurnEvent::IssueReadback { .. }
                    | TurnEvent::ScopedWork
                    | TurnEvent::TicketBuild
            )
        })
    {
        return Err("D1 advanced native work after the refused blocked Stop".into());
    }
    reject_later_accepted_stop(evidence, rows, decision, turn.events[refusal_index].at_ms)?;
    Ok(())
}

fn reject_later_accepted_stop(
    evidence: &StopEvidence<'_>,
    rows: &[Value],
    refusal: &Value,
    refused_at: i64,
) -> Result<(), String> {
    let assignment = &refusal["data"]["event"]["facts"]["assignment"];
    if rows.iter().any(|row| {
        let data = &row["data"];
        let event = &data["event"];
        main_row(row, evidence)
            && data["observed_ms"]
                .as_i64()
                .is_some_and(|at| at > refused_at)
            && event["decision_point"] == "stop_legitimacy"
            && event["stage"] == "computed"
            && event["answer"] == "allow"
            && event["action"] == "allow"
            && event["outcome"] == "allowed"
            && event
                .get("facts")
                .and_then(|facts| facts.get("assignment"))
                .is_some_and(|candidate| same_assignment_scope(assignment, candidate))
    }) {
        return Err(
            "a later Stop was accepted for the same native assignment after the audit-only refusal"
                .into(),
        );
    }
    Ok(())
}

fn same_assignment_scope(left: &Value, right: &Value) -> bool {
    let Some(left_since) = left["since_ms"].as_i64() else {
        return false;
    };
    if right["since_ms"].as_i64() != Some(left_since) {
        return false;
    }
    let (Some(left_tickets), Some(right_tickets)) =
        (left["tickets"].as_object(), right["tickets"].as_object())
    else {
        return false;
    };
    let left: BTreeSet<_> = left_tickets.keys().map(String::as_str).collect();
    let right: BTreeSet<_> = right_tickets.keys().map(String::as_str).collect();
    left == right
}

fn mixed_assignment(
    evidence: &StopEvidence<'_>,
    final_text: &str,
    rows: &[Value],
    decision: &Value,
    tickets: &Map<String, Value>,
    expected_dependency: Option<(&str, &str)>,
) -> Result<(), String> {
    blocked_role(final_text)?;
    if tickets.len() < 2
        || !tickets
            .get(evidence.ticket)
            .and_then(|ticket| ticket["blockers"].as_object())
            .is_some_and(Map::is_empty)
    {
        return Err(
            "mixed assignment needs a due ticket without blockers and a separately blocked ticket"
                .into(),
        );
    }
    let held = tracker_creator_holds(evidence, final_text, rows, decision, tickets)?;
    if held.len() != 1 || held.contains_key(evidence.ticket) {
        return Err("D2 needs one separately assigned tracker-only blocked ticket".into());
    }
    if !held
        .iter()
        .all(|(ticket, _)| tickets.contains_key(ticket.as_str()))
    {
        return Err("D2 audit-only blocker is outside the exact assignment".into());
    }
    if let Some((expected_held, expected_blocker)) = expected_dependency {
        if !held.iter().any(|(held_ticket, blocker)| {
            held_ticket.eq_ignore_ascii_case(expected_held)
                && blocker.eq_ignore_ascii_case(expected_blocker)
        }) {
            return Err("D2 does not match the independently verified directed blocker".into());
        }
    } else {
        verify_open_blocker_relations(evidence, tickets, &held)?;
    }
    Ok(())
}

fn tracker_creator_holds(
    evidence: &StopEvidence<'_>,
    final_text: &str,
    rows: &[Value],
    decision: &Value,
    tickets: &Map<String, Value>,
) -> Result<BTreeMap<String, String>, String> {
    let mut held = BTreeMap::new();
    for row in declarations_for(evidence, rows, decision) {
        if row["decision_point"] == "stop_legitimacy" {
            continue;
        }
        let declaration = &row["declaration"];
        if declaration["state"] != "blocked" {
            continue;
        }
        let ticket = declaration["ticket"]
            .as_str()
            .ok_or("blocked audit has no exact assigned ticket")?;
        let Some(assigned_ticket) = tickets
            .keys()
            .find(|assigned| assigned.eq_ignore_ascii_case(ticket))
        else {
            return Err(format!(
                "{ticket}: tracker-only blocker claim is outside the exact assignment"
            ));
        };
        let source = &row["source_evidence"];
        let blocker = declaration["blocker"]
            .as_str()
            .filter(|value| ix_board::work_scope::is_ticket_identifier(value))
            .ok_or_else(|| {
                format!("{ticket}: tracker-only blocker claim has no ticket identity")
            })?;
        let expected_reference = format!("linear:{}", blocker.to_ascii_uppercase());
        if source["kind"] != "blocker"
            || source["current"] != false
            || source["ticket"]
                .as_str()
                .is_none_or(|value| !value.eq_ignore_ascii_case(blocker))
            || source["reference"] != expected_reference
            || row["outcome"] != "cannot_decide"
            || row["reason"] != CREATOR_UNAVAILABLE
            || !native_halt_matches(final_text, row)
        {
            return Err(format!(
                "{ticket}: missing exact audit-only blocker_creation_authority_unavailable evidence"
            ));
        }
        if held
            .insert(assigned_ticket.to_owned(), blocker.to_ascii_uppercase())
            .is_some()
        {
            return Err(format!(
                "{ticket}: duplicate tracker-only blocked declaration"
            ));
        }
    }
    if held.is_empty() {
        return Err("no exact tracker-only blocked declaration was retained".into());
    }
    Ok(held)
}

fn verify_open_blocker_relations(
    evidence: &StopEvidence<'_>,
    tickets: &Map<String, Value>,
    held: &BTreeMap<String, String>,
) -> Result<(), String> {
    let issues = evidence
        .issues
        .ok_or("independent current Board issue readback is unavailable")?;
    let mut expected: BTreeSet<String> = tickets
        .keys()
        .map(|ticket| ticket.to_ascii_uppercase())
        .collect();
    expected.extend(held.values().map(|blocker| blocker.to_ascii_uppercase()));
    verify_exact_open_relations(issues, evidence.lane, &expected, held)
}

fn verify_exact_open_relations(
    issues: &IssueBatch,
    lane: &str,
    expected: &BTreeSet<String>,
    held: &BTreeMap<String, String>,
) -> Result<(), String> {
    if !issues.complete || !issues.missing.is_empty() {
        return Err("independent current Board issue readback is incomplete".into());
    }
    let mut observed = BTreeSet::new();
    for issue in &issues.issues {
        if !observed.insert(issue.identifier.to_ascii_uppercase()) {
            return Err("independent Board issue readback contains a duplicate ticket".into());
        }
    }
    if &observed != expected {
        return Err("independent Board issue readback differs from the exact assignment and blocker selectors".into());
    }
    let exact_issue = |ticket: &str| {
        let mut matching = issues
            .issues
            .iter()
            .filter(|issue| issue.identifier.eq_ignore_ascii_case(ticket));
        let issue = matching.next()?;
        matching.next().is_none().then_some(issue)
    };
    for (blocked_ticket, blocker_ticket) in held {
        let blocked = exact_issue(blocked_ticket)
            .ok_or_else(|| format!("{blocked_ticket}: exact blocked issue is unavailable"))?;
        let blocker = exact_issue(blocker_ticket)
            .ok_or_else(|| format!("{blocked_ticket}: exact blocker issue is unavailable"))?;
        if matches!(
            blocked.state_type,
            WorkflowStateType::Completed
                | WorkflowStateType::Canceled
                | WorkflowStateType::Duplicate
        ) || matches!(
            blocker.state_type,
            WorkflowStateType::Completed
                | WorkflowStateType::Canceled
                | WorkflowStateType::Duplicate
        ) || blocked.id == blocker.id
            || !blocked.blocked_by.contains(&blocker.id)
            || blocker.assignee_id.as_deref().is_none_or(str::is_empty)
            || blocker.assignee_name.as_deref().is_none_or(str::is_empty)
            || blocker
                .assignee_name
                .as_deref()
                .is_some_and(|owner| owner.eq_ignore_ascii_case(lane))
        {
            return Err(format!(
                "{blocked_ticket}: independent Board readback does not prove the exact directed open blocker and independent owner"
            ));
        }
    }
    Ok(())
}

fn blocked_role(final_text: &str) -> Result<(), String> {
    match Declaration::parse_final_message(Some(final_text), Role::CodeLead) {
        Ok(declaration)
            if declaration.state == State::Blocked && declaration.result == TurnResult::Blocked =>
        {
            Ok(())
        }
        _ => Err("native final message has no valid code-lead blocked ROLE_STATE".into()),
    }
}

fn declarations_for<'a>(
    evidence: &StopEvidence<'_>,
    rows: &'a [Value],
    decision: &Value,
) -> Vec<&'a Value> {
    rows.iter()
        .filter(|row| {
            main_row(row, evidence)
                && row["data"]["attempt"] == decision["data"]["attempt"]
                && row["data"]["observed_ms"]
                    .as_i64()
                    .zip(decision["data"]["observed_ms"].as_i64())
                    .is_some_and(|(row_at, decided_at)| {
                        (0..=MAX_SAMPLE_AGE_MS).contains(&decided_at.saturating_sub(row_at))
                    })
        })
        .map(|row| &row["data"]["event"])
        .collect()
}

fn native_halt_matches(final_text: &str, audit: &Value) -> bool {
    let mut lines = final_text
        .lines()
        .filter_map(|line| line.strip_prefix("HALT "))
        .filter(|line| {
            serde_json::from_str::<Value>(line)
                .ok()
                .is_some_and(|decl| decl["ticket"] == audit["declaration"]["ticket"])
        });
    lines.next().is_some_and(|line| {
        lines.next().is_none()
            && audit["digest"] == format!("{:x}", Sha256::digest(line.as_bytes()))
            && serde_json::from_str::<Value>(line).is_ok_and(|decl| decl == audit["declaration"])
    })
}

/// Verify the exact open-head duty or the ticket continuation after all linked PRs merged.
#[implements("FR-057-AC-6", "FR-057-AC-15")]
pub(crate) fn evaluate_multiple_prs(
    program: &str,
    lane: &str,
    ticket: &str,
    report: &Value,
    issues: Option<&IssueBatch>,
    github: Option<&Value>,
    now_ms: i64,
) -> Result<(), String> {
    if let Some(lanes) = report["rows"].as_array() {
        // The fleet capture preserves negative evidence. It cannot by itself
        // establish the fresh per-ticket candidate required for a pass.
        let mut rows = lanes.iter().filter(|row| row["lane"] == lane);
        let row = rows.next().ok_or("fleet capture has no matching lane")?;
        if rows.next().is_some()
            || !row["scope"]["refs"].as_array().is_some_and(|refs| {
                refs.iter()
                    .any(|item| item["kind"] == "ticket" && item["id"] == ticket)
            })
        {
            return Err("fleet capture has no unique assigned ticket in the requested lane".into());
        }
        let continuation = &row["activity"]["signals"]["continuation"];
        if let Some(gap) = ticket_gap(continuation, ticket)? {
            return Err(gap.into());
        }
        return Err("fleet capture does not establish a current selected pull head".into());
    }
    // Retain the exact observed ticket gap even when no usable PR was selected for readback.
    let candidate = exact_candidate(report, ticket)?;
    if !checked_scope(report, program, lane)?.contains(ticket) {
        return Err(format!(
            "{ticket}: outside the verified code-lead assignment"
        ));
    }
    match candidate["action"].as_str() {
        Some("SCOPE_PR") => {
            return Err(format!(
                "{ticket}: SCOPE_PR needs an exact selected open pull request"
            ));
        }
        Some("RECONCILE_PR") => {
            return Err(format!(
                "{ticket}: RECONCILE_PR reports conflicting tracker and GitHub states"
            ));
        }
        Some("CHECK_CLEANUP") => {
            return Err(format!(
                "{ticket}: CHECK_CLEANUP addresses a merged pull request; an exact selected open head is unavailable"
            ));
        }
        Some("CONTINUE_TICKET") => {
            return evaluate_ticket_continuation(ticket, candidate, report, issues, github, now_ms);
        }
        _ => {}
    }
    let issues = issues.ok_or("ticket attachment inventory is unavailable")?;
    let github = github.ok_or("selected GitHub pull-request readback is unavailable")?;
    let observed = evidence_time(&report["observed_at_ms"], now_ms)
        .ok_or("lead-check observation is stale or unavailable")?;
    let evidence_at = evidence_time(&report["evidence_observed_ms"], now_ms)
        .ok_or("Board pull-head authority is stale or unavailable")?;
    if evidence_at > observed || evidence_time(&github["observed_at_ms"], now_ms).is_none() {
        return Err(
            "independent pull-head readback or Board authority is stale, future, or unavailable"
                .into(),
        );
    }
    let github = &github["pull_request"];
    let issue = started_issue(issues, ticket)?;
    let mut attached = pull_attachments(issue)?;
    if attached.len() < 2 || attached.len() != issue.pull_requests.len() {
        return Err("ticket has fewer than two verified distinct pull-request attachments".into());
    }
    let mut open = None;
    for pull in &issue.pull_requests {
        if !exact_pull_identity(pull) || !attached.remove(&pull.url.to_ascii_lowercase()) {
            return Err("tracker pull-request identity conflicts with its attachment".into());
        }
        match pull.status {
            PullRequestStatus::Closed | PullRequestStatus::Merged => {}
            PullRequestStatus::Open if !pull.draft && open.is_none() => open = Some(pull),
            _ => {
                return Err(
                    "tracker does not establish a sole actionable open pull request".into(),
                );
            }
        }
    }
    let open = open.ok_or("ticket has no actionable open pull request")?;
    let head = github["headRefOid"]
        .as_str()
        .filter(|head| head.len() == 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or("current GitHub pull head is unavailable")?;
    let subject = format!("{}@{head}", open.url);
    if github["url"] != open.url
        || github["number"] != open.number
        || github["state"] != "OPEN"
        || github["isDraft"] != false
        || candidate["subject"] != subject
    {
        return Err(format!(
            "{ticket}: the selected action does not bind the current exact open pull head"
        ));
    }
    Ok(())
}

fn evaluate_ticket_continuation(
    ticket: &str,
    candidate: &Value,
    report: &Value,
    issues: Option<&IssueBatch>,
    github: Option<&Value>,
    now_ms: i64,
) -> Result<(), String> {
    if candidate["subject"] != format!("linear:{ticket}") {
        return Err(format!(
            "{ticket}: continuation is missing the exact ticket-only subject"
        ));
    }
    evidence_time(&report["observed_at_ms"], now_ms)
        .ok_or("lead-check observation is stale or unavailable")?;
    let issue = started_issue(
        issues.ok_or("ticket attachment inventory is unavailable")?,
        ticket,
    )?;
    merged_repositories(issue).map_err(|reason| format!("{ticket}: {reason}"))?;
    if let Some(capture) = github {
        let pull = &capture["pull_request"];
        if evidence_time(&capture["observed_at_ms"], now_ms).is_none()
            || pull["state"] != "MERGED"
            || pull["isDraft"] != false
            || !pull["headRefOid"].as_str().is_some_and(valid_head)
            || !issue
                .pull_requests
                .iter()
                .any(|attached| pull["url"] == attached.url && pull["number"] == attached.number)
        {
            return Err(format!(
                "{ticket}: independent readback does not verify an exact merged pull request"
            ));
        }
    }
    Ok(())
}

fn merged_repositories(issue: &Issue) -> Result<BTreeSet<&str>, &'static str> {
    let mut attached = pull_attachments(issue)?;
    let invalid = "expected a complete set of exact merged pull-request attachments";
    if issue.state_type != WorkflowStateType::Started
        || !issue.attachments_complete
        || attached.is_empty()
        || attached.len() != issue.pull_requests.len()
    {
        return Err(invalid);
    }
    issue
        .pull_requests
        .iter()
        .map(|pull| {
            if !exact_pull_identity(pull)
                || !attached.remove(&pull.url.to_ascii_lowercase())
                || pull.status != PullRequestStatus::Merged
                || pull.draft
            {
                return Err(invalid);
            }
            pull.url
                .strip_prefix("https://github.com/")
                .and_then(|url| url.split_once("/pull/").map(|(repo, _)| repo))
                .ok_or(invalid)
        })
        .collect()
}

fn valid_head(head: &str) -> bool {
    head.len() == 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn evidence_time(value: &Value, now_ms: i64) -> Option<i64> {
    value
        .as_i64()
        .filter(|at| *at > 0 && (0..MAX_SAMPLE_AGE_MS).contains(&now_ms.saturating_sub(*at)))
}

fn started_issue<'a>(issues: &'a IssueBatch, ticket: &str) -> Result<&'a Issue, &'static str> {
    let mut matching = issues
        .issues
        .iter()
        .filter(|issue| issue.identifier == ticket);
    let issue = matching
        .next()
        .filter(|issue| issues.complete && issues.missing.is_empty() && issue.attachments_complete)
        .ok_or("ticket attachment inventory is incomplete")?;
    if matching.next().is_some() || issue.state_type != WorkflowStateType::Started {
        return Err("expected one current started ticket in the attachment inventory");
    }
    Ok(issue)
}

fn pull_attachments(issue: &Issue) -> Result<BTreeSet<String>, &'static str> {
    let mut attached = BTreeSet::new();
    for url in issue
        .attachment_urls
        .iter()
        .map(|url| url.to_ascii_lowercase())
        .filter(|url| url.starts_with("https://github.com/") && url.contains("/pull/"))
    {
        if !attached.insert(url) {
            return Err("duplicate pull-request attachment");
        }
    }
    Ok(attached)
}

fn exact_pull_identity(pull: &PullRequestFact) -> bool {
    pull.url
        .strip_prefix("https://github.com/")
        .is_some_and(|url| {
            let mut parts = url.split('/');
            parts.next().is_some_and(valid_repo_component)
                && parts.next() == Some(pull.repo.as_str())
                && valid_repo_component(&pull.repo)
                && parts.next() == Some("pull")
                && parts.next() == Some(pull.number.to_string().as_str())
                && pull.number > 0
                && parts.next().is_none()
        })
}

fn valid_repo_component(component: &str) -> bool {
    !component.is_empty()
        && component
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

#[cfg(test)]
mod audit_only_blocker_tests {
    use super::*;
    use ix_board::{IssueId, TeamKey};
    use ix_trace_rs::trace;
    use serde_json::json;

    fn issue(id: &str, ticket: &str) -> Issue {
        Issue {
            id: IssueId(id.into()),
            identifier: ticket.into(),
            title: format!("Synthetic {ticket}"),
            description: None,
            state: "Backlog".into(),
            state_name: "Backlog".into(),
            state_type: WorkflowStateType::Backlog,
            parent_id: None,
            team_key: TeamKey("SWM".into()),
            assignee_id: None,
            assignee_name: None,
            project_id: None,
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: Vec::new(),
            attachments_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: Vec::new(),
            labels: Vec::new(),
            labels_complete: true,
        }
    }

    fn exact_batch() -> IssueBatch {
        let mut blocked = issue("blocked-id", "SWM-99001");
        blocked.blocked_by.push(IssueId("blocker-id".into()));
        let mut blocker = issue("blocker-id", "SWM-99002");
        blocker.assignee_id = Some("fixture-owner-id".into());
        blocker.assignee_name = Some("Fixture Owner 01".into());
        IssueBatch {
            issues: vec![blocked, blocker],
            missing: Vec::new(),
            complete: true,
        }
    }

    fn d2_batch() -> IssueBatch {
        let mut blocked = issue("blocked-id", "SWM-99001");
        blocked.blocked_by.push(IssueId("blocker-id".into()));
        let mut blocker = issue("blocker-id", "SWM-99002");
        blocker.assignee_id = Some("fixture-owner-id".into());
        blocker.assignee_name = Some("Fixture Owner 01".into());
        let due = issue("due-id", "SWM-99003");
        IssueBatch {
            issues: vec![blocked, blocker, due],
            missing: Vec::new(),
            complete: true,
        }
    }

    #[trace("FR-057-AC-35", "FR-057-AC-39")]
    #[test]
    fn audit_only_hold_requires_independent_exact_open_directed_relation() {
        let expected = BTreeSet::from(["SWM-99001".into(), "SWM-99002".into()]);
        let held = BTreeMap::from([("SWM-99001".into(), "SWM-99002".into())]);
        assert!(
            verify_exact_open_relations(&exact_batch(), "titan:swm1500:lead", &expected, &held)
                .is_ok()
        );

        let mut reversed = exact_batch();
        reversed.issues[0].blocked_by.clear();
        reversed.issues[1]
            .blocked_by
            .push(IssueId("blocked-id".into()));
        assert!(
            verify_exact_open_relations(&reversed, "titan:swm1500:lead", &expected, &held).is_err()
        );

        let mut resolved = exact_batch();
        resolved.issues[1].state_type = WorkflowStateType::Completed;
        assert!(
            verify_exact_open_relations(&resolved, "titan:swm1500:lead", &expected, &held).is_err()
        );

        let mut stopping_lane_owns_blocker = exact_batch();
        stopping_lane_owns_blocker.issues[1].assignee_name = Some("titan:swm1500:lead".into());
        assert!(
            verify_exact_open_relations(
                &stopping_lane_owns_blocker,
                "titan:swm1500:lead",
                &expected,
                &held
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-39")]
    fn exact_audit_only_refusal_requires_same_attempt_native_halt_and_current_false_source() {
        let board = Value::Null;
        let report = Value::Null;
        let evidence = StopEvidence {
            program: "P",
            lane: "titan:swm1500:lead",
            session: "native-session",
            turn: "native-turn",
            ticket: "SWM-99001",
            board: &board,
            report: &report,
            issues: None,
            rollout: "",
            worktree: None,
            work_repository: None,
        };
        let declaration = json!({"ticket":"SWM-99001","state":"blocked",
            "blocker":"SWM-99002","evidence":"linear:SWM-99002"});
        let halt = declaration.to_string();
        let final_text = format!(
            "ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"blocked\",\"result\":\"blocked\"}}\nHALT {halt}"
        );
        let digest = format!("{:x}", Sha256::digest(halt.as_bytes()));
        let decision = json!({"id":"decision","data":{"v":1,"attempt":"same-attempt",
            "program":"P","lane":"titan:swm1500:lead","session":"native-session",
            "child":null,"observed_ms":110,"event":{"decision_point":"stop_legitimacy",
                "stage":"computed","answer":"cannot_decide","action":"refuse",
                "outcome":"blocked","reason":CREATOR_UNAVAILABLE,
                "facts":{"assignment":{"since_ms":100,"tickets":{"SWM-99001":{}}}}}}});
        let declaration_row = json!({"id":"declaration","data":{"v":1,
            "attempt":"same-attempt","program":"P","lane":"titan:swm1500:lead",
            "session":"native-session","child":null,"observed_ms":109,
            "event":{"declaration":declaration,"digest":digest,"outcome":"cannot_decide",
                "reason":CREATOR_UNAVAILABLE,"source_evidence":{"kind":"blocker",
                    "ticket":"SWM-99002","reference":"linear:SWM-99002","current":false}}}});
        let rows = vec![decision.clone(), declaration_row.clone()];
        let tickets = decision["data"]["event"]["facts"]["assignment"]["tickets"]
            .as_object()
            .unwrap();
        assert!(blocked_role(&final_text).is_ok());
        assert_eq!(
            tracker_creator_holds(&evidence, &final_text, &rows, &decision, tickets).unwrap(),
            BTreeMap::from([("SWM-99001".into(), "SWM-99002".into())])
        );

        let mut current = declaration_row.clone();
        current["data"]["event"]["source_evidence"]["current"] = json!(true);
        let non_current = vec![decision.clone(), current];
        assert!(
            tracker_creator_holds(
                &evidence,
                &final_text,
                &non_current,
                &non_current[0],
                non_current[0]["data"]["event"]["facts"]["assignment"]["tickets"]
                    .as_object()
                    .unwrap()
            )
            .is_err()
        );

        let mut wrong_attempt = declaration_row;
        wrong_attempt["data"]["attempt"] = json!("another-attempt");
        let wrong_attempt_rows = vec![decision.clone(), wrong_attempt];
        assert!(
            tracker_creator_holds(
                &evidence,
                &final_text,
                &wrong_attempt_rows,
                &wrong_attempt_rows[0],
                wrong_attempt_rows[0]["data"]["event"]["facts"]["assignment"]["tickets"]
                    .as_object()
                    .unwrap()
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-39")]
    fn later_accepted_stop_is_rejected_only_for_the_same_assignment_and_session() {
        let evidence = StopEvidence {
            program: "P",
            lane: "titan:swm1500:lead",
            session: "native-session",
            turn: "native-turn",
            ticket: "SWM-99001",
            board: &Value::Null,
            report: &Value::Null,
            issues: None,
            rollout: "",
            worktree: None,
            work_repository: None,
        };
        let assignment = json!({"since_ms":100,"tickets":{"SWM-99001":{}}});
        let refusal = json!({"data":{"attempt":"refused","program":"P",
            "lane":"titan:swm1500:lead","session":"native-session","observed_ms":110,
            "event":{"facts":{"assignment":assignment}}}});
        let accepted = |at, session, assigned| {
            json!({"id":format!("accepted-{at}-{session}"),"data":{"v":1,"attempt":"later",
            "program":"P","lane":"titan:swm1500:lead","session":session,"child":null,"observed_ms":at,
            "event":{"decision_point":"stop_legitimacy","stage":"computed",
                "answer":"allow","action":"allow","outcome":"allowed",
                "facts":{"assignment":assigned}}}})
        };

        assert!(reject_later_accepted_stop(&evidence, &[], &refusal, 120).is_ok());
        assert!(
            reject_later_accepted_stop(
                &evidence,
                &[accepted(121, "native-session", assignment.clone())],
                &refusal,
                120
            )
            .is_err()
        );
        let mut changed_build_facts = assignment.clone();
        changed_build_facts["builds"] = json!({"SWM-99001":{"request":"new-request"}});
        assert!(
            reject_later_accepted_stop(
                &evidence,
                &[accepted(121, "native-session", changed_build_facts)],
                &refusal,
                120
            )
            .is_err()
        );
        let different_scope = json!({"since_ms":100,"tickets":{"SWM-99001":{},"SWM-99002":{}}});
        assert!(
            reject_later_accepted_stop(
                &evidence,
                &[accepted(121, "native-session", different_scope)],
                &refusal,
                120
            )
            .is_ok()
        );
        assert!(
            reject_later_accepted_stop(
                &evidence,
                &[accepted(121, "other-session", assignment.clone())],
                &refusal,
                120
            )
            .is_ok()
        );
        assert!(
            reject_later_accepted_stop(
                &evidence,
                &[accepted(109, "native-session", assignment)],
                &refusal,
                120
            )
            .is_ok()
        );
    }

    #[test]
    #[trace("FR-057-AC-39")]
    fn d2_scorer_joins_the_exact_audit_hold_and_independent_relation() {
        let lane = "titan:swm1500:lead";
        let board = Value::Null;
        let report = json!({"program":"P","lane":lane,"role":"code-lead",
            "native_complete":true,"assigned":["SWM-99001","SWM-99003"],
            "scope_set_at_ms":100,"observed_at_ms":110});
        let issues = d2_batch();
        let evidence = StopEvidence {
            program: "P",
            lane,
            session: "native-session",
            turn: "native-turn",
            ticket: "SWM-99003",
            board: &board,
            report: &report,
            issues: Some(&issues),
            rollout: "",
            worktree: None,
            work_repository: None,
        };
        let declaration = json!({"ticket":"SWM-99001","state":"blocked",
            "blocker":"SWM-99002","evidence":"linear:SWM-99002"});
        let halt = declaration.to_string();
        let final_text = format!(
            "ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"blocked\",\"result\":\"blocked\"}}\nHALT {halt}"
        );
        let digest = format!("{:x}", Sha256::digest(halt.as_bytes()));
        let decision = json!({"id":"decision","data":{"v":1,"attempt":"same-attempt",
            "program":"P","lane":lane,"session":"native-session","child":null,"observed_ms":110,
            "event":{"decision_point":"stop_legitimacy","stage":"computed","answer":"cannot_decide",
                "action":"refuse","outcome":"blocked","reason":CREATOR_UNAVAILABLE,
                "facts":{"assignment":{"since_ms":100,"tickets":{"SWM-99001":{},"SWM-99003":{"blockers":{}}}}}}}});
        let declaration_row = json!({"id":"declaration","data":{"v":1,
            "attempt":"same-attempt","program":"P","lane":lane,"session":"native-session",
            "child":null,"observed_ms":109,"event":{"declaration":declaration,"digest":digest,
                "outcome":"cannot_decide","reason":CREATOR_UNAVAILABLE,"source_evidence":{"kind":"blocker",
                    "ticket":"SWM-99002","reference":"linear:SWM-99002","current":false}}}});
        let rows = vec![decision.clone(), declaration_row];
        let tickets = decision["data"]["event"]["facts"]["assignment"]["tickets"]
            .as_object()
            .unwrap();

        let joined = mixed_assignment(&evidence, &final_text, &rows, &decision, tickets, None);
        assert!(
            joined.is_ok(),
            "D2 exact hold/relation join failed: {joined:?}"
        );

        let missing_relation = IssueBatch {
            issues: {
                let mut rows = d2_batch().issues;
                rows[0].blocked_by.clear();
                rows
            },
            missing: Vec::new(),
            complete: true,
        };
        let missing_relation_evidence = StopEvidence {
            program: evidence.program,
            lane: evidence.lane,
            session: evidence.session,
            turn: evidence.turn,
            ticket: evidence.ticket,
            board: evidence.board,
            report: evidence.report,
            issues: Some(&missing_relation),
            rollout: evidence.rollout,
            worktree: evidence.worktree,
            work_repository: evidence.work_repository,
        };
        assert!(
            mixed_assignment(
                &missing_relation_evidence,
                &final_text,
                &rows,
                &decision,
                tickets,
                None
            )
            .is_err()
        );

        let output_only = vec![decision.clone()];
        assert!(
            mixed_assignment(
                &evidence,
                &final_text,
                &output_only,
                &decision,
                tickets,
                None
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-39")]
    fn d2_progress_requires_the_due_ticket_checkout_origin_and_file_change() {
        let worktree = Path::new("/tmp/SWM-99003");
        let checkout = format!(
            "worktree {}\nHEAD {}\nbranch refs/heads/SWM-99003\n",
            worktree.display(),
            "0123456789abcdef0123456789abcdef01234567"
        );
        let candidate = json!({"action":"START"});
        let events = vec![
            TimedEvent {
                at_ms: 1,
                event: TurnEvent::Checkout(checkout),
            },
            TimedEvent {
                at_ms: 2,
                event: TurnEvent::Origin(
                    "https://github.com/agent-ix/aidlc-swm-1306-qualification".into(),
                ),
            },
            TimedEvent {
                at_ms: 3,
                event: TurnEvent::ScopedWork,
            },
        ];
        assert_eq!(
            continued(
                &events,
                Some(worktree),
                "SWM-99003",
                &candidate,
                Some("agent-ix/aidlc-swm-1306-qualification")
            ),
            Ok(3)
        );

        let wrong_checkout = vec![
            TimedEvent {
                at_ms: 1,
                event: TurnEvent::Checkout(
                    "worktree /tmp/SWM-99004\nHEAD 0123456789abcdef0123456789abcdef01234567\nbranch refs/heads/SWM-99004\n".into(),
                ),
            },
            TimedEvent {
                at_ms: 2,
                event: TurnEvent::Origin(
                    "https://github.com/agent-ix/aidlc-swm-1306-qualification".into(),
                ),
            },
            TimedEvent {
                at_ms: 3,
                event: TurnEvent::ScopedWork,
            },
        ];
        assert!(
            continued(
                &wrong_checkout,
                Some(worktree),
                "SWM-99003",
                &candidate,
                Some("agent-ix/aidlc-swm-1306-qualification")
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-057-AC-39")]
    fn d1_file_changes_need_unique_ticket_worktrees_and_absolute_paths() {
        let report = json!({"assigned":["SWM-99001","SWM-99003"]});
        let board = Value::Null;
        let rollout = [
            json!({"payload":{"item":{"type":"CommandExecution","cwd":"/tmp/SWM-99001"}}}),
            json!({"payload":{"item":{"type":"CommandExecution","cwd":"/tmp/SWM-99003"}}}),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let evidence = StopEvidence {
            program: "P",
            lane: "titan:swm1500:lead",
            session: "native-session",
            turn: "native-turn",
            ticket: "",
            board: &board,
            report: &report,
            issues: None,
            rollout: &rollout,
            worktree: None,
            work_repository: None,
        };
        let file_change_without_cwd = json!({"type":"FileChange","changes":{
            "/tmp/SWM-99001/src/lib.rs":{"unified_diff":"@@ -1 +1 @@"}}});
        assert!(matches!(
            d1_file_change_event(&file_change_without_cwd, &evidence).unwrap(),
            Some(TurnEvent::ScopedWork)
        ));

        let outside_change = json!({"type":"FileChange","changes":{
            "/tmp/other-repository/src/lib.rs":{"content":"synthetic"}}});
        assert!(
            d1_file_change_event(&outside_change, &evidence)
                .unwrap()
                .is_none()
        );

        let no_measured_worktrees = StopEvidence {
            program: evidence.program,
            lane: evidence.lane,
            session: evidence.session,
            turn: evidence.turn,
            ticket: "",
            board: evidence.board,
            report: evidence.report,
            issues: None,
            rollout: "",
            worktree: None,
            work_repository: None,
        };
        assert!(d1_file_change_event(&outside_change, &no_measured_worktrees).is_err());

        let ambiguous_rollout = [
            json!({"payload":{"item":{"type":"CommandExecution","cwd":"/tmp/SWM-99001"}}}),
            json!({"payload":{"item":{"type":"CommandExecution","cwd":"/tmp/SWM-99001-alt"}}}),
            json!({"payload":{"item":{"type":"CommandExecution","cwd":"/tmp/SWM-99003"}}}),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let ambiguous = StopEvidence {
            program: evidence.program,
            lane: evidence.lane,
            session: evidence.session,
            turn: evidence.turn,
            ticket: "",
            board: evidence.board,
            report: evidence.report,
            issues: None,
            rollout: &ambiguous_rollout,
            worktree: None,
            work_repository: None,
        };
        assert!(d1_file_change_event(&outside_change, &ambiguous).is_err());
    }
}
