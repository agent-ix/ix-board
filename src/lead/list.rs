// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Roster-first projection. An inactive session can own multiple unfinished duties.

use super::{reviews, sources};
use crate::{
    Issue, LinearGraphQlSource, NextStep, PullRequestStatus, ReadService,
    WorkflowStateType as State, WorkspaceSnapshot,
    fleet::{self, ClassKind, FleetConfig, LaneRow, WhenRelayUnreachable, signals::Signals},
    program_review::{LaneRef, ProgramScope},
    work_scope::{Scope, ScopeRefKind},
};
use ix_trace_rs::implements;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    process::ExitCode,
    time::Duration,
};

/// Observe every registered lead, including unassigned seats.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// Exact registered program.
    #[arg(long)]
    program: String,
}

#[derive(Serialize)]
struct Ticket {
    id: String,
    title: String,
    project_id: Option<String>,
    state: String,
    status: &'static str,
    responsibility: String,
    prs: Vec<Value>,
    review: Option<String>,
}

struct Tracker<'a> {
    by_id: HashMap<&'a crate::IssueId, &'a Issue>,
    issues: BTreeMap<String, &'a Issue>,
    members: BTreeSet<String>,
    ready: BTreeSet<String>,
    ambiguous: BTreeSet<String>,
}

#[implements("FR-063-AC-1", "FR-063-AC-3")]
fn tracker<'a>(program: &ProgramScope, snapshot: Option<&'a WorkspaceSnapshot>) -> Tracker<'a> {
    let mut index = Tracker {
        by_id: HashMap::new(),
        issues: BTreeMap::new(),
        members: BTreeSet::new(),
        ready: BTreeSet::new(),
        ambiguous: BTreeSet::new(),
    };
    let Some(data) = snapshot else { return index };
    if let Some(scope) = &program.scope {
        index.members = scope.members(data);
    }
    for issue in &data.issues {
        index.by_id.insert(&issue.id, issue);
        let id = issue.identifier.to_ascii_uppercase();
        if index.issues.insert(id.clone(), issue).is_some() {
            index.ambiguous.insert(id);
        }
    }
    if let Ok(ready) = crate::ready_queue_for(data, |i| {
        index.members.contains(&i.identifier)
            && i.state_type == State::Unstarted
            && i.attachments_complete
            && i.pull_requests.is_empty()
            && i.attachment_urls.is_empty()
    }) {
        index.ready = ready
            .into_iter()
            .filter(|r| r.next_step == NextStep::Coding)
            .map(|r| r.identifier.to_ascii_uppercase())
            .collect();
    }
    index
}

#[implements("FR-063-AC-1", "FR-063-AC-3", "FR-063-AC-4")]
fn tickets(
    scope: Option<&Scope>,
    index: &Tracker<'_>,
    signals: &Signals,
    labels: &BTreeMap<String, String>,
) -> Vec<Ticket> {
    let mut seen = BTreeSet::new();
    scope
        .into_iter()
        .flat_map(|s| &s.refs)
        .filter(|r| {
            r.kind == ScopeRefKind::Ticket && crate::work_scope::is_ticket_identifier(&r.id)
        })
        .map(|reference| {
            let id = reference.id.to_ascii_uppercase();
            let mut t = Ticket {
                id: id.clone(),
                title: reference
                    .label
                    .as_deref()
                    .unwrap_or_default()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
                state: "Unknown".into(),
                status: "UNKNOWN",
                project_id: None,
                responsibility: "UNKNOWN".into(),
                prs: vec![],
                review: None,
            };
            if !seen.insert(id.clone())
                || index.ambiguous.contains(&id)
                || !index.members.contains(&id)
            {
                return t;
            }
            let Some(i) = index.issues.get(&id) else {
                return t;
            };
            t.title = i.title.split_whitespace().collect::<Vec<_>>().join(" ");
            t.project_id = i.project_id.as_ref().map(|p| p.0.clone());
            t.state.clone_from(&i.state_name);
            t.review = labels.get(&id).cloned();
            t.prs = i
                .pull_requests
                .iter()
                .map(|pr| {
                    json!({
                        "number":pr.number,"url":pr.url,"state":pr.status
                    })
                })
                .collect();
            let open = i
                .pull_requests
                .iter()
                .any(|p| matches!(p.status, PullRequestStatus::Open | PullRequestStatus::Draft));
            let blocked = !crate::unresolved_blockers(i, &index.by_id).is_ok_and(|b| b.is_empty());
            let (status, duty) = match i.state_type {
                State::Completed => ("DONE", "COMPLETE"),
                State::Canceled | State::Duplicate => ("CANCELED", "CANCELED"),
                _ if blocked => ("BLOCKED", "DEPENDENCY"),
                State::Started if open && i.state_name.eq_ignore_ascii_case("in review") => {
                    ("ACTIVE", "AWAITING_REVIEW")
                }
                State::Started if open => ("ACTIVE", "OPEN_PR"),
                State::Started => ("ACTIVE", "IN_PROGRESS"),
                _ if index.ready.contains(&id) => ("READY", "READY"),
                _ => ("PENDING", "PENDING"),
            };
            t.status = status;
            let action = signals
                .continuation
                .as_ref()
                .filter(|c| c.ticket.as_deref() == Some(id.as_str()) && c.status == "CONTINUE")
                .and_then(|c| c.action.as_deref());
            t.responsibility = if matches!(status, "ACTIVE" | "READY") {
                action.unwrap_or(duty)
            } else {
                duty
            }
            .to_owned();
            t
        })
        .collect()
}

