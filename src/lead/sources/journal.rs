// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use crate::{
    WorkspaceSnapshot,
    fleet::LaneRow,
    lead::{evidence, recovery::RecoveryRow},
};
use ix_trace_rs::implements;
use redis::streams::StreamRangeReply;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, process::ExitCode, time::Duration};

const MAX_EVENT_BYTES: usize = 16_384;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Exact program name.
    #[arg(long)]
    program: String,
    /// Restrict to one registered address.
    #[arg(long)]
    lane: Option<String>,
    /// Read the original phases of one exact lead decision attempt.
    #[arg(long, requires = "lane")]
    attempt: Option<String>,
    /// Maximum records from each recent stream.
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(u32).range(1..=100))]
    limit: u32,
}

// Per-lane compare-and-append. Concurrent watchers and late samples cannot
// multiply identical evidence. This stream is never watched for wakeups.
const APPEND: &str = include_str!("append.lua");

#[implements("FR-062-AC-3", "FR-062-AC-4")]
pub(in crate::lead) fn connect() -> Option<(String, redis::Connection)> {
    let settings = relay_core::config::load_core(Default::default()).ok()?;
    let timeout = Duration::from_millis(350);
    let conn = redis::Client::open(settings.url.value.as_str())
        .ok()?
        .get_connection_with_timeout(timeout)
        .ok()?;
    conn.set_read_timeout(Some(timeout)).ok()?;
    conn.set_write_timeout(Some(timeout)).ok()?;
    Some((settings.prefix.value, conn))
}

#[implements("FR-062-AC-3")]
fn item(issue: &crate::Issue, data: &WorkspaceSnapshot, pulls: &evidence::Pulls) -> Value {
    let project = data
        .projects
        .iter()
        .find(|p| Some(&p.id) == issue.project_id.as_ref());
    let mut dependencies = issue
        .blocked_by
        .iter()
        .map(|id| {
            let state = data
                .issues
                .iter()
                .find(|i| &i.id == id)
                .map(|i| i.state_type);
            (&id.0, state)
        })
        .collect::<Vec<_>>();
    dependencies.sort_by_key(|(id, _)| *id);
    let pr: BTreeMap<_, _> = issue
        .pull_requests
        .iter()
        .map(|r| {
            let cached = pulls.get(&r.url);
            let key = format!("{:x}", Sha256::digest(r.url.as_bytes()));
            (
                key[..16].to_owned(),
                json!({"number":r.number,"tracker":r.status,"github":cached.map(|p|
            json!([p.head,p.state,p.review,p.checks,p.mergeable,p.draft]))}),
            )
        })
        .collect();
    json!({"tracker":issue.state_type,"project":project.map(|p|p.status_category),
        "state_revision":format!("{:x}",Sha256::digest(json!([issue.state,project.map(|p|&p.status)]).to_string())),
        "dependency_revision":format!("{:x}",Sha256::digest(json!(dependencies).to_string())),
        "attachments_complete":issue.attachments_complete,"pulls":pr})
}

