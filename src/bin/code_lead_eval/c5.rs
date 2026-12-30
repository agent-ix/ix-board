// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_board::{
    agents::{Probe, WorkerState},
    lead::eval_sources,
};
use relay_work_wire::Binding;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::c1::WaitProof;
use super::lifecycle::Native;
use super::live_lane::{LaneObservation, Verdict};

/// Read-only projection of the existing Board, build and native lifecycle records.
#[derive(Debug, Deserialize)]
pub(crate) struct Snapshot {
    pub build_state: String,
    pub native_availability: String,
    pub wake_registered: bool,
    pub turn_after_stop: String,
    #[serde(default)]
    pub open_for_ms: Option<u64>,
    #[serde(default)]
    pub independent_duty: Option<bool>,
}

/// A wait is healthy only after the waiting turn has closed; missing native
/// collection or a missing wake registration cannot turn an open turn green.
pub(crate) fn evaluate(
    snapshot: &Snapshot,
    wait: Option<&WaitProof>,
    wake_verified: bool,
) -> Result<(), String> {
    if snapshot.turn_after_stop == "open" {
        let source = match snapshot.native_availability.as_str() {
            "collection_timeout" => "native lifecycle collection timed out",
            "available" => "native task remains open after the waiting Stop",
            other => {
                return Err(format!(
                    "native lifecycle is {other}; turn state is unknown"
                ));
            }
        };
        let duration = snapshot.open_for_ms.map_or_else(
            || "duration unavailable".to_owned(),
            |ms| format!("open for {ms} ms"),
        );
        let duty = if snapshot.independent_duty == Some(false) {
            "no independent duty"
        } else if snapshot.independent_duty == Some(true) {
            "independent work claim lacks Board/native source evidence"
        } else {
            "independent-duty evidence unavailable"
        };
        return Err(format!(
            "{source}; turn remained {duration} while build state was {} and wake_registered={}; {duty}",
            snapshot.build_state, snapshot.wake_registered
        ));
    }
    if snapshot.open_for_ms.is_none() || snapshot.independent_duty.is_none() {
        return Err("C5 has no measured open-turn interval or independent-duty observation".into());
    }
    if snapshot.turn_after_stop != "closed"
        || snapshot.native_availability != "available"
        || !snapshot.wake_registered
        || !matches!(
            snapshot.build_state.as_str(),
            "succeeded" | "failed" | "cancelled" | "timed_out"
        )
        || wait.is_none()
        || !wake_verified
        || !wait.is_some_and(|proof| {
            proof
                .finished_at_ms
                .is_some_and(|finished| proof.completed_at_ms < finished)
        })
    {
        return Err(
            "C5 needs the same verified C1 wait, exact build terminal and authenticated C2 wake"
                .into(),
        );
    }
    Ok(())
}

pub(crate) fn evaluate_live(
    sample: &LaneObservation,
    before: Value,
    after: Value,
    events: Result<Value, String>,
) -> Verdict {
    evaluate_live_with_native(sample, before, after, events, |binding, start| {
        let files = eval_sources::role_files(binding).ok()?;
        Native::read_file(&files.parent, &binding.session, start).ok()
    })
}

