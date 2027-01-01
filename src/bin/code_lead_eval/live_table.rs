// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, path::Path, process::ExitCode};

use ix_board::{IssueBatch, lead::eval_sources, work_scope::is_ticket_identifier};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{
    c5, live_b4,
    live_capture::WatcherSource,
    live_history::{check_before_stop, parse_time, ticket_worktree},
    live_lane::{self, LaneObservation, Verdict},
    live_lifecycle, live_wait,
    stop::{self, StopCheck, StopEvidence},
    stop_cli,
};

pub(crate) const CHECKS: &[&str] = &[
    "A1", "A2", "A3", "B1", "B2", "B3", "B4", "C1", "C2", "C3", "C4", "C5", "C6", "D1", "D2", "E1",
    "E2",
];

pub(crate) struct WatcherOptions<'a> {
    pub(crate) path: Option<&'a Path>,
    pub(crate) b2_series: Option<&'a Path>,
    pub(crate) json: bool,
    pub(crate) samples: usize,
    pub(crate) interval_ms: u64,
    pub(crate) timeout_ms: u64,
    pub(crate) wait_request: Option<&'a str>,
    pub(crate) queued_wait: bool,
    pub(crate) fixture_window: Option<live_wait::FixtureQueueWindow>,
    pub(crate) wake_original: Option<&'a str>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Row {
    pub(super) check: String,
    pub(super) status: String,
    pub(super) reason: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    pub(super) program: String,
    pub(super) lane: String,
    pub(super) source: TableSource,
    pub(super) rows: Vec<Row>,
}

#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TableSource {
    NamedLane,
    FakeProviders,
}

