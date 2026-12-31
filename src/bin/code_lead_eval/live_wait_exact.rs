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
        c1::{self, CompletedWait, wire},
        c2::{self, RegistrationPhase},
        live::canonical_fixture_ticket,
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

#[derive(Debug)]
pub(crate) struct FixtureBuild<'a> {
    pub(crate) id: &'a str,
    pub(crate) queued_at_ms: i64,
    pub(crate) row: &'a Value,
}

impl FixtureBuild<'_> {
    pub(crate) fn matches(&self, request: &str, queued_at_ms: i64) -> bool {
        self.id == request && self.queued_at_ms == queued_at_ms
    }
}

#[derive(Clone, Copy)]
pub(crate) struct FixtureQueueWindow {
    pub(crate) started_at_ms: i64,
    pub(crate) queued_at_ms: i64,
}

/// Freeze one request from the independent host inventory for this fixture run.
pub(crate) fn fixture_build<'a>(
    status: &'a Value,
    lane: &str,
    ticket: &str,
    started_at_ms: i64,
) -> Result<Option<FixtureBuild<'a>>, String> {
    let observed = status["observed_at_ms"]
        .as_i64()
        .ok_or("ix-build status has no producer observation time")?;
    let rows = status["requests"]
        .as_array()
        .ok_or("ix-build status has no request inventory")?;
    let mut matches = rows.iter().filter_map(|row| {
        let queued = row["queued_at_ms"].as_i64()?;
        (row["owner"] == lane
            && row["ticket"] == ticket
            && (started_at_ms..=observed).contains(&queued))
        .then_some((row, queued))
    });
    let Some((row, queued_at_ms)) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err("fixture run has competing lane-owned exact-ticket ix-build requests".into());
    }
    let id = row["request_id"]
        .as_str()
        .ok_or("fixture build has no exact request ID")?;
    let store = status["store_id"]
        .as_str()
        .filter(|store| !store.is_empty())
        .ok_or("fixture build inventory has no exact store ID")?;
    if !id.rsplit_once(":r").is_some_and(|(prefix, sequence)| {
        prefix == store
            && !sequence.is_empty()
            && sequence.bytes().all(|byte| byte.is_ascii_digit())
    }) {
        return Err("fixture build has no full request ID in the observed ix-build store".into());
    }
    request_digest(id)?;
    Ok(Some(FixtureBuild {
        id,
        queued_at_ms,
        row,
    }))
}

pub(super) fn verify_fixture_request<'a>(
    observation: &Observation,
    program: &str,
    lane: &str,
    window: FixtureQueueWindow,
    expected: Option<&str>,
    status: &'a Value,
) -> Result<FixtureBuild<'a>, String> {
    let scope = observation
        .work
        .scope
        .as_ref()
        .ok_or("verified fixture has no assignment")?;
    let ticket = fixture_ticket(program, lane, scope)
        .filter(|_| window.started_at_ms >= scope.set_at_ms)
        .ok_or("independent fixture build selection requires the current private single-ticket assignment")?;
    let selected = fixture_build(status, lane, ticket, window.started_at_ms)?
        .ok_or("the fixture run contains no lane-owned exact-ticket ix-build request")?;
    if !expected.is_some_and(|request| selected.matches(request, window.queued_at_ms)) {
        return Err(
            "frozen fixture request or queue time disagrees with the independent ix-build inventory".into(),
        );
    }
    Ok(selected)
}