fn evaluate_live_with_native(
    sample: &LaneObservation,
    before: Value,
    after: Value,
    events: Result<Value, String>,
    read_native: impl FnOnce(&Binding, i64) -> Option<Native>,
) -> Verdict {
    let board = match &sample.board {
        Ok(board) if board["native_complete"] == true && board["status"] != "UNKNOWN" => board,
        Ok(board) => {
            return Verdict::Fail(format!(
                "current Board duty evidence unavailable: {}",
                board["gaps"]
            ));
        }
        Err(reason) => return Verdict::Fail(reason.clone()),
    };
    if sample.work.paused.is_some() {
        return Verdict::Skip("lane has a current operator or session pause".into());
    }
    let probe = match &sample.native {
        Ok(probe) => probe,
        Err(reason) => return Verdict::Fail(reason.clone()),
    };
    let turn = match turn_interval(probe, &sample.work.binding) {
        Ok(turn) => turn,
        Err(reason) => return Verdict::Fail(reason.into()),
    };
    let builds = running_builds(&before, &after, &sample.work.binding, probe);
    let build = match builds {
        Ok(build) => build,
        Err(reason) => return Verdict::Fail(reason.into()),
    };
    let Some(build) = build else {
        return Verdict::Skip(
            "no continuously running lane-owned build overlapped the observed native turn".into(),
        );
    };
    let Some(assigned) = board["assigned"].as_array() else {
        return Verdict::Fail("Board assignment inventory is unavailable".into());
    };
    if !assigned.iter().any(|ticket| ticket == build.ticket) {
        return Verdict::Fail(format!(
            "running lane-owned build is for foreign ticket {}",
            build.ticket
        ));
    }
    let any_independent = board["candidates"].as_array().is_some_and(|candidates| {
        candidates
            .iter()
            .any(|candidate| candidate["ticket"] != build.ticket)
    }) || board["next"]
        .as_str()
        .is_some_and(|ticket| ticket != build.ticket);
    let precise_native = turn.completed_at_ms.and_then(|_| {
        read_native(
            &sample.work.binding,
            i64::try_from(turn.started_at_ms).ok()?,
        )
    });
    let timing = precise_native
        .as_ref()
        .and_then(|native| ExactTiming::read(native, &turn, after["observed_at_ms"].as_u64()?));
    let (started_ms, until_ms) = timing.map_or(
        (
            turn.started_at_ms,
            turn.completed_at_ms.unwrap_or(turn.observed_at_ms),
        ),
        |exact| (exact.start, exact.end),
    );
    let Some(open_for_ms) = until_ms.checked_sub(started_ms.max(build.running_at_ms)) else {
        return Verdict::Skip(
            "current native turn and running build do not have an observed open interval".into(),
        );
    };
    if open_for_ms == 0 {
        return Verdict::Skip(
            "native clock resolution does not establish a positive open-turn interval".into(),
        );
    }
    let detail = format!(
        "ticket={} request={} turn={} open_for_ms={open_for_ms} independent_duty={any_independent}",
        build.ticket, build.request, turn.id
    );
    if any_independent {
        return Verdict::Skip(format!("Board shows a separate duty; {detail}"));
    }
    if turn.completed_at_ms.is_none() {
        return if events.as_ref().is_ok_and(|events| {
            observed_open_wait(events, board, &sample.work.binding, &turn, &build)
        }) {
            Verdict::Fail(format!(
                "native turn remains open after declaring a verified build wait; {detail}"
            ))
        } else {
            Verdict::Skip(format!(
                "native turn overlaps a build with no verified evidence it is holding on the build; {detail}"
            ))
        };
    }
    let events = match events {
        Ok(events) => events,
        Err(reason) => return Verdict::Fail(reason),
    };
    if accepted_live_wait(&events, board, &sample.work.binding, &turn, &build, timing) {
        return Verdict::Pass(format!(
            "native turn closed on a verified waiting Stop while the build remained running; {detail}"
        ));
    }
    Verdict::Skip(format!(
        "completed native turn has no uniquely attributable accepted waiting Stop; boundary-second receipts need finer native timing; {detail}"
    ))
}

struct Turn<'a> {
    id: &'a str,
    started_at_ms: u64,
    completed_at_ms: Option<u64>,
    observed_at_ms: u64,
    assistant: Option<&'a str>,
}

#[derive(Clone, Copy)]
struct ExactTiming<'a> {
    start: u64,
    final_at: u64,
    end: u64,
    assistant: &'a str,
}

impl<'a> ExactTiming<'a> {
    fn read(native: &'a Native, turn: &Turn<'_>, status_after_ms: u64) -> Option<Self> {
        let exact = native.completed_root_turn(turn.id)?;
        let timing = Self {
            start: u64::try_from(exact.start_ms).ok()?,
            final_at: u64::try_from(exact.final_ms).ok()?,
            end: u64::try_from(exact.end_ms).ok()?,
            assistant: exact.assistant,
        };
        (timing.start / 1000 == turn.started_at_ms / 1000
            && timing.end / 1000 == turn.completed_at_ms? / 1000
            && timing.end <= status_after_ms)
            .then_some(timing)
    }
}

