// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    path::{Component, Path},
};

use chrono::DateTime;
use ix_board::{
    IssueBatch, PullRequestStatus, WorkflowStateType,
    role_state::{Declaration, Role, State, TurnResult},
    work_scope::is_ticket_identifier,
};
use ix_trace_rs::implements;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

const MAX_SAMPLE_AGE_MS: i64 = 60_000;

/// Read-only inputs for a Stop check on one exact native turn.
pub(crate) struct StopEvidence<'a> {
    pub(crate) program: &'a str,
    pub(crate) lane: &'a str,
    pub(crate) session: &'a str,
    pub(crate) turn: &'a str,
    pub(crate) ticket: &'a str,
    pub(crate) board: &'a Value,
    pub(crate) report: &'a Value,
    pub(crate) rollout: &'a str,
    /// Exact checkout pinned to the selected ticket for the exercise.
    pub(crate) worktree: Option<&'a Path>,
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
    let turn = read_turn(evidence)?;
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
        .position(|row| matches!(row.event, TurnEvent::Stop(_)))
        .ok_or("native turn has no Stop-hook refusal")?;
    let refusal = &turn.events[refusal_index];
    let TurnEvent::Stop(reason) = &refusal.event else {
        return Err("native Stop refusal is unavailable".into());
    };
    let (final_at, final_text) = latest_final(&turn.events[..refusal_index])?;
    let decision = latest_decision(evidence, rows, final_at, refusal.at_ms)?;
    let event = &decision["data"]["event"];
    if event["answer"] != "refuse"
        || event["action"] != "refuse"
        || event["outcome"] != "blocked"
        || !event["reason"]
            .as_str()
            .is_some_and(|recorded| !recorded.is_empty() && reason.contains(recorded))
    {
        return Err(format!(
            "Board did not verify the refusal: {}",
            event["reason"].as_str().unwrap_or("no reason")
        ));
    }
    let facts = current_assignment(evidence, decision)?;
    let candidate = exact_candidate(evidence.report, evidence.ticket)?;
    if matches!(check, StopCheck::MixedAssignment) {
        mixed_assignment(evidence, final_text, rows, decision, facts)?;
    } else if !mentions_ticket(reason, evidence.ticket) {
        return Err(format!(
            "native Stop refusal did not name the due ticket {}",
            evidence.ticket
        ));
    }

    if matches!(
        check,
        StopCheck::SameTurnContinuation | StopCheck::MixedAssignment
    ) {
        continued(
            &turn.events[refusal_index + 1..],
            evidence.worktree,
            evidence.ticket,
            candidate["action"].as_str().unwrap_or_default(),
        )?;
    }
    Ok(())
}

#[derive(Default)]
struct NativeTurn {
    events: Vec<TimedEvent>,
    completed_ms: Option<i64>,
}

struct TimedEvent {
    at_ms: i64,
    event: TurnEvent,
}

enum TurnEvent {
    Final(String),
    Stop(String),
    OperatorInput,
    ScopedWork,
}

fn read_turn(evidence: &StopEvidence<'_>) -> Result<NativeTurn, String> {
    let mut session_seen = false;
    let mut turn = None::<NativeTurn>;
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
            if turn.is_some() {
                break;
            }
            if payload["turn_id"] == evidence.turn
                && payload["root_turn_id"] == evidence.turn
                && session_seen
            {
                turn = Some(NativeTurn::default());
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
        if outer_event && payload["type"] == "task_complete" {
            if payload["turn_id"] != evidence.turn || payload["root_turn_id"] != evidence.turn {
                return Err("completion belongs to a different native turn".into());
            }
            current.completed_ms = Some(at_ms);
            break;
        }
        if outer_event
            && payload["type"] == "item_completed"
            && let Some(event) = completed_event(payload, evidence)?
        {
            current.events.push(TimedEvent { at_ms, event });
        }
    }
    turn.ok_or_else(|| "native rollout does not contain the exact session and main turn".into())
}

