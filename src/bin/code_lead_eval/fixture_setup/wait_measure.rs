// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Measured waits on the session already prepared by the shared Fleet setup.

use std::{
    env, fs,
    io::Read,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    time::Duration,
};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    preflight::{APPROVED_WAIT_WRITERS, ApprovedWaitWriter},
    run::PreparedNative,
    run_legacy_config,
};
pub(crate) use crate::code_lead_eval::live::wait_driver::Check as WaitCheck;
use crate::code_lead_eval::{
    live::{
        self, declared_wait,
        delayed_admission::{self, PrivateQueue},
        native_watcher::NativeWatcher,
        path_arg, require_fixture_proof, restart_driver, shell_word, wait_driver, write_once,
    },
    live_wait::fixture_build,
};
const INCOMPATIBLE_WRITER_BOARD: &str =
    "53b49ad504d2d868a6a15d03bf3a775a6a42cee4ee07e9aef9f5a78d808ea584";

pub(crate) fn wait_writer_gate(
    options: &WaitOptions,
    dry: bool,
    verified_board_sha256: &str,
) -> Result<(), String> {
    verify_approved_writer(options, dry, verified_board_sha256, APPROVED_WAIT_WRITERS)
}

fn verify_approved_writer(
    options: &WaitOptions,
    dry: bool,
    verified_board_sha256: &str,
    approved_writers: &[ApprovedWaitWriter<'_>],
) -> Result<(), String> {
    if dry || !options.declared() {
        return Ok(());
    }
    if verified_board_sha256 == INCOMPATIBLE_WRITER_BOARD {
        return Err("C measurement is blocked on SWM-1389: Board 37d577c2 has no native Assigned-to-Building writer".into());
    }
    let evidence = options.writer_evidence.as_ref().ok_or(
        "C measurement requires approved native writer evidence for the exact Board pin (SWM-1389)",
    )?;
    let approval = approved_writers
        .iter()
        .find(|approval| {
            approval.board_sha256 == verified_board_sha256
                && approval.evidence_sha256 == evidence.sha256
        })
        .ok_or(
            "C measurement requires a registered Board and native writer evidence pair (SWM-1389)",
        )?;
    evidence.verify(approval)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WriterEvidencePin {
    path: PathBuf,
    sha256: String,
}

impl WriterEvidencePin {
    fn verify(&self, approval: &ApprovedWaitWriter<'_>) -> Result<(), String> {
        const MAX_BYTES: u64 = 16 * 1024 * 1024;
        let mut raw = Vec::new();
        if !self.path.is_absolute() {
            return Err("approved native writer evidence requires an absolute local path".into());
        }
        fs::File::open(&self.path)
            .and_then(|file| {
                if !file.metadata()?.is_file() {
                    return Err(std::io::Error::other(
                        "native writer evidence must be a regular file",
                    ));
                }
                file.take(MAX_BYTES + 1).read_to_end(&mut raw)
            })
            .map_err(|error| format!("read approved native writer evidence: {error}"))?;
        if raw.len() as u64 > MAX_BYTES
            || format!("{:x}", Sha256::digest(&raw)) != approval.evidence_sha256
        {
            return Err("approved native writer evidence digest or length changed".into());
        }
        let proof: Value = serde_json::from_slice(&raw)
            .map_err(|error| format!("decode approved native writer evidence: {error}"))?;
        verify_writer_observation(&proof, approval.board_sha256)
    }
}

fn verify_writer_observation(proof: &Value, board_sha256: &str) -> Result<(), String> {
    let assigned = &proof["assigned"];
    let building = &proof["building"];
    let transition = &building["transition"];
    let identity = &assigned["binding"];
    let exact = |value: &Value| value.as_str().is_some_and(|value| !value.is_empty());
    let ticket = assigned["ticket"]
        .as_str()
        .filter(|ticket| ix_board::work_scope::is_ticket_identifier(ticket))
        .ok_or("native writer evidence has no exact ticket")?;
    let lane = assigned["lane"]
        .as_str()
        .ok_or("native writer evidence has no exact lane")?;
    let machine = live::lane_parts(lane)?[0];
    if proof["schema"] != 1
        || proof["board_sha256"] != board_sha256
        || !exact(&assigned["case_id"])
        || !exact(&assigned["program"])
        || !exact(&assigned["scope_revision"])
        || !exact(&identity["session"])
        || !exact(&identity["pane"])
        || identity["address"] != lane
        || identity["machine"] != machine
        || identity["process_id"].as_u64().is_none_or(|pid| pid == 0)
        || assigned["state"] != "Assigned"
        || building["state"] != "Building"
        || assigned["revision"]
            .as_u64()
            .filter(|revision| *revision > 0)
            .and_then(|revision| revision.checked_add(1))
            .is_none_or(|revision| building["revision"] != revision)
        || [
            "case_id",
            "program",
            "lane",
            "ticket",
            "binding",
            "scope_revision",
            "scope_set_at_ms",
            "assignment_epoch_ms",
        ]
        .iter()
        .any(|field| assigned[*field] != building[*field])
        || transition["from"] != "Assigned"
        || transition["to"] != "Building"
        || transition["operation"] != "start_build"
        || !exact(&transition["actor"])
    {
        return Err("approved writer evidence does not bind an exact native Assigned-to-Building transition to this Board".into());
    }
    let epoch = assigned["assignment_epoch_ms"]
        .as_i64()
        .filter(|value| *value > 0)
        .ok_or("native writer evidence lacks its exact assignment epoch")?;
    let scope = assigned["scope_set_at_ms"]
        .as_i64()
        .filter(|value| *value >= epoch)
        .ok_or("native writer evidence lacks its exact assignment scope timestamp")?;
    let build = fixture_build(&proof["build_status"], lane, ticket, scope)?
        .ok_or("native writer evidence lacks its independent ix-build request")?;
    let request_evidence = format!("ix-build:{}", build.id);
    let observed = proof["build_status"]["observed_at_ms"].as_i64();
    let active = match build.row["lifecycle_state"].as_str() {
        Some("queued") => delayed_admission::queued_at(build.row).is_ok(),
        Some("running") => build.row["running_at_ms"].as_i64().is_some_and(|at| {
            build.queued_at_ms <= at && observed.is_some_and(|limit| at <= limit)
        }),
        _ => false,
    };
    if proof["request_id"] != build.id
        || proof["build_status"]["host"] != machine
        || build.row["suspect"] != false
        || !build.row["finished_at_ms"].is_null()
        || !active
        || transition["at_ms"].as_i64().is_none_or(|at| {
            at < build.queued_at_ms
                || observed.is_none_or(|observed| observed < at)
                || assigned["transition"]["at_ms"]
                    .as_i64()
                    .is_none_or(|assigned_at| !(scope..=build.queued_at_ms).contains(&assigned_at))
        })
        || !transition["evidence"].as_array().is_some_and(|references| {
            references
                .iter()
                .any(|reference| reference == &request_evidence)
        })
    {
        return Err(
            "approved native writer transition does not bind the exact active build request".into(),
        );
    }
    Ok(())
}

impl WaitOptions {
    pub(crate) fn declared(&self) -> bool {
        declared(self.wait_check)
    }
}

fn declared(check: WaitCheck) -> bool {
    matches!(check, WaitCheck::Short | WaitCheck::DelayedAdmission)
}

pub(super) fn run_legacy_live(args: live::LiveArgs) -> Result<(), String> {
    let manifest = args.fixture_launch.as_deref().ok_or(
        "measured live runs require --fixture-launch with the approved shared native role and Fleet case inputs",
    )?;
    let mut config: Value = serde_json::from_slice(
        &fs::read(manifest)
            .map_err(|error| format!("read approved shared fixture manifest: {error}"))?,
    )
    .map_err(|error| format!("decode approved shared fixture manifest: {error}"))?;
    let root = args
        .role_definition
        .parent()
        .ok_or("measured live output lacks its private run root")?;
    let workspace = live::lane_parts(&args.lane)?[1];
    let expected_checkout = live::git_output(&args.fixture_source, ["rev-parse", "HEAD"])?;
    verify_alias_scope(&config, args.scenario, &args.ticket)?;
    if config["root"].as_str().map(Path::new) != Some(root)
        || config["board"].as_str().map(Path::new) != Some(args.board.as_path())
        || config["checkout_revision"] != expected_checkout.trim()
        || config["lead_role"]["model"].as_str() != args.model.as_deref()
        || config["workspace"] != workspace
        || config["program"] != args.program
        || args.lane != format!("titan:{workspace}:lead")
    {
        return Err("legacy live arguments and the approved shared fixture disagree on checkout, pins, role or scope".into());
    }
    if let Some(pins) = args.relay_pins()? {
        verify_relay_alias(&config["relay_pins"], pins)?;
    }
    if let (Some(table), Some(pin)) = (&args.table, &args.table_sha256) {
        let digest = |path: &Path| {
            fs::read(path)
                .map(|bytes| format!("{:x}", Sha256::digest(bytes)))
                .map_err(|error| format!("read exact fixture evaluator pin: {error}"))
        };
        let running = env::current_exe()
            .map_err(|error| format!("resolve shared fixture evaluator: {error}"))?;
        if digest(table)? != *pin || digest(&running)? != *pin {
            return Err("legacy table pin must identify the same exact evaluator as this shared fixture runner".into());
        }
    }
    match args.scenario {
        live::Scenario::Wait => {
            let check = match args.wait_check {
                WaitCheck::Short => "short",
                WaitCheck::LongAndFailed => "long_and_failed",
                WaitCheck::Restart => "restart",
                WaitCheck::DelayedAdmission => "delayed_admission",
            };
            if config["wait"]["wait_check"] != check
                || config["wait"]["dry"].as_bool() == Some(true)
            {
                return Err(
                    "the approved shared manifest must select the requested measured wait check"
                        .into(),
                );
            }
            config["wait"]["samples"] = json!(args.samples);
            config["wait"]["interval_ms"] = json!(args.interval_ms);
        }
        live::Scenario::D1 | live::Scenario::D2 => {
            config["legacy_blocked_tables"] = json!(true);
            config["legacy_blocked_observation"] = json!({
                "samples":args.samples,"interval_ms":args.interval_ms,
            });
        }
        _ => {
            return Err(
                "legacy live scenario does not match its approved shared fixture profile".into(),
            );
        }
    }
    let result = run_legacy_config(config, "run");
    let retained = [
        ("lead.jsonl", &args.rollout),
        ("lead-role.json", &args.role_definition),
    ]
    .into_iter()
    .try_for_each(|(name, target)| {
        let source = root.join(name);
        if source != *target && source.is_file() {
            fs::hard_link(&source, target).map_err(|error| {
                format!("retain legacy live output {}: {error}", target.display())
            })?;
        }
        Ok(())
    });
    require_fixture_proof([result, retained])
}

fn verify_alias_scope(
    config: &Value,
    scenario: live::Scenario,
    ticket: &str,
) -> Result<(), String> {
    let scope = config["tickets"].as_array().map(Vec::as_slice);
    let matched = match (scenario, scope) {
        (live::Scenario::Wait, Some([first])) => config["scenario"] == "due" && first == ticket,
        (live::Scenario::D1, Some([first])) => {
            config["scenario"] == "blocked" && config["wait"].is_null() && first == ticket
        }
        (live::Scenario::D2, Some([first, second])) => {
            config["scenario"] == "blocked"
                && config["wait"].is_null()
                && first == ticket
                && second
                    .as_str()
                    .is_some_and(|next| next != ticket && live::canonical_fixture_ticket(next))
        }
        _ => false,
    };
    if !matched || !live::canonical_fixture_ticket(ticket) {
        return Err("--ticket and scenario must match the approved shared fixture's exact ordered ticket scope".into());
    }
    Ok(())
}

fn verify_relay_alias(config: &Value, pins: live::RelayPins<'_>) -> Result<(), String> {
    for (name, (path, pin)) in [("agent_msg", pins.cli), ("relay_watcher", pins.watcher)] {
        let verified_path = config[name]
            .as_str()
            .map(Path::new)
            .ok_or_else(|| format!("approved shared fixture manifest lacks Relay {name}"))?;
        if config[format!("{name}_sha256")] != pin || verified_path != path {
            return Err(format!(
                "legacy Relay {name} executable or digest differs from the approved shared fixture"
            ));
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WaitOptions {
    pub(crate) wait_check: WaitCheck,
    #[serde(default)]
    pub(crate) dry: bool,
    #[serde(default)]
    pub(crate) writer_evidence: Option<WriterEvidencePin>,
    /// Use the configured Board-managed submission for the native Assigned case.
    #[serde(default)]
    pub(crate) managed_build: bool,
    #[serde(default = "default_samples")]
    pub(crate) samples: u8,
    #[serde(default = "default_interval")]
    pub(crate) interval_ms: u64,
}

const fn default_samples() -> u8 {
    60
}

const fn default_interval() -> u64 {
    3_000
}

pub(in crate::code_lead_eval) struct WaitRun<'a> {
    pub(in crate::code_lead_eval) root: &'a Path,
    pub(in crate::code_lead_eval) rollout: &'a Path,
    pub(in crate::code_lead_eval) program: &'a str,
    pub(in crate::code_lead_eval) lane: &'a str,
    pub(in crate::code_lead_eval) ticket: &'a str,
    pub(in crate::code_lead_eval) wait_check: WaitCheck,
    pub(in crate::code_lead_eval) samples: u8,
    pub(in crate::code_lead_eval) interval_ms: u64,
}

impl WaitRun<'_> {
    pub(in crate::code_lead_eval) fn declared(&self) -> bool {
        declared(self.wait_check)
    }
}

pub(crate) struct WaitResources {
    queue: Option<PrivateQueue>,
    setup_started: i64,
    ticket: String,
    declared: bool,
}

pub(crate) fn private_wait_checkout(
    root: &Path,
    approved_source: &Path,
    approved_revision: &str,
) -> Result<PathBuf, String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("resolve private wait run: {error}"))?;
    let scratch = root.join("t");
    let metadata = fs::symlink_metadata(&scratch)
        .map_err(|error| format!("verify run-owned wait scratch: {error}"))?;
    if !metadata.file_type().is_dir() || metadata.permissions().mode() & 0o077 != 0 {
        return Err("the wait checkout requires an owner-only run scratch directory".into());
    }
    let source = approved_source
        .canonicalize()
        .map_err(|error| format!("resolve the approved wait checkout source: {error}"))?;
    if source.starts_with(&root)
        || approved_revision.len() != 40
        || !approved_revision
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(
            "the approved wait checkout must be outside the run and pinned to a full commit".into(),
        );
    }
    let origin = format!("https://github.com/{}.git", super::REPO);
    verify_wait_checkout_pin(&source, approved_revision, &origin)?;
    let checkout = scratch.join("wait-checkout");
    if checkout.exists() {
        return Err("the private wait checkout already exists".into());
    }
    let clone = live::fixture_git()
        .args(["clone", "--no-local", "--no-checkout", "--"])
        .arg(&source)
        .arg(&checkout)
        .output()
        .map_err(|error| format!("clone the approved wait checkout: {error}"))?;
    live::require_success("clone the approved wait checkout", &clone)?;
    live::git_output(&checkout, ["checkout", "--detach", approved_revision])?;
    live::git_output(&checkout, ["remote", "set-url", "origin", &origin])?;
    verify_wait_checkout_pin(&source, approved_revision, &origin)?;
    verify_wait_checkout_pin(&checkout, approved_revision, &origin)?;
    retain(
        &root,
        "wait-checkout-source.json",
        &json!({
            "source":source,"checkout":checkout,"head":approved_revision,"origin":origin,
        }),
    )?;
    Ok(checkout)
}

