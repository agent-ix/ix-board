// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Provision the declared wait through the private observer's native coordinator authority.

use std::{
    env, fs,
    io::Read,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{DECLARED_WAIT_TICKET, PrivateRedis, output_json, write_once};
use crate::code_lead_eval::{live_lane, live_wait::fixture_build};

const PLAN: &str = "declared-wait-plan.json";
const START: &str = "declared-wait-start.json";
const FAILED: &str = "declared-wait-error.json";
const QUEUE: &str = "wait-fixture";

#[derive(Deserialize, Serialize)]
pub(super) struct Plan {
    coordinator: String,
    coordinator_pane: String,
    lead_pane: String,
    lead_session: String,
    relay_url: String,
    relay_prefix: String,
    delayed: bool,
}

impl Plan {
    pub(super) fn write(
        root: &Path,
        coordinator: &str,
        coordinator_pane: &str,
        lead_pane: &str,
        lead_session: &str,
        redis: &PrivateRedis,
        delayed: bool,
    ) -> Result<(), String> {
        retain(
            root,
            PLAN,
            &Self {
                coordinator: coordinator.into(),
                coordinator_pane: coordinator_pane.into(),
                lead_pane: lead_pane.into(),
                lead_session: lead_session.into(),
                relay_url: redis.url.clone(),
                relay_prefix: redis.prefix.clone(),
                delayed,
            },
        )
    }
}

pub(super) fn ledger(root: &Path) -> PathBuf {
    root.join("declared-wait-fleet.sqlite3")
}

pub(super) fn begin(root: &Path, at: i64) -> Result<(), String> {
    // Publish the cutoff atomically before delivering the unchanged work prompt.
    let temporary = "declared-wait-start.pending";
    retain(root, temporary, &at)?;
    fs::rename(root.join(temporary), root.join(START))
        .map_err(|error| format!("publish declared wait start: {error}"))
}

fn retain(root: &Path, file: &str, value: &impl Serialize) -> Result<(), String> {
    write_once(
        &root.join(file),
        &serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?,
    )
}

pub(super) fn capture_result<T>(
    root: &Path,
    action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let result = action();
    if let Err(error) = &result {
        retain(root, FAILED, &json!({"error":error}))?;
    }
    result
}

pub(super) fn setup_error(root: &Path, error: String) -> String {
    match outcome(root) {
        Ok(()) => error,
        Err(detail) => format!("{error}. {detail}"),
    }
}

pub(super) fn outcome(root: &Path) -> Result<(), String> {
    match fs::read_to_string(root.join(FAILED)) {
        Ok(error) => Err(format!("native declared wait setup failed. {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("read native declared wait setup outcome: {error}")),
    }
}

pub(super) fn wait_for_scoped_consumer(root: &Path) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        outcome(root)?;
        if fs::read_to_string(root.join("scoped-relay.log")).is_ok_and(|log| {
            log.lines()
                .any(|line| line == "relay-watcher codex-wake: ready lanes=1")
        }) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(
                "scoped Relay consumer did not confirm readiness for the exact private lane".into(),
            );
        }
        thread::sleep(Duration::from_millis(200));
    }
}

pub(super) struct Enrollment {
    root: PathBuf,
    board: PathBuf,
    relay: PathBuf,
    program: String,
    lane: String,
    plan: Plan,
    approval: String,
    work: Value,
    epoch: Value,
    coordinator_binding: Value,
    next_poll: Instant,
    settled: bool,
}

