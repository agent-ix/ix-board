// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Native and recorded assignment evidence for the live C1–C3 checks.

use std::{fs, path::Path};

use ix_board::lead::eval_sources::{self, RoleFiles};
use relay_work_wire::{Binding, LaneScope, ScopeRefKind, Snapshot};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{
    super::{
        c1::{self, CompletedWait},
        c2::{self, RegistrationPhase},
        live_lane,
    },
    journal,
};

pub(super) struct Observation {
    pub(super) work: Snapshot,
    pub(super) files: RoleFiles,
    pub(super) parent: String,
}

impl Observation {
    pub(super) fn read(program: &str, lane: &str) -> Result<Self, String> {
        let work = eval_sources::assignment(program, lane)?;
        if work.paused.is_some() {
            return Err("current verified lane has an active pause".into());
        }
        let files = eval_sources::role_files(&work.binding)?;
        verify_role(&files, program, lane)?;
        let parent = live_lane::rollout_window(&files.parent, live_lane::PARENT_WINDOW)?;
        let result = Self {
            work,
            files,
            parent,
        };
        result.verify_current(program, lane)?;
        Ok(result)
    }

    pub(super) fn verify_current(&self, program: &str, lane: &str) -> Result<(), String> {
        let after = eval_sources::assignment(program, lane)?;
        if after.binding != self.work.binding
            || after.scope != self.work.scope
            || after.paused.is_some()
        {
            return Err(
                "native lane assignment, pause or incarnation changed during wait verification"
                    .into(),
            );
        }
        Ok(())
    }
}

fn verify_role(files: &RoleFiles, program: &str, lane: &str) -> Result<(), String> {
    let path = files.home.join(".codex-role-lane.json");
    let meta = fs::symlink_metadata(&path).map_err(|_| "native role manifest is unavailable")?;
    if !meta.is_file() || meta.len() > 4096 {
        return Err("native role manifest is not a bounded regular file".into());
    }
    let bytes = fs::read(path).map_err(|_| "native role manifest is unreadable")?;
    let role: Value =
        serde_json::from_slice(&bytes).map_err(|_| "native role manifest is malformed")?;
    if role["program"] != program
        || role["lane"] != lane
        || role["role"] != "code_lead"
        || role["socket"].as_str().map(Path::new) != Some(files.socket.as_path())
        || !role["hooks"]
            .as_array()
            .is_some_and(|hooks| hooks.iter().any(|hook| hook == "board_stop"))
    {
        return Err(
            "native role manifest does not grant Board Stop in the exact program and lane".into(),
        );
    }
    Ok(())
}

pub(super) fn assigned(scope: &LaneScope, ticket: &str) -> bool {
    scope.set_at_ms > 0
        && scope
            .refs
            .iter()
            .filter(|reference| reference.kind == ScopeRefKind::Ticket && reference.id == ticket)
            .count()
            == 1
}

pub(super) fn request_digest(request: &str) -> Result<String, String> {
    if request.is_empty()
        || request.len() > 128
        || !request
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b":_-".contains(&byte))
    {
        return Err("frozen ix-build request ID is malformed".into());
    }
    Ok(format!("{:x}", Sha256::digest(request.as_bytes())))
}

pub(super) struct Anchor {
    pub(super) wake: Value,
    pub(super) offset: usize,
}

