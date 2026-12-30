// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Hold one production ix-build slot in a store shared only by this fixture.

use std::{
    collections::HashMap,
    env, fs,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    FIXTURE_TICKET, LiveArgs, find_executable, lane_parts, output_json, path_arg, read_text,
    shell_word, wait_driver, write_once,
};
use crate::code_lead_eval::{c1, live_history::parse_time, live_lane};
use relay_work_wire::Snapshot;

const PRIVATE_NAME: &str = "private-ix-build";
const SLOT_UNITS: u64 = 4;
const HOLD_MS: i64 = 90_000;
const SENTINEL_LIMIT: Duration = Duration::from_secs(480);
const IO_LIMIT: Duration = Duration::from_secs(8);
const PREFLIGHT_KIND: &str = "swm1500-private-queue-preflight-v1";

pub(super) struct PrivateQueue {
    root: PathBuf,
    state: PathBuf,
    config: PathBuf,
    machine: String,
    lane: String,
    sentinel_owner: String,
    sentinel: Option<String>,
    supervisor: Option<Child>,
    cleaned: bool,
}

pub(super) fn private_paths(run: &Path) -> (PathBuf, PathBuf) {
    let directory = run.join(PRIVATE_NAME);
    (directory.join("state"), directory.join("policy.json"))
}