impl Enrollment {
    pub(super) fn establish(
        root: &Path,
        board: &Path,
        program: &str,
        lane: &str,
        control: &mut UnixStream,
        bootstrap_reaped: &mut bool,
    ) -> Result<Self, String> {
        let plan: Plan = serde_json::from_slice(
            &fs::read(root.join(PLAN))
                .map_err(|error| format!("read private declared wait plan: {error}"))?,
        )
        .map_err(|error| format!("decode private declared wait plan: {error}"))?;
        if plan.coordinator != format!("{lane}-watcher")
            || env::var("IX_BUILD_OWNER").as_deref() != Ok(plan.coordinator.as_str())
            || env::var("HERDR_PANE_ID").as_deref() != Ok(plan.coordinator_pane.as_str())
            || env::var("IX_RELAY_URL").as_deref() != Ok(plan.relay_url.as_str())
            || env::var("IX_RELAY_PREFIX").as_deref() != Ok(plan.relay_prefix.as_str())
            || env::var_os("IX_BOARD_LEDGER_PATH").as_deref() != Some(ledger(root).as_os_str())
        {
            return Err(
                "declared wait setup is outside the exact native coordinator and private providers"
                    .into(),
            );
        }
        let relay = board.with_file_name("agent-msg");
        let coordinator = wait_for_binding(|| {
            let work = read(&relay, &["work", "snapshot"])?;
            verify_binding(&work, &plan.coordinator, &plan.coordinator_pane, None)?;
            Ok(work)
        })?;
        if env::var("CODEX_THREAD_ID").ok().as_deref() != coordinator["binding"]["session"].as_str()
        {
            return Err(
                "observer tool does not carry the verified native coordinator thread".into(),
            );
        }
        let unassigned = wait_for_binding(|| read_work(&relay, lane, &plan))?;
        if !unassigned["scope"].is_null() {
            return Err("declared wait lead has a lane scope before authorized enrollment".into());
        }
        let approval = read(
            board,
            &[
                "program",
                "approve-queue",
                program,
                QUEUE,
                "--lane",
                lane,
                "--target-inventory",
                "1",
                DECLARED_WAIT_TICKET,
                "--json",
            ],
        )?;
        retain(root, "declared-wait-approval.json", &approval)?;
        let approval_id = approval["automation"]["queues"]
            .as_array()
            .and_then(|queues| match queues.as_slice() {
                [queue] => Some(queue),
                _ => None,
            })
            .filter(|queue| {
                queue["name"] == QUEUE
                    && queue["approved_by"] == plan.coordinator
                    && queue["lanes"] == json!([lane])
                    && queue["tickets"] == json!([DECLARED_WAIT_TICKET])
                    && queue["target_inventory"] == 1
            })
            .and_then(|queue| queue["approval_id"].as_str())
            .ok_or("Board did not approve the exact private single-ticket ready queue")?;
        let frames = root.join("declared-wait-enrollment.jsonl");
        let output = fs::File::create_new(&frames)
            .map_err(|error| format!("create native enrollment frames: {error}"))?;
        let diagnostics = fs::File::create_new(root.join("declared-wait-enrollment.stderr"))
            .map_err(|error| format!("create native enrollment diagnostics: {error}"))?;
        let mut bootstrap = super::native_watcher::board_recovery(board, program, lane, true);
        bootstrap.stdout(output).stderr(diagnostics);
        let enrollment = super::native_watcher::enroll_with_owned_watcher(
            bootstrap,
            control,
            bootstrap_reaped,
            || read_append_frames(&frames, program, lane),
            |pid| {
                retain(
                    root,
                    "declared-wait-enrollment-reaped.json",
                    &json!({
                        "pid":pid, "program":program, "lane":lane, "reaped":true,
                        "observed_at_ms": ix_board::work_scope::now_ms()
                    }),
                )
            },
        )?;
        retain(root, "declared-wait-enrollment.json", &enrollment)?;
        let work = read_work(&relay, lane, &plan)?;
        retain(root, "declared-wait-work.json", &work)?;
        let epoch = read_epoch(&plan, lane)?;
        retain(root, "declared-wait-epoch.json", &epoch)?;
        if work["binding"] != unassigned["binding"] {
            return Err("native lead binding changed during ready-queue enrollment".into());
        }
        if work["scope"]["set_by"] != plan.coordinator {
            return Err("enrolled scope does not name the authorized native coordinator".into());
        }
        verify_enrollment(program, lane, &enrollment, &work, &epoch)?;
        Ok(Self {
            root: root.to_owned(),
            board: board.to_owned(),
            relay,
            program: program.into(),
            lane: lane.into(),
            plan,
            approval: approval_id.into(),
            work,
            epoch,
            coordinator_binding: coordinator["binding"].clone(),
            next_poll: Instant::now(),
            settled: false,
        })
    }