#[implements("FR-058-AC-2", "FR-062-AC-3")]
pub(in crate::lead) fn event_payload(
    scope_set_at_ms: i64,
    tickets: BTreeMap<String, Option<Value>>,
    builds: Option<Vec<&super::Build>>,
    outcome: &RecoveryRow,
) -> (String, String) {
    let mut full = json!({"v":1,"scope_set_at_ms":scope_set_at_ms,"tickets":tickets,
        "builds":builds,"outcome":outcome.outcome,"action":outcome.action,"next":outcome.ticket});
    if let Some(wake) = &outcome.codex_wake {
        full["codex_wake"] = json!(wake);
    }
    let payload = full.to_string();
    let digest = format!("{:x}", Sha256::digest(payload.as_bytes()));
    if payload.len() <= MAX_EVENT_BYTES {
        return (digest, payload);
    }
    if outcome.codex_wake.is_none() {
        return (digest, r#"{"v":1,"truncated":true}"#.into());
    }
    let summary = json!({"v":1,"scope_set_at_ms":scope_set_at_ms,"outcome":outcome.outcome,
        "action":outcome.action,"next":outcome.ticket,"truncated":true,"codex_wake":full["codex_wake"].take()});
    (digest, summary.to_string())
}

#[implements("FR-062-AC-3")]
pub(crate) fn record(
    program: &str,
    selected: &[&LaneRow],
    data: &WorkspaceSnapshot,
    results: &[RecoveryRow],
    at: i64,
) {
    record_source(program, selected, Some(data), results, at);
}

#[implements("FR-058-AC-2")]
pub(crate) fn record_declared_build(program: &str, row: &LaneRow, outcome: &RecoveryRow, at: i64) {
    record_source(program, &[row], None, std::slice::from_ref(outcome), at);
}

fn record_source(
    program: &str,
    selected: &[&LaneRow],
    data: Option<&WorkspaceSnapshot>,
    results: &[RecoveryRow],
    at: i64,
) {
    let Some((prefix, mut conn)) = connect() else {
        return;
    };
    let ids: std::collections::BTreeSet<_> = selected
        .iter()
        .filter_map(|r| r.scope.as_ref())
        .flat_map(|s| s.tickets())
        .map(|t| t.to_ascii_uppercase())
        .collect();
    let issues: BTreeMap<_, _> = data
        .into_iter()
        .flat_map(|snapshot| &snapshot.issues)
        .filter(|i| ids.contains(&i.identifier.to_ascii_uppercase()))
        .map(|i| (i.identifier.to_ascii_uppercase(), i))
        .collect();
    // Reuse already fetched PR heads. Never trigger another GitHub call for diagnostics.
    let pulls = if issues.is_empty() {
        evidence::Pulls::new()
    } else {
        evidence::batch(
            issues
                .values()
                .flat_map(|i| &i.pull_requests)
                .take(256)
                .map(|pr| ("", pr))
                .collect(),
            crate::coordinator::now_ms(),
            evidence::Freshness::Decision,
        )
    };
    let mut writes = redis::pipe();
    let stream = format!("{prefix}board:lead:events:v1:{program}");
    for (row, outcome) in selected.iter().zip(results) {
        let (Some(scope), Some(session)) = (&row.scope, &row.session_id) else {
            continue;
        };
        if session.is_empty() || row.pause.is_some() {
            continue;
        }
        let tickets: BTreeMap<_, _> = scope
            .tickets()
            .into_iter()
            .map(|s| {
                let id = s.to_ascii_uppercase();
                let fact = data.and_then(|data| issues.get(&id).map(|i| item(i, data, &pulls)));
                (id, fact)
            })
            .collect();
        let builds = row
            .activity
            .as_ref()
            .and_then(|a| a.sources.builds.value.as_ref())
            .map(|b| {
                let mut list: Vec<_> = b
                    .tickets
                    .iter()
                    .filter(|b| tickets.contains_key(&b.ticket))
                    .collect();
                list.sort();
                list
            });
        let guard = json!([
            format!("{:x}", Sha256::digest(session)),
            scope.set_at_ms,
            builds
                .iter()
                .flatten()
                .filter(|b| b.finished.is_none())
                .map(|b| &b.ticket)
                .collect::<std::collections::BTreeSet<_>>()
        ])
        .to_string();
        let (digest, payload) = event_payload(scope.set_at_ms, tickets, builds, outcome);
        let lane = row.lane.to_ascii_lowercase();
        writes
            .cmd("EVAL")
            .arg(APPEND)
            .arg(2)
            .arg(format!("{stream}:last:{lane}"))
            .arg(&stream)
            .arg(at)
            .arg(digest)
            .arg(&row.lane)
            .arg(payload)
            .arg(guard)
            .ignore();
    }
    if writes.query::<()>(&mut conn).is_err() {
        eprintln!("coordination diagnostics unavailable");
    }
}

// Cache entries can veto duplicate starts but never authorize new duties.
#[implements("FR-062-AC-2")]
pub(crate) fn guarded(program: &str, work: &relay_work_wire::Snapshot) -> Option<Vec<String>> {
    let (prefix, mut conn) = connect()?;
    let lane = work.binding.address.to_ascii_lowercase();
    let (at, guard): (i64, String) = redis::cmd("HMGET")
        .arg(format!(
            "{prefix}board:lead:events:v1:{program}:last:{lane}"
        ))
        .arg("at")
        .arg("guard")
        .query(&mut conn)
        .ok()?;
    validate_guard(work, at, &guard)
}

#[implements("FR-062-AC-2")]
fn validate_guard(work: &relay_work_wire::Snapshot, at: i64, guard: &str) -> Option<Vec<String>> {
    let (identity, scope, ids): (String, i64, Vec<String>) = serde_json::from_str(guard).ok()?;
    (super::fresh_ms(work.observed_at_ms, at, 60_000)
        && work.scope.as_ref()?.set_at_ms == scope
        && identity == format!("{:x}", Sha256::digest(&work.binding.session)))
    .then_some(ids)
}

#[implements("FR-057-AC-32")]
fn exact_attempt(
    args: &Args,
    roster: &crate::program_review::ProgramScope,
    raw_id: &str,
) -> Result<Value, &'static str> {
    let lane = args
        .lane
        .as_deref()
        .ok_or("attempt readback requires a lane")?;
    let caller = crate::program_registry::caller_address()
        .map_err(|_| "attempt readback requires a verified lead")?;
    if !caller.eq_ignore_ascii_case(lane)
        && !roster
            .coordinator
            .as_deref()
            .is_some_and(|coordinator| coordinator.eq_ignore_ascii_case(&caller))
    {
        return Err("attempt readback requires the exact lane or its coordinator");
    }
    let attempt = crate::lead::attempt::Id::parse(raw_id).ok_or("invalid attempt ID")?;
    let (prefix, mut conn) = connect().ok_or("attempt journal unavailable")?;
    let phases = crate::lead::attempt::read(&mut conn, &prefix, &roster.program, lane, &attempt)?;
    if phases.is_empty() {
        return Err("unknown attempt");
    }
    Ok(json!({"program": roster.program, "lane": lane, "attempt": attempt, "phases": phases}))
}