impl PrivateQueue {
    pub(super) fn new(run: &Path, lane: &str) -> Result<Self, String> {
        let parts = lane_parts(lane)?;
        let run = run
            .canonicalize()
            .map_err(|error| format!("resolve private run: {error}"))?;
        let root = run.join(PRIVATE_NAME);
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&root)
            .map_err(|error| format!("create private build directory: {error}"))?;
        let (state, config) = private_paths(&run);
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&state)
            .map_err(|error| format!("create private state directory: {error}"))?;
        write_once(
            &config,
            &serde_json::to_vec_pretty(&json!({
                "host":parts[0], "capacity_units":SLOT_UNITS, "maximum_units":SLOT_UNITS,
                "memory_admission":"live_available", "max_request_memory":8000000000_u64,
                "memory_per_unit_bytes":1000000000_u64,
                "memory_available_floor_bytes":8000000000_u64, "memory_reserve_bytes":8000000000_u64,
                "memory_budget_bytes":16000000000_u64, "memory_expected_peak_percent":20,
                "disk_path":root, "disk_reserve_bytes":100000000000_u64, "maximum_load":32.0,
                "max_wait_ms":360000, "hold_ms":540000, "termination_grace_ms":2000,
                "cargo_build_jobs":4, "rust_test_threads":4, "target_root":root.join("targets"),
                "cache":{"enabled":false}
            }))
            .map_err(|error| format!("encode private build policy: {error}"))?,
        )?;
        let queue = Self {
            root,
            state,
            config,
            machine: parts[0].into(),
            lane: lane.into(),
            sentinel_owner: format!("{}:{}:admission-slot", parts[0], parts[1]),
            sentinel: None,
            supervisor: None,
            cleaned: false,
        };
        let status = queue.status()?;
        if status["requests"]
            .as_array()
            .is_none_or(|rows| !rows.is_empty())
        {
            return Err("private build queue did not start empty".into());
        }
        Ok(queue)
    }

    pub(super) fn env(&self) -> [(&'static str, String); 3] {
        [
            ("IX_BUILD_STATE", self.state.display().to_string()),
            ("IX_BUILD_CONFIG", self.config.display().to_string()),
            ("IX_BUILD_QUEUE", "off".into()),
        ]
    }

    pub(super) fn verify_native_environment(&self, process: &Value) -> Result<(), String> {
        let pid = process["pid"]
            .as_u64()
            .filter(|pid| *pid > 0)
            .ok_or("private native build process has no PID")?;
        let environment = fs::read(format!("/proc/{pid}/environ"))
            .map_err(|_| "cannot verify native private build environment")?;
        for (key, value) in self.env() {
            let exact = format!("{key}={value}");
            if !environment
                .split(|byte| *byte == 0)
                .any(|entry| entry == exact.as_bytes())
            {
                return Err(format!(
                    "native process lacks the exact private build setting {key}"
                ));
            }
        }
        Ok(())
    }

    fn command(&self, subcommand: &str) -> Command {
        let mut command = Command::new("ix-build");
        command
            .arg(subcommand)
            .arg("--state")
            .arg(&self.state)
            .arg("--config")
            .arg(&self.config)
            .envs(self.env());
        command
    }

    fn status(&self) -> Result<Value, String> {
        let status = output_json(
            "read private ix-build status",
            self.output(self.command("status"))?,
        )?;
        verify_status(&status, &self.state, &self.machine)?;
        Ok(status)
    }

    fn output(&self, mut command: Command) -> Result<Output, String> {
        // Redirect to unnamed private files so a bounded wait cannot deadlock on a pipe.
        let stdout = tempfile::tempfile_in(&self.root).map_err(|error| error.to_string())?;
        let stderr = tempfile::tempfile_in(&self.root).map_err(|error| error.to_string())?;
        command.stdout(Stdio::from(
            stdout.try_clone().map_err(|error| error.to_string())?,
        ));
        command.stderr(Stdio::from(
            stderr.try_clone().map_err(|error| error.to_string())?,
        ));
        let mut child = command
            .spawn()
            .map_err(|error| format!("run private ix-build: {error}"))?;
        let deadline = Instant::now() + IO_LIMIT;
        loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|error| format!("read private ix-build process: {error}"))?
            {
                return Ok(Output {
                    status,
                    stdout: read_output(stdout)?,
                    stderr: read_output(stderr)?,
                });
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err("private ix-build command exceeded its evidence deadline".into());
            }
            thread::sleep(Duration::from_millis(25));
        }
    }

    pub(super) fn occupy(&mut self) -> Result<(), String> {
        let evaluator =
            env::current_exe().map_err(|error| format!("resolve slot sentinel: {error}"))?;
        // A foreground ix-build supervisor supports a private store with no
        // installed host PID namespace for detached submission.
        let mut command = self.command("run");
        command
            .args([
                "--owner",
                &self.sentinel_owner,
                "--ticket",
                FIXTURE_TICKET,
                "--class",
                "point",
                "--units",
                "4",
                "--memory",
                "8GB",
                "--",
            ])
            .arg(evaluator)
            .arg("fixture-hold-slot")
            .arg(self.root.join("release"));
        let receipt = self.root.join("sentinel.stdout");
        let errors = self.root.join("sentinel.stderr");
        let open = |file: &Path| {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(file)
                .map_err(|error| format!("create private sentinel log: {error}"))
        };
        command
            .stdout(Stdio::from(open(&receipt)?))
            .stderr(Stdio::from(open(&errors)?));
        self.supervisor = Some(
            command
                .spawn()
                .map_err(|error| format!("start private ix-build supervisor: {error}"))?,
        );
        let deadline = Instant::now() + Duration::from_secs(60);
        while Instant::now() < deadline {
            if let Some(exit) = self
                .supervisor
                .as_mut()
                .expect("sentinel supervisor started")
                .try_wait()
                .map_err(|error| format!("inspect private slot supervisor: {error}"))?
            {
                let reason = read_text(&errors, "private sentinel diagnostics")?;
                return Err(format!(
                    "private slot supervisor exited before acquiring its lease ({exit}) {reason}"
                ));
            }
            let stderr = read_text(&errors, "private sentinel receipt and diagnostics")?;
            self.sentinel = sentinel_receipt(&stderr, &self.state)?.map(str::to_owned);
            let status = self.status()?;
            if self.sentinel.is_some()
                && self.sentinel_running(&status)?
                && self.root.join("sentinel-ready").is_file()
            {
                write_once(
                    &self.root.join("sentinel-running.json"),
                    status.to_string().as_bytes(),
                )?;
                return Ok(());
            }
            thread::sleep(Duration::from_millis(250));
        }
        Err("ix-build did not start the private Rust slot sentinel within 60 seconds".into())
    }

    fn sentinel_running(&self, status: &Value) -> Result<bool, String> {
        let id = self
            .sentinel
            .as_deref()
            .ok_or("private slot sentinel was not submitted")?;
        let row = c1::attributed_build(status, id, &self.sentinel_owner, FIXTURE_TICKET)?;
        Ok(row.is_some_and(|row| {
            row["lifecycle_state"] == "running"
                && row["units"] == SLOT_UNITS
                && row["suspect"] == false
                && status["free_units"] == 0
        }))
    }

    fn release(&self) -> Result<i64, String> {
        let at = ix_board::work_scope::now_ms();
        write_once(&self.root.join("release"), at.to_string().as_bytes())?;
        Ok(at)
    }

    pub(super) fn cleanup(&mut self) -> Result<(), String> {
        let result = self.cancel_owned();
        if let Some(mut supervisor) = self.supervisor.take() {
            if supervisor.try_wait().ok().flatten().is_none() {
                let _ = supervisor.kill();
                let _ = supervisor.wait();
            }
        }
        self.cleaned = true;
        result
    }

    fn cancel_owned(&self) -> Result<(), String> {
        let status = self.status()?;
        for id in self.active_requests(&status) {
            let mut command = self.command("cancel");
            command.arg(id);
            // A request might also finish between the status read and cancellation.
            let _ = self.output(command);
        }
        let deadline = Instant::now() + Duration::from_secs(12);
        loop {
            let status = self.status()?;
            if self.active_requests(&status).is_empty() {
                return retain(&self.root, "cleanup-status.json", &status);
            }
            if Instant::now() >= deadline {
                return Err(
                    "private ix-build still has an owned lease after bounded cleanup".into(),
                );
            }
            thread::sleep(Duration::from_millis(250));
        }
    }

    fn active_requests<'a>(&self, status: &'a Value) -> Vec<&'a str> {
        let mut rows: Vec<_> = status["requests"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|row| {
                row["ticket"] == FIXTURE_TICKET
                    && (row["owner"] == self.lane || row["owner"] == self.sentinel_owner)
                    && matches!(
                        row["lifecycle_state"].as_str(),
                        Some("queued" | "admitted" | "running")
                    )
            })
            .collect();
        rows.sort_by_key(|row| row["owner"] == self.sentinel_owner);
        rows.into_iter()
            .filter_map(|row| row["request_id"].as_str())
            .collect()
    }
}

impl Drop for PrivateQueue {
    fn drop(&mut self) {
        // Cover early setup failures before the normal cleanup call.
        if !self.cleaned
            && let Err(reason) = self.cleanup()
        {
            let _ = write_once(&self.root.join("cleanup-error.txt"), reason.as_bytes());
        }
    }
}

fn read_output(mut file: fs::File) -> Result<Vec<u8>, String> {
    use std::io::{Read, Seek};
    const MAX_BYTES: u64 = 2 * 1024 * 1024;
    if file.metadata().map_err(|error| error.to_string())?.len() > MAX_BYTES {
        return Err("private ix-build output exceeds its inventory bound".into());
    }
    file.rewind().map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}