    pub(super) fn observe(&mut self) -> Result<(), String> {
        if self.settled || Instant::now() < self.next_poll {
            return Ok(());
        }
        self.next_poll = Instant::now() + Duration::from_millis(500);
        let started: i64 = match fs::read(self.root.join(START)) {
            Ok(raw) => serde_json::from_slice(&raw)
                .map_err(|error| format!("decode measured fixture start: {error}"))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(format!("read measured fixture start: {error}")),
        };
        if self.epoch["set_at_ms"]
            .as_i64()
            .is_none_or(|at| at > started)
        {
            return Err("measured build window precedes the exact assignment epoch".into());
        }
        let status = self.build_status()?;
        let Some(build) = fixture_build(&status, &self.lane, DECLARED_WAIT_TICKET, started)? else {
            return Ok(());
        };
        let row = build.row;
        if row["suspect"] == false
            && matches!(
                row["lifecycle_state"].as_str(),
                Some("succeeded" | "failed")
            )
        {
            self.settled = true;
            return retain(
                &self.root,
                "declared-wait-terminal-before-adoption.json",
                row,
            );
        }
        if !active_request(row, self.plan.delayed) {
            return Ok(());
        }
        self.verify_authority()?;
        let confirmed = self.build_status()?;
        let current = fixture_build(&confirmed, &self.lane, DECLARED_WAIT_TICKET, started)?
            .filter(|current| current.matches(build.id, build.queued_at_ms))
            .ok_or("active fixture request changed before declared case adoption")?;
        if !active_request(current.row, self.plan.delayed) {
            return Ok(());
        }
        retain(
            &self.root,
            "declared-wait-build.json",
            &json!({
                "request":current.row, "store_id":confirmed["store_id"], "observed_at_ms":confirmed["observed_at_ms"]
            }),
        )?;
        let evidence = [
            format!("board-queue:{}", self.approval),
            format!("ix-build:{}", build.id),
        ];
        let receipt = read(
            &self.board,
            &[
                "lead",
                "case-adopt",
                "--program",
                &self.program,
                "--lane",
                &self.lane,
                "--ticket",
                DECLARED_WAIT_TICKET,
                "--state",
                "Building",
                "--evidence",
                &evidence[0],
                "--evidence",
                &evidence[1],
            ],
        )?;
        retain(&self.root, "declared-wait-adoption.json", &receipt)?;
        self.verify_authority()?;
        let current = self.read_case(&receipt, &evidence)?;
        retain(&self.root, "declared-wait-case.json", &current)?;
        self.settled = true;
        Ok(())
    }

