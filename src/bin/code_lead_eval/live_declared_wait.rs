// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Provision the declared wait through the private observer's native coordinator authority.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{DECLARED_WAIT_TICKET, PrivateRedis, output_json, write_once};
use crate::code_lead_eval::{
    lifecycle::{InitialAssignment, verify_assignment_binding},
    live_lane,
    live_wait::fixture_build,
};

const PLAN: &str = "declared-wait-plan.json";
const START: &str = "declared-wait-start.json";
const FAILED: &str = "declared-wait-error.json";
const ORIGINAL: &str = "declared-wait-fleet-original.json";

#[path = "live_fleet_delivery.rs"]
pub(super) mod fleet;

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
    fleet_original: String,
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
        deliver: impl FnOnce() -> Result<(), String>,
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
        let recipient = native_recipient(&unassigned)?;
        if !read_inbox(&plan, &recipient)?.is_empty() {
            return Err(
                "the exact private recipient inbox was occupied before Fleet assignment".into(),
            );
        }
        let fleet = read(
            board,
            &[
                "fleet",
                "assign",
                "--program",
                program,
                lane,
                DECLARED_WAIT_TICKET,
                "--json",
            ],
        )?;
        retain(root, "declared-wait-fleet.json", &fleet)?;
        let work = read_work(&relay, lane, &plan)?;
        retain(root, "declared-wait-work.json", &work)?;
        let epoch = read_epoch(&plan, lane)?;
        retain(root, "declared-wait-epoch.json", &epoch)?;
        if work["binding"] != unassigned["binding"] {
            return Err("native lead binding changed during Fleet assignment".into());
        }
        let assigned_at = verify_fleet(lane, &plan.coordinator, &fleet, &work, &epoch)?;
        let claim = read_fleet_claim(root, lane, &plan.coordinator, assigned_at)?;
        let queue = read_inbox(&plan, &recipient)?;
        let [entry] = queue.as_slice() else {
            return Err(
                "Fleet did not enqueue exactly one ordinary assignment for the native recipient"
                    .into(),
            );
        };
        let original = FleetOriginal::verify(entry, &recipient, &work, &epoch, &claim)?;
        retain(root, ORIGINAL, &original)?;
        deliver()?;
        if !read_inbox(&plan, &recipient)?.is_empty() {
            return Err(
                "the protected delivery left the exact private recipient inbox occupied".into(),
            );
        }
        let landed = read_work(&relay, lane, &plan)?;
        if landed["binding"] != work["binding"]
            || landed["scope"] != work["scope"]
            || read_epoch(&plan, lane)? != epoch
            || read_fleet_claim(root, lane, &plan.coordinator, assigned_at)? != claim
        {
            return Err(
                "native recipient or assignment changed during protected Fleet delivery".into(),
            );
        }
        Ok(Self {
            root: root.to_owned(),
            board: board.to_owned(),
            relay,
            program: program.into(),
            lane: lane.into(),
            plan,
            fleet_original: original.id,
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
            format!("fleet-assignment:{}", self.fleet_original),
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
        &raw.ok_or("private assignment epoch is missing after the exact Fleet assignment")?,
    )
    .map_err(|error| format!("decode private assignment epoch: {error}"))
}

fn native_recipient(work: &Value) -> Result<String, String> {
    let binding = &work["binding"];
    let machine = binding["machine"]
        .as_str()
        .and_then(|machine| machine.parse().ok())
        .ok_or("Fleet recipient has no exact native machine")?;
    let session = binding["session"]
        .as_str()
        .and_then(|session| session.parse().ok())
        .ok_or("Fleet recipient has no exact native session")?;
    Ok(relay_core::AgentName::for_session(&machine, &session).to_string())
}

fn read_inbox(plan: &Plan, recipient: &str) -> Result<Vec<Value>, String> {
    let client = redis::Client::open(plan.relay_url.as_str())
        .map_err(|error| format!("open private Fleet inbox: {error}"))?;
    let mut connection = client
        .get_connection_with_timeout(Duration::from_secs(2))
        .map_err(|error| format!("connect to private Fleet inbox: {error}"))?;
    connection
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|error| error.to_string())?;
    let rows: Vec<String> = redis::cmd("LRANGE")
        .arg(format!("{}inbox:{recipient}", plan.relay_prefix))
        .arg(0)
        .arg(1)
        .query(&mut connection)
        .map_err(|error| format!("read private Fleet inbox: {error}"))?;
    rows.into_iter()
        .map(|raw| {
            serde_json::from_str(&raw)
                .map_err(|error| format!("decode private Fleet inbox: {error}"))
        })
        .collect()
}