fn verify_wait_checkout_pin(checkout: &Path, revision: &str, origin: &str) -> Result<(), String> {
    let head = live::git_output(checkout, ["rev-parse", "HEAD"])?;
    let remote = live::git_output(checkout, ["remote", "get-url", "origin"])?;
    if head.trim() != revision || remote.trim() != origin {
        return Err(
            "wait checkout does not have the exact approved HEAD and repository origin".into(),
        );
    }
    Ok(())
}

impl WaitResources {
    pub(crate) fn prepare(
        options: &WaitOptions,
        root: &Path,
        checkout: &Path,
        lane: &str,
        ticket: &str,
    ) -> Result<Self, String> {
        if !live::canonical_fixture_ticket(ticket)
            || !live::lane_parts(lane)?[1].starts_with("swm1500-")
            || !(1..=60).contains(&options.samples)
            || !(100..=10_000).contains(&options.interval_ms)
        {
            return Err("wait profile requires its exact fixture ticket, lane and bounded observation window".into());
        }
        let root = root
            .canonicalize()
            .map_err(|error| format!("resolve private wait run: {error}"))?;
        let expected = root.join("t/wait-checkout");
        if checkout != expected
            || checkout.canonicalize().ok().as_deref() != Some(expected.as_path())
        {
            return Err("the wait fixture can add tests only to its fresh private checkout".into());
        }
        wait_driver::add_wait_tests(checkout)?;
        let queue = (options.wait_check == WaitCheck::DelayedAdmission)
            .then(|| PrivateQueue::new(&root, &root.join("t"), lane, ticket))
            .transpose()?;
        Ok(Self {
            queue,
            setup_started: ix_board::work_scope::now_ms(),
            ticket: ticket.into(),
            declared: options.declared(),
        })
    }