pub(super) fn accepted_anchor(
    watcher: &str,
    program: &str,
    binding: &Binding,
    scope_at: i64,
    wait: &CompletedWait<'_>,
    expected_digest: Option<&str>,
) -> Result<Anchor, String> {
    let recipient =
        serde_json::to_value(binding).map_err(|_| "verified native recipient cannot be encoded")?;
    let mut anchor: Option<Value> = None;
    let mut registration = None;
    let mut offset = 0;
    for line in watcher.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        if line.trim().is_empty() || line.trim_start().starts_with("ix-board:") {
            continue;
        }
        let frame: Value = serde_json::from_str(line)
            .map_err(|_| "retained enforcing watcher has a malformed frame")?;
        if frame["program"] != program || frame["complete"] != true {
            continue;
        }
        let mut matches = frame["recovery"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| {
                row["lane"] == binding.address
                    && row["ticket"] == wait.ticket
                    && row["codex_wake"]["job"] == wait.job
                    && row["codex_wake"]["wake"] == wait.wake
            });
        let Some(row) = matches.next() else { continue };
        if matches.next().is_some() {
            return Err("watcher frame has competing rows for the exact waiting turn".into());
        }
        let wake = &row["codex_wake"];
        let request = &wake["request"];
        let digest = wake["attempt_sha256"]
            .as_str()
            .ok_or("watcher wait has no full attempt digest")?;
        let queued = request["queued_at_ms"]
            .as_i64()
            .ok_or("watcher wait has no queue time")?;
        if wake["recipient"] != recipient
            || digest.len() != 64
            || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            || digest.get(..16) != Some(wait.job.as_str())
            || expected_digest.is_some_and(|expected| digest != expected)
            || request["attempt_sha256"] != digest
            || request["program"] != program
            || request["lane"] != binding.address
            || request["ticket"] != wait.ticket
            || request["scope_set_at_ms"] != scope_at
            || !request["program_revision"]
                .as_u64()
                .is_some_and(|revision| revision > 0)
            || !request["ticket_epoch_ms"]
                .as_i64()
                .is_some_and(|epoch| (1..=scope_at).contains(&epoch))
            || queued < scope_at
            || !request["running_at_ms"]
                .as_i64()
                .is_some_and(|running| queued <= running)
        {
            return Err(
                "watcher wait conflicts with the exact request or native assignment".into(),
            );
        }
        if row["outcome"] == "WAIT_REGISTERED" {
            registration.get_or_insert(start);
        }
        if !matches!(row["outcome"].as_str(), Some("WAIT_REGISTERED" | "QUEUED"))
            || wake["accepted_stop"].is_null()
        {
            continue;
        }
        if let Some(earlier) = &anchor {
            if earlier["accepted_stop"] != wake["accepted_stop"]
                || earlier["attempt_sha256"] != digest
                || ![
                    "ticket_epoch_ms",
                    "program_revision",
                    "running_at_ms",
                    "queued_at_ms",
                ]
                .into_iter()
                .all(|field| earlier["request"][field] == request[field])
            {
                return Err(
                    "watcher retainment has conflicting original Stop or assignment evidence"
                        .into(),
                );
            }
        } else {
            anchor = Some(wake.clone());
        }
    }
    Ok(Anchor {
        wake: anchor.ok_or("watcher retained no accepted Stop for the exact waiting turn")?,
        offset: registration.ok_or("watcher retained no matching native wait registration")?,
    })
}

pub(super) fn queued_anchor(
    watcher: &str,
    program: &str,
    binding: &Binding,
    scope_at: i64,
    completed: &CompletedWait<'_>,
    digest: &str,
    queued: i64,
    closed: i64,
) -> Result<Anchor, String> {
    let recipient =
        serde_json::to_value(binding).map_err(|_| "verified native recipient cannot be encoded")?;
    let mut found: Option<Anchor> = None;
    let mut offset = 0;
    for line in watcher.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        if line.trim().is_empty() || line.trim_start().starts_with("ix-board:") {
            continue;
        }
        let frame: Value =
            serde_json::from_str(line).map_err(|_| "malformed enforcing watcher frame")?;
        if frame["program"] != program || frame["complete"] != true {
            continue;
        }
        let mut rows = frame["recovery"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| {
                row["lane"] == binding.address
                    && row["ticket"] == completed.ticket
                    && row["outcome"] == "WAIT_REGISTERED"
                    && row["codex_wake"]["attempt_sha256"] == digest
            });
        let Some(row) = rows.next() else { continue };
        if rows.next().is_some() {
            return Err("competing watcher registrations for the exact queued request".into());
        }
        let wake = &row["codex_wake"];
        let request = &wake["request"];
        let stop = &wake["accepted_stop"];
        if !request["running_at_ms"].is_null() || stop.is_null() {
            continue;
        }
        let stop_at = stop["observed_at_ms"]
            .as_i64()
            .filter(|at| (queued..=closed).contains(at))
            .ok_or("watcher accepted Stop is outside the exact queued native turn")?;
        if wake["recipient"] != recipient
            || wake["job"] != completed.job
            || wake["wake"] != completed.wake
            || !completed
                .wake
                .strip_prefix("codex-wake-v2:")
                .is_some_and(|lease| {
                    lease.len() == 64 && lease.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            || request["attempt_sha256"] != digest
            || request["program"] != program
            || request["lane"] != binding.address
            || request["ticket"] != completed.ticket
            || request["scope_set_at_ms"] != scope_at
            || request["queued_at_ms"] != queued
            || !request["program_revision"]
                .as_u64()
                .is_some_and(|revision| revision > 0)
            || !request["ticket_epoch_ms"]
                .as_i64()
                .is_some_and(|epoch| (1..=scope_at).contains(&epoch))
            || !wake["expires_at_ms"]
                .as_i64()
                .is_some_and(|expires| expires > stop_at)
            || stop["stream_id"].as_str().is_none_or(str::is_empty)
            || !wake["completion"].is_null()
        {
            return Err(
                "enforcing watcher queued registration conflicts with the exact native assignment"
                    .into(),
            );
        }
        if let Some(previous) = &found {
            if previous.wake["accepted_stop"] != *stop {
                return Err(
                    "watcher retained different accepted Stops for the queued request".into(),
                );
            }
        } else {
            found = Some(Anchor {
                wake: wake.clone(),
                offset: start,
            });
        }
    }
    found.ok_or_else(|| {
        "no watcher registration and accepted Stop for this exact queued request".into()
    })
}

pub(super) fn request_from_status<'a>(
    status: &'a Value,
    lane: &str,
    ticket: &str,
    expected_request: Option<&str>,
    wake: &Value,
) -> Result<&'a Value, String> {
    let digest = wake["attempt_sha256"]
        .as_str()
        .ok_or("wait registration has no attempt digest")?;
    let mut builds = status["requests"]
        .as_array()
        .ok_or("host status has no build requests")?
        .iter()
        .filter(|row| {
            row["request_id"].as_str().is_some_and(|id| {
                expected_request.is_none_or(|expected| id == expected)
                    && request_digest(id).is_ok_and(|actual| actual == digest)
            })
        });
    let build = builds
        .next()
        .ok_or("host status has no exact frozen build request")?;
    if builds.next().is_some() {
        return Err("host status has competing rows for the exact frozen build request".into());
    }
    let queued = wake["request"]["queued_at_ms"]
        .as_i64()
        .filter(|time| *time > 0);
    let running = wake["request"]["running_at_ms"].as_i64();
    if build["owner"] != lane
        || build["ticket"] != ticket
        || build["suspect"] != false
        || !queued
            .zip(running)
            .is_some_and(|(queued, running)| queued <= running)
        || build["queued_at_ms"].as_i64() != queued
        || build["running_at_ms"].as_i64() != running
    {
        return Err(
            "frozen ix-build request disagrees with the watcher ownership or timestamps".into(),
        );
    }
    Ok(build)
}