#[implements("FR-057-AC-32", "FR-062-AC-4")]
fn read(args: &Args) -> Result<Value, &'static str> {
    let program = crate::program_registry::resolve_configured(&args.program)
        .map_err(|_| "program unavailable")?;
    let roster = program.scope();
    let includes = |lane: &str| {
        roster
            .lanes
            .iter()
            .any(|l| l.address.eq_ignore_ascii_case(lane))
            && args
                .lane
                .as_deref()
                .is_none_or(|a| a.eq_ignore_ascii_case(lane))
    };
    let includes_halt = |lane: &str| {
        includes(lane)
            || (roster
                .coordinator
                .as_deref()
                .is_some_and(|c| c.eq_ignore_ascii_case(lane))
                && args
                    .lane
                    .as_deref()
                    .is_none_or(|requested| requested.eq_ignore_ascii_case(lane)))
    };
    if args
        .lane
        .as_deref()
        .is_some_and(|lane| !includes_halt(lane))
    {
        return Err("unregistered lane");
    }
    if let Some(attempt) = args.attempt.as_deref() {
        return exact_attempt(args, roster, attempt);
    }
    let (prefix, mut conn) = connect().ok_or("relay unavailable")?;
    let mut scan = |name: &str, diagnostic: bool| -> Result<Vec<Value>, &'static str> {
        let page: StreamRangeReply = redis::cmd("XREVRANGE")
            .arg(format!("{prefix}{name}"))
            .arg("+")
            .arg("-")
            .arg("COUNT")
            .arg(256)
            .query(&mut conn)
            .map_err(|_| "event stream unavailable")?;
        Ok(page.ids.into_iter().filter_map(|e|{
            let lane=e.get::<String>("lane")?;
            let source_program=e.get::<String>("program").unwrap_or_default();
            if (!source_program.is_empty()&&source_program!=roster.program) ||
                !(includes(&lane)||(!diagnostic&&lane.is_empty()&&source_program==roster.program&&args.lane.is_none())) {return None}
            if diagnostic {
                let data:Value=serde_json::from_str(&e.get::<String>("data")?).ok()?;
                Some(json!({"id":e.id,"lane":lane,"observed_ms":e.get::<i64>("observed_ms")?,"revision":e.get::<String>("revision")?,"data":data}))
            } else {
                Some(json!({"id":e.id,"lane":lane,"observed_ms":e.get::<i64>("observed_ms")?,"kind":e.get::<String>("kind")?,"subject":e.get::<String>("subject")?}))
            }
        }).take(args.limit as usize).collect())
    };
    let invalidations = scan("coord-events", false)?;
    let observations = scan(&format!("board:lead:events:v1:{}", roster.program), true)?;
    let mut decisions = |stream_family: &str| -> Result<Vec<Value>, &'static str> {
        let page: StreamRangeReply = redis::cmd("XREVRANGE")
            .arg(format!(
                "{prefix}{stream_family}:{}",
                roster.program.to_ascii_lowercase()
            ))
            .arg("+")
            .arg("-")
            .arg("COUNT")
            .arg(256)
            .query(&mut conn)
            .map_err(|_| "judgement stream unavailable")?;
        Ok(page
            .ids
            .into_iter()
            .filter_map(|event| {
                let data: Value = serde_json::from_str(&event.get::<String>("data")?).ok()?;
                let lane = data["lane"].as_str()?;
                (includes_halt(lane) || (lane.is_empty() && args.lane.is_none()))
                    .then(|| json!({"id":event.id,"data":data}))
            })
            .take(args.limit as usize)
            .collect())
    };
    let halts = decisions("board:halt:events:v1")?;
    let snapshots = if args.lane.is_none() {
        decisions("board:snapshot:judgements:v1")?
    } else {
        Vec::new()
    };
    let declared_fallback_metrics: BTreeMap<_, _> = roster
        .lanes
        .iter()
        .filter(|entry| {
            args.lane
                .as_deref()
                .is_none_or(|lane| entry.address.eq_ignore_ascii_case(lane))
        })
        .map(|entry| {
            let key = super::super::declared_execution::metric_key(
                &prefix,
                &roster.program,
                &entry.address,
            );
            let counts: Result<(Option<i64>, Option<i64>), _> = redis::cmd("HMGET")
                .arg(key)
                .arg("on_unknown")
                .arg("lane_fallback")
                .query(&mut conn);
            let metric = match counts {
                Ok((on_unknown, lane_fallback)) => {
                    let decode = |count: Option<i64>| match count {
                        None => Ok(0),
                        Some(count) => u64::try_from(count)
                            .map_err(|_| "declared fallback metric value is invalid"),
                    };
                    match (decode(on_unknown), decode(lane_fallback)) {
                        (Ok(on_unknown), Ok(lane_fallback)) => json!({
                            "on_unknown": on_unknown,
                            "lane_fallback": lane_fallback,
                        }),
                        _ => json!({"telemetry_error":"declared fallback metric value is invalid"}),
                    }
                }
                Err(_) => json!({"telemetry_error":"declared lead telemetry unavailable"}),
            };
            (entry.address.clone(), metric)
        })
        .collect();
    Ok(
        json!({"program":roster.program,"invalidations":invalidations,
        "observations":observations,"halt_declarations":halts,"snapshot_judgements":snapshots,
        "declared_fallback_metrics":declared_fallback_metrics}),
    )
}