    pub(crate) fn env(&self) -> Vec<(&'static str, String)> {
        let mut env = Vec::new();
        if let Some(queue) = &self.queue {
            env.extend(queue.env());
        }
        if self.declared {
            env.push(("IX_RELAY_CODEX_WAKE_ROUTE", "scoped".into()));
        }
        env
    }

    pub(crate) fn cleanup(&mut self) -> Result<(), String> {
        self.queue.as_mut().map_or(Ok(()), PrivateQueue::cleanup)
    }

    fn status(&self) -> Result<Value, String> {
        match &self.queue {
            Some(queue) => queue.status(),
            None => crate::code_lead_eval::live_lane::build_status(),
        }
    }

    fn reject_prior_build(&self, run: &WaitRun<'_>, cutoff: Option<i64>) -> Result<(), String> {
        let status = self.status()?;
        if let Some(cutoff) = cutoff {
            let rows =
                live::pre_input_builds(&status, run.lane, run.ticket, self.setup_started, cutoff)?;
            retain(
                run.root,
                "wait-pre-input-build-audit.json",
                &json!({
                    "lane":run.lane,"ticket":run.ticket,"store_id":status["store_id"],
                    "setup_started_at_ms":self.setup_started,"native_input_at_ms":cutoff,
                    "observed_at_ms":status["observed_at_ms"],"pre_input_requests":rows,
                }),
            )?;
            if !rows.is_empty() {
                return Err(
                    "Fleet setup submitted a fixture request before the measured native input"
                        .into(),
                );
            }
        } else {
            match fixture_build(&status, run.lane, run.ticket, self.setup_started) {
                Ok(Some(build)) => {
                    retain(run.root, "wait-prework-request.json", build.row)?;
                    return Err(format!(
                        "Fleet setup submitted {} before the measured prompt",
                        build.id
                    ));
                }
                Ok(None) => {}
                Err(error) => {
                    let candidates: Vec<_> = status["requests"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|row| {
                            row["owner"] == run.lane
                                && row["ticket"] == run.ticket
                                && row["queued_at_ms"]
                                    .as_i64()
                                    .is_some_and(|at| at >= self.setup_started)
                        })
                        .collect();
                    retain(
                        run.root,
                        "wait-prework-request.json",
                        &json!({"error":error,"requests":candidates}),
                    )?;
                    return Err(error);
                }
            }
        }
        Ok(())
    }
}

