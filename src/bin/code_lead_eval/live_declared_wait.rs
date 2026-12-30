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

use super::{canonical_fixture_ticket, output_json, write_once};
use crate::code_lead_eval::{fixture_setup::PreparedNative, live_lane, live_wait::fixture_build};

const PLAN: &str = "declared-wait-plan.json";
const START: &str = "declared-wait-start.json";
const FAILED: &str = "declared-wait-error.json";

#[path = "live_fleet_delivery.rs"]
pub(in crate::code_lead_eval) mod fleet;

#[derive(Deserialize, Serialize)]
pub(in crate::code_lead_eval) struct Plan {
    coordinator: String,
    coordinator_pane: String,
    lead_pane: String,
    lead_session: String,
    relay_url: String,
    relay_prefix: String,
    herdr_socket: PathBuf,
    herdr_config: PathBuf,
    scope_revision: String,
    scope_timestamp: i64,
    ticket: String,
    original: String,
    case_id: String,
    delayed: bool,
    #[serde(default)]
    managed_build: bool,
}

impl Plan {
    pub(in crate::code_lead_eval) fn write(
        prepared: &PreparedNative<'_>,
        ticket: &str,
        delayed: bool,
        managed_build: bool,
    ) -> Result<String, String> {
        if !canonical_fixture_ticket(ticket) {
            return Err("shared C fixture needs its exact canonical Fleet ticket".into());
        }
        let runtime = prepared.runtime;
        let command = runtime.command(runtime.board_path());
        let setting = |name: &str| {
            command
                .get_envs()
                .find_map(|(key, value)| (key == name).then_some(value).flatten())
                .and_then(|value| value.to_str())
                .map(str::to_owned)
                .ok_or_else(|| format!("shared C fixture setup omitted {name}"))
        };
        let adoption = fs::read(runtime.root().join(format!("adopt-{ticket}.json")))
            .map_err(|error| format!("read shared C native adoption receipt: {error}"))?;
        let adoption: Value = serde_json::from_slice(&adoption)
            .map_err(|error| format!("decode shared C adoption receipt: {error}"))?;
        let receipt: Value = serde_json::from_str(
            adoption["stdout"]
                .as_str()
                .ok_or("shared C adoption lacks native readback")?,
        )
        .map_err(|error| format!("decode native Assigned readback: {error}"))?;
        let case_id = receipt["case_id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("shared C adoption lacks its exact case ID")?;
        if adoption["exit"] != 0
            || receipt["state"] != "Assigned"
            || receipt["revision"] != 1
            || receipt["operation"] != "adopt"
            || receipt["scope_revision"] != prepared.scope_revision
            || receipt["ticket"] != ticket
            || receipt["lane"] != runtime.lane()
            || receipt["program"] != runtime.program()
            || receipt["actor"] != runtime.coordinator()
        {
            return Err("shared C setup did not adopt the exact native Assigned case".into());
        }
        retain(
            runtime.root(),
            PLAN,
            &Self {
                coordinator: runtime.coordinator().into(),
                coordinator_pane: prepared.coordinator_pane.into(),
                lead_pane: prepared.lead_pane.into(),
                lead_session: prepared.session.into(),
                relay_url: setting("IX_RELAY_URL")?,
                relay_prefix: setting("IX_RELAY_PREFIX")?,
                herdr_socket: setting("HERDR_SOCKET_PATH")?.into(),
                herdr_config: setting("HERDR_CONFIG_PATH")?.into(),
                scope_revision: prepared.scope_revision.into(),
                scope_timestamp: prepared.scope_timestamp,
                ticket: ticket.into(),
                original: prepared.original.into(),
                case_id: case_id.into(),
                delayed,
                managed_build,
            },
        )?;
        Ok(case_id.into())
    }
}

pub(in crate::code_lead_eval) fn ledger(root: &Path) -> PathBuf {
    root.join("fleet.sqlite3")
}

pub(in crate::code_lead_eval) fn begin(root: &Path, at: i64) -> Result<(), String> {
    // Publish the cutoff atomically after auditing the exact native input.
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

pub(in crate::code_lead_eval) fn capture_result<T>(
    root: &Path,
    action: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    let result = action();
    if let Err(error) = &result {
        retain(root, FAILED, &json!({"error":error}))?;
    }
    result
}

pub(in crate::code_lead_eval) fn setup_error(root: &Path, error: String) -> String {
    match outcome(root) {
        Ok(()) => error,
        Err(detail) => format!("{error}. {detail}"),
    }
}

pub(in crate::code_lead_eval) fn outcome(root: &Path) -> Result<(), String> {
    match fs::read_to_string(root.join(FAILED)) {
        Ok(error) => Err(format!("native declared wait setup failed. {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("read native declared wait setup outcome: {error}")),
    }
}

pub(in crate::code_lead_eval) fn wait_for_scoped_consumer(root: &Path) -> Result<(), String> {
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

pub(in crate::code_lead_eval) struct Enrollment {
    root: PathBuf,
    board: PathBuf,
    relay: PathBuf,
    program: String,
    lane: String,
    plan: Plan,
    work: Value,
    epoch: Value,
    coordinator_binding: Value,
    next_poll: Instant,
    settled: bool,
}

impl Enrollment {
    pub(in crate::code_lead_eval) fn establish(
        root: &Path,
        board: &Path,
        program: &str,
        lane: &str,
    ) -> Result<Self, String> {
        let plan: Plan = serde_json::from_slice(
            &fs::read(root.join(PLAN))
                .map_err(|error| format!("read private declared wait plan: {error}"))?,
        )
        .map_err(|error| format!("decode private declared wait plan: {error}"))?;
        if env::var("IX_BUILD_OWNER").as_deref() != Ok(plan.coordinator.as_str())
            || env::var("HERDR_PANE_ID").as_deref() != Ok(plan.coordinator_pane.as_str())
            || env::var("IX_RELAY_URL").as_deref() != Ok(plan.relay_url.as_str())
            || env::var("IX_RELAY_PREFIX").as_deref() != Ok(plan.relay_prefix.as_str())
            || env::var_os("HERDR_SOCKET_PATH").as_deref() != Some(plan.herdr_socket.as_os_str())
            || env::var_os("HERDR_CONFIG_PATH").as_deref() != Some(plan.herdr_config.as_os_str())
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
        let work = read_work(&relay, lane, &plan)?;
        let epoch = read_epoch(&plan, lane)?;
        let scope = &work["scope"];
        if plan.original.is_empty()
            || !canonical_fixture_ticket(&plan.ticket)
            || epoch["revision"] != plan.scope_revision
            || epoch["set_at_ms"] != plan.scope_timestamp
            || epoch["tickets"] != json!({(plan.ticket.as_str()):plan.scope_timestamp})
            || scope["set_at_ms"] != plan.scope_timestamp
            || scope["set_by"] != plan.coordinator
            || !matches!(scope["refs"].as_array().map(Vec::as_slice), Some([only])
                if only["kind"] == "ticket" && only["id"] == plan.ticket)
        {
            return Err("shared C setup does not retain the exact Fleet ticket and epoch".into());
        }
        retain(root, "declared-wait-work.json", &work)?;
        retain(root, "declared-wait-epoch.json", &epoch)?;
        Ok(Self {
            root: root.to_owned(),
            board: board.to_owned(),
            relay,
            program: program.into(),
            lane: lane.into(),
            plan,
            work,
            epoch,
            coordinator_binding: coordinator["binding"].clone(),
            next_poll: Instant::now(),
            settled: false,
        })
    }

    pub(in crate::code_lead_eval) fn observe(&mut self) -> Result<(), String> {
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
        if self.plan.managed_build {
            return self.observe_managed(started);
        }
        let status = self.build_status()?;
        let Some(build) = fixture_build(&status, &self.lane, &self.plan.ticket, started)? else {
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
        let current = fixture_build(&confirmed, &self.lane, &self.plan.ticket, started)?
            .filter(|current| current.matches(build.id, build.queued_at_ms))
            .ok_or("active fixture request changed before declared case adoption")?;
        if !active_request(current.row, self.plan.delayed) {
            return Ok(());
        }
        if !self.root.join("declared-wait-build.json").is_file() {
            retain(
                &self.root,
                "declared-wait-build.json",
                &json!({
                    "request":current.row, "store_id":confirmed["store_id"], "observed_at_ms":confirmed["observed_at_ms"]
                }),
            )?;
        }
        let Some(case) = self.read_native_building(Some((build.id, build.queued_at_ms)))? else {
            return Ok(());
        };
        retain(&self.root, "declared-wait-native-building.json", &case)?;
        self.settled = true;
        Ok(())
    }

    fn observe_managed(&mut self, started: i64) -> Result<(), String> {
        let Some(case) = self.read_native_building(None)? else {
            return Ok(());
        };
        let binding = &case["build_start"];
        let request = binding["request_id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or("protected Building has no managed acceptance binding")?;
        if binding["attempt"]["case_revision"] != 1
            || binding["attempt"]["case_id"] != case["case_id"]
        {
            return Err("accepted request is outside the adopted case revision".into());
        }
        self.verify_authority()?;
        let source = self.build_status()?;
        let mut matching = source["requests"]
            .as_array()
            .ok_or("provider status lacks request rows")?
            .iter()
            .filter(|row| row["request_id"] == request);
        let row = matching
            .next()
            .ok_or("managed request is missing from provider readback")?;
        if matching.next().is_some()
            || row["owner"] != self.lane
            || row["ticket"] != DECLARED_WAIT_TICKET
            || row["queued_at_ms"].as_i64().is_none_or(|at| at < started)
            || source["store_id"] != binding["attempt"]["provider"]["store_id"]
            || source["host"] != binding["attempt"]["provider"]["host"]
        {
            return Err("provider readback conflicts with the protected managed request".into());
        }
        retain(&self.root, "declared-wait-native-building.json", &case)?;
        retain(
            &self.root,
            "declared-wait-build.json",
            &json!({"request":row,"store_id":source["store_id"],
            "observed_at_ms":source["observed_at_ms"]}),
        )?;
        self.settled = true;
        Ok(())
    }

    pub(in crate::code_lead_eval) fn scoped_watcher(&self) -> Result<Command, String> {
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
            .arg(self.root.join("t/scoped-wake"))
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

    fn read_native_building(
        &self,
        expected_request: Option<(&str, i64)>,
    ) -> Result<Option<Value>, String> {
        let connect = rusqlite::Connection::open_with_flags(
            self.root.join(".ix-board-declared-cases/cases.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(|error| format!("read private declared case ledger: {error}"))?;
        use rusqlite::OptionalExtension;
        let payloads: Option<(String, String, String)> = connect
            .query_row(
                "SELECT c.payload,e.payload,a.payload FROM declared_case_current c
             JOIN declared_case_event e ON e.case_id=c.case_id AND e.revision=c.revision
             JOIN declared_case_event a ON a.case_id=c.case_id AND a.revision=1
             WHERE c.program=?1 AND c.ticket=?2",
                (&self.program, &self.plan.ticket),
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|error| {
                format!("read exact current case and native transition history: {error}")
            })?;
        let Some((current, history, assigned)) = payloads else {
            return Ok(None);
        };
        if current != history {
            return Err("the shared current case and native transition history disagree".into());
        }
        let decode = |source: &str| {
            serde_json::from_str::<Value>(source)
                .map_err(|error| format!("decode shared wait case: {error}"))
        };
        let case = decode(&current)?;
        let assigned = decode(&assigned)?;
        if assigned["case_id"] != self.plan.case_id
            || assigned["ticket"] != self.plan.ticket
            || assigned["state"] != "Assigned"
            || assigned["binding"] != self.work["binding"]
            || assigned["scope_revision"] != self.epoch["revision"]
            || assigned["assignment_epoch_ms"] != self.epoch["tickets"][self.plan.ticket.as_str()]
        {
            return Err("the shared native Assigned case changed before build observation".into());
        }
        if case["state"] == "Assigned" && case == assigned {
            return Ok(None);
        }
        let transition = &case["transition"];
        if assigned["state"] != "Assigned"
            || assigned["transition"]["actor"] != self.plan.coordinator
            || case["case_id"] != assigned["case_id"]
            || case["ticket"] != self.plan.ticket
            || case["state"] != "Building"
            || case["revision"] != 2
            || case["binding"] != self.work["binding"]
            || case["scope_revision"] != self.epoch["revision"]
            || case["assignment_epoch_ms"] != self.epoch["tickets"][self.plan.ticket.as_str()]
            || transition["from"] != "Assigned"
            || transition["to"] != "Building"
            || transition["operation"] != "start_build"
            || expected_request.is_some_and(|(request, queued_at_ms)| {
                transition["at_ms"]
                    .as_i64()
                    .is_none_or(|at| at < queued_at_ms)
                    || !transition["evidence"].as_array().is_some_and(|references| {
                        references
                            .iter()
                            .any(|value| value == &format!("ix-build:{request}"))
                    })
            })
        {
            return Err("native Assigned-to-Building history does not bind the original assignment and exact request".into());
        }
        Ok(Some(case))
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
    let output = Command::new(relay)
        .args(["work", "--session", &plan.lead_session, "snapshot"])
        .env("HERDR_PANE_ID", &plan.lead_pane)
        .env("HERDR_SOCKET_PATH", &plan.herdr_socket)
        .env("HERDR_CONFIG_PATH", &plan.herdr_config)
        .output()
        .map_err(|error| format!("read exact shared C lead: {error}"))?;
    let work = output_json("read exact shared C lead", output)?;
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