#[implements("FR-063-AC-2", "FR-063-AC-3")]
fn assignment(tickets: &[Ticket], observed: bool) -> &'static str {
    if !observed || tickets.iter().any(|t| t.status == "UNKNOWN") {
        "UNKNOWN"
    } else if tickets.is_empty() {
        "UNASSIGNED"
    } else if tickets
        .iter()
        .all(|t| matches!(t.status, "DONE" | "CANCELED"))
    {
        "COMPLETE"
    } else {
        "ASSIGNED"
    }
}

#[implements("FR-063-AC-2")]
fn attention(class: ClassKind, signals: &Signals, assigned: &str) -> &'static str {
    match class {
        ClassKind::Loop | ClassKind::Stuck => "OVERDUE",
        ClassKind::Blocked | ClassKind::Paused => "BLOCKED",
        ClassKind::Unknown | ClassKind::Unreachable | ClassKind::Dead => "UNKNOWN",
        _ if assigned == "UNKNOWN" => "UNKNOWN",
        ClassKind::Idle if assigned == "ASSIGNED" => match signals.continuation.as_ref() {
            Some(c)
                if c.status == "CONTINUE"
                    && c.native_complete
                    && c.ticket.is_some()
                    && c.action.is_some()
                    && signals.ready_for_prompt() =>
            {
                "ACTIONABLE"
            }
            Some(c) if c.status == "BLOCKED" => "BLOCKED",
            Some(c) if matches!(c.status.as_str(), "IN_FLIGHT" | "AVAILABLE" | "WAITING") => {
                "HEALTHY"
            }
            _ => "UNKNOWN",
        },
        _ => "HEALTHY",
    }
}

#[implements("FR-063-AC-4")]
fn history(events: &Value, lane: &str, scope_ms: Option<i64>) -> Vec<String> {
    let Some(epoch) = scope_ms else {
        return Vec::new();
    };
    events["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|event| {
            let data = &event["data"];
            if !event["lane"].as_str()?.eq_ignore_ascii_case(lane)
                || data["scope_set_at_ms"].as_i64()? != epoch
            {
                return None;
            }
            let time = chrono::DateTime::from_timestamp_millis(event["observed_ms"].as_i64()?)?;
            Some(
                format!(
                    "{} {} {}",
                    time.format("%H:%MZ"),
                    data["outcome"].as_str()?,
                    data["next"].as_str().unwrap_or("")
                )
                .trim()
                .to_string(),
            )
        })
        .take(4)
        .collect()
}

#[implements("FR-063-AC-2", "FR-063-AC-3")]
fn since(row: &LaneRow, now: i64) -> Option<i64> {
    let activity = row.activity.as_ref()?;
    let turn = activity.sources.turn.value.as_ref()?;
    if turn.session_id.value()? != row.session_id.as_ref()? {
        return None;
    }
    let at = if activity.signals.turn_open? {
        turn.turn_started_at.value()
    } else {
        turn.turn_ended_at.value()
    }?;
    let stamp = i64::try_from((*at)?).ok()?.checked_mul(1000)?;
    (stamp > 0 && stamp <= now).then_some(stamp)
}

