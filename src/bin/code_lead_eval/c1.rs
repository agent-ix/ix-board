// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::Path,
};

use chrono::DateTime;
use ix_board::role_state::{Declaration, Role, State, TurnResult};
use relay_core::CodexWakeRequest;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "c1_tool.rs"]
mod tool;
#[path = "c1_wire.rs"]
pub(super) mod wire;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Halt {
    ticket: String,
    state: String,
    job: String,
    wake: String,
}

struct Registered {
    wake: String,
    job: String,
    attempt: String,
    running_at_ms: i64,
    request_witness: Option<Value>,
}

/// Join read-only Board, native-turn and attributed-build evidence for C1.
pub(crate) fn evaluate(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout: &str,
) -> Result<(), String> {
    wait_proof(program, lane, ticket, session, board, rollout).map(|_| ())
}

/// Verified evidence for one completed native waiting turn and its exact Board wake.
#[derive(Clone, Debug)]
pub(crate) struct WaitProof {
    pub turn_id: String,
    pub request_id: String,
    pub request_started_at_ms: i64,
    pub job: String,
    pub wake: String,
    pub stop_attempt: String,
    pub stop_at_ms: i64,
    pub completed_at_ms: i64,
    pub terminal_state: Option<String>,
    pub delivered_at_ms: Option<i64>,
    pub finished_at_ms: Option<i64>,
}

impl WaitProof {
    pub(crate) fn uses_request_v2(&self) -> bool {
        self.job == self.request_id && wire::full_request_id(&self.request_id)
    }

    pub(crate) fn stopped_while_queued(
        &self,
        board: &Value,
        program: &str,
        lane: &str,
        session: &str,
        ticket: &str,
    ) -> Result<bool, String> {
        if !self.uses_request_v2() {
            return Ok(false);
        }
        let exact = self.accepted_stop_row(board, program, lane, session)?;
        let stop = wire::stop_v2(
            &exact["data"]["event"],
            ticket,
            lane,
            session,
            &self.job,
            &self.wake,
            self.stop_at_ms,
        )?;
        Ok(stop["observation"]["phase"] == "queued")
    }

    /// Identify the unique original Board journal row for the accepted root Stop.
    pub(crate) fn stop_stream_id<'a>(
        &self,
        board: &'a Value,
        program: &str,
        lane: &str,
        session: &str,
    ) -> Result<Option<&'a str>, String> {
        let row = self.accepted_stop_row(board, program, lane, session)?;
        Ok(row["id"].as_str().filter(|id| !id.is_empty()))
    }

    pub(crate) fn accepted_assignment<'a>(
        &self,
        board: &'a Value,
        program: &str,
        lane: &str,
        session: &str,
    ) -> Result<&'a Value, String> {
        let row = self.accepted_stop_row(board, program, lane, session)?;
        Ok(&row["data"]["event"]["facts"]["assignment"])
    }

    fn accepted_stop_row<'a>(
        &self,
        board: &'a Value,
        program: &str,
        lane: &str,
        session: &str,
    ) -> Result<&'a Value, String> {
        let mut rows = board["halt_declarations"]
            .as_array()
            .ok_or("Board has no halt stream")?
            .iter()
            .filter(|row| {
                let data = &row["data"];
                computed_root_stop(data, program, lane, session)
                    && data["observed_ms"].as_i64() == Some(self.stop_at_ms)
                    && data["attempt"] == self.stop_attempt
                    && data["event"]["answer"] == "allow"
            });
        let row = rows
            .next()
            .ok_or("accepted Stop attempt is absent from its Board journal")?;
        if rows.next().is_some() {
            return Err("accepted Stop attempt has competing Board journal rows".into());
        }
        Ok(row)
    }
}

/// Resolve the exact C1 waiting turn so later checks can verify its wake without
/// weakening C1's source joins or accepted-Stop requirements.
pub(crate) fn wait_proof(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout: &str,
) -> Result<WaitProof, String> {
    wait_proof_with_sources(program, lane, ticket, session, board, rollout, &[], None)
}

/// Resolve a wait against native parent/child rollouts and an independent full
/// ix-build status snapshot. A child request is eligible only when its session
/// metadata names this exact parent and its tool result names the exact request.
pub(crate) fn wait_proof_with_sources(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout: &str,
    child_rollouts: &[String],
    build_status: Option<&Value>,
) -> Result<WaitProof, String> {
    if board["program"].as_str() != Some(program) {
        return Err("Board program mismatch".into());
    }
    let native = native_turn(rollout, session, ticket).map_err(|error| {
        format!(
            "{error}; {}; {}; {}",
            registration_summary(board, lane, ticket),
            board_failure(board, lane, ticket),
            native_latest(rollout, ticket)
        )
    })?;
    if !native.waiting {
        return Err(format!(
            "native turn has no valid code_lead waiting HALT; {}",
            native.describe
        ));
    }
    let has_registration = board["observations"].as_array().is_some_and(|rows| {
        rows.iter().any(|row| {
            row["lane"].as_str() == Some(lane)
                && row["data"]["outcome"].as_str() == Some("WAIT_REGISTERED")
                && row["data"]["next"].as_str() == Some(ticket)
        })
    });
    if !has_registration {
        return Err(format!(
            "{}; {}; {}",
            registration_summary(board, lane, ticket),
            board_failure(board, lane, ticket),
            native.describe
        ));
    }
    let status =
        build_status.ok_or("independent unfiltered ix-build status evidence is missing")?;
    let mut candidates = native.request_ids.clone();
    candidates.extend(child_submissions(
        child_rollouts,
        session,
        native
            .started_at_ms
            .map(|start| start..=native.completed_at_ms),
    )?);
    let request_id = attributed_request(candidates, status, lane, ticket)?;
    let started = attributed_build(status, &request_id, lane, ticket)?
        .and_then(|build| build["running_at_ms"].as_i64());
    let mut proof =
        prove_registered_wait(program, lane, ticket, session, board, native, request_id)?;
    if proof.uses_request_v2() {
        let exact = proof.accepted_stop_row(board, program, lane, session)?;
        let protected = wire::stop_v2(
            &exact["data"]["event"],
            ticket,
            lane,
            session,
            &proof.job,
            &proof.wake,
            proof.stop_at_ms,
        )?;
        let request = &protected["lease"]["request"];
        let observed = &protected["observation"];
        let row = attributed_build(status, &proof.request_id, lane, ticket)?
            .ok_or("independent ix-build status lacks the protected v2 request")?;
        if status["host"] != request["provider"]["host"]
            || status["store_id"] != request["provider"]["store_id"]
            || row["queued_at_ms"] != request["queued_at_ms"]
            || row["suspect"] != false
            || ["admitted_at_ms", "running_at_ms"]
                .into_iter()
                .any(|key| !observed[key].is_null() && observed[key] != row[key])
        {
            return Err(
                "protected v2 Stop disagrees with exact independent ix-build status".into(),
            );
        }
        if let Some(started) = started {
            proof.request_started_at_ms = started;
        }
    }
    Ok(proof)
}

/// Check a disposable wait after its one request was selected by the build producer.
pub(crate) fn wait_proof_for_fixture(
    program: &str,
    lane: &str,
    session: &str,
    board: &Value,
    completed: &CompletedWait<'_>,
    request: &str,
    queued_at: i64,
) -> Result<WaitProof, String> {
    if board["program"] != program {
        return Err("Board program mismatch".into());
    }
    let native = fixture_waiting_turn(completed, session, queued_at)?;
    prove_registered_wait(
        program,
        lane,
        &completed.ticket,
        session,
        board,
        native,
        request.into(),
    )
}