pub(crate) fn measure(
    prepared: &PreparedNative<'_>,
    options: &WaitOptions,
    resources: &mut WaitResources,
    after_measurement: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let runtime = prepared.runtime;
    let ticket = resources.ticket.clone();
    let run = WaitRun {
        root: runtime.root(),
        rollout: prepared.rollout,
        program: runtime.program(),
        lane: runtime.lane(),
        ticket: &ticket,
        wait_check: options.wait_check,
        samples: options.samples,
        interval_ms: options.interval_ms,
    };
    measure_inner(prepared, options, &run, resources, after_measurement)
}

fn measure_inner(
    prepared: &PreparedNative<'_>,
    options: &WaitOptions,
    run: &WaitRun<'_>,
    resources: &mut WaitResources,
    after_measurement: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let runtime = prepared.runtime;
    let fleet_boundary = declared_wait::fleet::verify_quiet_boundary(prepared, || {
        resources.reject_prior_build(run, None)
    })?;
    resources.reject_prior_build(run, None)?;

    let declared = run.declared();
    if declared && !options.dry {
        let board = fs::read(runtime.board_path())
            .map_err(|error| format!("read staged C Board pin: {error}"))?;
        wait_writer_gate(
            options,
            options.dry,
            &format!("{:x}", Sha256::digest(board)),
        )?;
    }
    let log = run.root.join("board-watcher.jsonl");
    let mut watcher = NativeWatcher::bind_socket(run.root.join("t/c-wait.sock"))?;
    let result = (|| {
        let case_id = if declared {
            Some(declared_wait::Plan::write(
                prepared,
                run.ticket,
                resources.queue.is_some(),
                options.managed_build,
            )?)
        } else {
            None
        };
        let supervisor = [
            shell_word(path_arg(runtime.evaluator_path())?),
            "fixture-native-watcher".into(),
            "--socket".into(),
            shell_word(path_arg(watcher.socket())?),
            "--board".into(),
            shell_word(path_arg(runtime.board_path())?),
            "--program".into(),
            shell_word(run.program),
            "--lane".into(),
            shell_word(run.lane),
            "--log".into(),
            shell_word(path_arg(&log)?),
        ]
        .join(" ");
        runtime
            .native_shell(prepared.coordinator_pane, &supervisor)
            .map_err(|error| error.to_string())?;
        let timeout = Duration::from_millis(u64::from(run.samples) * run.interval_ms);
        if declared {
            watcher
                .authorize_declared(timeout)
                .map_err(|error| declared_wait::setup_error(run.root, error))?;
            declared_wait::wait_for_scoped_consumer(run.root)?;
        } else {
            watcher.authorize(timeout)?;
        }
        wait_for_watcher(run, &log)?;
        let fleet_boundary = declared_wait::fleet::confirm_quiet_tail(prepared, &fleet_boundary)?;
        let current = runtime
            .native_work(run.lane)
            .map_err(|error| error.to_string())?;
        let binding = &current["binding"];
        if binding["address"] != run.lane
            || binding["pane"] != prepared.lead_pane
            || binding["session"] != prepared.session
            || binding["kind"] != "codex"
            || current["scope"]["set_at_ms"] != prepared.scope_timestamp
        {
            return Err(
                "the shared Fleet binding or scope changed before the measured wait gate".into(),
            );
        }
        resources.reject_prior_build(run, None)?;
        if options.dry {
            return retain(
                run.root,
                "wait-dry-preflight.json",
                &json!({
                    "program":run.program,"lane":run.lane,"ticket":run.ticket,"session":prepared.session,
                    "fleet_original":prepared.original,"fleet_turn":prepared.turn,"scope_revision":prepared.scope_revision,
                    "measured_prompt_sent":false,"pre_input_request":false,"held_slot":false,
                }),
            );
        }
        if let Some(queue) = &mut resources.queue {
            queue.occupy()?;
        }
        let board = shell_word(path_arg(runtime.board_path())?);
        let evaluator = shell_word(path_arg(runtime.evaluator_path())?);
        let prompt = if options.managed_build {
            let case = case_id
                .as_deref()
                .ok_or("managed wait requires a declared Assigned case")?;
            wait_driver::managed_prompt(run, &board, &evaluator, case)
        } else {
            wait_driver::prompt(run, &board, &evaluator)
        };
        write_once(&run.root.join("worker-prompt.txt"), prompt.as_bytes())?;
        runtime
            .prompt("lead", &prompt)
            .map_err(|error| error.to_string())?;
        let started = declared_wait::fleet::observe_input(prepared, &fleet_boundary, &prompt)?;
        resources.reject_prior_build(run, Some(started))?;
        if declared {
            declared_wait::begin(run.root, started)?;
        }
        let table_path = table_environment(prepared)?;
        let command = |checks: &str| {
            let mut command = runtime.command(runtime.evaluator_path());
            command
                .args([
                    "run",
                    "--program",
                    run.program,
                    "--lane",
                    run.lane,
                    "--only",
                    checks,
                    "--watcher-log",
                ])
                .arg(&log)
                .env("PATH", &table_path)
                .envs(resources.env());
            command
        };
        let snapshot = || -> Result<relay_work_wire::Snapshot, String> {
            let value = runtime
                .native_work(run.lane)
                .map_err(|error| error.to_string())?;
            let binding = &value["binding"];
            if binding["session"] != prepared.session
                || binding["address"] != run.lane
                || binding["pane"] != prepared.lead_pane
                || binding["kind"] != "codex"
            {
                return Err("wait fixture lost the exact shared native lead binding".into());
            }
            serde_json::from_value(value)
                .map_err(|error| format!("decode shared wait work: {error}"))
        };
        if let Some(queue) = &resources.queue {
            let binding = snapshot()?;
            return delayed_admission::observe(
                queue,
                run,
                run.root,
                &binding,
                started,
                &log,
                |request, queued| {
                    command("C1,C2,C3")
                        .args([
                            "--wait-request",
                            request,
                            "--queued-wait",
                            "--fixture-queue-window",
                        ])
                        .arg(started.to_string())
                        .arg(queued.to_string())
                        .output()
                },
            );
        }
        if run.wait_check == WaitCheck::Restart {
            return restart_driver::observe(
                run,
                run.root,
                prepared.session,
                started,
                &log,
                snapshot,
                || {
                    runtime
                        .resume_wait_lead(prepared)
                        .map_err(|error| error.to_string())
                },
                |capture| {
                    runtime
                        .command(runtime.evaluator_path())
                        .args([
                            "check",
                            "--only",
                            "A3",
                            "--program",
                            run.program,
                            "--lane",
                            run.lane,
                            "--ticket",
                            run.ticket,
                            "--session",
                            prepared.session,
                            "--lifecycle-capture",
                        ])
                        .arg(capture)
                        .output()
                },
            );
        }
        wait_driver::observe(
            run,
            run.root,
            prepared.session,
            started,
            &log,
            |checks, selection| {
                let mut command = command(checks);
                if let Some((request, queued)) = selection {
                    command
                        .args(["--wait-request", request, "--fixture-queue-window"])
                        .arg(started.to_string())
                        .arg(queued.to_string());
                }
                command.output()
            },
        )
    })();
    require_fixture_proof([result.and_then(|()| after_measurement()), watcher.close()])
}