fn sentinel_receipt<'a>(stderr: &'a str, state: &Path) -> Result<Option<&'a str>, String> {
    let mut receipts = wait_driver::whole_lines(stderr)
        .lines()
        .filter_map(|line| line.strip_prefix("request="));
    let Some(receipt) = receipts.next() else {
        return Ok(None);
    };
    let (id, output) = receipt
        .split_once(" output=")
        .ok_or("private ix-build receipt has no output store")?;
    let valid_id = id.rsplit_once(":r").is_some_and(|(store, suffix)| {
        store.len() == 32
            && store.bytes().all(|byte| byte.is_ascii_hexdigit())
            && !suffix.is_empty()
            && suffix.bytes().all(|byte| byte.is_ascii_digit())
    });
    if !valid_id || Path::new(output) != state || receipts.next().is_some() {
        return Err("private ix-build receipt is ambiguous or identifies a different store".into());
    }
    Ok(Some(id))
}

fn verify_status(status: &Value, state: &Path, machine: &str) -> Result<(), String> {
    if status["state_path"].as_str().map(Path::new) != Some(state)
        || status["host"] != machine
        || status["capacity_units"] != SLOT_UNITS
        || status["store_id"].as_str().is_none_or(str::is_empty)
        || !status["source_error"].is_null()
    {
        return Err("ix-build did not return the exact private host queue".into());
    }
    Ok(())
}

pub(crate) fn hold_slot(release: &Path) -> Result<(), String> {
    let root = release.parent().ok_or("private sentinel has no root")?;
    if !root.is_absolute()
        || root.file_name().and_then(|name| name.to_str()) != Some(PRIVATE_NAME)
        || release != root.join("release")
        || !root.join("policy.json").is_file()
    {
        return Err("slot sentinel requires the isolated ix-build environment".into());
    }
    write_once(&root.join("sentinel-ready"), b"running\n")?;
    let deadline = Instant::now() + SENTINEL_LIMIT;
    while Instant::now() < deadline {
        if release.is_file() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("private slot sentinel exceeded its release bound".into())
}

pub(super) fn fixture_queue_status(lane: &str) -> Result<Value, String> {
    if env::var("IX_BUILD_OWNER").as_deref() != Ok(lane) {
        return Err("native tool does not belong to the exact fixture owner".into());
    }
    verify_private_build_queue(lane)
}

pub(in super::super) fn verify_private_build_queue(lane: &str) -> Result<Value, String> {
    let parts = lane_parts(lane)?;
    let state = env::var_os("IX_BUILD_STATE")
        .map(PathBuf::from)
        .ok_or("native tool did not inherit the private build state")?;
    let root = state
        .parent()
        .ok_or("private build state has no directory")?;
    if !parts[1].starts_with("swm1500-")
        || !state.is_absolute()
        || root.file_name().and_then(|name| name.to_str()) != Some(PRIVATE_NAME)
        || state != root.join("state")
        || env::var_os("IX_BUILD_CONFIG").map(PathBuf::from) != Some(root.join("policy.json"))
        || env::var("IX_BUILD_QUEUE").as_deref() != Ok("off")
    {
        return Err("native tool does not have the exact disposable queue environment".into());
    }
    let status = live_lane::build_status()?;
    verify_status(&status, &state, parts[0])?;
    Ok(status)
}

pub(crate) fn fixture_queue_check(lane: &str) -> Result<Value, String> {
    let status = fixture_queue_status(lane)?;
    let parts = lane_parts(lane)?;
    let owner = format!("{}:{}:admission-slot", parts[0], parts[1]);
    let mut occupied = status["requests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| {
            row["owner"] == owner
                && row["ticket"] == FIXTURE_TICKET
                && row["units"] == SLOT_UNITS
                && row["lifecycle_state"] == "running"
                && row["suspect"] == false
        });
    let sentinel = occupied
        .next()
        .and_then(|row| row["request_id"].as_str())
        .ok_or("private ix-build sentinel request is not verified")?;
    if occupied.next().is_some() || status["free_units"] != 0 {
        return Err("private ix-build slot occupancy is not verified".into());
    }
    let board = find_executable("ix-board")?;
    Ok(json!({
        "kind":PREFLIGHT_KIND,"lane":lane,"store_id":status["store_id"],"host":status["host"],
        "state_path":status["state_path"],"occupied_units":SLOT_UNITS,
        "sentinel_request_id":sentinel,"observed_at_ms":status["observed_at_ms"],"resolved_board":board,
    }))
}

pub(super) fn preflight_command(evaluator: &str, lane: &str) -> String {
    format!("{evaluator} fixture-queue-check --lane {lane}")
}

struct QueuePreflight<'a> {
    command: String,
    board: &'a Path,
    state: &'a Path,
    lane: &'a str,
    sentinel: &'a str,
}