#[implements("FR-063-AC-3")]
fn milestone(
    tickets: &[Ticket],
    tracker: &Tracker<'_>,
    row: Option<&LaneRow>,
    epoch: i64,
    now: i64,
) -> Option<(i64, &'static str)> {
    let mut latest = None;
    let mut record = |at: Option<i64>, label| {
        if let Some(at) = at.filter(|at| *at > 0 && *at >= epoch && *at <= now) {
            latest = latest.max(Some((at, label)));
        }
    };
    let time = |v: &Option<String>| {
        chrono::DateTime::parse_from_rfc3339(v.as_deref()?)
            .ok()
            .map(|t| t.timestamp_millis())
    };
    let activity = row.and_then(|r| r.activity.as_ref());
    if let Some(p) = activity.and_then(|a| a.signals.progress) {
        record(
            i64::try_from(p.commit_age_secs)
                .ok()
                .and_then(|age| now.checked_sub(age.checked_mul(1000)?)),
            "commit",
        );
    }
    for t in tickets.iter().filter(|t| t.status != "UNKNOWN") {
        let Some(issue) = tracker.issues.get(&t.id) else {
            continue;
        };
        if t.status == "DONE" {
            record(time(&issue.completed_at), "ticket completed");
        }
        for pr in &issue.pull_requests {
            record(time(&pr.created_at), "PR opened");
            record(time(&pr.merged_at), "PR merged");
        }
        if let Some(builds) = activity.and_then(|a| a.sources.builds.value.as_ref()) {
            for build in &builds.tickets {
                if build.ticket == t.id && build.queued >= epoch {
                    record(build.finished, "build finished");
                }
            }
        }
    }
    latest
}

#[implements("FR-063-AC-1", "FR-063-AC-2", "FR-063-AC-3", "FR-063-AC-4")]
fn project(
    lane: &LaneRef,
    row: Option<&LaneRow>,
    tracker: &Tracker<'_>,
    labels: &BTreeMap<String, String>,
    events: &Value,
    now: i64,
) -> Value {
    let host = lane.address.split(':').next().unwrap_or_default();
    let role = lane.binding.as_ref().map_or("code-lead", |b| b.role.name());
    let scope = row.and_then(|r| r.scope.as_ref());
    let default = Signals::default();
    let signals = row
        .and_then(|r| r.activity.as_ref())
        .map_or(&default, |a| &a.signals);
    let class = row.map_or(ClassKind::Unknown, |r| r.class);
    let detail = row.and_then(|r| r.reason.as_deref());
    let session = match (class, signals.turn_open) {
        (ClassKind::Dead, _) => "OFFLINE",
        (_, Some(true)) => "ACTIVE",
        (_, Some(false)) => "IDLE",
        _ => "UNKNOWN",
    };
    let execution = match detail {
        Some("child") => json!("CHILD"),
        Some("build") => json!("BUILD"),
        _ => json!(class),
    };
    let tickets = tickets(scope, tracker, signals, labels);
    let assignment = assignment(
        &tickets,
        scope.map_or_else(
            || row.is_some_and(|r| r.session_id.is_some()),
            |s| s.refs.len() == tickets.len(),
        ),
    );
    let continuation = signals.continuation.as_ref();
    let primary = continuation
        .and_then(|c| c.ticket.as_ref())
        .and_then(|id| tickets.iter().find(|t| t.id.eq_ignore_ascii_case(id)))
        .or_else(|| tickets.iter().find(|t| t.status == "ACTIVE"))
        .or_else(|| {
            tickets
                .iter()
                .find(|t| !matches!(t.status, "DONE" | "CANCELED"))
        });
    let responsibility = match assignment {
        "UNKNOWN" => "UNKNOWN",
        "UNASSIGNED"
            if session == "IDLE"
                && class == ClassKind::Idle
                && signals.ready_for_prompt()
                && lane.binding.as_ref().is_some_and(|b| b.request.is_none()) =>
        {
            "AVAILABLE"
        }
        "UNASSIGNED" if session == "ACTIVE" => "ACTIVE",
        _ => primary.map_or(assignment, |t| &t.responsibility),
    };
    let attention = match attention(class, signals, assignment) {
        "HEALTHY" if session == "UNKNOWN" => "UNKNOWN",
        other => other,
    };
    let reason = if row.is_none() {
        Some("No fleet observation")
    } else if assignment == "UNKNOWN" {
        Some("Assignment or tracker evidence unavailable or conflicting")
    } else if attention == "UNKNOWN" {
        continuation
            .and_then(|c| c.gaps.first().map(String::as_str))
            .or(detail)
    } else {
        detail
    };
    let progress = scope.and_then(|s| milestone(&tickets, tracker, row, s.set_at_ms, now));
    let next = signals
        .next_duty()
        .filter(|_| attention == "ACTIONABLE")
        .map(|(id, _)| id);
    let workers: Vec<_> = continuation
        .into_iter()
        .flat_map(|c| &c.worker_reconciliation)
        .map(|w| format!("{} {} {}", w.ticket, w.outcome, w.reason))
        .collect();
    json!({
        "host":host,"lane":lane.address,"role":role,"session":session,
        "execution":execution,"assignment":assignment,"responsibility":responsibility,
        "attention":attention,"state_since_ms":row.and_then(|r|since(r,now)),
        "progress_at_ms":progress.map(|p|p.0),"progress_source":progress.map(|p|p.1),"slots":lane.slots.unwrap_or(1),
        "occupied":continuation.filter(|c|c.native_complete).and_then(|c|c.occupied),
        "reason":reason,"tickets":tickets,"workers":workers,
        "history":history(events,&lane.address,scope.map(|s|s.set_at_ms)),
        "next":next,"primary":primary.map(|t| &t.id),"gaps":continuation.map(|c|&c.gaps),
    })
}