fn wait_for_watcher(run: &WaitRun<'_>, log: &Path) -> Result<(), String> {
    for _ in 0..run.samples {
        if let Ok(source) = fs::read_to_string(log) {
            if wait_driver::whole_lines(&source).lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()).any(|frame| {
                frame["program"] == run.program && frame["complete"] == true
                    && matches!(frame["recovery"].as_array().map(Vec::as_slice), Some([row]) if row["lane"] == run.lane)
            }) {
                return Ok(());
            }
        }
        std::thread::sleep(Duration::from_millis(run.interval_ms));
    }
    Err("native wait watcher did not identify the exact shared fixture lane".into())
}

pub(super) fn report_legacy_blocked(prepared: &PreparedNative<'_>) -> Result<(), String> {
    use std::io::Write;

    let runtime = prepared.runtime;
    let root = runtime.root();
    let identity = fs::read(root.join("scope-identity.json"))
        .map_err(|error| format!("read the exact legacy blocked scope: {error}"))?;
    let identity: Value = serde_json::from_slice(&identity)
        .map_err(|error| format!("decode the exact legacy blocked scope: {error}"))?;
    if identity["program"] != runtime.program() || identity["lane"] != runtime.lane() {
        return Err("legacy blocked reporting scope differs from the prepared native lane".into());
    }
    let check = match identity["tickets"].as_array().map(Vec::as_slice) {
        Some([_]) => "D1",
        Some([_, _]) => "D2",
        _ => return Err("legacy blocked reporting lacks its exact prepared ticket order".into()),
    };
    let path = table_environment(prepared)?;
    let mut results = Vec::new();
    for attempt in 1..=3 {
        println!("Disposable table {attempt}");
        let started_at_ms = ix_board::work_scope::now_ms();
        let output = runtime
            .command(runtime.evaluator_path())
            .args([
                "run",
                "--program",
                runtime.program(),
                "--lane",
                runtime.lane(),
            ])
            .env("PATH", &path)
            .output();
        let finished_at_ms = ix_board::work_scope::now_ms();
        let file = |extension| root.join(format!("table-{attempt}.{extension}"));
        match output {
            Ok(output) => {
                results.push(write_once(&file("txt"), &output.stdout));
                results.push(write_once(&file("stderr"), &output.stderr));
                results.push(write_once(&file("json"), json!({"check":check,"started_at_ms":started_at_ms,
                    "finished_at_ms":finished_at_ms,"exit_code":output.status.code(),"success":output.status.success()})
                    .to_string().as_bytes()));
                results.push(
                    std::io::stdout()
                        .write_all(&output.stdout)
                        .map_err(|error| format!("display named legacy table {attempt}: {error}")),
                );
                if !output.status.success() {
                    results.push(Err(format!(
                        "named {check} table {attempt} exited with {}",
                        output.status
                    )));
                }
            }
            Err(error) => {
                results.push(write_once(&file("stderr"), error.to_string().as_bytes()));
                results.push(write_once(
                    &file("json"),
                    json!({"check":check,"started_at_ms":started_at_ms,
                    "finished_at_ms":finished_at_ms,"exit_code":null,"success":false})
                    .to_string()
                    .as_bytes(),
                ));
                results.push(Err(format!("run named {check} table {attempt}: {error}")));
            }
        }
    }
    require_fixture_proof(results)
}

