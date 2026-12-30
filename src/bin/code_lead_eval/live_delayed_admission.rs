// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Hold one production ix-build slot in a store shared only by this fixture.

use std::{
    env, fs,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{
    DECLARED_WAIT_TICKET, FIXTURE_TICKET, find_executable, lane_parts, output_json, read_text,
    wait_driver, write_once,
};
use crate::code_lead_eval::fixture_setup::wait_measure::WaitRun;
use crate::code_lead_eval::{c1, live_lane, live_wait::fixture_build};
use relay_work_wire::Snapshot;

const PRIVATE_NAME: &str = "private-ix-build";
const SLOT_UNITS: u64 = 4;
const HOLD_MS: i64 = 90_000;
const SENTINEL_LIMIT: Duration = Duration::from_secs(480);
const IO_LIMIT: Duration = Duration::from_secs(8);
const PREFLIGHT_KIND: &str = "swm1500-private-queue-preflight-v1";

pub(in crate::code_lead_eval) struct PrivateQueue {
    root: PathBuf,
    state: PathBuf,
    config: PathBuf,
    machine: String,
    lane: String,
    ticket: String,
    sentinel_owner: String,
    sentinel: Option<String>,
    supervisor: Option<Child>,
    cleaned: bool,
}

pub(in crate::code_lead_eval) fn private_paths(run: &Path) -> (PathBuf, PathBuf) {
    let directory = run.join(PRIVATE_NAME);
    (directory.join("state"), directory.join("policy.json"))
}

impl PrivateQueue {
    pub(in crate::code_lead_eval) fn new(
        run: &Path,
        scratch: &Path,
        lane: &str,
        ticket: &str,
    ) -> Result<Self, String> {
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
                "cargo_build_jobs":4, "rust_test_threads":4,
                "target_root":scratch.join("build-targets"), "tmpdir":scratch,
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
            ticket: ticket.into(),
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

    pub(in crate::code_lead_eval) fn env(&self) -> [(&'static str, String); 4] {
        [
            ("IX_BUILD_STATE", self.state.display().to_string()),
            ("IX_BUILD_CONFIG", self.config.display().to_string()),
            ("IX_BUILD_QUEUE", "off".into()),
            ("IX_SW1500_FIXTURE_TICKET", self.ticket.clone()),
        ]
    }

    pub(in crate::code_lead_eval) fn verify_native_environment(
        &self,
        process: &Value,
    ) -> Result<(), String> {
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

    pub(in crate::code_lead_eval) fn status(&self) -> Result<Value, String> {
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
                let reason = "private ix-build command exceeded its evidence deadline";
                return Err(match super::runtime::stop_child(&mut child) {
                    Ok(()) => reason.into(),
                    Err(cleanup) => format!("{reason}. {cleanup}"),
                });
            }
            thread::sleep(Duration::from_millis(25));
        }
    }

    pub(in crate::code_lead_eval) fn occupy(&mut self) -> Result<(), String> {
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
                &self.ticket,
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
        let row = c1::attributed_build(status, id, &self.sentinel_owner, &self.ticket)?;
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

    pub(in crate::code_lead_eval) fn cleanup(&mut self) -> Result<(), String> {
        let cancelled = self.cancel_owned();
        let stopped = self
            .supervisor
            .take()
            .map_or(Ok(()), |mut child| super::runtime::stop_child(&mut child));
        self.cleaned = true;
        match cancelled {
            Ok(status) => stopped.and_then(|()| retain(&self.root, "cleanup-status.json", &status)),
            Err(error) => super::require_fixture_proof([Err(error), stopped]),
        }
    }

    fn cancel_owned(&self) -> Result<Value, String> {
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
                return Ok(status);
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
                row["ticket"] == self.ticket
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

pub(in crate::code_lead_eval) fn fixture_queue_status(lane: &str) -> Result<Value, String> {
    if env::var("IX_BUILD_OWNER").as_deref() != Ok(lane) {
        return Err("native tool does not belong to the exact fixture owner".into());
    }
    verify_private_build_queue(lane)
}

pub(in crate::code_lead_eval) fn verify_private_build_queue(lane: &str) -> Result<Value, String> {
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
    let ticket = env::var("IX_SW1500_FIXTURE_TICKET")
        .ok()
        .filter(|ticket| matches!(ticket.as_str(), FIXTURE_TICKET | DECLARED_WAIT_TICKET))
        .ok_or("private queue has no exact fixture ticket")?;
    let parts = lane_parts(lane)?;
    let owner = format!("{}:{}:admission-slot", parts[0], parts[1]);
    let mut occupied = status["requests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| {
            row["owner"] == owner
                && row["ticket"] == ticket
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

pub(in crate::code_lead_eval) fn preflight_command(evaluator: &str, lane: &str) -> String {
    format!("{evaluator} fixture-queue-check --lane {lane}")
}

pub(in crate::code_lead_eval) fn queued_at(row: &Value) -> Result<i64, String> {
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

pub(in crate::code_lead_eval) fn observe(
    queue: &PrivateQueue,
    args: &WaitRun<'_>,
    run: &Path,
    work: &Snapshot,
    since: i64,
    watcher: &Path,
    table: impl FnOnce(&str, i64) -> std::io::Result<Output>,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(300);
    let mut observed = None;
    let mut accepted = None;
    let session = &work.binding.session;
    let poll = Duration::from_millis(args.interval_ms.min(1_000));
    let (request, queued, held_through) = loop {
        if Instant::now() >= deadline {
            return Err(if observed.is_none() {
                "the disposable delayed run contains no lane-owned exact-ticket build request"
                    .into()
            } else {
                "delayed fixture did not observe the exact request queued for 90 seconds".into()
            });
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
        let Some(selected) = fixture_build(&status, &args.lane, &args.ticket, since)? else {
            if observed.is_some() {
                return Err(
                    "the exact delayed fixture request disappeared from the private inventory"
                        .into(),
                );
            }
            thread::sleep(poll);
            continue;
        };
        let request = selected.id;
        let build = selected.row;
        let queued = queued_at(build)?;
        let seen = status["observed_at_ms"]
            .as_i64()
            .filter(|at| *at >= queued)
            .ok_or("private ix-build status has no valid queue observation time")?;
        let identity = observed.get_or_insert_with(|| (request.to_owned(), queued, Instant::now()));
        if identity.0 != request || identity.1 != queued || build["units"] != SLOT_UNITS {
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
                        && event["request_id"] == request
                        && event["state"] == "queued"
                        && event["observed_at_ms"].as_i64() == Some(queued)
                })
            {
                return Err("private ix-build did not retain its exact queued transition".into());
            }
            retain(run, "delayed-queued-first.json", &status)?;
        }
        let frames = read_text(watcher, "private enforcing Board watcher log")?;
        if let Some(candidate) = wait_driver::exact_queued_registration(
            wait_driver::whole_lines(&frames),
            &args.program,
            work,
            request,
            queued,
        )? && wait_driver::v2_provider_matches(&candidate, &status)
            && let Some(job) = candidate["job"].as_str()
            && let Some(wait) = c1::completed_wait_for_job(rollout, session, since, job)?.0
            && wait.ticket == args.ticket
            && wait.wake == candidate["wake"]
        {
            let (turn, closed) = c1::verify_queued_fixture_turn(&wait, session, queued)?;
            if closed_during_queue(closed, &candidate, queued, seen) {
                let proof = json!({"native_turn":turn,"closed_at_ms":closed,"watcher_registration":candidate});
                if accepted.as_ref().is_some_and(|earlier: &Value| {
                    earlier["watcher_registration"]["accepted_stop"] != candidate["accepted_stop"]
                }) {
                    return Err("private queued wait has conflicting accepted Stop IDs".into());
                }
                accepted = Some(proof);
            }
        }
        if queued_long_enough(seen, queued, build["queued_seconds"].as_f64())
            && identity.2.elapsed() >= Duration::from_millis(HOLD_MS as u64)
        {
            retain(run, "delayed-queued-before-release.json", &status)?;
            break (request.to_owned(), queued, seen);
        }
        thread::sleep(poll);
    };

    let released_at = queue.release()?;
    retain(
        run,
        "delayed-frozen-request.json",
        &json!({
            "request":request,"session":session,"fixture_started_at_ms":since,
            "queued_at_ms":queued,"queued_through_ms":held_through,"released_at_ms":released_at,
            "queued_stop_candidate":accepted
        }),
    )?;
    let terminal = wait_terminal(queue, args, run, &request, queued, since, released_at, poll);
    let terminal_error = terminal.as_ref().err().map(String::as_str);
    let terminal = terminal.as_ref().ok();
    let rollout = read_text(&args.rollout, "private native rollout")?;
    let submission = c1::fixture_turn_at(wait_driver::whole_lines(&rollout), session, queued)?;
    let submission_turn = submission
        .as_ref()
        .map_or("unavailable", |turn| turn.turn_id.as_str());
    let result = if accepted.is_some() && terminal.is_some() {
        let deadline = Instant::now() + Duration::from_secs(45);
        while Instant::now() < deadline {
            let frames = read_text(watcher, "private enforcing Board watcher log")?;
            let current = read_text(&args.rollout, "private native rollout")?;
            let state = terminal
                .and_then(|build| build["lifecycle_state"].as_str())
                .unwrap_or_default();
            if wait_driver::terminal_time(&frames, args, session, since, state, Some(&request))
                .is_some_and(|finished| wait_driver::continuation_input(&current, finished))
            {
                break;
            }
            thread::sleep(poll);
        }
        wait_driver::retain_table(run, "delayed-native", table(&request, queued))
    } else {
        Err(if accepted.is_none() {
            "no authenticated waiting Stop and closed native turn were observed while the exact request was queued".into()
        } else {
            "the private build did not reach a verified terminal result in bounds".into()
        })
    };
    let status = queue.status()?;
    if !fixture_build(&status, &args.lane, &args.ticket, since)?
        .is_some_and(|build| build.matches(&request, queued))
    {
        return Err("the frozen delayed request changed before fixture completion".into());
    }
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
        json!(submission.as_ref().and_then(|turn| turn.completed_at_ms)),
        json!(submission.as_ref().map(|turn| turn.waiting_attempted))
    ));
    if let Some(error) = terminal_error {
        summary.push_str(&format!("ix-build terminal evidence {error}\n"));
    }
    write_once(&run.join("table-delayed-admission.txt"), summary.as_bytes())?;
    print!("{summary}");
    result
}

fn queued_long_enough(seen: i64, queued: i64, provider_seconds: Option<f64>) -> bool {
    seen.saturating_sub(queued) >= HOLD_MS
        && provider_seconds.is_some_and(|seconds| seconds >= HOLD_MS as f64 / 1_000.0)
}

fn closed_during_queue(closed: i64, candidate: &Value, queued: i64, through: i64) -> bool {
    let stop = &candidate["accepted_stop"];
    stop["stream_id"].as_str().is_some_and(|id| !id.is_empty())
        && stop["observed_at_ms"]
            .as_i64()
            .is_some_and(|at| (queued..=closed).contains(&at))
        && closed <= through
}

fn wait_terminal(
    queue: &PrivateQueue,
    args: &WaitRun<'_>,
    run: &Path,
    request: &str,
    queued: i64,
    since: i64,
    released: i64,
    poll: Duration,
) -> Result<Value, String> {
    let deadline = Instant::now() + Duration::from_secs(180);
    let mut retained_admission = false;
    while Instant::now() < deadline {
        let status = queue.status()?;
        let selected = fixture_build(&status, &args.lane, &args.ticket, since)?
            .ok_or("exact delayed build is no longer in the private history")?;
        let row = selected.row;
        if !selected.matches(request, queued) || row["suspect"] != false {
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
        let mut wake = json!({"accepted_stop":{"stream_id":"150-0","observed_at_ms":150}});
        assert!(closed_during_queue(160, &wake, 100, 90100));
        wake["accepted_stop"]["observed_at_ms"] = json!(90101);
        assert!(!closed_during_queue(160, &wake, 100, 90100));
        wake["accepted_stop"]["observed_at_ms"] = json!(150);
        assert!(!closed_during_queue(90101, &wake, 100, 90100));
        wake["accepted_stop"] = Value::Null;
        assert!(!closed_during_queue(160, &wake, 100, 90100));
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
}