pub(super) fn fixture_ticket<'a>(
    program: &str,
    lane: &str,
    scope: &'a LaneScope,
) -> Option<&'a str> {
    if !program.starts_with("AIDLC_SW1500_")
        || !lane
            .split(':')
            .nth(1)
            .is_some_and(|workspace| workspace.starts_with("swm1500-"))
    {
        return None;
    }
    let [reference] = scope.refs.as_slice() else {
        return None;
    };
    let ticket = reference.id.as_str();
    (canonical_fixture_ticket(ticket) && assigned(scope, ticket)).then_some(ticket)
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
    expected_request: Option<&str>,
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
        let queued = request["queued_at_ms"]
            .as_i64()
            .ok_or("watcher wait has no queue time")?;
        let exact_identity = if wire::v2(wake) {
            let protected = wire::verify_v2_request(wake)?;
            wire::admission(wake)?;
            protected.request_id == wait.job
                && expected_request.is_none_or(|expected| expected == protected.request_id)
        } else {
            wake["attempt_sha256"].as_str().is_some_and(|digest| {
                digest.len() == 64
                    && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
                    && digest.get(..16) == Some(wait.job.as_str())
                    && request["attempt_sha256"] == digest
                    && expected_request.is_none_or(|expected| wire::matches_request(wake, expected))
                    && request["running_at_ms"]
                        .as_i64()
                        .is_some_and(|running| queued <= running)
            })
        };
        if wake["recipient"] != recipient
            || !exact_identity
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
                || !wire::same_request(earlier, wake)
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
    expected_request: &str,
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
                    && wire::matches_request(&row["codex_wake"], expected_request)
            });
        let Some(row) = rows.next() else { continue };
        if rows.next().is_some() {
            return Err("competing watcher registrations for the exact queued request".into());
        }
        let wake = &row["codex_wake"];
        let request = &wake["request"];
        let stop = &wake["accepted_stop"];
        let no_admission = if wire::v2(wake) {
            wire::verify_v2_request(wake)?;
            wire::admission(wake)?.is_none()
        } else {
            request["running_at_ms"].is_null()
        };
        if !no_admission || stop.is_null() {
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
            if previous.wake["accepted_stop"] != *stop || !wire::same_request(&previous.wake, wake)
            {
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
    let mut builds = status["requests"]
        .as_array()
        .ok_or("host status has no build requests")?
        .iter()
        .filter(|row| {
            row["request_id"].as_str().is_some_and(|id| {
                expected_request.is_none_or(|expected| id == expected)
                    && wire::matches_request(wake, id)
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
    let timing_matches = if wire::v2(wake) {
        let request = wire::verify_v2_request(wake)?;
        status["host"] == request.provider.host
            && status["store_id"] == request.provider.store_id
            && wire::admission(wake)?
                .as_ref()
                .is_none_or(|admission| wire::admission_matches(admission, build))
    } else {
        queued
            .zip(running)
            .is_some_and(|(queued, running)| queued <= running)
            && build["running_at_ms"].as_i64() == running
    };
    if build["owner"] != lane
        || build["ticket"] != ticket
        || build["suspect"] != false
        || !timing_matches
        || build["queued_at_ms"].as_i64() != queued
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
            running <= finished
                && (wire::v2(wake) || c2::registration_start_matches(request, running, phase))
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
    fixture_status: Option<&Value>,
) -> Result<Option<String>, String> {
    let scope = observation
        .work
        .scope
        .as_ref()
        .ok_or("verified lane scope is unavailable")?;
    let Some(ticket) = fixture_ticket(program, lane, scope) else {
        return Ok(None);
    };
    let current;
    let status = if let Some(status) = fixture_status {
        status
    } else {
        current = live_lane::build_status()?;
        &current
    };
    let Some(build) = c1::attributed_build(status, request, lane, ticket)? else {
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
    if fixture_status.is_some() {
        let Some(turn) = c1::fixture_turn_at(
            &observation.parent,
            &observation.work.binding.session,
            queued,
        )?
        else {
            return Ok(None);
        };
        if turn.waiting_attempted {
            return Err("original native build turn attempted a waiting declaration without an accepted wait".into());
        }
        if build["suspect"] != false
            || scope.set_at_ms > turn.started_at_ms
            || queued > running
            || running > finished
            || finished > turn.observed_through_ms
        {
            return Ok(None);
        }
        journal::verify_no_wait_stop(
            program,
            &observation.work.binding,
            turn.started_at_ms..=turn.observed_through_ms,
        )?;
        return Ok(Some(format!(
            "request={request} terminal={terminal} finished_at_ms={finished} before any accepted wait in native thread={} turn={} attribution=independent_fixture_queue",
            observation.work.binding.session, turn.turn_id
        )));
    }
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
        if c1::attributed_build(status, &other.request_id, lane, ticket)?.is_some() {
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
        || build["ticket"] != ticket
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
    use serde_json::json;

    use super::*;

    const FIXTURE_TICKET: &str = "SWM-7401";

    #[test]
    fn exact_fixture_selection_uses_the_private_positive_singleton_scope() {
        let program = "AIDLC_SW1500_QUALIFY";
        let lane = "titan:swm1500-native:lead";
        let mut raw = json!({"set_at_ms":100,"set_by":"titan:swm1500-native:coordinator",
            "refs":[{"id":FIXTURE_TICKET,"kind":"ticket","label":null}]});
        let select = |raw: &Value| serde_json::from_value::<LaneScope>(raw.clone()).unwrap();
        assert_eq!(
            fixture_ticket(program, lane, &select(&raw)),
            Some(FIXTURE_TICKET)
        );
        assert_eq!(fixture_ticket("AIDLC", lane, &select(&raw)), None);
        raw["refs"][0]["id"] = json!("SWM-1510");
        assert_eq!(
            fixture_ticket(program, lane, &select(&raw)),
            Some("SWM-1510")
        );
        raw["refs"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":FIXTURE_TICKET,"kind":"ticket"}));
        assert_eq!(fixture_ticket(program, lane, &select(&raw)), None);
    }

    #[test]
    fn fixture_build_selects_only_the_independent_lane_ticket_and_queue_window() {
        let lane = "titan:swm1500-native:lead";
        let row = |id, owner, ticket, queued| json!({"request_id":id,"owner":owner,"ticket":ticket,"queued_at_ms":queued});
        let mut inventory = json!({"store_id":"store","observed_at_ms":500,"requests":[
            row("store:r1",lane,FIXTURE_TICKET,99),
            row("store:r2","titan:swm1500-native:sentinel",FIXTURE_TICKET,100),
            row("store:r3",lane,"SWM-OTHER",200),
            row("store:r4",lane,FIXTURE_TICKET,501),
        ]});
        assert!(
            fixture_build(&inventory, lane, FIXTURE_TICKET, 100)
                .unwrap()
                .is_none()
        );
        inventory["requests"].as_array_mut().unwrap().push(row(
            "store:r5",
            lane,
            FIXTURE_TICKET,
            250,
        ));
        let exact = fixture_build(&inventory, lane, FIXTURE_TICKET, 100)
            .unwrap()
            .unwrap();
        assert_eq!((exact.id, exact.queued_at_ms), ("store:r5", 250));
        assert!(exact.matches("store:r5", 250));
        assert!(!exact.matches("store:r5", 251));
        inventory["requests"].as_array_mut().unwrap().push(row(
            "store:r6",
            lane,
            FIXTURE_TICKET,
            400,
        ));
        assert!(
            fixture_build(&inventory, lane, FIXTURE_TICKET, 100)
                .unwrap_err()
                .contains("competing")
        );
    }

    #[test]
    fn fixture_build_requires_a_full_request_id_from_the_reported_store() {
        let lane = "titan:swm1500-native:lead";
        let mut inventory = json!({"store_id":"native-store","observed_at_ms":500,"requests":[
            {"request_id":"native-store:r3","owner":lane,"ticket":FIXTURE_TICKET,"queued_at_ms":200}
        ]});
        assert_eq!(
            fixture_build(&inventory, lane, FIXTURE_TICKET, 100)
                .unwrap()
                .unwrap()
                .id,
            "native-store:r3"
        );
        for bad in [
            "r3",
            "another-store:r3",
            "native-store:r",
            "native-store:r3a",
        ] {
            inventory["requests"][0]["request_id"] = json!(bad);
            assert!(
                fixture_build(&inventory, lane, FIXTURE_TICKET, 100)
                    .unwrap_err()
                    .contains("full request ID")
            );
        }
        inventory["requests"][0]["request_id"] = json!("native-store:r3");
        inventory["store_id"] = json!("");
        assert!(
            fixture_build(&inventory, lane, FIXTURE_TICKET, 100)
                .unwrap_err()
                .contains("store ID")
        );
    }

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