#[implements("FR-063-AC-1", "FR-063-AC-3", "FR-063-AC-4", "FR-063-AC-5")]
fn read(args: &Args) -> Result<Value, &'static str> {
    let settings = crate::settings_value().map_err(|_| "invalid configuration")?;
    let (mut config, definition) = FleetConfig::for_program(
        settings.as_ref(),
        std::env::var("IX_PROMETHEUS_URL").ok(),
        Some(&args.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "program unavailable")?;
    let definition = definition.ok_or("missing program")?;
    let program = definition.scope();
    config.membership = LinearGraphQlSource::from_env()
        .and_then(ReadService::open_default)
        .and_then(|mut service| {
            service.workspace_snapshot_bounded(&crate::ReadPolicy {
                max_age: Duration::from_secs(60),
                deadline: Duration::from_secs(7),
            })
        })
        .ok()
        .map(std::sync::Arc::new);
    let mut report = fleet::live_status_report(&config);
    let snapshot = config.membership.as_deref().filter(|s| {
        (0..=crate::CACHE_TTL_SECONDS)
            .contains(&(report.run_ms / 1000).saturating_sub(s.fetched_at))
    });
    let display = super::Freshness::Display(fleet::open_prs::record_bound(&config));
    fleet::signals::annotate(&mut report, program, snapshot, config.host_timeout, display);
    let index = tracker(program, snapshot);
    let events = sources::journal::recent(&program.program).unwrap_or_default();
    let mut lanes: Vec<_> = program.lanes.iter().collect();
    lanes.sort_by_key(|l| l.address.to_ascii_lowercase());
    let leads: Vec<_> = lanes
        .iter()
        .map(|lane| {
            let mut rows = report
                .rows
                .iter()
                .filter(|r| r.lane.eq_ignore_ascii_case(&lane.address));
            let row = rows.next().filter(|_| rows.next().is_none());
            let labels = row
                .and_then(|r| r.scope.as_ref().map(|s| (r, s)))
                .map(|(r, s)| {
                    reviews::labels(
                        &program.program,
                        lane,
                        s.set_at_ms,
                        crate::coordinator::now_ms(),
                        r.session_id.as_deref(),
                        display,
                    )
                })
                .unwrap_or_default();
            let mut lead = project(lane, row, &index, &labels, &events, report.run_ms);
            lead["evidence_complete"] = json!(lead_evidence_complete(row, &lead));
            lead
        })
        .collect();
    // Only this program's lanes count: a defect on another program's host leaves it alone.
    let complete =
        snapshot.is_some() && leads.iter().all(|l| l["evidence_complete"] == json!(true));
    Ok(json!({
        "program":program.program,"observed_ms":report.run_ms,
        "evidence_complete":complete,"leads":leads
    }))
}