pub(super) fn verify_terminal_build(
    build: &Value,
    wake: &Value,
    wait_closed_at_ms: i64,
    phase: RegistrationPhase,
) -> Result<i64, String> {
    let request = &wake["request"];
    let completion = &wake["completion"];
    let finished = completion["finished_at_ms"]
        .as_i64()
        .filter(|time| *time > wait_closed_at_ms)
        .ok_or("terminal build did not finish after the native wait closed")?;
    if build["queued_at_ms"] != request["queued_at_ms"]
        || !build["running_at_ms"].as_i64().is_some_and(|running| {
            running <= finished && c2::registration_start_matches(request, running, phase)
        })
        || build["finished_at_ms"].as_i64() != Some(finished)
        || build["lifecycle_state"] != completion["terminal_state"]
    {
        return Err(
            "ix-build and watcher terminal evidence disagree for the frozen request".into(),
        );
    }
    Ok(finished)
}

pub(super) fn terminal_in_submission_turn(
    observation: &Observation,
    program: &str,
    lane: &str,
    request: &str,
) -> Result<Option<String>, String> {
    let scope = observation
        .work
        .scope
        .as_ref()
        .ok_or("verified lane scope is unavailable")?;
    let [reference] = scope.refs.as_slice() else {
        return Ok(None);
    };
    if !program.starts_with("AIDLC_SW1500_")
        || !lane
            .split(':')
            .nth(1)
            .is_some_and(|workspace| workspace.starts_with("swm1500-"))
        || reference.kind != ScopeRefKind::Ticket
        || reference.id != "SWM-1500"
    {
        return Ok(None);
    }
    let status = live_lane::build_status()?;
    let Some(build) = c1::attributed_build(&status, request, lane, &reference.id)? else {
        return Ok(None);
    };
    let Some(terminal) = build["lifecycle_state"]
        .as_str()
        .filter(|state| matches!(*state, "succeeded" | "failed"))
    else {
        return Ok(None);
    };
    let Some((queued, running, finished)) = build["queued_at_ms"]
        .as_i64()
        .zip(build["running_at_ms"].as_i64())
        .zip(build["finished_at_ms"].as_i64())
        .map(|((queued, running), finished)| (queued, running, finished))
    else {
        return Err(
            "terminal ix-build request has no exact queue, running or completion time".into(),
        );
    };
    let runs = c1::submitted_wait_runs(&observation.parent, &observation.work.binding.session)?;
    let mut matching = runs.iter().filter(|run| {
        run.request_id == request && (run.started_at_ms..=run.submitted_at_ms).contains(&queued)
    });
    let Some(run) = matching.next() else {
        return Ok(None);
    };
    if matching.next().is_some() {
        return Err("native transcript contains competing turns for the frozen request".into());
    }
    for other in runs
        .iter()
        .filter(|other| other.turn_id == run.turn_id && other.request_id != request)
    {
        if c1::attributed_build(&status, &other.request_id, lane, &reference.id)?.is_some() {
            return Err(
                "native submission turn contains competing exact-ticket request IDs".into(),
            );
        }
    }
    if run.waiting_attempted {
        return Err(
            "original native build turn attempted a waiting declaration without an accepted wait"
                .into(),
        );
    }
    let observed = run.completed_at_ms.unwrap_or(run.observed_through_ms);
    if build["owner"] != lane
        || build["ticket"] != reference.id
        || build["suspect"] != false
        || scope.set_at_ms > run.started_at_ms
        || run.started_at_ms > queued
        || queued > run.submitted_at_ms
        || run.submitted_at_ms > observed
        || queued > running
        || running > finished
        || finished > observed
    {
        return Ok(None);
    }
    journal::verify_no_wait_stop(
        program,
        &observation.work.binding,
        run.started_at_ms..=observed,
    )?;
    Ok(Some(format!(
        "request={request} terminal={terminal} finished_at_ms={finished} before any accepted wait in native thread={} turn={} tool_call={}",
        observation.work.binding.session, run.turn_id, run.call_id
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn request_lookup_rejects_missing_duplicate_or_unrelated_records() {
        let request = "build-store:r123";
        let lane = "titan:workspace:lead";
        let ticket = "SWM-1500";
        let wake = json!({
            "attempt_sha256": request_digest(request).unwrap(),
            "request": {"queued_at_ms": 30, "running_at_ms": 40}
        });
        let row = json!({
            "request_id": request, "owner": lane, "ticket": ticket, "suspect": false,
            "queued_at_ms": 30, "running_at_ms": 40
        });
        let status = json!({"requests": [row]});
        assert!(request_from_status(&status, lane, ticket, Some(request), &wake).is_ok());
        assert!(
            request_from_status(&status, lane, ticket, Some("build-store:r124"), &wake).is_err()
        );
        let duplicate = json!({"requests": [row, row]});
        assert!(request_from_status(&duplicate, lane, ticket, Some(request), &wake).is_err());
        let mut wrong_time = status;
        wrong_time["requests"][0]["running_at_ms"] = json!(41);
        assert!(request_from_status(&wrong_time, lane, ticket, Some(request), &wake).is_err());
        wrong_time["requests"][0]["running_at_ms"] = json!(40);
        wrong_time["requests"][0]["queued_at_ms"] = json!(31);
        assert!(request_from_status(&wrong_time, lane, ticket, Some(request), &wake).is_err());
        wrong_time["requests"][0]["queued_at_ms"] = json!(30);
        wrong_time["requests"][0]["suspect"] = json!(true);
        assert!(request_from_status(&wrong_time, lane, ticket, Some(request), &wake).is_err());
    }

    #[test]
    fn historical_and_named_wakes_require_the_same_terminal_build_after_stop() {
        let wake = json!({
            "request":{"queued_at_ms":30,"running_at_ms":40},
            "completion":{"finished_at_ms":90,"terminal_state":"failed"}
        });
        let observed = json!({
            "queued_at_ms":30,"running_at_ms":40,"finished_at_ms":90,"lifecycle_state":"failed"
        });
        assert_eq!(
            verify_terminal_build(&observed, &wake, 70, RegistrationPhase::Running),
            Ok(90)
        );
        assert_eq!(
            verify_terminal_build(&observed, &wake, 90, RegistrationPhase::Running),
            Err("terminal build did not finish after the native wait closed".into())
        );
        for (field, conflicting) in [
            ("queued_at_ms", json!(31)),
            ("running_at_ms", json!(41)),
            ("finished_at_ms", json!(91)),
            ("finished_at_ms", Value::Null),
            ("lifecycle_state", json!("succeeded")),
        ] {
            let mut changed = observed.clone();
            changed[field] = conflicting;
            assert!(
                verify_terminal_build(&changed, &wake, 70, RegistrationPhase::Running).is_err(),
                "{field}"
            );
        }
    }

    #[test]
    fn terminal_queued_lease_can_preserve_an_empty_start_but_cannot_contradict_ix_build() {
        let observed = json!({"queued_at_ms":30,"admitted_at_ms":60,"running_at_ms":70,
            "finished_at_ms":90,"lifecycle_state":"succeeded"});
        let mut wake = json!({"request":{"queued_at_ms":30,"running_at_ms":null},
            "completion":{"finished_at_ms":90,"terminal_state":"succeeded"}});
        assert_eq!(
            verify_terminal_build(&observed, &wake, 50, RegistrationPhase::Queued),
            Ok(90)
        );
        assert!(verify_terminal_build(&observed, &wake, 50, RegistrationPhase::Running).is_err());
        wake["request"]["running_at_ms"] = json!(69);
        assert!(verify_terminal_build(&observed, &wake, 50, RegistrationPhase::Queued).is_err());
        wake["request"]["running_at_ms"] = json!("70");
        assert!(verify_terminal_build(&observed, &wake, 50, RegistrationPhase::Queued).is_err());
    }
}