    pub(super) fn scoped_watcher(&self) -> Result<Command, String> {
        let runtime = self
            .board
            .parent()
            .ok_or("private Board has no runtime directory")?;
        let stdout = fs::File::create_new(self.root.join("scoped-relay.log"))
            .map_err(|error| format!("create private scoped Relay watcher log: {error}"))?;
        let stderr = stdout.try_clone().map_err(|error| error.to_string())?;
        let mut command = Command::new(runtime.join("relay-watcher"));
        command
            .args([
                "codex-wake",
                "--program",
                &self.program,
                "--lane",
                &self.lane,
                "--state-dir",
            ])
            .arg(runtime.join("rw"))
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr);
        Ok(command)
    }

    fn build_status(&self) -> Result<Value, String> {
        if self.plan.delayed {
            let (state, _) = super::delayed_admission::private_paths(&self.root);
            if env::var_os("IX_BUILD_STATE").as_deref() != Some(state.as_os_str()) {
                return Err("declared queued request is outside its private ix-build state".into());
            }
            super::delayed_admission::verify_private_build_queue(&self.lane)
        } else {
            live_lane::build_status()
        }
    }

    fn verify_authority(&self) -> Result<(), String> {
        let coordinator = read(&self.relay, &["work", "snapshot"])?;
        let work = read_work(&self.relay, &self.lane, &self.plan)?;
        if self.coordinator_binding != coordinator["binding"]
            || self.work["binding"] != work["binding"]
            || self.work["scope"] != work["scope"]
            || self.epoch != read_epoch(&self.plan, &self.lane)?
        {
            return Err(
                "declared wait coordinator, assigned native lead or ticket epoch changed".into(),
            );
        }
        Ok(())
    }

    fn read_case(&self, receipt: &Value, evidence: &[String; 2]) -> Result<Value, String> {
        let case_id = receipt["case_id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("Board adoption has no declared case ID")?;
        let connect = rusqlite::Connection::open_with_flags(
            self.root.join(".ix-board-declared-cases/cases.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|error| format!("read private declared case ledger: {error}"))?;
        let (current, history): (String, String) = connect.query_row(
            "SELECT c.payload,e.payload FROM declared_case_current c JOIN declared_case_event e ON e.case_id=c.case_id AND e.revision=c.revision WHERE c.program=?1 AND c.ticket=?2 AND c.case_id=?3 AND c.revision=1",
            (&self.program, DECLARED_WAIT_TICKET, case_id), |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|error| format!("read exact current declared case and history: {error}"))?;
        let case: Value = serde_json::from_str(&current)
            .map_err(|error| format!("decode current declared case: {error}"))?;
        if current != history
            || receipt["program"] != self.program
            || receipt["lane"] != self.lane
            || receipt["ticket"] != DECLARED_WAIT_TICKET
            || receipt["state"] != "Building"
            || receipt["actor"] != self.plan.coordinator
            || receipt["scope_revision"] != self.epoch["revision"]
            || receipt["operation"] != "adopt"
            || receipt["revision"] != 1
            || case["binding"] != self.work["binding"]
            || case["case_id"] != case_id
            || case["state"] != "Building"
            || case["scope_revision"] != self.epoch["revision"]
            || case["scope_set_at_ms"] != self.epoch["set_at_ms"]
            || case["assignment_epoch_ms"] != self.epoch["tickets"][DECLARED_WAIT_TICKET]
            || case["transition"]["actor"] != self.plan.coordinator
            || case["transition"]["evidence"] != json!(evidence)
        {
            return Err("authorized Building case and history do not match the exact enrolled lead, epoch and active request".into());
        }
        Ok(case)
    }
}

fn read(tool: &Path, args: &[&str]) -> Result<Value, String> {
    let label = format!(
        "native coordinator {}",
        args.iter().take(2).copied().collect::<Vec<_>>().join(" ")
    );
    let output = Command::new(tool)
        .args(args)
        .output()
        .map_err(|error| format!("{label}: {error}"))?;
    output_json(&label, output)
}

fn read_work(relay: &Path, lane: &str, plan: &Plan) -> Result<Value, String> {
    let work = read(relay, &["work", "--lead", lane, "snapshot"])?;
    verify_binding(&work, lane, &plan.lead_pane, Some(&plan.lead_session))?;
    Ok(work)
}

fn wait_for_binding(mut read: impl FnMut() -> Result<Value, String>) -> Result<Value, String> {
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        match read() {
            Err(_) if Instant::now() < deadline => thread::sleep(Duration::from_millis(200)),
            result => return result,
        }
    }
}

fn verify_binding(
    work: &Value,
    lane: &str,
    pane: &str,
    session: Option<&str>,
) -> Result<(), String> {
    let binding = &work["binding"];
    if work["version"] != relay_work_wire::SNAPSHOT_VERSION
        || binding["kind"] != "codex"
        || binding["address"] != lane
        || binding["pane"] != pane
        || !work["paused"].is_null()
        || binding["process_id"].as_u64().is_none_or(|pid| pid == 0)
        || binding["session"]
            .as_str()
            .is_none_or(|id| id.is_empty() || session.is_some_and(|expected| expected != id))
    {
        return Err("declared wait has no exact authenticated stock native binding".into());
    }
    Ok(())
}

fn read_epoch(plan: &Plan, lane: &str) -> Result<Value, String> {
    let client = redis::Client::open(plan.relay_url.as_str())
        .map_err(|error| format!("open private epoch source: {error}"))?;
    let mut connection = client
        .get_connection_with_timeout(Duration::from_secs(2))
        .map_err(|error| format!("connect to private epoch source: {error}"))?;
    connection
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|error| error.to_string())?;
    let raw: Option<String> = redis::cmd("HGET")
        .arg(format!("{}lane:scope-versions", plan.relay_prefix))
        .arg(format!("epoch:{lane}"))
        .query(&mut connection)
        .map_err(|error| format!("read private assignment epoch: {error}"))?;
    serde_json::from_str(
        &raw.ok_or("private assignment epoch is missing after the exact ready-queue append")?,
    )
    .map_err(|error| format!("decode private assignment epoch: {error}"))
}