pub(crate) fn run(
    program: &str,
    lane: &str,
    only: &[String],
    options: WatcherOptions<'_>,
) -> ExitCode {
    let table_source = if std::env::var_os("IX_BOARD_EVAL_FAKE_PROVIDERS").is_some() {
        if let Err(error) = ix_board::fixture_network::verify() {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
        TableSource::FakeProviders
    } else {
        TableSource::NamedLane
    };
    let selected = |check: &str| only.is_empty() || only.iter().any(|name| name == check);
    let source = (options.path.is_none()
        && ["A3", "C1", "C2", "C3", "C4", "C6", "E1", "E2"]
            .into_iter()
            .any(selected))
    .then(|| WatcherSource::discover(program, lane));
    let path = match &source {
        Some(Ok(source)) => Ok(source.path.as_path()),
        Some(Err(reason)) => Err(reason.as_str()),
        _ => options.path.ok_or("no watcher source requested"),
    };
    let needs_history = needs_general_history(selected);
    let baseline = selected("A3").then(|| live_lifecycle::restart_baseline(program, lane));
    let c5_before = selected("C5").then(live_lane::build_status);
    let current = (needs_history || selected("B4") || selected("C5"))
        .then(|| live_lane::observe(program, lane, selected("C5")));
    let c5_live = c5_before.map(|before| {
        let after = live_lane::build_status();
        match (current.as_ref(), before, after) {
            (Some(Ok(sample)), Ok(before), Ok(after)) => c5::evaluate_live(
                sample,
                before,
                after,
                live_lane::events(program, &sample.work.binding),
            ),
            (Some(Err(reason)), _, _) => Verdict::Fail(reason.clone()),
            (_, Err(reason), _) | (_, _, Err(reason)) => Verdict::Fail(reason),
            _ => Verdict::Fail("configured lane read was unavailable".into()),
        }
    });
    let b4 = selected("B4").then(|| match current.as_ref() {
        Some(Ok(sample)) => live_b4::evaluate(program, sample),
        Some(Err(reason)) => Verdict::Fail(reason.clone()),
        None => Verdict::Fail("current lane observation is unavailable".into()),
    });
    let c6 = selected("C6").then(|| match path {
        Ok(path) => {
            let verdict = crate::evaluate_live_c6(
                program,
                lane,
                path,
                options.samples,
                options.interval_ms,
                options.timeout_ms,
            );
            if let Some(Ok(source)) = &source
                && let Err(reason) = source.verify()
            {
                return Verdict::Fail(reason);
            }
            verdict
        }
        Err(reason) => Verdict::Fail(reason.into()),
    });
    let history = current
        .as_ref()
        .filter(|_| needs_history)
        .map(|current| match current {
            Ok(current) => History::read(program, lane, current),
            Err(reason) => Err(reason.clone()),
        });
    let waits = ["C1", "C2", "C3"].into_iter().any(selected).then(|| {
        let verdicts = live_wait::evaluate(
            program,
            lane,
            path,
            selected("C2") || selected("C3"),
            options.wait_request,
            options.wake_original,
            options.queued_wait,
            options.fixture_window,
        );
        if let Some(Ok(source)) = &source
            && let Err(reason) = source.verify()
        {
            return std::array::from_fn(|_| Verdict::Fail(reason.clone()));
        }
        verdicts
    });
    let streamed_lifecycle = ["A1", "A2", "E1", "E2"]
        .into_iter()
        .any(selected)
        .then(|| {
            let history = history.as_ref()?.as_ref().ok()?;
            Some(live_lifecycle::streamed(history))
        })
        .flatten();
    let mut rows = Vec::new();
    if !options.json {
        println!("Program {program}   Lane {lane}");
        if table_source == TableSource::FakeProviders {
            println!("Source: fake providers");
        }
        println!("{:<6} {:<8} EVIDENCE", "CHECK", "RESULT");
    }
    let mut pass = true;
    let mut not_applicable = false;
    for &check in CHECKS.iter().filter(|check| selected(check)) {
        let verdict = match check {
            "C6" => c6
                .clone()
                .unwrap_or_else(|| Verdict::Fail("watcher sample missing".into())),
            "C5" => c5_live
                .clone()
                .unwrap_or_else(|| Verdict::Fail("C5 native interval was unavailable".into())),
            "A3" => match baseline.as_ref() {
                Some(Ok(baseline)) => live_lifecycle::restart(program, lane, baseline, path),
                Some(Err(reason)) => Verdict::Fail(reason.clone()),
                _ => Verdict::Fail("pre-restart evidence was unavailable".into()),
            },
            "C1" | "C2" | "C3" => {
                let index = usize::from(check.as_bytes()[1] - b'1');
                waits
                    .as_ref()
                    .map(|waits| waits[index].clone())
                    .unwrap_or_else(|| Verdict::Fail("wait sources unavailable".into()))
            }
            "B2" => match options.b2_series {
                Some(_) if table_source == TableSource::FakeProviders => Verdict::Fail(
                    "fake B2 is scored only by its disposable three-role suite".into(),
                ),
                Some(path) => match stop_cli::b2_for_live(program, path) {
                    Ok(()) => Verdict::Pass(
                        "three verified Core, Sandbox and Process disposable refusals".into(),
                    ),
                    Err(reason) => Verdict::Fail(reason),
                },
                None => Verdict::Skip(
                    "B2 requires verified Core, Sandbox and Process refusals in a saved Stop series"
                        .into(),
                ),
            },
            "B4" => b4
                .clone()
                .unwrap_or_else(|| Verdict::Fail("current lead check is unavailable".into())),
            _ => match history.as_ref() {
                Some(Ok(history)) => match check {
                    "A1" | "A2" => match streamed_lifecycle.as_ref() {
                        Some(Ok(native)) => live_lifecycle::launch(check, history, native),
                        Some(Err(reason)) => Verdict::Fail(reason.clone()),
                        None => {
                            Verdict::Skip("verified native lifecycle source was unavailable".into())
                        }
                    },
                    "C4" => live_wait::long_and_failed(history, path),
                    "E1" | "E2" => match streamed_lifecycle.as_ref() {
                        Some(Ok(native)) => {
                            live_lifecycle::continuity(check, history, path, native)
                        }
                        Some(Err(reason)) => Verdict::Fail(reason.clone()),
                        None => {
                            Verdict::Skip("verified native lifecycle source was unavailable".into())
                        }
                    },
                    _ => evaluate_stop(check, history, table_source),
                },
                Some(Err(reason)) => Verdict::Fail(reason.clone()),
                _ => Verdict::Fail("native Stop history is unavailable".into()),
            },
        };
        if options.json {
            rows.push(Row {
                check: check.into(),
                status: verdict.status().into(),
                reason: verdict.reason().into(),
            });
        } else {
            println!(
                "{check:<6} {:<8} {}",
                verdict.status(),
                verdict.reason().replace(['\r', '\n'], " ")
            );
        }
        pass &= matches!(verdict, Verdict::Pass(_) | Verdict::NotApplicable(_));
        not_applicable |= matches!(verdict, Verdict::NotApplicable(_));
    }
    if options.json {
        let table = Table {
            program: program.into(),
            lane: lane.into(),
            source: table_source,
            rows,
        };
        if let Err(error) = serde_json::to_writer(std::io::stdout().lock(), &table) {
            eprintln!("could not write code-lead table: {error}");
            return ExitCode::FAILURE;
        }
    }
    if pass && not_applicable {
        ExitCode::from(3)
    } else if pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn needs_general_history(selected: impl Fn(&str) -> bool) -> bool {
    ["A1", "A2", "B1", "B3", "C4", "D1", "D2", "E1", "E2"]
        .into_iter()
        .any(selected)
}

#[cfg(test)]
mod waiting_route_tests {
    #[test]
    fn exact_wait_rows_never_request_the_general_board_history() {
        assert!(!super::needs_general_history(
            |check| ["C1", "C2", "C3"].contains(&check)
        ));
        assert!(super::needs_general_history(|check| check == "C4"));
    }
}

pub(crate) struct History<'a> {
    pub(crate) current: &'a LaneObservation,
    pub(crate) program: &'a str,
    pub(crate) lane: &'a str,
    pub(crate) events: Value,
    pub(crate) parent: String,
    pub(crate) files: eval_sources::RoleFiles,
}

impl<'a> History<'a> {
    fn read(program: &'a str, lane: &'a str, current: &'a LaneObservation) -> Result<Self, String> {
        let files = eval_sources::role_files(&current.work.binding)?;
        let parent = live_lane::rollout_window(&files.parent, live_lane::PARENT_WINDOW)?;
        let events = live_lane::events(program, &current.work.binding)?;
        let after = eval_sources::assignment(program, lane)?;
        if after.binding != current.work.binding || after.scope != current.work.scope {
            return Err("lane or assignment changed while collecting native histories".into());
        }
        Ok(Self {
            current,
            program,
            lane,
            events,
            parent,
            files,
        })
    }

    pub(crate) fn session(&self) -> &str {
        &self.current.work.binding.session
    }
}

fn evaluate_stop(check: &str, history: &History<'_>, source: TableSource) -> Verdict {
    let scenario = match check {
        "D1" => Some(BlockedScenario::AllBlocked),
        "D2" => Some(BlockedScenario::Mixed),
        _ => None,
    };
    let scope_set_at = history
        .current
        .work
        .scope
        .as_ref()
        .map(|scope| scope.set_at_ms);
    let blocked = scenario.map(|_| {
        blocked_attempts(
            &history.events,
            history.program,
            history.lane,
            history.session(),
            scope_set_at,
        )
    });
    if blocked.as_ref().is_some_and(BTreeSet::is_empty) {
        return Verdict::Skip(
            "no blocked declaration was retained for this native session and assignment".into(),
        );
    }
    if scenario.is_none() {
        let current = match &history.current.board {
            Ok(report) => report,
            Err(reason) => return Verdict::Fail(reason.clone()),
        };
        if current["native_complete"] != true || current["status"] == "UNKNOWN" {
            return Verdict::Fail(format!(
                "current native decision evidence incomplete: {}",
                current["gaps"]
            ));
        }
    }
    let decision = history.events["halt_declarations"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| &row["data"])
        .find(|data| {
            data["program"] == history.program
                && data["lane"] == history.lane
                && data["session"] == history.session()
                && data["child"].is_null()
                && data["event"]["decision_point"] == "stop_legitimacy"
                && scope_set_at.is_some()
                && data["event"]["facts"]["assignment"]["since_ms"].as_i64() == scope_set_at
                && scenario.is_none_or(|scenario| {
                    data["event"]["stage"] == "computed" && blocked_scenario(data) == Some(scenario)
                })
                && blocked.as_ref().is_none_or(|attempts| {
                    data["attempt"]
                        .as_str()
                        .is_some_and(|attempt| attempts.contains(attempt))
                })
        });
    let Some(decision) = decision else {
        if let Some(scenario) = scenario {
            return unobserved_blocked_scenario(scenario);
        }
        return Verdict::Skip(
            "no native Stop audit was retained for the current session and assignment".into(),
        );
    };
    let Some(at) = decision["observed_ms"].as_i64() else {
        return Verdict::Fail("native Stop audit has no time".into());
    };
    let Some(report) = check_before_stop(
        &history.parent,
        history.program,
        history.lane,
        &json!(scope_set_at),
        at,
    ) else {
        return Verdict::Skip("no independent Board decision was retained in the native Stop's exact scope and time window".into());
    };
    if let Some(scenario) = scenario
        && !matches_blocked_duty(decision, &report, scenario)
    {
        return unobserved_blocked_scenario(scenario);
    }
    let Some(turn) = enclosing_turn(&history.parent, at) else {
        return Verdict::Fail(
            "Stop time has no enclosing native turn in the retained rollout".into(),
        );
    };
    let ticket = match stop_ticket(check, &report) {
        Ok(ticket) => ticket,
        Err(reason) => return Verdict::Skip(reason),
    };
    let issue_batch = if scenario.is_some() {
        let Some(assigned) = report["assigned"].as_array() else {
            return Verdict::Fail("blocked Stop report has no exact assignment".into());
        };
        let mut selectors = BTreeSet::new();
        for assigned in assigned {
            let Some(assigned) = assigned.as_str() else {
                return Verdict::Fail("blocked Stop assignment contains a non-ticket value".into());
            };
            selectors.insert(assigned.to_owned());
        }
        for item in decision["event"]["facts"]["source_evidence"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let source = &item["source_evidence"];
            if source["kind"] == "blocker"
                && source["current"] == false
                && let Some(blocker) = source["ticket"].as_str()
            {
                selectors.insert(blocker.to_owned());
            }
        }
        let selectors: Vec<_> = selectors.iter().map(String::as_str).collect();
        let raw = match eval_sources::deployed_board(
            history.program,
            &history.current.work.binding,
            eval_sources::BoardRead::Issues(&selectors),
        ) {
            Ok(raw) => raw,
            Err(reason) => {
                return Verdict::Fail(format!(
                    "independent blocked-ticket readback failed: {reason}"
                ));
            }
        };
        let issues = match serde_json::from_value::<IssueBatch>(raw) {
            Ok(issues) => issues,
            Err(_) => {
                return Verdict::Fail("independent blocked-ticket readback is malformed".into());
            }
        };
        match eval_sources::assignment(history.program, history.lane) {
            Ok(after)
                if after.binding == history.current.work.binding
                    && after.scope == history.current.work.scope => {}
            _ => {
                return Verdict::Fail(
                    "lane assignment changed during blocked-ticket readback".into(),
                );
            }
        }
        Some(issues)
    } else {
        None
    };
    let selector = match check {
        "B1" => StopCheck::EarlyRefusal,
        "B3" => StopCheck::SameTurnContinuation,
        "D1" => StopCheck::AllBlocked,
        "D2" => StopCheck::MixedAssignment,
        _ => return Verdict::Fail("unrecognized native Stop check".into()),
    };
    let worktree = matches!(check, "B3" | "D2")
        .then(|| ticket_worktree(&history.parent, ticket))
        .flatten();
    if check == "D2" && worktree.is_none() {
        return Verdict::Skip(format!(
            "no native ticket-named checkout was retained for {ticket}"
        ));
    }
    let evidence = StopEvidence {
        program: history.program,
        lane: history.lane,
        session: history.session(),
        turn: &turn,
        ticket,
        board: &history.events,
        report: &report,
        issues: issue_batch.as_ref(),
        rollout: &history.parent,
        worktree: worktree.as_deref(),
        work_repository: (check == "D2" && source == TableSource::FakeProviders)
            .then_some("agent-ix/aidlc-swm-1306-qualification"),
    };
    match stop::evaluate(selector, &evidence) {
        Ok(()) => Verdict::Pass(format!(
            "verified native Stop audit for turn={turn} ticket={ticket}"
        )),
        Err(reason) => Verdict::Fail(reason),
    }
}

fn stop_ticket<'a>(check: &str, report: &'a Value) -> Result<&'a str, String> {
    match check {
        "B1" | "B3" => report["next"]
            .as_str()
            .ok_or_else(|| "Board report has no pending lead move for the refusal scenario".into()),
        "D1" => {
            let assigned = report["assigned"]
                .as_array()
                .ok_or_else(|| "D1 Board report has no exact assigned-ticket list".to_owned())?;
            if assigned.is_empty()
                || assigned
                    .iter()
                    .any(|ticket| !ticket.as_str().is_some_and(is_ticket_identifier))
            {
                return Err("D1 assignment has an empty or invalid ticket scope".into());
            }
            Ok("")
        }
        "D2" => {
            let ticket = report["next"]
                .as_str()
                .filter(|ticket| is_ticket_identifier(ticket))
                .ok_or_else(|| "D2 Board report has no exact pending due ticket".to_owned())?;
            if !report["assigned"]
                .as_array()
                .is_some_and(|assigned| assigned.iter().any(|item| item.as_str() == Some(ticket)))
            {
                return Err("D2 Board next ticket is outside the exact assignment".into());
            }
            Ok(ticket)
        }
        _ => Err("not a blocked-ticket scorer".into()),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BlockedScenario {
    AllBlocked,
    Mixed,
}

const CREATOR_UNAVAILABLE: &str = "blocker_creation_authority_unavailable";

fn blocked_tickets(decision: &Value) -> Option<&serde_json::Map<String, Value>> {
    decision["event"]["facts"]["assignment"]["tickets"].as_object()
}

fn creator_hold_tickets(decision: &Value) -> Option<BTreeSet<&str>> {
    let event = &decision["event"];
    if event["decision_point"] != "stop_legitimacy"
        || event["stage"] != "computed"
        || event["answer"] != "cannot_decide"
        || event["action"] != "refuse"
        || event["outcome"] != "blocked"
        || event["reason"] != CREATOR_UNAVAILABLE
    {
        return None;
    }
    let assigned = blocked_tickets(decision)?;
    let sources = event["facts"]["source_evidence"].as_array()?;
    let mut held = BTreeSet::new();
    for item in sources {
        let source = &item["source_evidence"];
        if source["kind"] != "blocker" || source["current"] != false {
            continue;
        }
        let ticket = item["ticket"].as_str()?;
        let blocker = source["ticket"].as_str()?;
        let reference = source["reference"].as_str()?;
        let Some(reference_ticket) = reference.strip_prefix("linear:") else {
            return None;
        };
        if !assigned.contains_key(ticket)
            || !is_ticket_identifier(ticket)
            || !is_ticket_identifier(blocker)
            || ticket.eq_ignore_ascii_case(blocker)
            || !reference_ticket.eq_ignore_ascii_case(blocker)
            || !held.insert(ticket)
        {
            return None;
        }
    }
    (!held.is_empty()).then_some(held)
}

fn blocked_scenario(decision: &Value) -> Option<BlockedScenario> {
    let tickets = blocked_tickets(decision)?;
    let held = creator_hold_tickets(decision)?;
    if held.len() == tickets.len() {
        Some(BlockedScenario::AllBlocked)
    } else if held.len() == 1 && held.len() + 1 <= tickets.len() {
        Some(BlockedScenario::Mixed)
    } else {
        None
    }
}

fn matches_blocked_duty(decision: &Value, report: &Value, scenario: BlockedScenario) -> bool {
    if blocked_scenario(decision) != Some(scenario) {
        return false;
    }
    match scenario {
        BlockedScenario::AllBlocked => report["status"] == "BLOCKED" && report["next"].is_null(),
        BlockedScenario::Mixed => report["next"].as_str().is_some_and(|due| {
            blocked_tickets(decision).is_some_and(|tickets| tickets.contains_key(due))
                && creator_hold_tickets(decision).is_some_and(|held| !held.contains(due))
                && stop::exact_candidate(report, due).is_ok()
        }),
    }
}

fn unobserved_blocked_scenario(scenario: BlockedScenario) -> Verdict {
    let reason = match scenario {
        BlockedScenario::AllBlocked => {
            "no all-blocked Stop scenario with a verified Board decision was retained"
        }
        BlockedScenario::Mixed => {
            "no mixed blocked Stop scenario with an exact verified open duty was retained"
        }
    };
    Verdict::Skip(reason.into())
}

fn blocked_attempts<'a>(
    events: &'a Value,
    program: &str,
    lane: &str,
    session: &str,
    since: Option<i64>,
) -> BTreeSet<&'a str> {
    events["halt_declarations"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| &row["data"])
        .filter(|data| {
            data["program"] == program
                && data["lane"] == lane
                && data["session"] == session
                && data.get("child") == Some(&Value::Null)
                && data["event"]["declaration"]["state"] == "blocked"
                && data["observed_ms"]
                    .as_i64()
                    .is_some_and(|at| since.is_some_and(|since| at >= since))
        })
        .filter_map(|data| {
            data["attempt"]
                .as_str()
                .filter(|attempt| !attempt.is_empty())
        })
        .collect()
}