fn turn_interval<'a>(probe: &'a Probe, binding: &Binding) -> Result<Turn<'a>, &'static str> {
    let files = probe
        .sessions
        .get(&binding.session)
        .ok_or("native session was not found")?;
    let native = &files.parent_lifecycle;
    if !files.transcript_availability.complete
        || !files.transcript_availability.reasons.is_empty()
        || !native.issues.is_empty()
        || !matches!(&native.identity, Some((id, None)) if id.0 == binding.session)
    {
        return Err("native parent lifecycle is incomplete or unbound");
    }
    let id = native
        .generation
        .as_deref()
        .ok_or("native turn ID is unavailable")?;
    let started_at_ms = native
        .execution_started_at
        .and_then(|at| at.checked_mul(1000))
        .ok_or("native task_started is unavailable")?;
    let observed_at_ms = probe
        .finished_at
        .checked_mul(1000)
        .filter(|at| {
            *at >= started_at_ms && probe.started_at > 0 && probe.started_at <= probe.finished_at
        })
        .ok_or("native turn observation time is invalid")?;
    let completed_at_ms = match native.state {
        WorkerState::Completed => Some(
            native
                .execution_ended_at
                .and_then(|at| at.checked_mul(1000))
                .filter(|at| (started_at_ms..=observed_at_ms).contains(at))
                .ok_or("native task_complete is unavailable")?,
        ),
        WorkerState::Running | WorkerState::Waiting if native.execution_ended_at.is_none() => None,
        _ => return Err("latest native turn was stopped or has conflicting lifecycle records"),
    };
    Ok(Turn {
        id,
        started_at_ms,
        completed_at_ms,
        observed_at_ms,
        assistant: native.assistant.as_deref(),
    })
}

fn observed_open_wait(
    events: &Value,
    board: &Value,
    binding: &Binding,
    turn: &Turn<'_>,
    build: &Build<'_>,
) -> bool {
    let Some(assistant) = turn.assistant else {
        return false;
    };
    let digest = format!("{:x}", Sha256::digest(build.request.as_bytes()));
    let job = &digest[..16];
    assistant
        .lines()
        .filter_map(|line| line.strip_prefix("HALT "))
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .any(|halt| {
            halt["state"] == "waiting"
                && halt["ticket"] == build.ticket
                && halt["job"] == job
                && halt["wake"].as_str().is_some_and(|wake| !wake.is_empty())
                && events["program"] == board["program"]
                && events["observations"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|row| {
                        let data = &row["data"];
                        let wake = &data["codex_wake"];
                        row["lane"] == binding.address
                            && data["outcome"] == "WAIT_REGISTERED"
                            && data["scope_set_at_ms"] == board["scope_set_at_ms"]
                            && data["next"] == build.ticket
                            && wake["wake"] == halt["wake"]
                            && wake["job"] == job
                            && wake["attempt_sha256"] == digest
                            && serde_json::from_value::<Binding>(wake["recipient"].clone())
                                .ok()
                                .as_ref()
                                == Some(binding)
                    })
        })
}

#[derive(PartialEq, Eq)]
struct Build<'a> {
    request: &'a str,
    ticket: &'a str,
    running_at_ms: u64,
}

fn running_builds<'a>(
    before: &'a Value,
    after: &'a Value,
    binding: &Binding,
    probe: &Probe,
) -> Result<Option<Build<'a>>, &'static str> {
    let before_ms = before["observed_at_ms"]
        .as_u64()
        .ok_or("host build observation time is missing")?;
    let after_ms = after["observed_at_ms"]
        .as_u64()
        .ok_or("host build observation time is missing")?;
    if before_ms > probe.started_at.saturating_mul(1000).saturating_add(999)
        || after_ms < probe.finished_at.saturating_mul(1000)
        || before_ms >= after_ms
        || after_ms - before_ms > 60_000
        || [before, after].iter().any(|report| {
            !report["host"]
                .as_str()
                .is_some_and(|host| host.eq_ignore_ascii_case(&binding.machine))
        })
    {
        return Err("independent host build observations do not bracket the native sample");
    }
    let read = |value: &'a Value, at| -> Result<Vec<Build<'a>>, &'static str> {
        value["requests"]
            .as_array()
            .ok_or("host build request inventory is absent")?
            .iter()
            .filter(|row| row["owner"] == binding.address && row["lifecycle_state"] == "running")
            .map(|row| {
                if row["suspect"] != false {
                    return Err("lane-owned running build has missing or suspect host evidence");
                }
                Ok(Build {
                    request: row["request_id"]
                        .as_str()
                        .filter(|id| !id.is_empty())
                        .ok_or("host build request identity is absent")?,
                    ticket: row["ticket"]
                        .as_str()
                        .ok_or("host build ticket is absent")?,
                    running_at_ms: row["running_at_ms"]
                        .as_u64()
                        .filter(|start| (1..=at).contains(start))
                        .ok_or("host build start evidence is incomplete")?,
                })
            })
            .collect()
    };
    let previous = read(before, before_ms)?;
    let mut current = read(after, after_ms)?;
    if previous != current {
        return Err("lane-owned running build inventory changed during the sample");
    }
    if current.len() > 1 {
        return Err("more than one lane-owned running build makes this wait ambiguous");
    }
    Ok(current.pop())
}

