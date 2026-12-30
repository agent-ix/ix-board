// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Measured waits on the session already prepared by the shared Fleet setup.

use std::{
    env, fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{run::PreparedNative, run_legacy_config};
use crate::code_lead_eval::{
    live::{
        self, DECLARED_WAIT_TICKET, declared_wait,
        delayed_admission::{self, PrivateQueue},
        native_watcher::NativeWatcher,
        path_arg, require_fixture_proof, restart_driver, shell_word, wait_driver, write_once,
    },
    live_wait::fixture_build,
};

pub(crate) use crate::code_lead_eval::live::wait_driver::Check as WaitCheck;
const INCOMPATIBLE_WRITER_BOARD: &str =
    "53b49ad504d2d868a6a15d03bf3a775a6a42cee4ee07e9aef9f5a78d808ea584";

pub(crate) fn wait_writer_gate(
    declared: bool,
    dry: bool,
    verified_board_sha256: &str,
) -> Result<(), String> {
    if declared && !dry && verified_board_sha256 == INCOMPATIBLE_WRITER_BOARD {
        return Err("C measurement is blocked on SWM-1389: Board 37d577c2 has no native Assigned-to-Building writer".into());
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
    if config["root"].as_str().map(Path::new) != Some(root)
        || config["board"].as_str().map(Path::new) != Some(args.board.as_path())
        || config["tickets"] != json!(args.scenario.tickets())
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
            if args.ticket != DECLARED_WAIT_TICKET
                || config["scenario"] != "due"
                || config["wait"]["wait_check"] != check
                || config["wait"]["dry"].as_bool() == Some(true)
            {
                return Err("the approved shared manifest must select the requested wait and the real disposable SWM-1510 Fleet ticket".into());
            }
            config["wait"]["samples"] = json!(args.samples);
            config["wait"]["interval_ms"] = json!(args.interval_ms);
        }
        live::Scenario::D1 | live::Scenario::D2
            if config["scenario"] == "blocked" && config["wait"].is_null() => {}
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
    let clone = Command::new("git")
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
        if ticket != DECLARED_WAIT_TICKET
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
    measure_inner(prepared, options, &run, resources)
}

fn measure_inner(
    prepared: &PreparedNative<'_>,
    options: &WaitOptions,
    run: &WaitRun<'_>,
    resources: &mut WaitResources,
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
            declared,
            options.dry,
            &format!("{:x}", Sha256::digest(board)),
        )?;
    }
    let log = run.root.join("board-watcher.jsonl");
    let mut watcher = NativeWatcher::bind_socket(run.root.join("t/c-wait.sock"))?;
    let result = (|| {
        if declared {
            declared_wait::Plan::write(prepared, resources.queue.is_some())?;
        }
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
        let prompt = wait_driver::prompt(
            run,
            &shell_word(path_arg(runtime.board_path())?),
            &shell_word(path_arg(runtime.evaluator_path())?),
        );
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
    require_fixture_proof([result, watcher.close()])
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

fn table_environment(prepared: &PreparedNative<'_>) -> Result<std::ffi::OsString, String> {
    let runtime = prepared.runtime;
    let root = runtime.root().join("t/wait-table-bin");
    fs::create_dir(&root)
        .map_err(|error| format!("create the private wait evaluator command directory: {error}"))?;
    for (name, executable) in [
        ("agent-msg", runtime.relay_path()),
        ("ix-board", runtime.board_path()),
    ] {
        symlink(executable, root.join(name))
            .map_err(|error| format!("bind wait evaluator {name}: {error}"))?;
    }
    let original = env::var_os("PATH").ok_or("PATH is not set for the wait evaluator")?;
    env::join_paths(std::iter::once(root).chain(env::split_paths(&original)))
        .map_err(|error| format!("construct the evaluator-only PATH: {error}"))
}

fn retain(root: &Path, name: &str, value: &Value) -> Result<(), String> {
    write_once(&root.join(name), value.to_string().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::DirBuilderExt;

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
            samples: 1,
            interval_ms: 100,
        };
        let lane = "titan:swm1500-test:lead";

        assert!(
            WaitResources::prepare(&options, &root, &source, lane, DECLARED_WAIT_TICKET).is_err()
        );
        assert!(private_wait_checkout(&root, &source, &"0".repeat(40)).is_err());
        let checkout = private_wait_checkout(&root, &source, revision).unwrap();
        assert!(private_wait_checkout(&root, &source, revision).is_err());
        WaitResources::prepare(&options, &root, &checkout, lane, DECLARED_WAIT_TICKET).unwrap();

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
    fn missing_writer_at_37d_only_blocks_its_declared_measured_wait() {
        assert!(wait_writer_gate(true, false, INCOMPATIBLE_WRITER_BOARD).is_err());
        assert!(wait_writer_gate(true, true, INCOMPATIBLE_WRITER_BOARD).is_ok());
        assert!(wait_writer_gate(false, false, INCOMPATIBLE_WRITER_BOARD).is_ok());
        assert!(wait_writer_gate(true, false, &"01".repeat(32)).is_ok());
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