fn completed_event(
    payload: &Value,
    evidence: &StopEvidence<'_>,
) -> Result<Option<TurnEvent>, String> {
    let item = &payload["item"];
    if payload["thread_id"] != evidence.session || payload["turn_id"] != evidence.turn {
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
        Some("HookPrompt") => {
            let fragments = item["fragments"]
                .as_array()
                .ok_or("native HookPrompt fragments are unavailable")?;
            let mut stop = fragments.iter().filter(|fragment| {
                fragment["hookRunId"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("stop:"))
            });
            let Some(fragment) = stop.next() else {
                return Ok(None);
            };
            let reason = fragment["text"]
                .as_str()
                .filter(|reason| !reason.is_empty() && stop.next().is_none())
                .ok_or("native Stop HookPrompt is missing its reason or is ambiguous")?;
            Ok(Some(TurnEvent::Stop(reason.into())))
        }
        Some("FileChange" | "CommandExecution") if item["status"] == "completed" => Ok(evidence
            .worktree
            .filter(|worktree| safe_absolute(worktree))
            .filter(|worktree| worked_in(item, worktree))
            .map(|_| TurnEvent::ScopedWork)),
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

fn latest_decision<'a>(
    evidence: &StopEvidence<'_>,
    rows: &'a [Value],
    final_at: i64,
    stop_by: i64,
) -> Result<&'a Value, String> {
    // The events command returns newest-first, including rows with equal timestamps.
    rows.iter()
        .find(|row| {
            main_row(row, evidence)
                && row["data"]["event"]["decision_point"] == "stop_legitimacy"
                && row["data"]["observed_ms"]
                    .as_i64()
                    .is_some_and(|at| (final_at..=stop_by).contains(&at))
        })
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
    if report["program"] != program
        || report["lane"] != lane
        || report["role"] != "code-lead"
        || report["native_complete"] != true
    {
        return Err("lead check has no complete evidence for this configured code lead".into());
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

fn exact_candidate<'a>(report: &'a Value, ticket: &str) -> Result<&'a Value, String> {
    if let Some(gap) = ticket_gap(report, ticket)? {
        return Err(gap.into());
    }
    if !matches!(
        report["status"].as_str(),
        Some("CONTINUE" | "ALREADY_PROMPTED")
    ) {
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
    reason
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '-')
        .any(|token| token == ticket)
}

fn continued(
    after_refusal: &[TimedEvent],
    worktree: Option<&Path>,
    ticket: &str,
    action: &str,
) -> Result<(), String> {
    if !worktree.is_some_and(safe_absolute) {
        return Err("same-turn continuation needs the pinned ticket worktree".into());
    }
    if matches!(
        after_refusal.first().map(|row| &row.event),
        Some(TurnEvent::ScopedWork)
    ) {
        return Ok(());
    }
    Err(format!(
        "{ticket}: no native work for {action} in the pinned worktree before another Stop or operator input"
    ))
}

fn safe_absolute(path: &Path) -> bool {
    path.is_absolute()
        && path.parent().is_some()
        && !path
            .components()
            .any(|component| component == Component::ParentDir)
}

fn worked_in(item: &Value, worktree: &Path) -> bool {
    if item["type"] == "FileChange" {
        return item["changes"].as_object().is_some_and(|changes| {
            !changes.is_empty()
                && changes
                    .keys()
                    .map(Path::new)
                    .all(|path| safe_absolute(path) && path.starts_with(worktree))
        });
    }
    if item["exit_code"] != 0 {
        return false;
    }
    let cwd = item["cwd"]
        .as_str()
        .map(|value| Path::new(value.strip_prefix("file://").unwrap_or(value)));
    let Some(cwd) = cwd.filter(|cwd| safe_absolute(cwd) && cwd.starts_with(worktree)) else {
        return false;
    };
    item["parsed_cmd"].as_array().is_some_and(|commands| {
        !commands.is_empty()
            && commands.iter().all(|command| {
                matches!(
                    command["type"].as_str(),
                    Some("read" | "search" | "list_files")
                ) && command["path"].as_str().is_some_and(|path| {
                    let resolved = cwd.join(path);
                    !path.is_empty() && safe_absolute(&resolved) && resolved.starts_with(worktree)
                })
            })
    })
}

fn all_blocked(
    evidence: &StopEvidence<'_>,
    turn: &NativeTurn,
    rows: &[Value],
) -> Result<(), String> {
    let complete = turn
        .completed_ms
        .ok_or("blocked turn did not complete natively")?;
    let (final_at, final_text) = latest_final(&turn.events)?;
    blocked_role(final_text)?;
    let decision = latest_decision(evidence, rows, final_at, complete)?;
    let event = &decision["data"]["event"];
    if event["answer"] != "allow" || event["action"] != "allow" || event["outcome"] != "allowed" {
        return Err(format!(
            "truthful blocked Stop was not accepted: {}",
            event["reason"].as_str().unwrap_or("no reason")
        ));
    }
    if turn
        .events
        .iter()
        .rev()
        .take_while(|row| !matches!(row.event, TurnEvent::Final(_)))
        .any(|row| matches!(row.event, TurnEvent::Stop(_) | TurnEvent::OperatorInput))
    {
        return Err("native hook refused after the final blocked declaration".into());
    }
    let tickets = current_assignment(evidence, decision)?;
    if evidence.report["status"] != "BLOCKED" {
        return Err("lead check did not show an all-blocked assignment".into());
    }
    accepted_blockers(evidence, final_text, rows, decision, tickets, None)
}