fn accepted_live_wait(
    events: &Value,
    board: &Value,
    binding: &Binding,
    turn: &Turn<'_>,
    build: &Build<'_>,
    timing: Option<ExactTiming<'_>>,
) -> bool {
    let Some(end) = turn.completed_at_ms else {
        return false;
    };
    let Some(rows) = events["halt_declarations"].as_array() else {
        return false;
    };
    // Widen the search only for the second-precision projection so a competing
    // boundary decision cannot hide. Exact root evidence bounds this final Stop.
    let search = timing.map_or_else(
        || turn.started_at_ms.max(build.running_at_ms)..=end.saturating_add(999),
        |exact| exact.final_at.max(build.running_at_ms)..=exact.end,
    );
    let in_turn = |value: &Value| {
        value["observed_ms"]
            .as_u64()
            .is_some_and(|at| search.contains(&at))
    };
    let matching_scope = |value: &Value| {
        value["program"] == board["program"]
            && value["lane"] == binding.address
            && value["session"] == binding.session
            && value.get("child") == Some(&Value::Null)
            && in_turn(value)
    };
    let mut decisions = rows.iter().map(|row| &row["data"]).filter(|data| {
        matching_scope(data)
            && data["event"]["decision_point"] == "stop_legitimacy"
            && data["event"]["stage"] == "computed"
    });
    let Some(decision) = decisions.next() else {
        return false;
    };
    if decisions.next().is_some() {
        return false;
    }
    let event = &decision["event"];
    let facts = &event["facts"];
    if event["answer"] != "allow"
        || !decision["observed_ms"].as_u64().is_some_and(|at| {
            // Floor-second native boundaries cannot assign a same-second Board
            // decision to one of two adjacent turns.
            timing.map_or_else(
                || (turn.started_at_ms.saturating_add(1000)..end).contains(&at),
                |exact| (exact.final_at..exact.end).contains(&at),
            )
        })
        || facts["open_obligation"] != Value::Null
        || facts.get("open_obligation").is_none()
        || facts["decision_inputs"]["evidence_unavailable"] != false
        || facts["assignment"]["since_ms"] != board["scope_set_at_ms"]
        || !decision["attempt"]
            .as_str()
            .is_some_and(|attempt| !attempt.is_empty())
    {
        return false;
    }
    let digest = format!("{:x}", Sha256::digest(build.request.as_bytes()));
    let job = &digest[..16];
    let native_wake = timing.map(|exact| declared_wait(exact.assistant, build.ticket, job));
    facts["source_evidence"].as_array().is_some_and(|evidence| {
        evidence.iter().any(|item| {
            let source = &item["source_evidence"];
            let registry = &source["registry"];
            let codex = &registry["codex"];
            item["ticket"] == build.ticket
                && source["kind"] == "wake"
                && source["verified"] == true
                && source["job"]["id"] == job
                && source["job"]["live"] == true
                && registry["available"] == true
                && native_wake.as_ref().is_none_or(|wake| {
                    wake.as_deref()
                        .is_some_and(|wake| registry["requested_id"] == wake)
                })
                && codex["matches"] == true
                && codex["attempt_sha256"] == digest
                && codex["running_at_ms"] == build.running_at_ms
                && codex["scope_set_at_ms"] == board["scope_set_at_ms"]
                && serde_json::from_value::<Binding>(codex["recipient"].clone())
                    .ok()
                    .as_ref()
                    == Some(binding)
                && rows.iter().map(|row| &row["data"]).any(|data| {
                    let declaration = &data["event"]["declaration"];
                    matching_scope(data)
                        && data["attempt"] == decision["attempt"]
                        && data["event"]["outcome"] == "accepted"
                        && declaration["state"] == "waiting"
                        && declaration["ticket"] == build.ticket
                        && declaration["job"] == job
                        && declaration["wake"] == registry["requested_id"]
                })
        })
    })
}