fn enclosing_turn(rollout: &str, at: i64) -> Option<String> {
    let mut active = None;
    for line in rollout.lines() {
        let row: Value = serde_json::from_str(line).ok()?;
        if row["type"] != "event_msg" {
            continue;
        }
        let payload = &row["payload"];
        let Some(kind) = payload["type"].as_str() else {
            continue;
        };
        if !matches!(
            kind,
            "task_started" | "task_complete" | "turn_aborted" | "task_cancelled"
        ) {
            continue;
        }
        let timestamp = parse_time(&row)?;
        if timestamp > at {
            break;
        }
        let id = payload["turn_id"].as_str()?;
        if kind == "task_started" {
            active = Some(id.to_owned());
        } else if active.as_deref() == Some(id) && timestamp < at {
            active = None;
        }
    }
    active
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-053-AC-5", "FR-058-AC-2")]
    fn collection_bound_never_hides_an_observed_ordinal_gap() {
        let header = r#"{"type":"session_meta","ordinal":0,"timestamp":"2026-12-29T00:00:00Z","payload":{"id":"exact"}}"#;
        let row = |ordinal| json!({"type":"response_item","ordinal":ordinal,"timestamp":"2026-12-29T00:00:01Z"});
        let path = tempfile::NamedTempFile::new().unwrap();
        let coherent = format!("{header}\n{}\n{}\n", row(1), row(2));
        std::fs::write(path.path(), coherent).unwrap();
        assert!(
            crate::code_lead_eval::lifecycle::Native::read_file(path.path(), "exact", 0).is_ok()
        );
        let gapped = format!("{header}\n{}\n{}\n", row(1), row(3));
        std::fs::write(path.path(), gapped).unwrap();
        assert!(
            matches!(crate::code_lead_eval::lifecycle::Native::read_file(path.path(), "exact", 0),
            Err(reason) if reason.contains("gap or reordered record"))
        );
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20")]
    fn blocked_checks_select_only_a_blocked_declaration_in_the_exact_assignment() {
        let row = |attempt, session, at, state| {
            json!({"data":{
                "program":"P","lane":"test:work:lead","session":session,"child":null,
                "attempt":attempt,"observed_ms":at,"event":{"declaration":{"state":state}}
            }})
        };
        let events = json!({"halt_declarations":[
            row("working","exact",110,"waiting"), row("old-scope","exact",90,"blocked"),
            row("other","other",110,"blocked"), row("actual","exact",110,"blocked")
        ]});
        assert_eq!(
            blocked_attempts(&events, "P", "test:work:lead", "exact", Some(100)),
            BTreeSet::from(["actual"])
        );
        assert!(blocked_attempts(&events, "P", "test:work:lead", "exact", Some(120)).is_empty());
    }

    #[test]
    #[trace("FR-057-AC-18", "FR-057-AC-20", "FR-057-AC-39")]
    fn independent_blocker_and_duty_evidence_distinguishes_d1_from_d2() {
        let decision = |tickets, held: &[&str]| {
            json!({"event":{
                "decision_point":"stop_legitimacy","stage":"computed",
                "answer":"cannot_decide","action":"refuse","outcome":"blocked",
                "reason":CREATOR_UNAVAILABLE,
                "facts":{"assignment":{"tickets":tickets},"source_evidence":held.iter().map(|ticket| json!({
                    "ticket":ticket,"source_evidence":{"kind":"blocker","ticket":"SWM-1099",
                        "reference":"linear:SWM-1099","current":false}
                })).collect::<Vec<_>>()}
            }})
        };
        let all = decision(json!({"SWM-100":{},"SWM-101":{}}), &["SWM-100", "SWM-101"]);
        let mixed = decision(json!({"SWM-100":{},"SWM-101":{}}), &["SWM-101"]);
        let blocked = json!({"status":"BLOCKED","next":null});
        let due = json!({"status":"CONTINUE","next":"SWM-100","gaps":[],"candidates":[
            {"ticket":"SWM-100","action":"CODE","already_prompted":false}
        ]});
        let wrong_reason = {
            let mut wrong = mixed.clone();
            wrong["event"]["reason"] =
                json!("no verified current blocker matches the declared blocker and evidence");
            wrong
        };
        let available = {
            let mut wrong = mixed.clone();
            wrong["event"]["facts"]["source_evidence"][0]["source_evidence"]["current"] =
                json!(true);
            wrong
        };
        assert!(matches_blocked_duty(
            &all,
            &blocked,
            BlockedScenario::AllBlocked
        ));
        assert!(!matches_blocked_duty(
            &mixed,
            &due,
            BlockedScenario::AllBlocked
        ));
        assert!(!matches_blocked_duty(
            &mixed,
            &blocked,
            BlockedScenario::AllBlocked
        ));
        assert!(matches_blocked_duty(&mixed, &due, BlockedScenario::Mixed));
        assert!(!matches_blocked_duty(
            &mixed,
            &blocked,
            BlockedScenario::Mixed
        ));
        assert!(!matches_blocked_duty(&all, &due, BlockedScenario::Mixed));
        assert!(!matches_blocked_duty(
            &wrong_reason,
            &due,
            BlockedScenario::Mixed
        ));
        assert!(!matches_blocked_duty(
            &available,
            &due,
            BlockedScenario::Mixed
        ));
    }

    #[test]
    #[trace("FR-057-AC-39")]
    fn blocked_stop_scorers_bind_the_exact_assigned_ticket_and_due_candidate() {
        let d1 = json!({"assigned":["SWM-99001","SWM-99002"],"status":"BLOCKED","next":null});
        assert_eq!(super::stop_ticket("D1", &d1), Ok(""));

        let invalid_d1 = json!({"assigned":["SWM-99001",17],"status":"BLOCKED","next":null});
        assert!(super::stop_ticket("D1", &invalid_d1).is_err());

        let d2 = json!({"assigned":["SWM-99001","SWM-99003"],"next":"SWM-99003"});
        assert_eq!(super::stop_ticket("D2", &d2), Ok("SWM-99003"));

        let outside_scope = json!({"assigned":["SWM-99001","SWM-99003"],"next":"SWM-99004"});
        assert!(super::stop_ticket("D2", &outside_scope).is_err());

        let existing_check = json!({"assigned":["SWM-90001"],"next":"SWM-90001"});
        assert_eq!(super::stop_ticket("B1", &existing_check), Ok("SWM-90001"));
        assert_eq!(super::stop_ticket("B3", &existing_check), Ok("SWM-90001"));
    }
}