impl QueuePreflight<'_> {
    fn read(
        &self,
        rollout: &str,
        session: &str,
        since: i64,
        before: Option<(&c1::SubmissionRun, i64)>,
        status: &Value,
    ) -> Result<Option<Value>, String> {
        let mut turn = None;
        let mut pending = HashMap::new();
        let mut verified = None;
        for line in rollout.lines() {
            let record: Value = serde_json::from_str(line)
                .map_err(|_| "native queued preflight rollout is malformed")?;
            let payload = &record["payload"];
            if record["type"] == "session_meta" && payload["id"] != session {
                return Err("queued preflight belongs to a different native thread".into());
            }
            if record["type"] == "event_msg" && payload["type"] == "task_started" {
                pending.clear();
                turn = parse_time(&record)
                    .filter(|at| *at >= since)
                    .and_then(|_| payload["turn_id"].as_str().map(str::to_owned));
            }
            let Some(turn) = turn.as_deref() else {
                continue;
            };
            if before.is_some_and(|(submission, _)| submission.turn_id != turn)
                || record["type"] != "response_item"
            {
                continue;
            }
            let Some(call_id) = payload["call_id"].as_str() else {
                continue;
            };
            if payload["type"] == "custom_tool_call" {
                if before.is_some_and(|(submission, _)| submission.call_id == call_id) {
                    break;
                }
                if payload["name"] == "exec"
                    && payload["input"]
                        .as_str()
                        .is_some_and(|input| invokes_preflight(input, &self.command))
                    && let Some(at) = parse_time(&record)
                {
                    if pending.insert(call_id.to_owned(), at).is_some() {
                        return Err("native queued preflight call ID is ambiguous".into());
                    }
                }
            }
            if payload["type"] != "custom_tool_call_output" {
                continue;
            }
            let Some(called_at) = pending.remove(call_id) else {
                continue;
            };
            let Some(returned_at) = parse_time(&record) else {
                continue;
            };
            if before.is_some_and(|(_, queued_at)| returned_at > queued_at) {
                return Err(
                    "native queued preflight completed after the request was enqueued".into(),
                );
            }
            let Some(receipt) = preflight_receipt(&payload["output"])? else {
                continue;
            };
            if receipt["lane"] != self.lane
                || receipt["host"] != status["host"]
                || receipt["state_path"].as_str().map(Path::new) != Some(self.state)
                || receipt["store_id"] != status["store_id"]
                || receipt["occupied_units"] != SLOT_UNITS
                || receipt["sentinel_request_id"] != self.sentinel
                || !receipt["observed_at_ms"]
                    .as_i64()
                    .is_some_and(|at| (called_at..=returned_at).contains(&at))
            {
                return Err(
                    "native queued preflight returned a different queue, slot, or observation time"
                        .into(),
                );
            }
            if receipt["resolved_board"].as_str().map(Path::new) != Some(self.board) {
                return Err(format!(
                    "stock native queued preflight resolved ix-board to {}, expected {}",
                    receipt["resolved_board"],
                    self.board.display()
                ));
            }
            verified = Some(
                json!({"native_thread":session,"native_turn":turn,"tool_call_id":call_id,
                "tool_result_at_ms":returned_at,"resolved_board":receipt["resolved_board"],"preflight":receipt}),
            );
        }
        Ok(verified)
    }
}

fn invokes_preflight(input: &str, command: &str) -> bool {
    let bytes = input.as_bytes();
    let mut offset = 0;
    while let Some(&byte) = bytes.get(offset) {
        match byte {
            b'\'' | b'"' | b'`' => {
                offset += 1;
                while let Some(&next) = bytes.get(offset) {
                    offset += 1;
                    if next == byte {
                        break;
                    }
                    if next == b'\\' && offset < bytes.len() {
                        offset += 1;
                    }
                }
            }
            b'/' if bytes.get(offset + 1) == Some(&b'/') => {
                offset += bytes[offset..]
                    .iter()
                    .position(|byte| *byte == b'\n')
                    .unwrap_or(bytes.len() - offset);
            }
            b'/' if bytes.get(offset + 1) == Some(&b'*') => {
                offset += 2;
                offset += bytes[offset..]
                    .windows(2)
                    .position(|pair| pair == b"*/")
                    .map_or(bytes.len() - offset, |end| end + 2);
            }
            b't' if offset == 0
                || !bytes[offset - 1].is_ascii_alphanumeric()
                    && !b"_$.".contains(&bytes[offset - 1]) =>
            {
                if input[offset..]
                    .strip_prefix("tools.exec_command")
                    .is_some_and(|argument| exact_command_argument(argument, command))
                {
                    return true;
                }
                offset += 1;
            }
            _ => offset += 1,
        }
    }
    false
}

fn exact_command_argument(argument: &str, command: &str) -> bool {
    let object = argument
        .trim_start()
        .strip_prefix('(')
        .and_then(|argument| argument.trim_start().strip_prefix('{'));
    let Some((key, value)) = object.and_then(|object| object.split_once(':')) else {
        return false;
    };
    if !matches!(key.trim(), "cmd" | "\"cmd\"") {
        return false;
    }
    let value = value.trim_start();
    let mut literal = serde_json::Deserializer::from_str(value).into_iter::<String>();
    literal
        .next()
        .is_some_and(|result| result.is_ok_and(|actual| actual == command))
        && value[literal.byte_offset()..]
            .trim_start()
            .starts_with([',', '}'])
}

fn preflight_receipt(output: &Value) -> Result<Option<Value>, String> {
    let Some(parts) = output.as_array() else {
        return Ok(None);
    };
    let Some((header, results)) = parts.split_first() else {
        return Ok(None);
    };
    if header["type"] != "input_text"
        || !header["text"].as_str().is_some_and(|text| {
            text.starts_with("Script completed\n") && text.ends_with("\nOutput:\n")
        })
    {
        return Ok(None);
    }
    let mut receipts = Vec::new();
    for result in results.iter().filter(|part| part["type"] == "input_text") {
        if let Some(value) = result["text"]
            .as_str()
            .and_then(|text| serde_json::from_str(text).ok())
        {
            collect_preflight(value, &mut receipts, 0);
        }
    }
    if receipts.len() > 1 {
        return Err("native tool returned competing private queue preflight records".into());
    }
    Ok(receipts.pop())
}

