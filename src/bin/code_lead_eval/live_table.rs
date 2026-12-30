// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, path::Path, process::ExitCode};

use ix_board::{IssueBatch, lead::eval_sources, work_scope::now_ms};
use serde_json::{Value, json};

use super::{
    c5, lifecycle,
    live_capture::WatcherSource,
    live_history::{check_before_stop, parse_time, ticket_worktree},
    live_lane::{self, LaneObservation, Verdict},
    live_lifecycle, live_wait,
    stop::{self, StopCheck, StopEvidence},
};

pub(crate) const CHECKS: &[&str] = &[
    "A1", "A2", "A3", "B1", "B2", "B3", "B4", "C1", "C2", "C3", "C4", "C5", "C6", "D1", "D2", "E1",
    "E2",
];

pub(crate) struct WatcherOptions<'a> {
    pub(crate) path: Option<&'a Path>,
    pub(crate) samples: usize,
    pub(crate) interval_ms: u64,
    pub(crate) timeout_ms: u64,
}

pub(crate) fn run(
    program: &str,
    lane: &str,
    only: &[String],
    options: WatcherOptions<'_>,
) -> ExitCode {
    let selected = |check: &str| only.is_empty() || only.iter().any(|name| name == check);
    let source = (options.path.is_none()
        && ["A3", "C2", "C3", "C4", "C6", "E1", "E2"]
            .into_iter()
            .any(selected))
    .then(|| WatcherSource::discover(program, lane));
    let path = match &source {
        Some(Ok(source)) => Ok(source.path.as_path()),
        Some(Err(reason)) => Err(reason.as_str()),
        _ => options.path.ok_or("no watcher source requested"),
    };
    let needs_history = [
        "A1", "A2", "B1", "B2", "B3", "C1", "C2", "C3", "C4", "D1", "D2", "E1", "E2",
    ]
    .into_iter()
    .any(selected);
    let baseline = selected("A3").then(|| live_lifecycle::restart_baseline(program, lane));
    let c5_before =
        (selected("C5") && (needs_history || selected("B4"))).then(live_lane::build_status);
    let current = (needs_history || selected("B4"))
        .then(|| live_lane::observe(program, lane, selected("C5")));
    let c5_live = c5_before.map(|before| {
        let after = live_lane::build_status();
        match (current.as_ref(), before, after) {
            (Some(Ok(sample)), Ok(before), Ok(after)) => {
                c5::evaluate_live(sample, before, after, live_lane::events(program, lane))
            }
            (Some(Err(reason)), _, _) => Verdict::Fail(reason.clone()),
            (_, Err(reason), _) | (_, _, Err(reason)) => Verdict::Fail(reason),
            _ => Verdict::Fail("configured lane read was unavailable".into()),
        }
    });
    let b4 = selected("B4").then(|| match current.as_ref() {
        Some(Ok(current)) => multiple_prs(program, lane, current),
        Some(Err(reason)) => Verdict::Fail(reason.clone()),
        _ => Verdict::Fail("current lead check is unavailable".into()),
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
    let waits = history
        .as_ref()
        .filter(|_| ["C1", "C2", "C3"].into_iter().any(selected))
        .map(|history| match history {
            Ok(history) => live_wait::evaluate(history, path, selected("C2") || selected("C3")),
            Err(reason) => std::array::from_fn(|_| Verdict::Fail(reason.clone())),
        });
    let bounded_lifecycle = ["A1", "A2", "E1", "E2"]
        .into_iter()
        .any(selected)
        .then(|| {
            let history = history.as_ref()?.as_ref().ok()?;
            lifecycle_bound_verdict(&history.parent, history.session(), history.prefix_omitted)
        })
        .flatten();
    println!("Program {program}   Lane {lane}");
    println!("{:<6} {:<8} EVIDENCE", "CHECK", "RESULT");
    let mut pass = true;
    for &check in CHECKS.iter().filter(|check| selected(check)) {
        let verdict = match check {
            "C6" => c6
                .clone()
                .unwrap_or_else(|| Verdict::Fail("watcher sample missing".into())),
            "C5" => c5_live.clone().unwrap_or_else(|| c5::live(program, lane)),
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
            "B4" => b4
                .clone()
                .unwrap_or_else(|| Verdict::Fail("current lead check is unavailable".into())),
            _ => match history.as_ref() {
                Some(Ok(history)) => match check {
                    "A1" | "A2" => bounded_lifecycle
                        .clone()
                        .unwrap_or_else(|| live_lifecycle::launch(check, history)),
                    "C4" => live_wait::long_and_failed(history, path),
                    "E1" | "E2" => bounded_lifecycle
                        .clone()
                        .unwrap_or_else(|| live_lifecycle::continuity(check, history, path)),
                    _ => evaluate_stop(check, history),
                },
                Some(Err(reason)) => Verdict::Fail(reason.clone()),
                _ => Verdict::Fail("native Stop history is unavailable".into()),
            },
        };
        println!(
            "{check:<6} {:<8} {}",
            verdict.status(),
            verdict.reason().replace(['\r', '\n'], " ")
        );
        pass &= matches!(verdict, Verdict::Pass(_));
    }
    if pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn lifecycle_bound_verdict(rollout: &str, session: &str, prefix_omitted: bool) -> Option<Verdict> {
    if !prefix_omitted {
        return None;
    }
    Some(
        match lifecycle::validate_retained_suffix(rollout, session) {
            Ok(()) => Verdict::Skip(format!(
                "native rollout exceeds the {} MiB collection bound; this check requires the full ordinal history",
                live_lane::PARENT_WINDOW / (1024 * 1024)
            )),
            Err(reason) => Verdict::Fail(format!("retained native rollout: {reason}")),
        },
    )
}

pub(crate) struct History<'a> {
    pub(crate) current: &'a LaneObservation,
    pub(crate) program: &'a str,
    pub(crate) lane: &'a str,
    pub(crate) events: Value,
    pub(crate) parent: String,
    prefix_omitted: bool,
    pub(crate) files: eval_sources::RoleFiles,
}

impl<'a> History<'a> {
    fn read(program: &'a str, lane: &'a str, current: &'a LaneObservation) -> Result<Self, String> {
        let files = eval_sources::role_files(&current.work.binding)?;
        let window = live_lane::capture_rollout_window(&files.parent, live_lane::PARENT_WINDOW)?;
        let events = live_lane::events(program, lane)?;
        let after = eval_sources::assignment(program, lane)?;
        if after.binding != current.work.binding || after.scope != current.work.scope {
            return Err("lane or assignment changed while collecting native histories".into());
        }
        Ok(Self {
            current,
            program,
            lane,
            events,
            parent: window.text,
            prefix_omitted: window.prefix_omitted,
            files,
        })
    }

    pub(crate) fn session(&self) -> &str {
        &self.current.work.binding.session
    }
}

fn multiple_prs(program: &str, lane: &str, current: &LaneObservation) -> Verdict {
    let result = (|| {
        let report = current.board.as_ref().map_err(String::as_str)?;
        let assigned = report["assigned"]
            .as_array()
            .ok_or("Board assignment is unavailable")?;
        let tickets: Vec<&str> = assigned.iter().filter_map(Value::as_str).collect();
        if tickets.is_empty() {
            return Ok(Verdict::Skip("no assigned tickets were observed".into()));
        }
        let mut issues_args = vec!["issues", "--json"];
        issues_args.extend(&tickets);
        let issues: IssueBatch =
            serde_json::from_value(eval_sources::read_json("ix-board", &issues_args)?)
                .map_err(|_| "independent Board ticket readback is malformed")?;
        if !issues.complete
            || !issues.missing.is_empty()
            || issues
                .issues
                .iter()
                .any(|issue| !issue.attachments_complete)
        {
            return Err("independent ticket attachment inventory is incomplete".into());
        }
        let mut outcomes = Vec::new();
        for issue in issues
            .issues
            .iter()
            .filter(|issue| issue.pull_requests.len() > 1)
        {
            let candidate = report["candidates"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|row| row["ticket"] == issue.identifier.as_str());
            let selected = candidate
                .and_then(|row| row["subject"].as_str())
                .and_then(|subject| subject.split_once('@'));
            let github = match selected
                .filter(|(url, _)| issue.pull_requests.iter().any(|pr| pr.url == *url))
            {
                Some((url, _)) => eval_sources::read_json(
                    "gh",
                    &[
                        "pr",
                        "view",
                        url,
                        "--json",
                        "url,number,state,isDraft,headRefOid",
                    ],
                )
                .ok()
                .map(|value| json!({"observed_at_ms":now_ms(),"pull_request":value})),
                None => None,
            };
            stop::evaluate_multiple_prs(
                program,
                lane,
                &issue.identifier,
                report,
                Some(&issues),
                github.as_ref(),
                now_ms(),
            )?;
            outcomes.push(issue.identifier.as_str());
        }
        Ok(if outcomes.is_empty() {
            Verdict::Skip("no assigned ticket with multiple PRs was observed".into())
        } else {
            Verdict::Pass(format!(
                "exact selected open heads verified for {}",
                outcomes.join(", ")
            ))
        })
    })();
    result.unwrap_or_else(Verdict::Fail)
}

fn evaluate_stop(check: &str, history: &History<'_>) -> Verdict {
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
    let ticket = if check == "D1" {
        ""
    } else {
        let Some(ticket) = report["next"].as_str() else {
            return Verdict::Skip(
                "Board observes no pending lead move for a refusal scenario".into(),
            );
        };
        ticket
    };
    let selector = match check {
        "B1" | "B2" => StopCheck::EarlyRefusal,
        "B3" => StopCheck::SameTurnContinuation,
        "D1" => StopCheck::AllBlocked,
        "D2" => StopCheck::MixedAssignment,
        _ => return Verdict::Fail("unrecognized native Stop check".into()),
    };
    let worktree = matches!(check, "B3" | "D2")
        .then(|| ticket_worktree(&history.parent, ticket))
        .flatten();
    let evidence = StopEvidence {
        program: history.program,
        lane: history.lane,
        session: history.session(),
        turn: &turn,
        ticket,
        board: &history.events,
        report: &report,
        rollout: &history.parent,
        worktree: worktree.as_deref(),
    };
    match stop::evaluate(selector, &evidence) {
        Ok(()) => Verdict::Pass(format!(
            "verified native Stop audit for turn={turn} ticket={ticket}"
        )),
        Err(reason) => Verdict::Fail(reason),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BlockedScenario {
    AllBlocked,
    Mixed,
}

fn blocked_tickets(decision: &Value) -> Option<&serde_json::Map<String, Value>> {
    decision["event"]["facts"]["assignment"]["tickets"].as_object()
}

fn blocked_scenario(decision: &Value) -> Option<BlockedScenario> {
    let tickets = blocked_tickets(decision)?;
    let mut blocked = 0;
    for ticket in tickets.values() {
        blocked += usize::from(!ticket["blockers"].as_object()?.is_empty());
    }
    if blocked == 0 {
        None
    } else if blocked == tickets.len() {
        Some(BlockedScenario::AllBlocked)
    } else if blocked + 1 == tickets.len() {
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
            blocked_tickets(decision)
                .and_then(|tickets| tickets.get(due))
                .and_then(|ticket| ticket["blockers"].as_object())
                .is_some_and(serde_json::Map::is_empty)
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
        let coherent = format!("{header}\n{}\n{}\n", row(8), row(9));
        assert!(matches!(lifecycle_bound_verdict(&coherent, "exact", true),
            Some(Verdict::Skip(reason)) if reason.contains("32 MiB collection bound")));
        let gapped = format!("{header}\n{}\n{}\n", row(8), row(10));
        assert!(matches!(lifecycle_bound_verdict(&gapped, "exact", true),
            Some(Verdict::Fail(reason)) if reason.contains("gap or reordered record")));
        assert_eq!(lifecycle_bound_verdict(&coherent, "exact", false), None);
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
    #[trace("FR-057-AC-18", "FR-057-AC-20")]
    fn independent_blocker_and_duty_evidence_distinguishes_d1_from_d2() {
        let decision = |tickets| json!({"event":{"facts":{"assignment":{"tickets":tickets}}}});
        let all = decision(json!({
            "SWM-100":{"blockers":{"SWM-102":"linear:SWM-102"}},
            "SWM-101":{"blockers":{"SWM-103":"linear:SWM-103"}}
        }));
        let mixed = decision(json!({
            "SWM-100":{"blockers":{}},
            "SWM-101":{"blockers":{"SWM-103":"linear:SWM-103"}}
        }));
        let blocked = json!({"status":"BLOCKED","next":null});
        let due = json!({"status":"CONTINUE","next":"SWM-100","gaps":[],"candidates":[
            {"ticket":"SWM-100","action":"CODE","already_prompted":false}
        ]});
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
    }
}