fn read_append_frames(path: &Path, program: &str, lane: &str) -> Result<Option<Value>, String> {
    const MAX_ENROLLMENT_BYTES: u64 = 1024 * 1024;
    let mut raw = Vec::new();
    let bytes = fs::File::open(path)
        .and_then(|file| file.take(MAX_ENROLLMENT_BYTES + 1).read_to_end(&mut raw))
        .map_err(|error| format!("read native enrollment frames: {error}"))?;
    if bytes as u64 > MAX_ENROLLMENT_BYTES {
        return Err("native enrollment exceeded its bounded frame history".into());
    }
    let complete = raw
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |index| index + 1);
    let text = std::str::from_utf8(&raw[..complete])
        .map_err(|error| format!("decode native enrollment frames: {error}"))?;
    select_append(program, lane, text)
}

fn select_append(program: &str, lane: &str, frames: &str) -> Result<Option<Value>, String> {
    let mut appended = None;
    for line in frames.lines() {
        let frame: Value = serde_json::from_str(line)
            .map_err(|error| format!("decode native enrollment frame: {error}"))?;
        if append_epoch(program, lane, &frame).is_some() && appended.replace(frame).is_some() {
            return Err("native enrollment watcher emitted competing exact append frames".into());
        }
    }
    Ok(appended)
}

fn append_epoch(program: &str, lane: &str, frame: &Value) -> Option<i64> {
    if frame["program"] != program || frame["automation"]["complete"] != true {
        return None;
    }
    let [queue] = frame["automation"]["queues"].as_array()?.as_slice() else {
        return None;
    };
    let [row] = queue["lanes"].as_array()?.as_slice() else {
        return None;
    };
    if queue["queue"] != QUEUE
        || row["lane"] != lane
        || row["effect"] != "appended"
        || row["target"] != 1
        || !row["suppressed"].is_null()
        || row["inventory"]["append"] != json!([DECLARED_WAIT_TICKET])
    {
        return None;
    }
    row["scope_set_at_ms"].as_i64().filter(|at| *at > 0)
}