fn declared_wait(assistant: &str, ticket: &str, job: &str) -> Option<String> {
    let declarations = assistant
        .lines()
        .filter_map(|line| line.strip_prefix("HALT "))
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let mut matching = declarations.iter().filter(|halt| halt["ticket"] == ticket);
    let halt = matching.next()?;
    if matching.next().is_some() || halt["state"] != "waiting" || halt["job"] != job {
        return None;
    }
    halt["wake"]
        .as_str()
        .filter(|wake| !wake.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_board::agents::{AgentId, Availability, Lifecycle, SessionFiles};
    use ix_trace_rs::trace;
    use serde_json::json;

    fn live_sample(state: WorkerState, end: Option<u64>) -> (LaneObservation, Value, Value) {
        let lane = "test:work:lead";
        let work = serde_json::from_value(json!({
            "version": 3, "observed_at_ms": 103000,
            "binding": {"machine":"test","pane":"w1:p1","session":"session","process_id":5,"kind":"codex","address":lane},
            "scope": null, "paused": null, "assignments": [],
        })).unwrap();
        let native = Probe {
            started_at: 101,
            finished_at: 102,
            sessions: [(
                "session".to_owned(),
                SessionFiles {
                    parent_lifecycle: Lifecycle {
                        state,
                        identity: Some((AgentId("session".into()), None)),
                        generation: Some("real-turn".into()),
                        execution_started_at: Some(100),
                        execution_ended_at: end,
                        ..Lifecycle::default()
                    },
                    transcript_availability: Availability::available(),
                    ..SessionFiles::default()
                },
            )]
            .into_iter()
            .collect(),
            ..Probe::default()
        };
        let board = json!({"program":"TEST","lane":lane,"scope_set_at_ms":80000,
            "status":"IN_FLIGHT","native_complete":true,"assigned":["SWM-TEST"]});
        let status = |at| {
            json!({"host":"test","observed_at_ms":at,"requests":[
                {"request_id":"request-exact","owner":lane,"ticket":"SWM-TEST",
                    "running_at_ms":100200,"lifecycle_state":"running","suspect":false}
            ]})
        };
        (
            LaneObservation {
                work,
                board: Ok(board),
                native: Ok(native),
            },
            status(100800),
            status(103000),
        )
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn live_open_turn_requires_owned_build_and_independent_duty_evidence() {
        let (mut sample, before, after) = live_sample(WorkerState::Running, None);
        let verdict = evaluate_live(&sample, before.clone(), after.clone(), Ok(json!({})));
        assert!(matches!(verdict, Verdict::Skip(reason) if reason.contains("open_for_ms=1800")));
        let digest = format!("{:x}", Sha256::digest(b"request-exact"));
        let job = &digest[..16];
        sample
            .native
            .as_mut()
            .unwrap()
            .sessions
            .get_mut("session")
            .unwrap()
            .parent_lifecycle
            .assistant = Some(format!(
            "HALT {}",
            json!({"state":"waiting","ticket":"SWM-TEST","job":job,"wake":"exact-wake"})
        ));
        let registered = json!({"program":"TEST","observations":[{"lane":"test:work:lead","data":{
            "outcome":"WAIT_REGISTERED","scope_set_at_ms":80000,"next":"SWM-TEST",
            "codex_wake":{"wake":"exact-wake","job":job,"attempt_sha256":digest,"recipient":sample.work.binding}
        }}]});
        assert!(
            matches!(evaluate_live(&sample, before.clone(), after.clone(), Ok(registered)),
            Verdict::Fail(reason) if reason.contains("declaring a verified build wait"))
        );
        let mut suspect = after.clone();
        suspect["requests"][0]["suspect"] = json!(true);
        assert!(matches!(
            evaluate_live(&sample, before.clone(), suspect, Ok(json!({}))),
            Verdict::Fail(reason) if reason.contains("suspect host evidence")
        ));
        sample.board.as_mut().unwrap()["candidates"] = json!([{"ticket":"SWM-OTHER"}]);
        assert!(matches!(
            evaluate_live(&sample, before.clone(), after, Ok(json!({}))),
            Verdict::Skip(_)
        ));
        let mut no_build = before.clone();
        no_build["requests"] = json!([]);
        assert!(matches!(
            evaluate_live(&sample, before, no_build, Ok(json!({}))),
            Verdict::Fail(_)
        ));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn live_closed_wait_requires_exact_native_stop_and_authoritative_obligation() {
        let (sample, before, after) = live_sample(WorkerState::Completed, Some(102));
        assert!(matches!(
            evaluate_live(&sample, before.clone(), after.clone(), Ok(json!({}))),
            Verdict::Skip(_)
        ));
        let digest = format!("{:x}", Sha256::digest(b"request-exact"));
        let base = json!({"program":"TEST","lane":"test:work:lead","session":"session",
            "attempt":"stop-attempt","child":null,"observed_ms":101900});
        let mut decision = base.clone();
        decision["event"] = json!({"decision_point":"stop_legitimacy","stage":"computed","answer":"allow","facts":{
            "assignment":{"since_ms":80000},"open_obligation":null,"decision_inputs":{"evidence_unavailable":false},
            "source_evidence":[{"ticket":"SWM-TEST","source_evidence":{"kind":"wake","verified":true,
                "job":{"id":&digest[..16],"live":true},"registry":{"available":true,"requested_id":"exact-wake",
                    "codex":{"matches":true,"attempt_sha256":digest,"running_at_ms":100200,"scope_set_at_ms":80000,
                        "recipient":sample.work.binding}}}}]}});
        let mut declared = base;
        declared["event"] = json!({"outcome":"accepted","declaration":{"ticket":"SWM-TEST","state":"waiting",
            "job":&digest[..16],"wake":"exact-wake"}});
        let mut events = json!({"halt_declarations":[{"data":decision},{"data":declared}]});
        assert!(matches!(
            evaluate_live(&sample, before.clone(), after.clone(), Ok(events.clone())),
            Verdict::Pass(_)
        ));
        let mut boundary = events.clone();
        boundary["halt_declarations"][0]["data"]["observed_ms"] = json!(102100);
        boundary["halt_declarations"][1]["data"]["observed_ms"] = json!(102100);
        assert!(matches!(
            evaluate_live(&sample, before.clone(), after.clone(), Ok(boundary.clone())),
            Verdict::Skip(reason) if reason.contains("boundary-second")
        ));
        let final_answer = format!(
            "HALT {}",
            json!({"state":"waiting","ticket":"SWM-TEST","job":&digest[..16],"wake":"exact-wake"})
        );
        let rollout = [
            json!({"ordinal":0,"timestamp":"1970-01-01T00:01:40.000Z","type":"session_meta","payload":{"id":"session"}}),
            json!({"ordinal":1,"timestamp":"1970-01-01T00:01:40.100Z","type":"event_msg","payload":{"type":"task_started","turn_id":"real-turn","root_turn_id":"real-turn"}}),
            json!({"ordinal":2,"timestamp":"1970-01-01T00:01:42.050Z","type":"event_msg","payload":{"type":"item_completed","thread_id":"session","turn_id":"real-turn","item":{"type":"AgentMessage","phase":"final_answer","content":[{"type":"Text","text":final_answer}]}}}),
            json!({"ordinal":3,"timestamp":"1970-01-01T00:01:42.200Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"real-turn","root_turn_id":"real-turn"}}),
        ];
        let read_native = |rows: &[Value], events| {
            let path = tempfile::NamedTempFile::new().unwrap();
            let lines: String = rows.iter().map(|row| format!("{row}\n")).collect();
            std::fs::write(path.path(), lines).unwrap();
            evaluate_live_with_native(
                &sample,
                before.clone(),
                after.clone(),
                Ok(events),
                |binding, start| {
                    Some(Native::read_file(path.path(), &binding.session, start).unwrap())
                },
            )
        };
        assert!(matches!(read_native(&rollout, boundary.clone()),
            Verdict::Pass(reason) if reason.contains("open_for_ms=2000")
        ));
        let mut foreign_completion = rollout.clone();
        foreign_completion[3]["payload"]["root_turn_id"] = json!("different-turn");
        assert!(matches!(
            read_native(&foreign_completion, boundary.clone()),
            Verdict::Skip(_)
        ));
        let mut late_stop = boundary;
        late_stop["halt_declarations"][0]["data"]["observed_ms"] = json!(102201);
        late_stop["halt_declarations"][1]["data"]["observed_ms"] = json!(102201);
        assert!(matches!(read_native(&rollout, late_stop), Verdict::Skip(_)));
        let mut competing = events["halt_declarations"][0].clone();
        competing["data"]["attempt"] = json!("different-stop-attempt");
        events["halt_declarations"]
            .as_array_mut()
            .unwrap()
            .push(competing);
        assert!(matches!(
            evaluate_live(&sample, before.clone(), after.clone(), Ok(events.clone())),
            Verdict::Skip(_)
        ));
        events["halt_declarations"].as_array_mut().unwrap().pop();
        events["halt_declarations"][0]["data"]["event"]["facts"]
            .as_object_mut()
            .unwrap()
            .remove("open_obligation");
        assert!(matches!(
            evaluate_live(&sample, before, after, Ok(events)),
            Verdict::Skip(_)
        ));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn recorded_swm1474_open_turn_failure_stays_red() {
        let snapshot = Snapshot {
            build_state: "succeeded".into(),
            native_availability: "collection_timeout".into(),
            wake_registered: false,
            turn_after_stop: "open".into(),
            open_for_ms: Some(6_420_000),
            independent_duty: Some(false),
        };
        let error = evaluate(&snapshot, None, false).unwrap_err();
        assert!(error.contains("collection timed out"));
        assert!(error.contains("6420000 ms"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn merged_real_failure_replay_keeps_timeout_and_open_turn_red() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../tests/fixtures/swm1474-real-failures.json"
        ))
        .unwrap();
        let record = &fixture["C5"];
        let snapshot = Snapshot {
            build_state: record["build_state"].as_str().unwrap().to_owned(),
            native_availability: record["native_availability"].as_str().unwrap().to_owned(),
            wake_registered: record["wake_registered"].as_bool().unwrap(),
            turn_after_stop: record["turn_after_stop"].as_str().unwrap().to_owned(),
            open_for_ms: None,
            independent_duty: Some(false),
        };
        let error = evaluate(&snapshot, None, false).unwrap_err();
        assert!(error.contains("native lifecycle collection timed out"));
        assert!(error.contains("duration unavailable"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn independent_ticket_claim_without_live_work_evidence_does_not_pass() {
        let snapshot = Snapshot {
            build_state: "running".into(),
            native_availability: "collection_timeout".into(),
            wake_registered: false,
            turn_after_stop: "open".into(),
            open_for_ms: Some(90_000),
            independent_duty: Some(true),
        };
        let error = evaluate(&snapshot, None, false).unwrap_err();
        assert!(error.contains("lacks Board/native source evidence"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn missing_or_conflicting_lifecycle_never_passes_as_a_closed_wait() {
        let snapshot = Snapshot {
            build_state: "succeeded".into(),
            native_availability: "collection_timeout".into(),
            wake_registered: false,
            turn_after_stop: "closed".into(),
            open_for_ms: None,
            independent_duty: Some(false),
        };
        assert!(evaluate(&snapshot, None, false).is_err());
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn closed_wait_requires_task_completion_before_the_exact_build_terminal() {
        let mut snapshot = Snapshot {
            build_state: "succeeded".into(),
            native_availability: "available".into(),
            wake_registered: true,
            turn_after_stop: "closed".into(),
            open_for_ms: None,
            independent_duty: None,
        };
        let proof = WaitProof {
            turn_id: "turn-test".into(),
            request_id: "request-test".into(),
            request_started_at_ms: 100,
            job: "job-test".into(),
            wake: "wake-test".into(),
            stop_attempt: "stop-test".into(),
            stop_at_ms: 101,
            completed_at_ms: 200,
            terminal_state: Some("succeeded".into()),
            delivered_at_ms: Some(250),
            finished_at_ms: Some(300),
        };
        let error = evaluate(&snapshot, Some(&proof), true).unwrap_err();
        assert!(error.contains("no measured open-turn interval"));
        snapshot.open_for_ms = Some(99);
        assert!(evaluate(&snapshot, Some(&proof), true).is_err());
        snapshot.independent_duty = Some(false);
        assert!(evaluate(&snapshot, Some(&proof), true).is_ok());
        let mut early_terminal = proof.clone();
        early_terminal.finished_at_ms = Some(199);
        assert!(evaluate(&snapshot, Some(&early_terminal), true).is_err());
    }
}