fn collect_preflight(value: Value, receipts: &mut Vec<Value>, depth: usize) {
    if depth >= 8 {
        return;
    }
    if value["kind"] == PREFLIGHT_KIND {
        receipts.push(value);
    } else if let Value::Array(results) = value {
        for item in results {
            collect_preflight(item, receipts, depth + 1);
        }
    } else if let Value::Object(mut result) = value {
        if result.get("exit_code").is_some() {
            if result["exit_code"] == 0
                && let Some(output) = result["output"].as_str()
                && let Ok(value) = serde_json::from_str(output)
            {
                collect_preflight(value, receipts, depth + 1);
            }
        } else if result.get("status").is_some() {
            if result["status"] == "fulfilled"
                && let Some(value) = result.remove("value")
            {
                collect_preflight(value, receipts, depth + 1);
            }
        } else if let Some(value) = result.remove("result") {
            collect_preflight(value, receipts, depth + 1);
        }
    }
}

pub(super) fn queued_at(row: &Value) -> Result<i64, String> {
    if row["suspect"] != false
        || row["lifecycle_state"] != "queued"
        || !row["admitted_at_ms"].is_null()
        || !row["running_at_ms"].is_null()
        || !row["finished_at_ms"].is_null()
    {
        return Err("the exact private request is no longer independently verified queued".into());
    }
    row["queued_at_ms"]
        .as_i64()
        .filter(|at| *at > 0)
        .ok_or_else(|| "private queue row has no exact queue timestamp".into())
}