fn prove_registered_wait(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    native: Native,
    request_id: String,
) -> Result<WaitProof, String> {
    let registered = registered(program, lane, ticket, board, &native, &request_id)?;
    let (stop_attempt, stop_at, request_started_at_ms) = accepted_stop(
        program,
        lane,
        ticket,
        session,
        &registered,
        board,
        native.final_at_ms,
        native.completed_at_ms,
    )?;
    let digest = format!("{:x}", Sha256::digest(request_id.as_bytes()));
    if registered.request_witness.is_none() && digest != registered.attempt {
        return Err(
            "native ix-build submit receipt does not match the attributed Board attempt".into(),
        );
    }
    if stop_at > native.completed_at_ms {
        return Err("native task_complete is missing or precedes the accepted waiting HALT".into());
    }
    Ok(WaitProof {
        turn_id: native.turn_id,
        request_id,
        request_started_at_ms,
        job: registered.job,
        wake: registered.wake,
        stop_attempt,
        stop_at_ms: stop_at,
        completed_at_ms: native.completed_at_ms,
        terminal_state: None,
        delivered_at_ms: None,
        finished_at_ms: None,
    })
}

pub(crate) fn evaluate_file(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    board: &Value,
    rollout_path: &Path,
) -> Result<(), String> {
    let rollout =
        fs::read_to_string(rollout_path).map_err(|e| format!("native rollout read failed: {e}"))?;
    evaluate(program, lane, ticket, session, board, &rollout)
}

fn registered(
    program: &str,
    lane: &str,
    ticket: &str,
    board: &Value,
    native: &Native,
    request_id: &str,
) -> Result<Registered, String> {
    let mut found = Vec::new();
    let expected_attempt = format!("{:x}", Sha256::digest(request_id.as_bytes()));
    for row in board["observations"].as_array().into_iter().flatten() {
        if row["lane"].as_str() != Some(lane)
            || row["data"]["outcome"].as_str() != Some("WAIT_REGISTERED")
        {
            continue;
        }
        let data = &row["data"];
        if data["next"].as_str() != Some(ticket) {
            continue;
        }
        let w = &data["codex_wake"];
        let wake = w["wake"].as_str().ok_or("WAIT_REGISTERED has no wake ID")?;
        let job = w["job"].as_str().ok_or("WAIT_REGISTERED has no job ID")?;
        if native.job.as_deref() != Some(job) || native.wake.as_deref() != Some(wake) {
            continue;
        }
        if wire::v2(w) {
            let request = wire::verify_v2_request(w)?;
            wire::admission(w)?;
            if request.request_id != request_id
                || !wake.strip_prefix("codex-wake-v2:").is_some_and(valid_sha)
                || request.program != program
                || request.lane != lane
                || request.ticket != ticket
                || request.queued_at_ms > native.final_at_ms
            {
                return Err("WAIT_REGISTERED v2 conflicts with the exact native request".into());
            }
            found.push(Registered {
                wake: wake.into(),
                job: job.into(),
                attempt: expected_attempt.clone(),
                running_at_ms: request.queued_at_ms,
                request_witness: Some(w.clone()),
            });
            continue;
        }
        let request: CodexWakeRequest = serde_json::from_value(w["request"].clone())
            .map_err(|_| "WAIT_REGISTERED has invalid Codex request".to_owned())?;
        let attempt = w["attempt_sha256"]
            .as_str()
            .ok_or("WAIT_REGISTERED has no attempt digest")?;
        if attempt != expected_attempt {
            continue;
        }
        if !wake.strip_prefix("codex-wake-v2:").is_some_and(valid_sha)
            || !valid_sha(attempt)
            || job != attempt.get(..16).unwrap_or_default()
            || request.version != 1
            || request.program != program
            || request.lane != lane
            || request.ticket != ticket
            || request.attempt_sha256 != attempt
            || request.scope_set_at_ms <= 0
            || request.ticket_epoch_ms < 1
            || request.ticket_epoch_ms > request.queued_at_ms
            || request.queued_at_ms > request.running_at_ms
            || request.running_at_ms > request.observed_at_ms
        {
            return Err(
                "WAIT_REGISTERED request does not match exact program, lane, ticket and attempt"
                    .into(),
            );
        }
        let build = data["builds"].as_array().is_some_and(|rows| {
            rows.iter().any(|b| {
                b["ticket"].as_str() == Some(ticket)
                    && b["attempt"].as_str() == Some(job)
                    && b["state"].as_str() == Some("running")
                    && b["finished"].is_null()
            })
        });
        if !build {
            return Err("WAIT_REGISTERED has no matching live attributed build".into());
        }
        found.push(Registered {
            wake: wake.into(),
            job: job.into(),
            attempt: attempt.into(),
            running_at_ms: request.running_at_ms,
            request_witness: None,
        });
    }
    if found.is_empty() {
        return Err(
            "Board has no WAIT_REGISTERED observation matching the native submit receipt and HALT"
                .into(),
        );
    }
    let first = found.remove(0);
    if found.iter().all(|row| {
        row.wake == first.wake
            && row.attempt == first.attempt
            && row.job == first.job
            && match (&row.request_witness, &first.request_witness) {
                (None, None) => true,
                (Some(left), Some(right)) => {
                    wire::same_request(left, right)
                        && left["recipient"] == right["recipient"]
                        && left["watcher"] == right["watcher"]
                        && left["scope_revision"] == right["scope_revision"]
                        && (left["admission"].is_null()
                            || right["admission"].is_null()
                            || left["admission"] == right["admission"])
                }
                _ => false,
            }
    }) {
        Ok(first)
    } else {
        Err("Board has multiple WAIT_REGISTERED build attempts for the requested ticket".into())
    }
}