pub(super) fn table_environment(
    prepared: &PreparedNative<'_>,
) -> Result<std::ffi::OsString, String> {
    let runtime = prepared.runtime;
    let original = env::var_os("PATH").ok_or("PATH is not set for the wait evaluator")?;
    pinned_table_path(
        runtime.root(),
        runtime.relay_path(),
        runtime.board_path(),
        &original,
    )
}

#[implements("FR-057-AC-38")]
fn pinned_table_path(
    run: &Path,
    relay: &Path,
    board: &Path,
    original: &std::ffi::OsStr,
) -> Result<std::ffi::OsString, String> {
    let root = run.join("t/wait-table-bin");
    match fs::create_dir(&root) {
        Ok(()) => (),
        Err(error)
            if error.kind() == std::io::ErrorKind::AlreadyExists
                && fs::symlink_metadata(&root).is_ok_and(|metadata| metadata.is_dir()) =>
        {
            ()
        }
        Err(error) => {
            return Err(format!(
                "create the private wait evaluator command directory: {error}"
            ));
        }
    }
    for (name, executable) in [("agent-msg", relay), ("ix-board", board)] {
        let alias = root.join(name);
        match symlink(executable, &alias) {
            Ok(()) => (),
            Err(error)
                if error.kind() == std::io::ErrorKind::AlreadyExists
                    && fs::read_link(&alias).is_ok_and(|target| target == executable) =>
            {
                ()
            }
            Err(error) => return Err(format!("bind wait evaluator {name}: {error}")),
        }
    }
    env::join_paths(std::iter::once(root).chain(env::split_paths(&original)))
        .map_err(|error| format!("construct the evaluator-only PATH: {error}"))
}