fn verify_enrollment(
    program: &str,
    lane: &str,
    enrollment: &Value,
    work: &Value,
    epoch: &Value,
) -> Result<(), String> {
    let scope = &work["scope"];
    let set_at = scope["set_at_ms"].as_i64().filter(|at| *at > 0);
    if set_at.is_none()
        || append_epoch(program, lane, enrollment) != set_at
        || epoch["set_at_ms"].as_i64() != set_at
        || epoch["revision"]
            .as_str()
            .and_then(|revision| revision.parse::<u64>().ok())
            .is_none_or(|revision| revision == 0)
        || !epoch["tickets"].as_object().is_some_and(|tickets| {
            tickets.len() == 1
                && tickets.get(DECLARED_WAIT_TICKET).and_then(Value::as_i64) == set_at
        })
        || !matches!(scope["refs"].as_array().map(Vec::as_slice), Some([only]) if only["kind"] == "ticket" && only["id"] == DECLARED_WAIT_TICKET)
    {
        return Err("ready-queue provider did not enroll only SWM-1510 under its exact positive assignment epoch".into());
    }
    Ok(())
}

fn active_request(row: &Value, delayed: bool) -> bool {
    let phase = if delayed {
        super::delayed_admission::queued_at(row).is_ok()
    } else {
        row["lifecycle_state"] == "running"
            && matches!(
                (row["queued_at_ms"].as_i64(), row["running_at_ms"].as_i64()),
                (Some(queued), Some(running)) if 0 < queued && queued <= running
            )
    };
    phase && row["suspect"] == false && row["finished_at_ms"].is_null()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enrollment_requires_the_exact_queue_effect_and_positive_ticket_epoch() {
        let program = "AIDLC_SW1500_TEST";
        let lane = "titan:swm1500-test:lead";
        let enrollment = json!({"program":program,"automation":{"complete":true,"queues":[
            {"queue":QUEUE,"lanes":[{"lane":lane,"effect":"appended","target":1,"inventory":{"append":[DECLARED_WAIT_TICKET]},"scope_set_at_ms":20}]}
        ]}});
        let work =
            json!({"scope":{"refs":[{"kind":"ticket","id":DECLARED_WAIT_TICKET}],"set_at_ms":20}});
        let epoch = json!({"revision":"1","tickets":{DECLARED_WAIT_TICKET:20},"set_at_ms":20});
        assert!(verify_enrollment(program, lane, &enrollment, &work, &epoch).is_ok());
        assert!(verify_enrollment(program, lane, &enrollment, &work, &Value::Null).is_err());
        let mut observed = enrollment.clone();
        observed["automation"]["queues"][0]["lanes"][0]["effect"] = json!("observe");
        observed["automation"]["queues"][0]["lanes"][0]["suppressed"] =
            json!("incomplete lane evidence");
        assert!(
            select_append(program, lane, &observed.to_string())
                .unwrap()
                .is_none()
        );
        assert!(verify_enrollment(program, lane, &observed, &work, &epoch).is_err());
        assert_eq!(
            select_append(program, lane, &format!("{observed}\n{enrollment}")).unwrap(),
            Some(enrollment.clone())
        );
        assert!(select_append(program, lane, &format!("{enrollment}\n{enrollment}")).is_err());
        let mut wrong = epoch.clone();
        wrong["tickets"][DECLARED_WAIT_TICKET] = json!(21);
        assert!(verify_enrollment(program, lane, &enrollment, &work, &wrong).is_err());
        let mut duplicate = enrollment.clone();
        let rows = duplicate["automation"]["queues"][0]["lanes"]
            .as_array_mut()
            .unwrap();
        rows.push(rows[0].clone());
        assert!(verify_enrollment(program, lane, &duplicate, &work, &epoch).is_err());
    }

    #[test]
    fn building_adoption_requires_a_real_queued_or_running_fixture_phase() {
        let mut row = json!({"lifecycle_state":"queued","queued_at_ms":20,"admitted_at_ms":null,
            "running_at_ms":null,"finished_at_ms":null,"suspect":false});
        assert!(active_request(&row, true));
        assert!(!active_request(&row, false));
        row["admitted_at_ms"] = json!(21);
        assert!(!active_request(&row, true));
        row["lifecycle_state"] = json!("running");
        row["running_at_ms"] = json!(22);
        assert!(active_request(&row, false));
        assert!(!active_request(&row, true));
        row["suspect"] = json!(true);
        assert!(!active_request(&row, false));
    }
}