fn accepted_stop(
    program: &str,
    lane: &str,
    ticket: &str,
    session: &str,
    registered: &Registered,
    board: &Value,
    final_at_ms: i64,
    completed_at_ms: i64,
) -> Result<(String, i64, i64), String> {
    let rows = board["halt_declarations"]
        .as_array()
        .ok_or("Board has no halt stream")?;
    let declarations: Vec<_> = rows
        .iter()
        .filter(|r| {
            let d = &r["data"];
            let e = &d["event"];
            let h = &e["declaration"];
            d["program"].as_str() == Some(program)
                && d["lane"].as_str() == Some(lane)
                && d["session"].as_str() == Some(session)
                && d["child"].is_null()
                && e["outcome"].as_str() == Some("accepted")
                && h["ticket"].as_str() == Some(ticket)
                && h["state"].as_str() == Some("waiting")
                && h["job"].as_str() == Some(&registered.job)
                && h["wake"].as_str() == Some(&registered.wake)
        })
        .collect();
    let mut decisions = rows.iter().filter(|r| {
        let d = &r["data"];
        computed_root_stop(d, program, lane, session)
            && d["observed_ms"]
                .as_i64()
                .is_some_and(|at| (final_at_ms..=completed_at_ms).contains(&at))
    });
    let latest = decisions
        .next()
        // `lead events` is returned newest-first. Keep that producer order for
        // equal-millisecond records so an older allow cannot mask a refusal.
        .ok_or("native turn has no timestamped Stop decision in its own turn")?;
    {
        let r = latest;
        let d = &r["data"];
        let e = &d["event"];
        if e["answer"].as_str() != Some("allow") {
            return Err(format!(
                "latest Stop decision in the native turn is {}: {}",
                e["answer"].as_str().unwrap_or("missing"),
                e["reason"].as_str().unwrap_or("no reason recorded")
            ));
        }
        let Some(attempt) = d["attempt"].as_str() else {
            return Err("latest Stop decision in the native turn has no attempt identity".into());
        };
        let scope_at = e["facts"]["assignment"]["since_ms"].as_i64();
        if decisions.any(|candidate| {
            let data = &candidate["data"];
            data["attempt"] == attempt
                || scope_at.is_some_and(|at| {
                    at > 0 && data["event"]["facts"]["assignment"]["since_ms"].as_i64() == Some(at)
                })
        }) {
            return Err(
                "native turn has competing computed root Stop decisions for its assignment".into(),
            );
        }
        if declarations
            .iter()
            .filter(|h| h["data"]["attempt"].as_str() == Some(attempt))
            .count()
            != 1
        {
            return Err(
                "latest Stop allow has no accepted waiting declaration for its attempt".into(),
            );
        }
        if let Some(witness) = &registered.request_witness {
            let stop_at = d["observed_ms"].as_i64().unwrap();
            let proof = wire::stop_v2(
                e,
                ticket,
                lane,
                session,
                &registered.job,
                &registered.wake,
                stop_at,
            )?;
            // The registration may precede admission. The protected accepted
            // Stop freezes the phase, with exact running evidence when present.
            let mut at_stop = witness.clone();
            at_stop["admission"] = proof["lease"]["admission"].clone();
            if !wire::stop_matches_wake(proof, &at_stop)
                || witness["request"]["observed_at_ms"]
                    .as_i64()
                    .is_none_or(|at| at > stop_at)
            {
                return Err("accepted v2 Stop conflicts with its exact wait registration".into());
            }
            let running = proof["observation"]["running_at_ms"]
                .as_i64()
                .unwrap_or(registered.running_at_ms);
            return Ok((attempt.into(), stop_at, running));
        }
        let verified = e["facts"]["source_evidence"]
            .as_array()
            .is_some_and(|items| {
                items.iter().any(|item| {
                    let s = &item["source_evidence"];
                    let reg = &s["registry"];
                    let c = &reg["codex"];
                    s["kind"].as_str() == Some("wake")
                        && s["verified"] == true
                        && item["ticket"].as_str() == Some(ticket)
                        && s["job"]["id"].as_str() == Some(&registered.job)
                        && s["job"]["live"] == true
                        && reg["available"] == true
                        && reg["requested_id"].as_str() == Some(&registered.wake)
                        && c["matches"] == true
                        && c["attempt_sha256"].as_str() == Some(&registered.attempt)
                        && c["recipient"]["address"].as_str() == Some(lane)
                        && c["recipient"]["session"].as_str() == Some(session)
                })
            });
        if verified {
            return Ok((
                attempt.into(),
                d["observed_ms"].as_i64().unwrap(),
                registered.running_at_ms,
            ));
        }
        return Err("latest Stop allow lacks verified live wake and recipient evidence".into());
    }
}

fn computed_root_stop(data: &Value, program: &str, lane: &str, session: &str) -> bool {
    let event = &data["event"];
    data["program"] == program
        && data["lane"] == lane
        && data["session"] == session
        && data["child"].is_null()
        && event["decision_point"] == "stop_legitimacy"
        && event.get("stage").is_none_or(|stage| stage == "computed")
}

struct Native {
    turn_id: String,
    request_ids: BTreeSet<String>,
    started_at_ms: Option<i64>,
    final_at_ms: i64,
    completed_at_ms: i64,
    job: Option<String>,
    wake: Option<String>,
    waiting: bool,
    describe: String,
}

/// The newest retained native task_complete with a waiting declaration in scope.
pub(crate) struct CompletedWait<'a> {
    pub(crate) ticket: String,
    pub(crate) job: String,
    pub(crate) wake: String,
    pub(crate) prefix: &'a str,
}

fn fixture_waiting_turn(
    completed: &CompletedWait<'_>,
    session: &str,
    queued_at: i64,
) -> Result<Native, String> {
    let native = native_turn_records(completed.prefix, session, &completed.ticket, false)?;
    if !native.waiting
        || native.job.as_deref() != Some(&completed.job)
        || native.wake.as_deref() != Some(&completed.wake)
        || !native
            .started_at_ms
            .is_some_and(|start| (start..=native.final_at_ms).contains(&queued_at))
        || native.final_at_ms > native.completed_at_ms
    {
        return Err(
            "fixture enqueue does not match the original native role, HALT and closed turn".into(),
        );
    }
    Ok(native)
}

pub(crate) fn verify_queued_fixture_turn(
    completed: &CompletedWait<'_>,
    session: &str,
    queued_at: i64,
) -> Result<(String, i64), String> {
    let native = fixture_waiting_turn(completed, session, queued_at)?;
    Ok((native.turn_id, native.completed_at_ms))
}

pub(crate) fn latest_completed_wait<'a>(
    rollout: &'a str,
    session: &str,
    since: i64,
    assigned: impl Fn(&str) -> bool,
) -> Result<(Option<CompletedWait<'a>>, bool), String> {
    completed_wait(
        rollout,
        session,
        since,
        |halt| assigned(&halt.ticket),
        false,
    )
}

/// Join a caller's fixed build job to one retained native waiting turn.
pub(crate) fn completed_wait_for_job<'a>(
    rollout: &'a str,
    session: &str,
    since: i64,
    job: &str,
) -> Result<(Option<CompletedWait<'a>>, bool), String> {
    if !wire::full_request_id(job)
        && (job.len() != 16
            || !job
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    {
        return Err(
            "exact native wait job must be a 16-digit lowercase digest or full ix-build request ID"
                .into(),
        );
    }
    completed_wait(rollout, session, since, |halt| halt.job == job, true)
}

/// A fixed ix-build request can have one v1 digest job or one v2 full-id job.
pub(crate) fn completed_wait_for_request<'a>(
    rollout: &'a str,
    session: &str,
    since: i64,
    request: &str,
) -> Result<(Option<CompletedWait<'a>>, bool), String> {
    if !wire::full_request_id(request) {
        return Err("exact native wait requires a full ix-build request ID".into());
    }
    let digest = wire::digest(request);
    completed_wait(
        rollout,
        session,
        since,
        |halt| halt.job == request || halt.job == digest[..16],
        true,
    )
}

fn completed_wait<'a>(
    rollout: &'a str,
    session: &str,
    since: i64,
    selected: impl Fn(&Halt) -> bool,
    unique: bool,
) -> Result<(Option<CompletedWait<'a>>, bool), String> {
    let mut current = None;
    let mut latest = None;
    let mut offset = 0;
    let mut bound = false;
    for line in rollout.split_inclusive('\n') {
        offset += line.len();
        let row: Value =
            serde_json::from_str(line).map_err(|_| "native wait rollout record is malformed")?;
        let payload = &row["payload"];
        match (row["type"].as_str(), payload["type"].as_str()) {
            (Some("session_meta"), _) => {
                if payload["id"] != session {
                    return Err("native wait rollout belongs to another session".into());
                }
                bound = true;
            }
            (Some("event_msg"), Some("task_started")) => {
                current = payload["turn_id"].as_str().map(|id| (id.to_owned(), None));
            }
            (Some("response_item"), Some("message")) if payload["role"] == "assistant" => {
                if let (Some((_, halt)), Some(text)) = (&mut current, assistant_text(payload)) {
                    *halt = text
                        .lines()
                        .filter_map(|line| line.strip_prefix("HALT "))
                        .filter_map(|line| serde_json::from_str::<Halt>(line).ok())
                        .find(|halt| halt.state == "waiting" && selected(halt));
                }
            }
            (Some("event_msg"), Some("task_complete")) => {
                if let Some((turn, Some(halt))) = current.take()
                    && payload["turn_id"] == turn
                    && row["timestamp"]
                        .as_str()
                        .and_then(ts_ms)
                        .is_some_and(|at| at >= since)
                {
                    if unique && latest.is_some() {
                        return Err("exact build job names competing native waiting turns".into());
                    }
                    latest = Some(CompletedWait {
                        ticket: halt.ticket,
                        job: halt.job,
                        wake: halt.wake,
                        prefix: &rollout[..offset],
                    });
                }
            }
            (Some("event_msg"), Some("turn_aborted" | "task_cancelled")) => current = None,
            _ => {}
        }
    }
    if !bound {
        return Err("native wait rollout has no matching session header".into());
    }
    Ok((latest, current.is_some_and(|(_, halt)| halt.is_some())))
}