/// A lead's evidence is complete when its one status row is, and its session, assignment
/// and attention are known.
#[implements("FR-063-AC-5")]
fn lead_evidence_complete(row: Option<&crate::fleet::LaneRow>, lead: &Value) -> bool {
    row.is_some_and(|row| row.evidence_complete)
        && ["session", "assignment", "attention"]
            .iter()
            .all(|key| lead[*key] != "UNKNOWN")
}

/// Report incomplete evidence explicitly, without spending a continuation claim.
#[implements("FR-063-AC-1")]
pub fn run(args: Args) -> ExitCode {
    match read(&args) {
        Ok(data) => {
            println!("{data}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{}", json!({"status":"UNKNOWN","reason":reason}));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fleet::signals::{Continuation, RelayInput},
        lead::tests::{NOW, fixture},
    };
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-063-AC-1", "FR-063-AC-3", "FR-063-AC-4")]
    fn preserves_order_and_ownership_even_when_the_turn_closed() {
        let (program, work, mut data) = fixture();
        let scope: Scope = serde_json::from_value(json!(work.scope.unwrap())).unwrap();
        data.issues[1].state_type = State::Started;
        data.issues[1].pull_requests.push(
            serde_json::from_value(json!({
                "url":"https://github.com/agent-ix/example/pull/5769","number":5769,
                "repo":"example","status":"draft","draft":true,"created_at":"1970-01-01T00:01:00Z","merged_at":null
            }))
            .unwrap(),
        );
        let signals = Signals {
            turn_open: Some(false),
            ..Default::default()
        };
        let labels = BTreeMap::from([("QSL-2".to_string(), "Review failed #5769".to_string())]);
        let index = tracker(&program, Some(&data));
        let rows = tickets(Some(&scope), &index, &signals, &labels);
        assert_eq!(
            milestone(&rows, &index, None, 1, 60000),
            Some((60000, "PR opened"))
        );
        assert_eq!(milestone(&rows, &index, None, 60001, 70000), None);
        assert_eq!(milestone(&rows, &index, None, 1, 59000), None);
        assert_eq!(
            rows.iter().map(|t| &t.id).cloned().collect::<Vec<_>>(),
            ["QSL-1", "QSL-3", "QSL-2"]
        );
        assert_eq!(rows[0].status, "DONE");
        assert_eq!(rows[2].responsibility, "OPEN_PR");
        assert_eq!(rows[2].project_id.as_deref(), Some("p"));
        assert_eq!(rows[2].prs[0]["number"], 5769);
        assert_eq!(rows[2].review.as_deref(), Some("Review failed #5769"));
        assert_eq!(assignment(&rows, true), "ASSIGNED");
        let unresolved = tickets(Some(&scope), &tracker(&program, None), &signals, &labels);
        assert_eq!(unresolved.len(), 3);
        assert_eq!(assignment(&unresolved, true), "UNKNOWN");
        assert!(unresolved[2].review.is_none());
        let canceled = data.issues[0].id.clone();
        data.issues[0].state_type = State::Canceled;
        data.issues[1].blocked_by.push(canceled);
        let blocked = tickets(
            Some(&scope),
            &tracker(&program, Some(&data)),
            &signals,
            &labels,
        );
        assert_eq!(blocked[2].status, "BLOCKED");
    }

    #[test]
    #[trace("FR-063-AC-1", "FR-063-AC-3")]
    fn non_ticket_scopes_never_break_sibling_ticket_strips() {
        let (program, work, data) = fixture();
        let mut scope: Scope = serde_json::from_value(json!(work.scope.unwrap())).unwrap();
        scope
            .refs
            .insert(1, program.scope.as_ref().unwrap().refs[0].clone());
        let rows = tickets(
            Some(&scope),
            &tracker(&program, Some(&data)),
            &Signals::default(),
            &BTreeMap::new(),
        );
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|t| t.id.starts_with("QSL-")));
        assert_eq!(assignment(&rows, scope.refs.len() == rows.len()), "UNKNOWN");
    }

    #[test]
    #[trace("FR-063-AC-1", "FR-063-AC-2", "FR-063-AC-3")]
    fn includes_unobserved_lanes_and_keeps_missing_clocks_unknown() {
        let (program, _, _) = fixture();
        let row = project(
            &program.lanes[0],
            None,
            &tracker(&program, None),
            &BTreeMap::new(),
            &Value::Null,
            NOW,
        );
        assert_eq!(row["host"], "draco");
        assert_eq!(row["assignment"], "UNKNOWN");
        assert_eq!(row["attention"], "UNKNOWN");
        assert_eq!(row["session"], "UNKNOWN");
        assert!(row["state_since_ms"].is_null() && row["progress_at_ms"].is_null());
        assert!(row["occupied"].is_null());
        assert_eq!(assignment(&[], true), "UNASSIGNED");
    }

    #[test]
    #[trace("FR-063-AC-5")]
    fn a_lead_is_evidence_complete_only_with_a_complete_row_and_known_facts() {
        let known = json!({"session":"OPEN","assignment":"ASSIGNED","attention":"HEALTHY"});
        let mut row = crate::fleet::LaneRow {
            activity: None,
            lane: "host-a:team:lane".into(),
            session_id: None,
            state_evidence: None,
            host: "host-a".into(),
            class: ClassKind::Idle,
            reason: None,
            contradictions: Vec::new(),
            state_age_secs: None,
            last_event_ms: None,
            evidence: Vec::new(),
            compile_seconds: None,
            observed: None,
            scope: None,
            pause: None,
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: crate::fleet::SCHEMA_VERSION,
        };
        assert!(lead_evidence_complete(Some(&row), &known));
        assert!(!lead_evidence_complete(None, &known), "no single row");
        let mut unknown = known.clone();
        unknown["attention"] = json!("UNKNOWN");
        assert!(!lead_evidence_complete(Some(&row), &unknown));
        row.evidence_complete = false;
        assert!(!lead_evidence_complete(Some(&row), &known));
    }

    #[test]
    #[trace("FR-063-AC-2")]
    fn actionable_only_with_a_verified_idle_duty() {
        let mut signals = Signals {
            turn_open: Some(false),
            relay_input: Some(RelayInput {
                queued: 0,
                in_flight: 0,
                oldest_sent_at_ms: None,
            }),
            continuation: Some(Continuation {
                native_complete: true,
                status: "CONTINUE".into(),
                action: Some("RESOLVE_FINDINGS".into()),
                ticket: Some("QSL-2".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert_eq!(
            attention(ClassKind::Idle, &signals, "ASSIGNED"),
            "ACTIONABLE"
        );
        assert_eq!(
            attention(ClassKind::Idle, &signals, "UNASSIGNED"),
            "HEALTHY"
        );
        assert_eq!(
            attention(ClassKind::Paused, &signals, "ASSIGNED"),
            "BLOCKED"
        );
        assert_eq!(
            attention(ClassKind::Waiting, &signals, "ASSIGNED"),
            "HEALTHY"
        );
        signals.relay_input.as_mut().unwrap().queued = 1;
        assert_eq!(attention(ClassKind::Idle, &signals, "ASSIGNED"), "UNKNOWN");
        signals.relay_input.as_mut().unwrap().queued = 0;
        signals.continuation.as_mut().unwrap().native_complete = false;
        assert_eq!(attention(ClassKind::Idle, &signals, "ASSIGNED"), "UNKNOWN");
    }

    #[test]
    #[trace("FR-063-AC-4")]
    fn history_is_scoped_to_the_lane_and_assignment() {
        let record = |lane: &str, epoch: i64| {
            json!({"lane":lane,"observed_ms":NOW,"data":{
                "outcome":"ELIGIBLE","next":"QSL-2","scope_set_at_ms":epoch
            }})
        };
        let events =
            json!({"observations":[record("a:b:c",1),record("a:b:d",2),record("a:b:c",2)]});
        assert_eq!(
            history(&events, "A:B:C", Some(2)),
            ["01:23Z ELIGIBLE QSL-2"]
        );
        assert!(history(&events, "a:b:c", None).is_empty());
    }
}