fn verify_fleet(
    lane: &str,
    coordinator: &str,
    fleet: &Value,
    work: &Value,
    epoch: &Value,
) -> Result<i64, String> {
    let scope = &work["scope"];
    let set_at = scope["set_at_ms"]
        .as_i64()
        .filter(|at| *at > 0)
        .ok_or("Fleet did not set a positive native scope timestamp")?;
    if fleet["lane"] != lane
        || fleet["sender_addr"] != coordinator
        || fleet["tickets"] != json!([DECLARED_WAIT_TICKET])
        || !fleet["previous_tickets"]
            .as_array()
            .is_some_and(Vec::is_empty)
        || !fleet["defects"].as_array().is_some_and(Vec::is_empty)
        || fleet["scope"] != *scope
        || fleet["sent_at_ms"] != set_at
        || fleet["scope_set_at_ms"] != set_at
        || scope["set_by"] != coordinator
        || epoch["set_at_ms"] != set_at
        || epoch["revision"] != "1"
        || !epoch["tickets"].as_object().is_some_and(|tickets| {
            tickets.len() == 1
                && tickets.get(DECLARED_WAIT_TICKET).and_then(Value::as_i64) == Some(set_at)
        })
        || !matches!(scope["refs"].as_array().map(Vec::as_slice), Some([only]) if only["kind"] == "ticket" && only["id"] == DECLARED_WAIT_TICKET)
    {
        return Err(
            "native Fleet receipt, sole ticket, coordinator scope or initial epoch disagrees"
                .into(),
        );
    }
    Ok(set_at)
}

#[derive(Deserialize, Serialize)]
struct FleetOriginal {
    id: String,
    recipient: String,
    sent_at_ms: i64,
    rendered_body_sha256: String,
    claim_digest: String,
    assigned_at_ms: i64,
}