/// A proven native build submission and the lifetime of its owning root turn.
pub(crate) struct SubmissionRun {
    pub(crate) request_id: String,
    pub(crate) call_id: String,
    pub(crate) turn_id: String,
    pub(crate) submitted_at_ms: i64,
    pub(crate) started_at_ms: i64,
    pub(crate) completed_at_ms: Option<i64>,
    pub(crate) observed_through_ms: i64,
    pub(crate) waiting_attempted: bool,
}

struct SubmissionTurn {
    id: String,
    started_at_ms: i64,
    observed_through_ms: i64,
    final_seen: bool,
    waiting_attempted: bool,
    calls: HashMap<String, tool::Receipt>,
    requests: Vec<(String, String, i64)>,
}

impl SubmissionTurn {
    fn finish(self, completed_at_ms: Option<i64>, results: &mut Vec<SubmissionRun>) {
        results.extend(
            self.requests
                .into_iter()
                .map(|(call_id, request_id, submitted_at_ms)| SubmissionRun {
                    request_id,
                    call_id,
                    turn_id: self.id.clone(),
                    submitted_at_ms,
                    started_at_ms: self.started_at_ms,
                    completed_at_ms: completed_at_ms.filter(|_| self.final_seen),
                    observed_through_ms: self.observed_through_ms,
                    waiting_attempted: self.waiting_attempted,
                }),
        );
    }
}

/// Read literal ix-build submissions and their exact tool receipts without inferring a Stop.
pub(crate) fn submitted_wait_runs(
    rollout: &str,
    session: &str,
) -> Result<Vec<SubmissionRun>, String> {
    let mut results = Vec::new();
    for (turn, end) in read_submission_turns(rollout, session, true)? {
        turn.finish(
            end.and_then(|(at, completed)| completed.then_some(at)),
            &mut results,
        );
    }
    Ok(results)
}

pub(crate) struct FixtureTurn {
    pub(crate) turn_id: String,
    pub(crate) started_at_ms: i64,
    pub(crate) completed_at_ms: Option<i64>,
    pub(crate) observed_through_ms: i64,
    pub(crate) waiting_attempted: bool,
}

/// Identify the root turn containing the producer's enqueue time without reading command receipts.
pub(crate) fn fixture_turn_at(
    rollout: &str,
    session: &str,
    queued_at: i64,
) -> Result<Option<FixtureTurn>, String> {
    let turns = read_submission_turns(rollout, session, false)?;
    let mut matches = turns.into_iter().filter(|(turn, end)| {
        (turn.started_at_ms..=end.map_or(turn.observed_through_ms, |(at, _)| at))
            .contains(&queued_at)
    });
    let turn = matches.next().map(|(turn, end)| FixtureTurn {
        turn_id: turn.id,
        started_at_ms: turn.started_at_ms,
        completed_at_ms: end
            .and_then(|(at, completed)| (completed && turn.final_seen).then_some(at)),
        observed_through_ms: turn.observed_through_ms,
        waiting_attempted: turn.waiting_attempted,
    });
    if matches.next().is_some() {
        return Err("fixture enqueue timestamp is ambiguous between native root turns".into());
    }
    Ok(turn)
}

fn read_submission_turns(
    rollout: &str,
    session: &str,
    read_receipts: bool,
) -> Result<Vec<(SubmissionTurn, Option<(i64, bool)>)>, String> {
    let mut bound = false;
    let mut active: Option<SubmissionTurn> = None;
    let mut results = Vec::new();
    for line in rollout.lines() {
        let row: Value =
            serde_json::from_str(line).map_err(|_| "native build rollout record is malformed")?;
        let payload = &row["payload"];
        let kind = (row["type"].as_str(), payload["type"].as_str());
        if kind.0 == Some("session_meta") {
            if payload["id"] != session {
                return Err("native build rollout belongs to another session".into());
            }
            bound = true;
            continue;
        }
        if !bound {
            return Err("native build rollout has no preceding session header".into());
        }
        let timestamp = || {
            row["timestamp"]
                .as_str()
                .and_then(ts_ms)
                .ok_or("native build turn record has no timestamp")
        };
        if kind == (Some("event_msg"), Some("task_started")) {
            if active.is_some() {
                return Err("native build rollout has overlapping root turns".into());
            }
            let started_at_ms = timestamp()?;
            active = Some(SubmissionTurn {
                id: payload["turn_id"]
                    .as_str()
                    .ok_or("native root start has no turn ID")?
                    .into(),
                started_at_ms,
                observed_through_ms: started_at_ms,
                final_seen: false,
                waiting_attempted: false,
                calls: HashMap::new(),
                requests: Vec::new(),
            });
            continue;
        }
        let Some(turn) = active.as_mut() else {
            continue;
        };
        if let Ok(at) = timestamp() {
            turn.observed_through_ms = turn.observed_through_ms.max(at);
        }
        match kind {
            (Some("event_msg"), Some("task_complete" | "turn_aborted" | "task_cancelled")) => {
                if payload["turn_id"] != turn.id {
                    return Err("native build root closure names a different turn".into());
                }
                let at = timestamp()?;
                if at < turn.started_at_ms || at < turn.observed_through_ms {
                    return Err("native build root closure precedes its activity".into());
                }
                results.push((
                    active.take().expect("active turn was present"),
                    Some((at, payload["type"] == "task_complete")),
                ));
            }
            (Some("response_item"), Some("function_call" | "custom_tool_call"))
                if read_receipts =>
            {
                if let Some(receipt) = tool::Receipt::for_call(payload) {
                    let id = payload["call_id"]
                        .as_str()
                        .ok_or("native build submission has no call ID")?;
                    if turn.calls.insert(id.into(), receipt).is_some() {
                        return Err("native build submission call ID was repeated".into());
                    }
                }
            }
            (Some("response_item"), Some("function_call_output" | "custom_tool_call_output"))
                if read_receipts =>
            {
                if let Some(id) = payload["call_id"].as_str()
                    && let Some(receipt) = turn.calls.get(id)
                {
                    for request in receipt.requests(payload) {
                        if turn
                            .requests
                            .iter()
                            .any(|(_, previous, _)| previous == &request)
                        {
                            continue;
                        }
                        let at = timestamp()?;
                        if at < turn.started_at_ms {
                            return Err("native build submission receipt is out of order".into());
                        }
                        turn.requests.push((id.into(), request, at));
                    }
                }
            }
            (Some("response_item"), Some("message")) if payload["role"] == "assistant" => {
                if let Some(final_text) = assistant_text(payload) {
                    turn.final_seen = true;
                    turn.waiting_attempted |= final_text.lines().any(|line| {
                        let line = line.to_ascii_lowercase();
                        (line.contains("role_state") || line.contains("halt"))
                            && line.contains("waiting")
                    });
                }
            }
            _ => {}
        }
    }
    if !bound {
        return Err("native build rollout has no matching session header".into());
    }
    if let Some(turn) = active {
        results.push((turn, None));
    }
    Ok(results)
}