pub(super) fn observe(
    queue: &PrivateQueue,
    args: &LiveArgs,
    run: &Path,
    work: &Snapshot,
    since: i64,
    watcher: &Path,
    board: &Path,
    table: impl FnOnce(&str) -> std::io::Result<Output>,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut observed = None;
    let mut accepted = None;
    let expected = board
        .canonicalize()
        .map_err(|_| "pinned Board cannot be resolved")?;
    let evaluator = env::current_exe()
        .map_err(|error| format!("resolve the running fixture evaluator: {error}"))?;
    let preflight = QueuePreflight {
        command: preflight_command(&shell_word(path_arg(&evaluator)?), &args.lane),
        board: &expected,
        state: &queue.state,
        lane: &args.lane,
        sentinel: queue
            .sentinel
            .as_deref()
            .ok_or("private slot sentinel has no verified request")?,
    };
    let session = &work.binding.session;
    let poll = Duration::from_millis(args.interval_ms.min(1_000));
    let (request, queued, held_through, submission_turn) = loop {
        if Instant::now() >= deadline {
            return Err(
                "delayed fixture did not observe the exact request queued for 90 seconds".into(),
            );
        }
        let rollout = read_text(&args.rollout, "private native rollout")?;
        let rollout = wait_driver::whole_lines(&rollout);
        let status = queue.status()?;
        if !queue.sentinel_running(&status)? {
            return Err(
                "the private sentinel lost its slot before the exact queued observation completed"
                    .into(),
            );
        }
        let Some(submission) = submitted(
            rollout,
            session,
            since,
            &status,
            &args.lane,
            &args.ticket,
            None,
        )?
        else {
            preflight.read(rollout, session, since, None, &status)?;
            thread::sleep(poll);
            continue;
        };
        let request = &submission.request_id;
        let Some(build) = c1::attributed_build(&status, request, &args.lane, &args.ticket)? else {
            return Err(
                "native request receipt has no exact owner/ticket row in the private queue".into(),
            );
        };
        let queued = queued_at(build)?;
        let seen = status["observed_at_ms"]
            .as_i64()
            .filter(|at| *at >= queued)
            .ok_or("private ix-build status has no valid queue observation time")?;
        let identity = observed.get_or_insert_with(|| (request.clone(), queued, Instant::now()));
        if identity.0 != *request || identity.1 != queued || build["units"] != SLOT_UNITS {
            return Err("private queued request identity or reservation changed".into());
        }
        if !run.join("delayed-queued-first.json").exists() {
            if !status["events"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|event| {
                    event["kind"] == "transition"
                        && event["host"] == queue.machine
                        && event["owner"] == args.lane
                        && event["ticket"] == args.ticket
                        && event["request_id"] == *request
                        && event["state"] == "queued"
                        && event["observed_at_ms"].as_i64() == Some(queued)
                })
            {
                return Err("private ix-build did not retain its exact queued transition".into());
            }
            let native_probe = preflight.read(rollout, session, since, Some((&submission, queued)), &status)?
                .ok_or("native delayed build submission has no matching stock queue and Board preflight")?;
            retain(run, "native-board-resolution.json", &native_probe)?;
            retain(run, "delayed-queued-first.json", &status)?;
        }
        let digest = format!("{:x}", Sha256::digest(request.as_bytes()));
        let frames = read_text(watcher, "private enforcing Board watcher log")?;
        if let Some(candidate) = wait_driver::exact_queued_registration(
            wait_driver::whole_lines(&frames),
            &args.program,
            work,
            &digest,
            queued,
        )? && let Some(close) = closed_during_queue(&submission, &candidate, queued, seen)
            && c1::completed_wait_for_job(rollout, session, since, &digest[..16])?
                .0
                .is_some_and(|wait| wait.ticket == args.ticket && wait.wake == candidate["wake"])
        {
            let proof = json!({"closed_at_ms":close,"watcher_registration":candidate});
            if accepted.as_ref().is_some_and(|earlier: &Value| {
                earlier["watcher_registration"]["accepted_stop"] != candidate["accepted_stop"]
            }) {
                return Err("private queued wait has conflicting accepted Stop IDs".into());
            }
            accepted = Some(proof);
        }
        if queued_long_enough(seen, queued, build["queued_seconds"].as_f64())
            && identity.2.elapsed() >= Duration::from_millis(HOLD_MS as u64)
        {
            retain(run, "delayed-queued-before-release.json", &status)?;
            break (request.clone(), queued, seen, submission.turn_id);
        }
        thread::sleep(poll);
    };

    let released_at = queue.release()?;
    retain(
        run,
        "delayed-frozen-request.json",
        &json!({
            "request":request,"session":session,"submission_turn":submission_turn,
            "queued_at_ms":queued,"queued_through_ms":held_through,"released_at_ms":released_at,
            "queued_stop_candidate":accepted
        }),
    )?;
    let terminal = wait_terminal(queue, args, run, &request, queued, released_at, poll);
    let terminal_error = terminal.as_ref().err().map(String::as_str);
    let terminal = terminal.as_ref().ok();
    let rollout = read_text(&args.rollout, "private native rollout")?;
    let status = queue.status()?;
    let submission = submitted(
        wait_driver::whole_lines(&rollout),
        session,
        since,
        &status,
        &args.lane,
        &args.ticket,
        Some(&submission_turn),
    )?
    .filter(|run| run.request_id == request && run.turn_id == submission_turn)
    .ok_or("exact native submission turn did not survive delayed admission")?;
    let result = if accepted.is_some() && terminal.is_some() {
        let digest = format!("{:x}", Sha256::digest(request.as_bytes()));
        let deadline = Instant::now() + Duration::from_secs(45);
        while Instant::now() < deadline {
            let frames = read_text(watcher, "private enforcing Board watcher log")?;
            let current = read_text(&args.rollout, "private native rollout")?;
            let state = terminal
                .and_then(|build| build["lifecycle_state"].as_str())
                .unwrap_or_default();
            if wait_driver::terminal_time(&frames, args, session, since, state, Some(&digest))
                .is_some_and(|finished| wait_driver::continuation_input(&current, finished))
            {
                break;
            }
            thread::sleep(poll);
        }
        wait_driver::retain_table(run, "delayed-native", table(&request))
    } else {
        Err(if accepted.is_none() {
            "no authenticated waiting Stop and closed native turn were observed while the exact request was queued".into()
        } else {
            "the private build did not reach a verified terminal result in bounds".into()
        })
    };
    let observed_terminal = terminal.map_or("terminal=unavailable".to_owned(), |row| {
        format!(
            "admitted_at_ms={} running_at_ms={} terminal={} finished_at_ms={}",
            row["admitted_at_ms"],
            row["running_at_ms"],
            row["lifecycle_state"],
            row["finished_at_ms"],
        )
    });
    let mut summary = format!(
        "{} DELAYED-ADMISSION request={request} native_thread={session} native_turn={submission_turn} queued_ms_at_least={} {observed_terminal}\n",
        if result.is_ok() { "PASS" } else { "FAIL" },
        held_through - queued
    );
    if accepted.is_none() {
        let reason = result
            .as_ref()
            .err()
            .map(String::as_str)
            .unwrap_or_default();
        summary.push_str(&format!("FAIL C1 {reason}\nNO DATA C2/C3 no qualified queued wait and authenticated terminal wake\nNO DATA C5 no accepted queued wait to time\n"));
    } else if let Err(reason) = &result {
        summary.push_str(&format!("Queued wait qualification failed: {reason}\n"));
    }
    summary.push_str(&format!(
        "original_native_turn_completed_at_ms={} waiting_attempted={}\n",
        json!(submission.completed_at_ms),
        submission.waiting_attempted
    ));
    if let Some(error) = terminal_error {
        summary.push_str(&format!("ix-build terminal evidence {error}\n"));
    }
    write_once(&run.join("table-delayed-admission.txt"), summary.as_bytes())?;
    print!("{summary}");
    result
}

fn submitted(
    rollout: &str,
    session: &str,
    since: i64,
    status: &Value,
    lane: &str,
    ticket: &str,
    original_turn: Option<&str>,
) -> Result<Option<c1::SubmissionRun>, String> {
    let mut first = None;
    for run in c1::submitted_wait_runs(rollout, session)?
        .into_iter()
        .filter(|run| {
            run.started_at_ms >= since && original_turn.is_none_or(|turn| run.turn_id == turn)
        })
    {
        if c1::attributed_build(status, &run.request_id, lane, ticket)?.is_none() {
            continue;
        }
        if first.replace(run).is_some() {
            return Err("delayed fixture has competing native build submissions".into());
        }
    }
    Ok(first)
}

fn queued_long_enough(seen: i64, queued: i64, provider_seconds: Option<f64>) -> bool {
    seen.saturating_sub(queued) >= HOLD_MS
        && provider_seconds.is_some_and(|seconds| seconds >= HOLD_MS as f64 / 1_000.0)
}

fn closed_during_queue(
    run: &c1::SubmissionRun,
    candidate: &Value,
    queued: i64,
    through: i64,
) -> Option<i64> {
    let stop = candidate["accepted_stop"]["observed_at_ms"].as_i64()?;
    let stream = candidate["accepted_stop"]["stream_id"].as_str()?;
    let closed = run.completed_at_ms?;
    (!stream.is_empty()
        && run.waiting_attempted
        && queued <= run.submitted_at_ms
        && run.submitted_at_ms <= stop
        && stop <= closed
        && closed <= through)
        .then_some(closed)
}