impl FleetOriginal {
    fn verify(
        entry: &Value,
        recipient: &str,
        work: &Value,
        epoch: &Value,
        claim: &str,
    ) -> Result<Self, String> {
        let metadata = &entry["_relay"];
        let id = metadata["original"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("Fleet inbox row has no original ID")?;
        let binding: relay_work_wire::Binding = serde_json::from_value(work["binding"].clone())
            .map_err(|error| format!("decode verified native Fleet recipient: {error}"))?;
        let scope: ix_board::work_scope::Scope = serde_json::from_value(work["scope"].clone())
            .map_err(|error| format!("decode verified native Fleet scope: {error}"))?;
        let mut message = entry.clone();
        message
            .as_object_mut()
            .ok_or("Fleet inbox entry is not an object")?
            .remove("_relay");
        let message: relay_core::Message = serde_json::from_value(message)
            .map_err(|error| format!("decode the original Fleet assignment: {error}"))?;
        verify_assignment_binding(
            &binding,
            &scope,
            &InitialAssignment {
                original_id: id,
                message: &message,
            },
        )?;
        let stamp = message
            .assignment
            .as_ref()
            .ok_or("Fleet inbox row has no managed assignment stamp")?;
        if metadata["recipient"] != recipient
            || !metadata["attempt"].is_null()
            || stamp.recipient.as_str() != recipient
            || Some(stamp.revision) != epoch["revision"].as_str().and_then(|rev| rev.parse().ok())
            || message.sent_at_ms <= 0
            || stamp.digest != claim
        {
            return Err("private inbox original is not the current managed Fleet assignment for the exact native recipient".into());
        }
        let assigned_at_ms = epoch["set_at_ms"]
            .as_i64()
            .ok_or("Fleet inbox original has no independently recorded assignment time")?;
        Ok(Self {
            id: id.into(),
            recipient: recipient.into(),
            sent_at_ms: message.sent_at_ms,
            rendered_body_sha256: format!(
                "{:x}",
                Sha256::digest(message.text.replace('\n', "\n    ").as_bytes())
            ),
            claim_digest: claim.into(),
            assigned_at_ms,
        })
    }
}

fn read_fleet_claim(
    root: &Path,
    lane: &str,
    coordinator: &str,
    assigned_at: i64,
) -> Result<String, String> {
    let ledger = rusqlite::Connection::open_with_flags(
        ledger(root),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|error| format!("open private Fleet assignment ledger: {error}"))?;
    let mut select = ledger.prepare(
        "SELECT lower(hex(claim.claim)), length(claim.claim) FROM assignment_history history JOIN assignment_claim claim
         ON claim.assignment_id = history.id AND claim.assigned_at = history.assigned_at
         WHERE history.lane = ?1 AND history.ticket = ?2 AND history.sender_addr = ?3
           AND history.assigned_at = ?4 AND history.replaced_at IS NULL LIMIT 2",
    ).map_err(|error| format!("prepare exact Fleet claim read: {error}"))?;
    let claims = select
        .query_map(
            (lane, DECLARED_WAIT_TICKET, coordinator, assigned_at),
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, usize>(1)?)),
        )
        .and_then(|rows| rows.collect::<Result<Vec<_>, _>>())
        .map_err(|error| format!("read exact Fleet claim: {error}"))?;
    let [(claim, 32)] = claims.as_slice() else {
        return Err("Fleet ledger has no unique current 32-byte assignment claim".into());
    };
    Ok(claim.clone())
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
    fn enrollment_requires_a_single_fleet_assignment_and_exact_epoch() {
        let lane = "titan:swm1500-test:lead";
        let coordinator = "titan:swm1500-test:lead-watcher";
        let scope = json!({"refs":[{"kind":"ticket","id":DECLARED_WAIT_TICKET}],"set_at_ms":20,"set_by":coordinator});
        let fleet = json!({"lane":lane,"sender_addr":coordinator,"tickets":[DECLARED_WAIT_TICKET],"scope":scope,
            "previous_tickets":[],"defects":[],"sent_at_ms":20,"scope_set_at_ms":20});
        let work = json!({"scope":scope});
        let epoch = json!({"revision":"1","tickets":{DECLARED_WAIT_TICKET:20},"set_at_ms":20});
        assert_eq!(
            verify_fleet(lane, coordinator, &fleet, &work, &epoch).unwrap(),
            20
        );
        assert!(verify_fleet(lane, coordinator, &fleet, &work, &Value::Null).is_err());
        let mut other = fleet.clone();
        other["tickets"] = json!([DECLARED_WAIT_TICKET, "SWM-1500"]);
        assert!(verify_fleet(lane, coordinator, &other, &work, &epoch).is_err());
        let mut wrong = epoch;
        wrong["tickets"][DECLARED_WAIT_TICKET] = json!(21);
        assert!(verify_fleet(lane, coordinator, &fleet, &work, &wrong).is_err());
    }

    #[test]
    fn fleet_original_authentication_refuses_a_substituted_body_or_digest() {
        let lane = "titan:swm1500-test:lead";
        let coordinator = "titan:swm1500-test:lead-watcher";
        let session = "01a2c757-1c71-7612-b668-91d4732061c6";
        let scope = json!({"refs":[{"kind":"ticket","id":DECLARED_WAIT_TICKET,"label":null}],
            "description":null,"set_at_ms":20,"set_by":coordinator});
        let work = json!({"scope":scope,"binding":{"address":lane,"kind":"codex","machine":"titan",
            "pane":"w1:p1","session":session,"process_id":1}});
        let epoch = json!({"revision":"1","set_at_ms":20});
        let scope: ix_board::work_scope::Scope = serde_json::from_value(scope).unwrap();
        let wire = relay_core::LaneScope::from(&scope);
        let recipient = native_recipient(&work).unwrap();
        let body = format!(
            "ASSIGNMENT for lane {lane}: work these 1 ticket(s) in order, starting with {DECLARED_WAIT_TICKET}.\n\n=== 1/1 {DECLARED_WAIT_TICKET} ===\nOriginal ticket body\n"
        );
        let digest_for = |text: &str| {
            format!(
                "{:x}",
                Sha256::digest(
                    serde_json::to_vec(&(
                        lane,
                        &wire.refs,
                        &wire.description,
                        &wire.set_by,
                        coordinator,
                        &recipient,
                        text,
                        false,
                    ))
                    .unwrap()
                )
            )
        };
        let digest = digest_for(&body);
        let raw = json!({"from":coordinator,"to":lane,"text":body,"sent_at_ms":19,
            "assignment":{"schema":"managed_assignment_v1","authority":coordinator,"lane":lane,
                "recipient":recipient,"session":session,"revision":1,"digest":digest},
            "_relay":{"original":"20-0/1","recipient":recipient}});
        assert!(FleetOriginal::verify(&raw, &recipient, &work, &epoch, &digest).is_ok());
        let mut changed = raw.clone();
        let replacement = body.replace("Original ticket body", "Unrelated work order");
        changed["text"] = json!(replacement);
        assert!(FleetOriginal::verify(&changed, &recipient, &work, &epoch, &digest).is_err());
        let other_digest = digest_for(&replacement);
        changed["assignment"]["digest"] = json!(other_digest);
        assert!(FleetOriginal::verify(&changed, &recipient, &work, &epoch, &other_digest).is_ok());
        assert!(FleetOriginal::verify(&changed, &recipient, &work, &epoch, &digest).is_err());
        let mut changed = raw;
        changed["assignment"]["digest"] = json!("ab".repeat(32));
        assert!(FleetOriginal::verify(&changed, &recipient, &work, &epoch, &digest).is_err());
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