#[implements("FR-063-AC-4")]
pub(crate) fn recent(program: &str) -> Result<Value, &'static str> {
    read(&Args {
        program: program.into(),
        lane: None,
        attempt: None,
        limit: 100,
    })
}

#[implements("FR-062-AC-4")]
pub(crate) fn events(args: &Args) -> ExitCode {
    match read(args) {
        Ok(output) => {
            println!("{output}");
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
    use crate::lead::tests::{NOW, fixture};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-062-AC-2")]
    fn veto_expires_on_changed_session_scope_or_age() {
        let (_, mut work, _) = fixture();
        let guard = json!([format!("{:x}", Sha256::digest("session")), 42, ["QSL-3"]]).to_string();
        assert_eq!(validate_guard(&work, NOW, &guard).unwrap(), ["QSL-3"]);
        assert!(validate_guard(&work, NOW - 60_001, &guard).is_none());
        work.scope.as_mut().unwrap().set_at_ms += 1;
        assert!(validate_guard(&work, NOW, &guard).is_none());
        work.scope.as_mut().unwrap().set_at_ms = 42;
        work.binding.session = "replacement".into();
        assert!(validate_guard(&work, NOW, &guard).is_none());
    }

    #[test]
    #[trace("FR-062-AC-3")]
    fn tracker_and_pr_changes_ignore_issue_text_and_capture_reopened_dependencies() {
        let (_, _, mut data) = fixture();
        let dependency = data.issues[0].id.clone();
        data.issues[2].blocked_by.push(dependency);
        let pulls = evidence::Pulls::new();
        let before = item(&data.issues[2], &data, &pulls);
        data.issues[2].title = "private title".into();
        assert_eq!(before, item(&data.issues[2], &data, &pulls));
        data.issues[0].state_type = crate::WorkflowStateType::Started;
        assert_ne!(before, item(&data.issues[2], &data, &pulls));
    }
}