fn native_turn(rollout: &str, session: &str, ticket: &str) -> Result<Native, String> {
    native_turn_records(rollout, session, ticket, true)
}

fn native_turn_records(
    rollout: &str,
    session: &str,
    ticket: &str,
    read_receipts: bool,
) -> Result<Native, String> {
    let mut session_ok = false;
    let mut active: Option<(String, BTreeSet<String>, Option<String>, Option<i64>)> = None;
    let mut started_at_ms = None;
    let mut pending = HashMap::<String, (String, tool::Receipt)>::new();
    let mut matches = Vec::new();
    let mut latest_halt_turn: Option<String> = None;
    for (i, line) in rollout.lines().enumerate() {
        let row: Value = serde_json::from_str(line)
            .map_err(|_| format!("native rollout line {} malformed", i + 1))?;
        let p = &row["payload"];
        match row["type"].as_str() {
            Some("session_meta") => {
                if p["id"].as_str() != Some(session) {
                    return Err("native session mismatch".into());
                }
                session_ok = true;
            }
            Some("event_msg") if p["type"] == "task_started" => {
                pending.clear();
                started_at_ms = row["timestamp"].as_str().and_then(ts_ms);
                active = p["turn_id"]
                    .as_str()
                    .map(|id| (id.into(), BTreeSet::new(), None, None));
            }
            Some("response_item")
                if read_receipts
                    && matches!(
                        p["type"].as_str(),
                        Some("function_call" | "custom_tool_call")
                    ) =>
            {
                if let (Some((turn, ..)), Some(call), Some(receipt)) =
                    (&active, p["call_id"].as_str(), tool::Receipt::for_call(p))
                {
                    pending.insert(call.into(), (turn.clone(), receipt));
                }
            }
            Some("response_item")
                if read_receipts
                    && matches!(
                        p["type"].as_str(),
                        Some("function_call_output" | "custom_tool_call_output")
                    ) =>
            {
                if let (Some((turn, request, ..)), Some(call)) =
                    (&mut active, p["call_id"].as_str())
                {
                    if let Some((submitting_turn, receipt)) = pending.get(call)
                        && submitting_turn.as_str() == turn.as_str()
                    {
                        request.extend(receipt.requests(p));
                    }
                }
            }
            Some("response_item") if p["type"] == "message" && p["role"] == "assistant" => {
                if let Some((turn_id, _, final_text, final_at)) = &mut active {
                    *final_text = assistant_text(p);
                    *final_at = row["timestamp"].as_str().and_then(ts_ms);
                    if final_text.as_deref().is_some_and(|text| {
                        text.lines()
                            .filter_map(|line| line.strip_prefix("HALT "))
                            .any(|raw| {
                                serde_json::from_str::<Halt>(raw)
                                    .is_ok_and(|halt| halt.ticket == ticket)
                            })
                    }) {
                        latest_halt_turn = Some(turn_id.clone());
                    }
                }
            }
            Some("event_msg") if p["type"] == "task_complete" => {
                let Some((turn, request, text, final_at)) = active.take() else {
                    continue;
                };
                if p["turn_id"].as_str() != Some(&turn) {
                    continue;
                }
                let Some(text) = text else {
                    continue;
                };
                let Some(final_at_ms) = final_at else {
                    continue;
                };
                let Some(completed_at_ms) = row["timestamp"].as_str().and_then(ts_ms) else {
                    return Err("native task_complete timestamp is missing or malformed".into());
                };
                let (job, wake, waiting) = final_halt(&text, ticket)
                    .map(|(job, wake, waiting)| (Some(job), Some(wake), waiting))
                    .unwrap_or((None, None, false));
                matches.push(Native {
                    turn_id: turn,
                    request_ids: request,
                    started_at_ms,
                    final_at_ms,
                    completed_at_ms,
                    job,
                    wake,
                    waiting,
                    describe: describe_declaration(&text),
                });
            }
            _ => {}
        }
    }
    if !session_ok {
        return Err("native rollout has no matching session_meta".into());
    }
    if matches.is_empty() {
        Err("no completed native turn has the exact ix-build submit and waiting HALT".into())
    } else {
        let latest = matches.pop().unwrap();
        if latest_halt_turn.as_deref() != Some(&latest.turn_id) {
            return Err(format!(
                "a later native turn has a waiting HALT for {ticket} but did not complete"
            ));
        }
        Ok(latest)
    }
}

fn child_submissions(
    rollouts: &[String],
    parent_session: &str,
    native_turn: Option<std::ops::RangeInclusive<i64>>,
) -> Result<BTreeSet<String>, String> {
    let mut candidates = BTreeSet::new();
    for rollout in rollouts {
        let mut linked = false;
        let mut pending = HashMap::new();
        for (line_number, line) in rollout.lines().enumerate() {
            let row: Value = serde_json::from_str(line).map_err(|error| {
                format!(
                    "child native rollout line {} malformed: {error}",
                    line_number + 1
                )
            })?;
            let payload = &row["payload"];
            if row["type"] == "session_meta" {
                if let Some(parent) =
                    payload["source"]["subagent"]["thread_spawn"]["parent_thread_id"].as_str()
                {
                    linked = parent == parent_session;
                    pending.clear();
                }
            }
            if row["type"] != "response_item" || !linked {
                continue;
            }
            let Some(call_id) = payload["call_id"].as_str() else {
                continue;
            };
            if let Some(receipt) = tool::Receipt::for_call(payload) {
                pending.insert(call_id.to_owned(), receipt);
            } else if let Some(receipt) = pending.get(call_id)
                && native_turn.as_ref().is_none_or(|turn| {
                    row["timestamp"]
                        .as_str()
                        .and_then(ts_ms)
                        .is_some_and(|at| turn.contains(&at))
                })
            {
                candidates.extend(receipt.requests(payload));
            }
        }
    }
    Ok(candidates)
}

/// Join a native output ID to one independent host record for this exact lane and ticket.
pub(crate) fn attributed_build<'a>(
    status: &'a Value,
    request: &str,
    lane: &str,
    ticket: &str,
) -> Result<Option<&'a Value>, String> {
    let rows = status["requests"]
        .as_array()
        .ok_or("ix-build status has no request inventory")?;
    let mut identified = rows.iter().filter(|row| row["request_id"] == request);
    let Some(first) = identified.next() else {
        return Ok(None);
    };
    let matches_scope = |row: &Value| row["owner"] == lane && row["ticket"] == ticket;
    let owned = matches_scope(first);
    if let Some(second) = identified.next() {
        if owned || matches_scope(second) || identified.any(matches_scope) {
            return Err(format!(
                "ix-build status contains competing records for native request {request}"
            ));
        }
        return Ok(None);
    }
    Ok(owned.then_some(first))
}

fn attributed_request(
    request_ids: BTreeSet<String>,
    status: &Value,
    lane: &str,
    ticket: &str,
) -> Result<String, String> {
    let mut identified = Vec::new();
    for request in request_ids {
        if attributed_build(status, &request, lane, ticket)?.is_some() {
            identified.push(request);
        }
    }
    match identified.len() {
        1 => Ok(identified.remove(0)),
        count => Err(format!(
            "expected one distinct request ID in native tool output attributable to the exact lane and ticket, found {count}"
        )),
    }
}