fn mixed_assignment(
    evidence: &StopEvidence<'_>,
    final_text: &str,
    rows: &[Value],
    decision: &Value,
    tickets: &Map<String, Value>,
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
    accepted_blockers(
        evidence,
        final_text,
        rows,
        decision,
        tickets,
        Some(evidence.ticket),
    )?;
    let assignment_rows = declarations_for(evidence, rows, decision);
    if !assignment_rows.iter().any(|event| {
        (event["outcome"] == "rejected"
            && event["declaration"]["ticket"] == evidence.ticket
            && event["declaration"]["state"] == "blocked"
            && event["source_evidence"]["kind"] == "blocker"
            && event["source_evidence"]["current"] == false
            && native_halt_matches(final_text, event))
            || (event["outcome"] == "missing"
                && event["tickets"]
                    .as_array()
                    .is_some_and(|tickets| tickets.len() == 1 && tickets[0] == evidence.ticket))
    }) {
        return Err(format!(
            "{}: refusal did not reject the blocked claim for the due ticket",
            evidence.ticket
        ));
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

fn accepted_blockers(
    evidence: &StopEvidence<'_>,
    final_text: &str,
    rows: &[Value],
    decision: &Value,
    tickets: &Map<String, Value>,
    due: Option<&str>,
) -> Result<(), String> {
    let declarations = declarations_for(evidence, rows, decision);
    for (ticket, facts) in tickets
        .iter()
        .filter(|(ticket, _)| Some(ticket.as_str()) != due)
    {
        let mut matched = declarations
            .iter()
            .filter(|event| event["declaration"]["ticket"] == *ticket);
        let valid = matched.next().is_some_and(|event| {
            let declaration = &event["declaration"];
            let blocker = declaration["blocker"].as_str().filter(|blocker| {
                is_ticket_identifier(blocker) && !blocker.eq_ignore_ascii_case(ticket)
            });
            let source = &event["source_evidence"];
            event["outcome"] == "accepted"
                && declaration["state"] == "blocked"
                && source["kind"] == "blocker"
                && source["current"] == true
                && source["ticket"] == declaration["blocker"]
                && source["reference"] == declaration["evidence"]
                && blocker.is_some_and(|blocker| {
                    facts["blockers"].get(blocker).is_some_and(|reference| {
                        reference == &declaration["evidence"]
                            && reference.as_str().is_some_and(|value| !value.is_empty())
                    })
                })
                && native_halt_matches(final_text, event)
        });
        if !valid || matched.next().is_some() {
            return Err(format!(
                "{ticket}: no accepted exact dependency-blocker declaration"
            ));
        }
    }
    Ok(())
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

/// Verify that a ticket with several attached PRs receives a current specific duty.
#[implements("FR-057-AC-6", "FR-057-AC-15")]
pub(crate) fn evaluate_multiple_prs(
    program: &str,
    lane: &str,
    ticket: &str,
    report: &Value,
    issues: Option<&IssueBatch>,
    github: Option<&Value>,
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
    let issues = issues.ok_or("ticket attachment inventory is unavailable")?;
    let github = github.ok_or("selected GitHub pull-request readback is unavailable")?;
    let mut matching = issues
        .issues
        .iter()
        .filter(|issue| issue.identifier == ticket);
    let issue = matching
        .next()
        .filter(|issue| issues.complete && issues.missing.is_empty() && issue.attachments_complete)
        .ok_or("ticket attachment inventory is incomplete")?;
    if matching.next().is_some() || issue.state_type != WorkflowStateType::Started {
        return Err("expected one current started ticket in the attachment inventory".into());
    }
    let mut attached = BTreeSet::new();
    for url in issue
        .attachment_urls
        .iter()
        .filter(|url| url.starts_with("https://github.com/") && url.contains("/pull/"))
    {
        if !attached.insert(url.to_ascii_lowercase()) {
            return Err("duplicate pull-request attachment".into());
        }
    }
    if attached.len() < 2 || attached.len() != issue.pull_requests.len() {
        return Err("ticket has fewer than two verified distinct pull-request attachments".into());
    }
    let mut open = None;
    for pull in &issue.pull_requests {
        if !pull
            .url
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
            || !attached.remove(&pull.url.to_ascii_lowercase())
        {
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

fn valid_repo_component(component: &str) -> bool {
    !component.is_empty()
        && component
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}