fn retain(root: &Path, name: &str, value: &Value) -> Result<(), String> {
    write_once(&root.join(name), value.to_string().as_bytes())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::DirBuilderExt;

    use ix_trace_rs::trace;

    use super::*;

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_scenario_scoring_executes_pins_when_the_image_path_has_no_readers() {
        let run = tempfile::tempdir().unwrap();
        fs::create_dir(run.path().join("t")).unwrap();
        let path = pinned_table_path(
            run.path(),
            Path::new("/bin/true"),
            Path::new("/bin/true"),
            std::ffi::OsStr::new("/missing"),
        )
        .unwrap();
        for reader in ["agent-msg", "ix-board"] {
            let status = std::process::Command::new(reader)
                .env_clear()
                .env("PATH", &path)
                .status()
                .unwrap();
            assert!(status.success(), "{reader}");
        }
        assert_eq!(
            pinned_table_path(
                run.path(),
                Path::new("/bin/true"),
                Path::new("/bin/true"),
                std::ffi::OsStr::new("/missing")
            )
            .unwrap(),
            path
        );
        assert!(
            pinned_table_path(
                run.path(),
                Path::new("/bin/false"),
                Path::new("/bin/true"),
                std::ffi::OsStr::new("/missing")
            )
            .is_err()
        );
    }

    const FRESH_TICKET: &str = "SWM-7401";

    #[test]
    #[trace("FR-057-AC-28")]
    fn legacy_alias_binds_the_scenario_and_ticket_to_the_approved_order() {
        let due = json!({"scenario":"due","tickets":[FRESH_TICKET],"wait":{"wait_check":"short"}});
        assert!(verify_alias_scope(&due, live::Scenario::Wait, FRESH_TICKET).is_ok());
        assert!(verify_alias_scope(&due, live::Scenario::Wait, "SWM-1510").is_err());
        assert!(verify_alias_scope(&due, live::Scenario::D1, FRESH_TICKET).is_err());
        let single = json!({"scenario":"blocked","tickets":[FRESH_TICKET]});
        assert!(verify_alias_scope(&single, live::Scenario::D1, FRESH_TICKET).is_ok());
        assert!(verify_alias_scope(&single, live::Scenario::D2, FRESH_TICKET).is_err());
        let mut mixed = json!({"scenario":"blocked","tickets":[FRESH_TICKET,"SWM-7402"]});
        assert!(verify_alias_scope(&mixed, live::Scenario::D2, FRESH_TICKET).is_ok());
        assert!(verify_alias_scope(&mixed, live::Scenario::D2, "SWM-7402").is_err());
        assert!(verify_alias_scope(&mixed, live::Scenario::D1, FRESH_TICKET).is_err());
        mixed["tickets"][1] = json!(FRESH_TICKET);
        assert!(verify_alias_scope(&mixed, live::Scenario::D2, FRESH_TICKET).is_err());
    }

    #[test]
    fn each_wait_stages_its_test_only_in_an_independent_pinned_clone() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("approved-source");
        fs::create_dir(&source).unwrap();
        live::git_output(&source, ["init", "--quiet", "--initial-branch", "main"]).unwrap();
        fs::write(source.join("README.md"), b"Exact wait fixture source\n").unwrap();
        live::git_output(&source, ["add", "README.md"]).unwrap();
        live::git_output(
            &source,
            [
                "-c",
                "user.name=Fixture source",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "--no-pager",
                "commit",
                "--quiet",
                "-m",
                "Approved source",
            ],
        )
        .unwrap();
        let origin = format!("https://github.com/{}.git", super::super::REPO);
        live::git_output(&source, ["remote", "add", "origin", &origin]).unwrap();
        let revision = live::git_output(&source, ["rev-parse", "HEAD"]).unwrap();
        let revision = revision.trim();
        let root = directory.path().join("disposable-run");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(root.join("t"))
            .unwrap();
        let options = WaitOptions {
            wait_check: WaitCheck::Short,
            dry: true,
            writer_evidence: None,
            managed_build: false,
            samples: 1,
            interval_ms: 100,
        };
        let lane = "titan:swm1500-test:lead";

        assert!(WaitResources::prepare(&options, &root, &source, lane, FRESH_TICKET).is_err());
        assert!(private_wait_checkout(&root, &source, &"0".repeat(40)).is_err());
        let checkout = private_wait_checkout(&root, &source, revision).unwrap();
        assert!(private_wait_checkout(&root, &source, revision).is_err());
        assert!(WaitResources::prepare(&options, &root, &checkout, lane, "swm-7401").is_err());
        let resources =
            WaitResources::prepare(&options, &root, &checkout, lane, FRESH_TICKET).unwrap();
        assert_eq!(resources.ticket, FRESH_TICKET);

        assert!(checkout.join("tests/c1_live_registered_wait.rs").is_file());
        assert!(!source.join("tests").exists());
        assert!(
            live::git_output(&source, ["status", "--porcelain"])
                .unwrap()
                .is_empty()
        );
        verify_wait_checkout_pin(&checkout, revision, &origin).unwrap();
        verify_wait_checkout_pin(&source, revision, &origin).unwrap();
    }

    #[test]
    fn declared_measurement_requires_positive_exact_writer_evidence() {
        let mut options = WaitOptions {
            wait_check: WaitCheck::DelayedAdmission,
            dry: false,
            writer_evidence: None,
            managed_build: false,
            samples: 1,
            interval_ms: 100,
        };
        let pin = "01".repeat(32);
        assert!(wait_writer_gate(&options, false, INCOMPATIBLE_WRITER_BOARD).is_err());
        assert!(wait_writer_gate(&options, false, &pin).is_err());
        assert!(wait_writer_gate(&options, true, INCOMPATIBLE_WRITER_BOARD).is_ok());
        options.wait_check = WaitCheck::LongAndFailed;
        assert!(wait_writer_gate(&options, false, INCOMPATIBLE_WRITER_BOARD).is_ok());
        options.wait_check = WaitCheck::DelayedAdmission;

        let lane = "titan:swm1500-native-writer-proof:lead";
        let request = "proof-store:r42";
        let assigned = json!({
            "case_id":"case-1","program":"AIDLC_SW1500_NATIVE_WRITER_PROOF","lane":lane,"ticket":FRESH_TICKET,
            "binding":{"address":lane,"machine":"titan","session":"native-session","pane":"w1:p1","process_id":42},
            "scope_revision":"1","scope_set_at_ms":20,"assignment_epoch_ms":20,"state":"Assigned",
            "revision":1,"transition":{"at_ms":21},
        });
        let mut building = assigned.clone();
        building["state"] = json!("Building");
        building["revision"] = json!(2);
        building["transition"] = json!({"from":"Assigned","to":"Building","operation":"start_build","actor":lane,
            "at_ms":31,"evidence":[format!("ix-build:{request}")]});
        let proof = json!({"schema":1,"board_sha256":pin,"assigned":assigned,"building":building,"request_id":request,
            "build_status":{"observed_at_ms":33,"host":"titan","store_id":"proof-store","requests":[{"request_id":request,
                "owner":lane,"ticket":FRESH_TICKET,"queued_at_ms":30,"lifecycle_state":"queued","suspect":false}]}});
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("retained-qualification.json");
        let native = serde_json::to_vec(&proof).unwrap();
        fs::write(&path, &native).unwrap();
        let evidence_sha256 = format!("{:x}", Sha256::digest(&native));
        options.writer_evidence = Some(WriterEvidencePin {
            path: path.clone(),
            sha256: evidence_sha256.clone(),
        });
        assert!(verify_writer_observation(&proof, &pin).is_ok());
        assert!(
            wait_writer_gate(&options, false, &pin)
                .unwrap_err()
                .contains("registered")
        );
        let different_board = "02".repeat(32);
        let different_evidence = "03".repeat(32);
        let split_approvals = [
            ApprovedWaitWriter {
                board_sha256: &pin,
                evidence_sha256: &different_evidence,
            },
            ApprovedWaitWriter {
                board_sha256: &different_board,
                evidence_sha256: &evidence_sha256,
            },
        ];
        assert!(verify_approved_writer(&options, false, &pin, &split_approvals).is_err());
        let registered_pair = [ApprovedWaitWriter {
            board_sha256: &pin,
            evidence_sha256: &evidence_sha256,
        }];
        assert!(verify_approved_writer(&options, false, &pin, &registered_pair).is_ok());
        assert!(
            verify_approved_writer(&options, false, &different_board, &registered_pair).is_err()
        );
        assert!(wait_writer_gate(&options, false, INCOMPATIBLE_WRITER_BOARD).is_err());
        let mut substituted = proof.clone();
        substituted["building"]["revision"] = json!(3);
        assert!(verify_writer_observation(&substituted, &pin).is_err());
        substituted = proof.clone();
        substituted["request_id"] = json!("proof-store:r43");
        assert!(verify_writer_observation(&substituted, &pin).is_err());
        substituted = proof;
        substituted["build_status"]["requests"][0]["ticket"] = json!("SWM-1500");
        assert!(verify_writer_observation(&substituted, &pin).is_err());
        fs::write(path, serde_json::to_vec(&substituted).unwrap()).unwrap();
        assert!(
            verify_approved_writer(&options, false, &pin, &registered_pair)
                .unwrap_err()
                .contains("digest")
        );
    }

    #[test]
    fn legacy_alias_requires_both_shared_relay_executables_and_digests() {
        let cli_digest = "01".repeat(32);
        let watcher_digest = "23".repeat(32);
        let pins = live::RelayPins {
            cli: (Path::new("/approved/agent-msg"), &cli_digest),
            watcher: (Path::new("/approved/relay-watcher"), &watcher_digest),
        };
        let mut manifest = json!({
            "agent_msg":"/approved/agent-msg", "agent_msg_sha256":cli_digest,
            "relay_watcher":"/approved/relay-watcher", "relay_watcher_sha256":watcher_digest,
        });
        assert!(verify_relay_alias(&manifest, pins).is_ok());
        manifest["agent_msg_sha256"] = json!(watcher_digest);
        assert!(
            verify_relay_alias(&manifest, pins)
                .unwrap_err()
                .contains("agent_msg")
        );
        manifest["agent_msg_sha256"] = json!(cli_digest);
        manifest["relay_watcher"] = json!("/other/relay-watcher");
        assert!(
            verify_relay_alias(&manifest, pins)
                .unwrap_err()
                .contains("relay_watcher")
        );
    }
}