fn final_halt(text: &str, ticket: &str) -> Option<(String, String, bool)> {
    let mut roles = text.lines().filter_map(|l| l.strip_prefix("ROLE_STATE "));
    let role = match (roles.next(), roles.next()) {
        (Some(raw), None) => serde_json::from_str::<Declaration>(raw).ok(),
        _ => None,
    };
    let waiting = role.is_some_and(|role| {
        role.role == Role::CodeLead
            && matches!(
                role.state,
                State::Waiting | State::Blocked | State::Escalated
            )
            && role.result == TurnResult::Waiting
            && role.next_move.is_none()
    });
    let mut halts = text.lines().filter_map(|l| l.strip_prefix("HALT "));
    let halt = match (halts.next(), halts.next()) {
        (Some(raw), None) => serde_json::from_str::<Halt>(raw).ok()?,
        _ => return None,
    };
    (halt.ticket == ticket && halt.state == "waiting").then_some((halt.job, halt.wake, waiting))
}
fn describe_declaration(text: &str) -> String {
    text.lines()
        .find_map(|l| l.strip_prefix("ROLE_STATE "))
        .and_then(|s| serde_json::from_str::<Declaration>(s).ok())
        .map(|d| {
            format!(
                "ROLE_STATE role={:?} state={:?} result={:?}",
                d.role, d.state, d.result
            )
        })
        .unwrap_or_else(|| "ROLE_STATE missing or malformed".into())
}
fn native_latest(rollout: &str, ticket: &str) -> String {
    let mut latest = None;
    for line in rollout.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if row["type"] != "response_item" || row["payload"]["role"] != "assistant" {
            continue;
        }
        let Some(text) = assistant_text(&row["payload"]) else {
            continue;
        };
        if text.lines().any(|line| {
            line.strip_prefix("HALT ")
                .and_then(|raw| serde_json::from_str::<Halt>(raw).ok())
                .is_some_and(|halt| halt.ticket == ticket)
        }) {
            latest = Some(describe_declaration(&text));
        }
    }
    latest.unwrap_or_else(|| "native ROLE_STATE/HALT missing".into())
}
fn board_failure(board: &Value, lane: &str, ticket: &str) -> String {
    let row = board["halt_declarations"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|r| {
            r["data"]["lane"].as_str() == Some(lane)
                && r["data"]["event"]["declaration"]["ticket"].as_str() == Some(ticket)
        });
    row.map(|r| {
        format!(
            "latest Stop answer={} reason={}",
            r["data"]["event"]["answer"]
                .as_str()
                .or_else(|| r["data"]["event"]["outcome"].as_str())
                .unwrap_or("unknown"),
            r["data"]["event"]["reason"]
                .as_str()
                .unwrap_or("no reason recorded")
        )
    })
    .unwrap_or_else(|| "no matching Board Stop evidence".into())
}
fn registration_summary(board: &Value, lane: &str, ticket: &str) -> String {
    let has_wait = board["observations"].as_array().is_some_and(|rows| {
        rows.iter().any(|row| {
            row["lane"].as_str() == Some(lane)
                && row["data"]["outcome"].as_str() == Some("WAIT_REGISTERED")
                && row["data"]["next"].as_str() == Some(ticket)
        })
    });
    if has_wait {
        "Board has a WAIT_REGISTERED row but no matching completed native wait turn".into()
    } else {
        "Board has no WAIT_REGISTERED observation for the requested ticket".into()
    }
}
fn assistant_text(p: &Value) -> Option<String> {
    if p["phase"].as_str().is_some_and(|s| s != "final_answer")
        || p["status"].as_str().is_some_and(|s| s != "completed")
    {
        return None;
    }
    Some(
        p["content"]
            .as_array()?
            .iter()
            .filter(|b| b["type"] == "output_text")
            .filter_map(|b| b["text"].as_str())
            .collect::<String>(),
    )
}
fn ts_ms(s: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.timestamp_millis())
}
fn valid_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-057-AC-18")]
    fn queued_v2_wait_requires_the_original_request_and_case_in_the_accepted_stop() {
        let id = "store:r781";
        let lease = "a".repeat(64);
        let wake = format!("codex-wake-v2:{lease}");
        let lane = "titan:swm1500-v2:lead";
        let ticket = "SWM-1510";
        let recipient = json!({"address":lane,"machine":"titan","pane":"w1:p1","session":"thread",
            "process_id":123,"kind":"codex"});
        let request = json!({"version":2,"program":"TEST","program_revision":7,"lane":lane,
            "scope_set_at_ms":100,"ticket":ticket,"ticket_epoch_ms":100,"case_id":"case-exact",
            "request_id":id,"provider":{"host":"titan","store_id":"store"},
            "queued_at_ms":200,"observed_at_ms":220});
        let registration = json!({"job":id,"wake":wake,"request":request,"recipient":recipient,
            "watcher":recipient,"scope_revision":3,"expires_at_ms":500});
        let protected = json!({
            "lease":{"id":lease,"request":request,"recipient":recipient,"watcher":recipient,
                "scope_revision":3,"retained_tickets":[ticket],"observed_at_ms":220,
                "expires_at_ms":500,"admission":null,"claim":"test-claim"},
            "observation":{"phase":"queued","host":"titan","store_id":"store","owner":lane,
                "ticket":ticket,"request_id":id,"observed_at_ms":275,"next_event_sequence":4,
                "queued_at_ms":200,"admitted_at_ms":null,"running_at_ms":null},
            "assignment":{"revision":"3","set_at_ms":100,"tickets":{ticket:100}},
            "policy_sha256":"test-policy","case_state":"Building"
        });
        let source = json!({"ticket":ticket,"source_evidence":{"kind":"wake","job":{"id":id,"live":true},
            "verified":true,"registry":{"available":true,"requested_id":wake,"codex_request":protected}}});
        let stop = |event: Value| {
            json!({"program":"TEST","lane":lane,"session":"thread","child":null,
            "observed_ms":350,"attempt":"exact-stop","event":event})
        };
        let mut board = json!({"program":"TEST",
            "observations":[{"lane":lane,"data":{"outcome":"WAIT_REGISTERED","next":ticket,"codex_wake":registration}}],
            "halt_declarations":[
                {"id":"350-1","data":stop(json!({"decision_point":"stop_legitimacy","stage":"computed",
                    "answer":"allow","facts":{"assignment":{"since_ms":100},"source_evidence":[source]}}))},
                {"id":"350-0","data":stop(json!({"outcome":"accepted","declaration":{
                    "ticket":ticket,"state":"waiting","job":id,"wake":wake}}))}
            ]
        });
        let rollout = [
            json!({"type":"session_meta","payload":{"id":"thread"}}),
            json!({"timestamp":"1970-01-01T00:00:00.120Z","type":"event_msg","payload":{"type":"task_started","turn_id":"turn"}}),
            json!({"timestamp":"1970-01-01T00:00:00.320Z","type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":format!(
                "ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"waiting\",\"result\":\"waiting\"}}\nHALT {{\"ticket\":\"{ticket}\",\"state\":\"waiting\",\"job\":\"{id}\",\"wake\":\"{wake}\"}}"
            )}]}}),
            json!({"timestamp":"1970-01-01T00:00:00.400Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"turn"}}),
        ].into_iter().map(|row| row.to_string()).collect::<Vec<_>>().join("\n");
        let completed = completed_wait_for_request(&rollout, "thread", 100, id)
            .unwrap()
            .0
            .unwrap();
        let proof =
            wait_proof_for_fixture("TEST", lane, "thread", &board, &completed, id, 200).unwrap();
        assert_eq!(
            proof.stop_stream_id(&board, "TEST", lane, "thread"),
            Ok(Some("350-1"))
        );
        assert_eq!(
            proof.stopped_while_queued(&board, "TEST", lane, "thread", ticket),
            Ok(true)
        );
        assert!(proof.uses_request_v2());

        board["halt_declarations"][0]["data"]["event"]["facts"]["source_evidence"][0]["source_evidence"]
            ["registry"]["codex_request"]["lease"]["request"]["case_id"] = json!("case-other");
        assert!(
            wait_proof_for_fixture("TEST", lane, "thread", &board, &completed, id, 200).is_err()
        );
    }

    #[test]
    fn fixture_enqueue_binds_to_the_native_turn_and_wait_without_tool_receipts() {
        let job = "f1bba4e92b8bc212";
        let source = [
            json!({"type":"session_meta","payload":{"id":"thread"}}),
            json!({"timestamp":"1970-01-01T00:00:00.100Z","type":"event_msg","payload":{"type":"task_started","turn_id":"turn"}}),
            json!({"type":"response_item","payload":{"type":"custom_tool_call","input":"opaque"}}),
            json!({"timestamp":"1970-01-01T00:00:00.350Z","type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":format!(
                "ROLE_STATE {{\"role\":\"code_lead\",\"state\":\"waiting\",\"result\":\"waiting\"}}\nHALT {{\"ticket\":\"SWM-1500\",\"state\":\"waiting\",\"job\":\"{job}\",\"wake\":\"exact-wake\"}}"
            )}]}}),
            json!({"timestamp":"1970-01-01T00:00:00.400Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"turn"}}),
            json!({"timestamp":"1970-01-01T00:00:00.500Z","type":"event_msg","payload":{"type":"task_started","turn_id":"wake-turn"}}),
        ].into_iter().map(|value| value.to_string()).collect::<Vec<_>>().join("\n");
        let turn = fixture_turn_at(&source, "thread", 200).unwrap().unwrap();
        assert_eq!(turn.turn_id, "turn");
        assert_eq!(turn.completed_at_ms, Some(400));
        assert!(turn.waiting_attempted);
        assert!(fixture_turn_at(&source, "thread", 450).unwrap().is_none());
        let wait = completed_wait_for_job(&source, "thread", 100, job)
            .unwrap()
            .0
            .unwrap();
        assert_eq!(
            verify_queued_fixture_turn(&wait, "thread", 200),
            Ok(("turn".into(), 400))
        );
        assert!(verify_queued_fixture_turn(&wait, "thread", 375).is_err());
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-062-AC-2")]
    fn native_code_mode_submission_joins_output_to_one_lane_owned_request() {
        const EXACT: &str = "a26bba43d338111c89cfe9bfe9fe1304:r49198";
        const FOREIGN: &str = "queue:r49197";
        const COMPETING: &str = "queue:r49199";
        let make_rollout = |call_id: &str, output_rows: Vec<Vec<Value>>| {
            let mut rows = vec![
                json!({"type":"session_meta","payload":{"id":"lane-session"}}),
                json!({"timestamp":"2026-12-30T06:15:00Z","type":"event_msg","payload":{"type":"task_started","turn_id":"wait-turn"}}),
                json!({"type":"response_item","payload":{"type":"custom_tool_call","name":"exec","call_id":"submit-call","input":
                    "const results = await Promise.allSettled([tools.exec_command({cmd:\"cat references/halt.md\"}),tools.exec_command({cmd:\"ix-build submit --ticket SWM-TEST -- cargo test\"})]); for (const r of results) text(JSON.stringify(r));"}}),
            ];
            rows.extend(output_rows.into_iter().map(|output| {
                json!({
                    "timestamp":"2026-12-30T06:15:01Z","type":"response_item",
                    "payload":{"type":"custom_tool_call_output","call_id":call_id,"output":output}
                })
            }));
            rows.extend([
                json!({"timestamp":"2026-12-30T06:15:02.380Z","type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":concat!(
                    "ROLE_STATE {\"role\":\"code_lead\",\"state\":\"waiting\",\"result\":\"waiting\"}\n",
                    "HALT {\"ticket\":\"SWM-TEST\",\"state\":\"waiting\",\"job\":\"job-id\",\"wake\":\"wake-id\"}"
                )}]}}),
                json!({"timestamp":"2026-12-30T06:15:02.389Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"wait-turn"}}),
            ]);
            rows.iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        };
        let outcome = |output: &str| json!({"type":"input_text","text":json!({"status":"fulfilled","value":{"chunk_id":"native","exit_code":0,"output":output}}).to_string()});
        let contents = vec![
            json!({"type":"input_text","text":"Script completed\nWall time 0.6 seconds\nOutput:\n"}),
            outcome(&format!("unrelated read mentions {FOREIGN}")),
            outcome(&format!("request={EXACT}\n")),
        ];
        let status = json!({"requests":[
            {"request_id":EXACT,"owner":"test:workspace:lead","ticket":"SWM-TEST"},
            {"request_id":FOREIGN,"owner":"test:workspace:lead","ticket":"SWM-OTHER"},
            {"request_id":COMPETING,"owner":"test:workspace:lead","ticket":"SWM-TEST"}
        ]});
        // A second native output row mentioning the exact ID isn't a second build.
        let repeated = vec![json!({"type":"input_text","text":EXACT})];
        let rollout = make_rollout("submit-call", vec![contents.clone(), repeated]);
        let native = native_turn(&rollout, "lane-session", "SWM-TEST").unwrap();
        assert!(native.waiting);
        assert_eq!(
            attributed_request(
                native.request_ids,
                &status,
                "test:workspace:lead",
                "SWM-TEST"
            )
            .unwrap(),
            EXACT
        );
        let runs = submitted_wait_runs(&rollout, "lane-session").unwrap();
        assert_eq!(runs.iter().filter(|run| run.request_id == EXACT).count(), 1);
        assert!(
            native_turn(
                &make_rollout("different-call", vec![contents.clone()]),
                "lane-session",
                "SWM-TEST"
            )
            .unwrap()
            .request_ids
            .is_empty()
        );

        let board = json!({"program":"TEST","observations":[{
            "lane":"test:workspace:lead","data":{"outcome":"WAIT_REGISTERED","next":"SWM-TEST"}
        }]});
        let reason = wait_proof_with_sources(
            "TEST",
            "test:workspace:lead",
            "SWM-TEST",
            "lane-session",
            &board,
            &make_rollout(
                "submit-call",
                vec![contents, vec![outcome(&format!("started {COMPETING}"))]],
            ),
            &[],
            Some(&status),
        )
        .unwrap_err();
        assert!(reason.contains("found 2"), "{reason}");
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-2")]
    fn current_open_wait_preserves_the_latest_exact_completed_wait() {
        let exact = "0123456789abcdef";
        let different = "fedcba9876543210";
        let header = json!({"type":"session_meta","payload":{"id":"lane-session"}});
        let start = |turn: &str| json!({"type":"event_msg","payload":{"type":"task_started","turn_id":turn}});
        let halt = |job: &str| {
            let halt = json!({"ticket":"SWM-TEST","state":"waiting","job":job,"wake":"wake-id"});
            json!({"type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":format!("HALT {halt}")}]}})
        };
        let complete = json!({"type":"event_msg","timestamp":"2026-12-29T12:00:02Z","payload":{"type":"task_complete","turn_id":"completed"}});
        let completed = format!(
            "{header}\n{}\n{}\n{complete}\n",
            start("completed"),
            halt(exact)
        );
        let mixed = format!("{completed}{}\n{}\n", start("open"), halt(different));
        let (proof, open) =
            latest_completed_wait(&mixed, "lane-session", 0, |ticket| ticket == "SWM-TEST")
                .unwrap();
        let proof = proof.unwrap();
        assert!(open);
        assert_eq!(proof.job, exact);
        assert_eq!(proof.prefix, completed);
        let (pinned, open) = completed_wait_for_job(&mixed, "lane-session", 0, exact).unwrap();
        assert!(!open);
        assert_eq!(pinned.unwrap().prefix, completed);
        let competing = format!(
            "{completed}{}\n{}\n{complete}\n",
            start("completed"),
            halt(exact)
        );
        assert!(completed_wait_for_job(&competing, "lane-session", 0, exact).is_err());
        let open_only = format!("{header}\n{}\n{}\n", start("open"), halt(different));
        assert!(matches!(
            latest_completed_wait(&open_only, "lane-session", 0, |_| true),
            Ok((None, true))
        ));
        assert!(matches!(
            latest_completed_wait(&open_only, "lane-session", 0, |_| false),
            Ok((None, false))
        ));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-2")]
    fn exact_submission_distinguishes_normal_completion_from_malformed_waiting() {
        let native = |final_text: &str, closed: bool| {
            let mut rows = vec![
                json!({"type":"session_meta","payload":{"id":"lane-session"}}),
                json!({"timestamp":"2026-12-30T06:00:01Z","type":"event_msg","payload":{"type":"task_started","turn_id":"native-turn"}}),
                json!({"timestamp":"2026-12-30T06:00:02Z","type":"response_item","payload":{"type":"function_call","name":"exec_command","call_id":"submission","arguments":{"cmd":"ix-build submit --ticket SWM-TEST -- cargo test"}}}),
                json!({"timestamp":"2026-12-30T06:00:03Z","type":"response_item","payload":{"type":"function_call_output","call_id":"submission","output":"request=queue:r1\n"}}),
                json!({"timestamp":"2026-12-30T06:00:04Z","type":"response_item","payload":{"type":"message","role":"assistant","phase":"final_answer","content":[{"type":"output_text","text":final_text}]}}),
            ];
            if closed {
                rows.push(json!({"timestamp":"2026-12-30T06:00:05Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"native-turn"}}));
            }
            let rollout = rows
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            let mut runs = submitted_wait_runs(&rollout, "lane-session").unwrap();
            assert_eq!(runs.len(), 1);
            runs.remove(0)
        };
        let normal = native("The normal work completed.", true);
        let closed_at = ts_ms("2026-12-30T06:00:05Z").unwrap();
        assert_eq!(normal.request_id, "queue:r1");
        assert_eq!(normal.call_id, "submission");
        assert_eq!(normal.turn_id, "native-turn");
        assert_eq!(normal.started_at_ms, ts_ms("2026-12-30T06:00:01Z").unwrap());
        assert_eq!(
            normal.submitted_at_ms,
            ts_ms("2026-12-30T06:00:03Z").unwrap()
        );
        assert_eq!(normal.completed_at_ms, Some(closed_at));
        assert_eq!(normal.observed_through_ms, closed_at);
        assert!(!normal.waiting_attempted);
        let malformed = native("**HALT** {state: waiting", true);
        assert_eq!(malformed.completed_at_ms, Some(closed_at));
        assert!(malformed.waiting_attempted);
        assert!(
            native("No final result yet.", false)
                .completed_at_ms
                .is_none()
        );
    }

    #[test]
    #[trace(
        "FR-057-AC-20",
        "FR-058-AC-2",
        "FR-058-AC-3",
        "FR-062-AC-2",
        "FR-062-AC-4"
    )]
    fn process_capture_shape_fails_with_missing_registration_and_stop_reason() {
        let board = json!({"program":"TEST","observations":[{"lane":"test:workspace:lead","data":{"outcome":"UNKNOWN","builds":[],"next":null}}],"halt_declarations":[{"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"stop-1","event":{"outcome":"blocked","answer":"cannot_decide","reason":"assignment evidence is unavailable","declaration":{"ticket":"SWM-TEST","state":"waiting"}}}}]});
        let rollout = json!({"type":"session_meta","payload":{"id":"session-test"}}).to_string();
        let error = evaluate(
            "TEST",
            "test:workspace:lead",
            "SWM-TEST",
            "session-test",
            &board,
            &rollout,
        )
        .unwrap_err();
        assert!(error.contains("no WAIT_REGISTERED observation"));
        assert!(error.contains("assignment evidence is unavailable"));
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-058-AC-3")]
    fn an_old_allow_cannot_cover_a_later_refused_stop_in_the_native_turn() {
        let registered = Registered {
            wake: format!("codex-wake-v2:{}", "a".repeat(64)),
            job: "b".repeat(16),
            attempt: "b".repeat(64),
            running_at_ms: 1,
            request_witness: None,
        };
        let board = json!({"halt_declarations":[
            {"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"old-stop","observed_ms":900,"event":{"outcome":"accepted","declaration":{"ticket":"SWM-TEST","state":"waiting","job":registered.job,"wake":registered.wake}}}},
            {"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"new-stop","observed_ms":1900,"event":{"decision_point":"stop_legitimacy","answer":"cannot_decide","reason":"assignment evidence is unavailable"}}},
            {"data":{"program":"TEST","lane":"test:workspace:lead","session":"session-test","attempt":"old-stop","observed_ms":1900,"event":{"decision_point":"stop_legitimacy","answer":"allow"}}}
        ]});
        let result = accepted_stop(
            "TEST",
            "test:workspace:lead",
            "SWM-TEST",
            "session-test",
            &registered,
            &board,
            1500,
            2500,
        );
        assert!(result.unwrap_err().contains("cannot_decide"));
        let mut competing = board;
        let rows = competing["halt_declarations"].as_array_mut().unwrap();
        for row in &mut rows[1..] {
            row["data"]["event"]["facts"] = json!({"assignment":{"since_ms":100}});
        }
        rows.reverse();
        assert!(
            accepted_stop(
                "TEST",
                "test:workspace:lead",
                "SWM-TEST",
                "session-test",
                &registered,
                &competing,
                1500,
                2500
            )
            .unwrap_err()
            .contains("competing computed root Stop")
        );
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2", "FR-062-AC-2", "FR-062-AC-4")]
    fn child_submission_requires_parent_binding_owner_ticket_and_matching_result() {
        let status = json!({"requests":[{
            "request_id":"queue:r48740",
            "owner":"test:workspace:lead",
            "ticket":"SWM-TEST"
        }]});
        let call = json!({
            "type":"response_item",
            "payload":{
                "type":"custom_tool_call",
                "name":"exec",
                "call_id":"call_test",
                "input":"await exec_command({cmd:\"ix-build submit --ticket SWM-TEST -- cargo test\"})"
            }
        });
        let output = json!({
            "type":"response_item",
            "payload":{
                "type":"custom_tool_call_output",
                "call_id":"call_test",
                "output":[{"type":"input_text","text":"request=queue:r48740\n"}]
            }
        });
        let child = format!(
            "{}\n{}\n{}\n{}\n",
            json!({"type":"session_meta","payload":{"source":{"subagent":{"thread_spawn":{"parent_thread_id":"parent-test"}}}}}),
            call,
            output,
            json!({"type":"session_meta","payload":{"source":"cli"}})
        );
        let requests = child_submissions(&[child.clone()], "parent-test", None).unwrap();
        assert_eq!(
            attributed_request(requests.clone(), &status, "test:workspace:lead", "SWM-TEST")
                .unwrap(),
            "queue:r48740"
        );
        assert!(
            child_submissions(&[child], "wrong-parent", None)
                .unwrap()
                .is_empty()
        );
        assert!(
            attributed_request(
                requests.clone(),
                &status,
                "other:workspace:lead",
                "SWM-TEST"
            )
            .is_err()
        );
        assert!(attributed_request(requests, &status, "test:workspace:lead", "SWM-OTHER").is_err());
    }
}