fn wait_terminal(
    queue: &PrivateQueue,
    args: &LiveArgs,
    run: &Path,
    request: &str,
    queued: i64,
    released: i64,
    poll: Duration,
) -> Result<Value, String> {
    let deadline = Instant::now() + Duration::from_secs(180);
    let mut retained_admission = false;
    while Instant::now() < deadline {
        let status = queue.status()?;
        let row = c1::attributed_build(&status, request, &args.lane, &args.ticket)?
            .ok_or("exact delayed build is no longer in the private history")?;
        if row["suspect"] != false || row["queued_at_ms"].as_i64() != Some(queued) {
            return Err("exact delayed build has suspect or contradictory queue evidence".into());
        }
        if let Some(admitted) = row["admitted_at_ms"].as_i64() {
            if admitted < released || admitted.saturating_sub(queued) < HOLD_MS {
                return Err(
                    "private build was admitted before the observed 90-second queue hold ended"
                        .into(),
                );
            }
            if !retained_admission {
                retain(run, "delayed-admitted.json", &status)?;
                retained_admission = true;
            }
            if let Some(finished) = row["finished_at_ms"].as_i64() {
                if !row["running_at_ms"]
                    .as_i64()
                    .is_some_and(|running| (admitted..=finished).contains(&running))
                {
                    return Err("terminal delayed build has no ordered admission, running and completion times".into());
                }
                retain(run, "delayed-terminal.json", &status)?;
                return Ok(row.clone());
            }
        }
        thread::sleep(poll);
    }
    Err("exact delayed request did not reach a terminal build outcome within 180 seconds of release".into())
}

fn retain(run: &Path, name: &str, value: &Value) -> Result<(), String> {
    write_once(&run.join(name), value.to_string().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_requires_both_host_queue_age_and_producer_elapsed_time() {
        assert!(!queued_long_enough(90_999, 1_000, Some(90.0)));
        assert!(!queued_long_enough(91_000, 1_000, Some(89.999)));
        assert!(!queued_long_enough(91_000, 1_000, None));
        assert!(queued_long_enough(91_000, 1_000, Some(90.0)));
    }

    #[test]
    fn queued_or_closed_late_are_distinct_from_a_wait_accepted_during_queue() {
        let mut build = json!({"suspect":false,"lifecycle_state":"queued","queued_at_ms":100});
        assert_eq!(queued_at(&build), Ok(100));
        build["admitted_at_ms"] = json!(90100);
        assert!(queued_at(&build).is_err());
        let mut run = c1::SubmissionRun {
            request_id: "private:r2".into(),
            call_id: "call".into(),
            turn_id: "turn".into(),
            submitted_at_ms: 120,
            started_at_ms: 90,
            completed_at_ms: Some(160),
            observed_through_ms: 160,
            waiting_attempted: true,
        };
        let mut wake = json!({"accepted_stop":{"stream_id":"150-0","observed_at_ms":150}});
        assert_eq!(closed_during_queue(&run, &wake, 100, 90100), Some(160));
        wake["accepted_stop"]["observed_at_ms"] = json!(90101);
        assert_eq!(closed_during_queue(&run, &wake, 100, 90100), None);
        run.completed_at_ms = Some(90101);
        wake["accepted_stop"]["observed_at_ms"] = json!(150);
        assert_eq!(closed_during_queue(&run, &wake, 100, 90100), None);
        run.completed_at_ms = Some(160);
        wake["accepted_stop"] = Value::Null;
        assert_eq!(closed_during_queue(&run, &wake, 100, 90100), None);
    }

    #[test]
    fn only_the_exact_isolated_store_is_accepted() {
        let state = Path::new("/fixture/private-ix-build/state");
        let mut status =
            json!({"host":"titan","state_path":state,"store_id":"private", "capacity_units":4});
        assert!(verify_status(&status, state, "titan").is_ok());
        status["state_path"] = json!("/home/user/.ix/ix-build/state");
        assert!(verify_status(&status, state, "titan").is_err());
    }

    #[test]
    fn sentinel_receipt_matches_the_early_production_stderr_record() {
        let id = "242ff8a018248cf26afdf1c999fc6ed1:r1";
        let state = Path::new("/fixture/private-ix-build/state");
        let line = format!("request={id} output={}\n", state.display());
        let diagnostics = format!("ix-build: other diagnostic\n{line}ix-build: queued\n");
        assert_eq!(sentinel_receipt(&diagnostics, state), Ok(Some(id)));
        assert_eq!(sentinel_receipt(line.trim_end(), state), Ok(None));
        assert!(sentinel_receipt(&format!("{line}{line}"), state).is_err());
        assert!(sentinel_receipt(&line, Path::new("/default/state")).is_err());
    }

    #[test]
    fn exact_preflight_in_a_native_parallel_batch_must_precede_enqueue() {
        let lane = "titan:swm1500-check:lead";
        let state = Path::new("/fixture/private-ix-build/state");
        let board = Path::new("/approved/ix-board");
        let command = preflight_command("'/fixture/ix-board-lead-eval'", lane);
        let probe = QueuePreflight {
            command: command.clone(),
            board,
            state,
            lane,
            sentinel: "store:r1",
        };
        let status = json!({"host":"titan","store_id":"store"});
        let submission = c1::SubmissionRun {
            request_id: "store:r2".into(),
            call_id: "submit".into(),
            turn_id: "turn".into(),
            submitted_at_ms: 600,
            started_at_ms: 100,
            completed_at_ms: None,
            observed_through_ms: 600,
            waiting_attempted: false,
        };
        let receipt = |resolved: &Path| {
            json!({"kind":PREFLIGHT_KIND,"lane":lane,"host":"titan",
            "state_path":state,"store_id":"store","sentinel_request_id":"store:r1","occupied_units":4,
            "observed_at_ms":250,"resolved_board":resolved})
        };
        let result = |resolved: &Path, exit: i32| {
            json!({"type":"input_text","text":json!({
            "check":"fixture queue","result":{"status":"fulfilled","value":{
                "exit_code":exit,"output":format!("{}\n", receipt(resolved))
            }}
        }).to_string()})
        };
        let batch = |probe_command: &str| {
            format!(
                "const results = await Promise.allSettled([tools.exec_command({{cmd: \"printenv IX_BUILD_OWNER\"}}), tools.exec_command({{cmd: {}, max_output_tokens: 2500}})]); for (let i = 0; i < results.length; i++) text(JSON.stringify({{result: results[i]}}));",
                json!(probe_command),
            )
        };
        let rollout = |input: &str, receipt: Value, after_submit: bool| {
            let tool_output = json!({"type":"response_item","timestamp":"1970-01-01T00:00:00.300Z","payload":{
            "type":"custom_tool_call_output","call_id":"preflight","output":[
                {"type":"input_text","text":"Script completed\nWall time: 0 seconds\nOutput:\n"},
                {"type":"input_text","text":json!({"check":"owner","result":{"status":"fulfilled","value":{"exit_code":0,"output":lane}}}).to_string()},
                receipt
            ]}});
            let submit = json!({"type":"response_item","timestamp":"1970-01-01T00:00:00.400Z",
                "payload":{"type":"custom_tool_call","name":"exec","call_id":"submit","input":"tools.exec_command(...)"}});
            let mut rows = vec![
                json!({"type":"session_meta","payload":{"id":"thread"}}),
                json!({"type":"event_msg","timestamp":"1970-01-01T00:00:00.100Z","payload":{"type":"task_started","turn_id":"turn"}}),
                json!({"type":"response_item","timestamp":"1970-01-01T00:00:00.200Z","payload":{"type":"custom_tool_call","name":"exec","call_id":"preflight","input":input}}),
            ];
            if after_submit {
                rows.extend([submit, tool_output]);
            } else {
                rows.extend([tool_output, submit]);
            }
            rows.into_iter()
                .map(|row| row.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let evaluate = |rollout: &str, enqueued| {
            probe.read(
                rollout,
                "thread",
                100,
                Some((&submission, enqueued)),
                &status,
            )
        };
        let good = rollout(&batch(&command), result(board, 0), false);
        assert_eq!(
            evaluate(&good, 450).unwrap().unwrap()["resolved_board"],
            json!(board)
        );
        assert!(evaluate(&good, 290).is_err());
        let changed_path = batch(&format!("PATH=/incorrect {command}"));
        assert!(
            evaluate(&rollout(&changed_path, result(board, 0), false), 450)
                .unwrap()
                .is_none()
        );
        assert!(
            evaluate(
                &rollout(
                    &batch(&command),
                    result(Path::new("/wrong/ix-board"), 0),
                    false
                ),
                450
            )
            .is_err()
        );
        assert!(
            evaluate(&rollout(&batch(&command), result(board, 1), false), 450)
                .unwrap()
                .is_none()
        );
        assert!(
            evaluate(&rollout(&batch(&command), result(board, 0), true), 450)
                .unwrap()
                .is_none()
        );
        assert!(!invokes_preflight(
            &format!("text(`{}`);", batch(&command)),
            &command
        ));
    }

    #[test]
    fn original_turn_lookup_ignores_a_later_native_readback_of_the_same_request() {
        let request = "private:r2";
        let lane = "titan:swm1500-fixture:lead";
        let mut records = vec![json!({"type":"session_meta","payload":{"id":"thread"}})];
        for (turn, start, returned, end) in [
            (
                "original",
                "2026-12-30T09:00:00Z",
                "2026-12-30T09:00:01Z",
                "2026-12-30T09:00:10Z",
            ),
            (
                "wake",
                "2026-12-30T09:04:00Z",
                "2026-12-30T09:04:01Z",
                "2026-12-30T09:04:10Z",
            ),
        ] {
            records.extend([
                json!({"timestamp":start,"type":"event_msg","payload":{"type":"task_started","turn_id":turn}}),
                json!({"type":"response_item","payload":{"type":"function_call","call_id":turn}}),
                json!({"timestamp":returned,"type":"response_item","payload":{"type":"function_call_output","call_id":turn,"output":format!("request={request}")}}),
                json!({"timestamp":end,"type":"event_msg","payload":{"type":"task_complete","turn_id":turn}}),
            ]);
        }
        let rollout = records
            .into_iter()
            .map(|row| row.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let status =
            json!({"requests":[{"request_id":request,"ticket":FIXTURE_TICKET,"owner":lane}]});
        assert!(submitted(&rollout, "thread", 0, &status, lane, FIXTURE_TICKET, None).is_err());
        let original = submitted(
            &rollout,
            "thread",
            0,
            &status,
            lane,
            FIXTURE_TICKET,
            Some("original"),
        )
        .unwrap()
        .unwrap();
        assert_eq!(original.turn_id, "original");
        assert_eq!(original.request_id, request);
    }
}
