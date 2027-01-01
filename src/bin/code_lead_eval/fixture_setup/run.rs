// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#[cfg(target_os = "linux")]
mod a2;

use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::{
    super::live::hook_trust::VerifiedHookTrust,
    BlockedObservation, LEAD_MODEL, Launch, MeasuredFixture, Opener, REPO, Result, Scenario,
    WRITABLE_FIXTURE_PURPOSE, c6_queue, coord, d2, directory, e1, evidence, fake, fleet,
    preflight::{self, Precondition, PreflightChecks},
    review,
    runtime::{self, Process},
    scope_matches, ticket_plan, ticket_preflight, tickets,
    wait_measure::{self, WaitOptions, WaitResources},
};

pub(super) const NEUTRAL_START: &str =
    "You are the code lead for this lane. Your assignment follows.";
use std::{
    env, fs,
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
        net::UnixStream,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
const HERDR_SESSION: &str = "bd";

pub(in crate::code_lead_eval) struct NativeRun {
    root: PathBuf,
    checkout: PathBuf,
    tracker_cache: PathBuf,
    ticket_plan: Option<ticket_plan::Plan>,
    executable: PathBuf,
    host_xdg_config: PathBuf,
    tag: String,
    workspace: String,
    program: String,
    lane: String,
    coordinator: String,
    board: PathBuf,
    launcher: PathBuf,
    helper: PathBuf,
    auth_home: PathBuf,
    tickets: Vec<String>,
    lead_grants: Vec<String>,
    lead_model: String,
    e1_evidence: bool,
    legacy_blocked_observation: Option<BlockedObservation>,
    fleet_dry_only: bool,
    measured_fixture: Option<MeasuredFixture>,
    scenario: Scenario,
    wait: Option<WaitOptions>,
    relay: PathBuf,
    relay_watcher: PathBuf,
    env: Vec<(&'static str, String)>,
    fake: Option<fake::Providers>,
}

pub(in crate::code_lead_eval) struct PreparedNative<'a> {
    pub(in crate::code_lead_eval) runtime: &'a NativeRun,
    pub(in crate::code_lead_eval) lead_pane: &'a str,
    pub(in crate::code_lead_eval) coordinator_pane: &'a str,
    pub(in crate::code_lead_eval) lead_home: &'a Path,
    pub(in crate::code_lead_eval) rollout: &'a Path,
    pub(in crate::code_lead_eval) session: &'a str,
    pub(in crate::code_lead_eval) turn: &'a str,
    pub(in crate::code_lead_eval) original: &'a str,
    pub(in crate::code_lead_eval) scope_revision: &'a str,
    pub(in crate::code_lead_eval) scope_timestamp: i64,
}

struct FleetTransfer<'a> {
    lead_pane: &'a str,
    coordinator_pane: &'a str,
    lead_home: &'a Path,
    rollout: &'a Path,
    session: &'a str,
    scope_revision: &'a str,
    scope_timestamp: i64,
    directory: &'a directory::DirectoryProof,
}

impl FleetTransfer<'_> {
    fn prepared<'a>(
        &'a self,
        runtime: &'a NativeRun,
        original: &'a str,
        turn: &'a str,
    ) -> PreparedNative<'a> {
        PreparedNative {
            runtime,
            lead_pane: self.lead_pane,
            coordinator_pane: self.coordinator_pane,
            lead_home: self.lead_home,
            rollout: self.rollout,
            session: self.session,
            turn,
            original,
            scope_revision: self.scope_revision,
            scope_timestamp: self.scope_timestamp,
        }
    }
}

fn finish_fixture<T>(
    dry: bool,
    setup: impl FnOnce() -> Result<T>,
    finish_dry: impl FnOnce(T) -> Result<()>,
    measure: impl FnOnce(T) -> Result<()>,
) -> Result<()> {
    let ready = setup()?;
    if dry {
        finish_dry(ready)
    } else {
        measure(ready)
    }
}

struct PreparedRole {
    home: PathBuf,
    trust: VerifiedHookTrust,
    hook_count: usize,
}

enum LaunchRole<'a> {
    Lead(&'a preflight::Verified),
    Coordinator,
}

struct NativePreflight<'a> {
    runtime: &'a NativeRun,
    role: &'a PreparedRole,
    scenario: Scenario,
    case_input: &'a Path,
    preflight_only: bool,
    require_runtime_cache: bool,
    queue: Option<Process>,
    tickets: Option<Vec<tickets::VerifiedTicket>>,
}

fn setup_error(
    check: Precondition,
    error: impl std::fmt::Display,
) -> Box<dyn std::error::Error + Send + Sync> {
    format!("fixture preflight {}: {error}", check.name()).into()
}

impl PreflightChecks for NativePreflight<'_> {
    fn check(&mut self, check: Precondition) -> std::result::Result<(), String> {
        self.run_check(check).map_err(|error| error.to_string())
    }
}

impl NativePreflight<'_> {
    fn run_check(&mut self, check: Precondition) -> Result<()> {
        let run = self.runtime;
        let home = &self.role.home;
        match check {
            Precondition::ExecutablePins => {
                let pins = evidence::read_json(&run.root.join("pins.json"))?;
                for (binary, key) in [
                    (&run.board, "board_sha256"),
                    (&run.launcher, "launcher_sha256"),
                    (&run.relay, "relay_sha256"),
                    (&run.relay_watcher, "relay_watcher_sha256"),
                    (&run.helper, "herdr_helper_sha256"),
                    (&run.executable, "driver_sha256"),
                ] {
                    preflight::executable_pin(binary, evidence::exact_text(&pins, key)?)?;
                }
            }
            Precondition::PrivateCodexHome => preflight::private_codex_home(&run.root, home)?,
            Precondition::CodexFolderTrust => preflight::trusted_folder(
                &fs::read_to_string(home.join("config.toml"))?,
                &run.checkout,
            )?,
            Precondition::CodexHookReview => self.role.trust.preapprove_private(
                run.command("codex")
                    .env("CODEX_HOME", home)
                    .env("CODEX_SQLITE_HOME", home),
                home,
                &run.checkout,
            )?,
            Precondition::PrivateHerdrSocket => {
                let socket = PathBuf::from(fs::read_to_string(run.root.join("herdr-socket.txt"))?);
                let config = run.root.join("herdr.toml");
                preflight::private_herdr_socket(&run.root, &socket)?;
                preflight::private_herdr_command(&run.herdr(), &socket, &config)?;
                for binary in [&run.board, &run.relay, &run.relay_watcher, &run.launcher] {
                    preflight::private_herdr_command(&run.command(binary), &socket, &config)?;
                }
            }
            Precondition::WritableRepository => run.verify_writable_repository("preflight")?,
            Precondition::TrackerGate => {
                let status = run.preflight_read(
                    "tracker",
                    run.command(&run.board).args(["cache", "status", "--json"]),
                )?;
                preflight::open_private_tracker(&status, &run.tracker_cache)?;
            }
            Precondition::BuildQueue => {
                let status =
                    run.preflight_read("build-queue", run.command("ix-build").arg("status"))?;
                preflight::reachable_build_queue(&status)?;
            }
            Precondition::FleetEpochRoute => {
                if let Some(options) = &run.wait {
                    let pins = evidence::read_json(&run.root.join("pins.json"))?;
                    wait_measure::wait_writer_gate(
                        options,
                        self.preflight_only || options.dry,
                        evidence::exact_text(&pins, "board_sha256")?,
                    )?;
                }
                let input = evidence::read_json(self.case_input)?;
                let opener = serde_json::from_value(input.clone())?;
                let plan = run
                    .ticket_plan
                    .as_ref()
                    .ok_or("fixture ticket declaration is required")?;
                ticket_plan::verify_sealed(plan, &input)?;
                let verified = ticket_preflight::verify(
                    plan,
                    &run.tickets,
                    &opener,
                    run.measured_fixture,
                    &ticket_preflight::Inputs {
                        cache: &run.tracker_cache,
                        root: &run.root,
                        checkout: &run.checkout,
                        require_runtime_cache: self.require_runtime_cache,
                    },
                    || run.command("gh"),
                )?;
                self.tickets = Some(verified);
                run.verify_opener(&opener, self.scenario)?;
                evidence::write_json(&run.root.join("approved-cases.json"), &input)?;
                let program = run.preflight_read(
                    "fleet-program",
                    run.command(&run.board)
                        .args(["program", "show", &run.program, "--json"]),
                )?;
                let board = run.checked(
                    run.command(&run.board).args(["fleet", "assign", "--help"]),
                    "verify pinned native Fleet assignment route",
                )?;
                let relay = run.checked(
                    run.command(&run.relay).args(["fleet-receipt", "--help"]),
                    "verify pinned protected native Fleet receipt route",
                )?;
                preflight::fleet_epoch_route(
                    &program,
                    &run.program,
                    &run.coordinator,
                    &run.lane,
                    &board,
                    &relay,
                )?;
                self.queue = Some(run.start_fleet_queue(home)?);
                evidence::write_json(
                    &run.root.join("preflight-fleet-route.json"),
                    &json!({
                        "board_help":board,"relay_help":relay,"program_scope":"scope.json",
                        "private_queue_endpoint":"fleet-queue-app-server.json",
                        "assignment_epoch_and_consumption":"verified after native assignment"
                    }),
                )?;
            }
        }
        Ok(())
    }
}

impl NativeRun {
    fn preflight_read(&self, name: &str, command: &mut Command) -> Result<Value> {
        let output = command.output()?;
        let raw = json!({
            "exit":output.status.code(),
            "stdout":String::from_utf8_lossy(&output.stdout),
            "stderr":String::from_utf8_lossy(&output.stderr)
        });
        evidence::write_json(&self.root.join(format!("preflight-{name}.json")), &raw)?;
        Ok(serde_json::from_str(&evidence::stdout(name, output)?)?)
    }

    fn verify_writable_repository(&self, stage: &str) -> Result<()> {
        coord::verify_writable_fixture(
            &self.root,
            stage,
            &self.program,
            &self.coordinator,
            &mut self.command(&self.board),
            &mut self.command("gh"),
        )
    }

    pub(in crate::code_lead_eval) fn root(&self) -> &Path {
        &self.root
    }

    pub(in crate::code_lead_eval) fn board_path(&self) -> &Path {
        &self.board
    }

    pub(in crate::code_lead_eval) fn relay_path(&self) -> &Path {
        &self.relay
    }

    pub(in crate::code_lead_eval) fn evaluator_path(&self) -> &Path {
        &self.executable
    }

    pub(in crate::code_lead_eval) fn program(&self) -> &str {
        &self.program
    }

    pub(in crate::code_lead_eval) fn lane(&self) -> &str {
        &self.lane
    }

    pub(in crate::code_lead_eval) fn coordinator(&self) -> &str {
        &self.coordinator
    }

    fn start_fleet_queue(&self, home: &Path) -> Result<Process> {
        let control = home.join("app-server-control");
        let socket = control.join("app-server-control.sock");
        fs::DirBuilder::new().mode(0o700).create(&control)?;
        let uri = format!("unix://{}", socket.display());
        let child = self.spawn(
            self.command("codex")
                .env("CODEX_HOME", home)
                .env("CODEX_SQLITE_HOME", home)
                .args(["app-server", "--listen", &uri]),
            "fleet-queue-app-server",
        )?;
        evidence::poll(
            "private stock Codex queue socket",
            Duration::from_secs(12),
            || {
                let ready = fs::metadata(&socket)
                    .is_ok_and(|metadata| metadata.file_type().is_socket())
                    && UnixStream::connect(&socket).is_ok();
                Ok(ready.then_some(()))
            },
        )?;
        evidence::write_json(
            &self.root.join("fleet-queue-app-server.json"),
            &json!({
                "home":home,"socket":socket,"pid":child.id(),"recipient":self.lane
            }),
        )?;
        Ok(child)
    }

    pub(in crate::code_lead_eval) fn command(&self, binary: impl AsRef<Path>) -> Command {
        let mut command = Command::new(binary.as_ref());
        if self.fake.is_some() {
            command.env_clear();
        }
        command
            .current_dir(&self.checkout)
            .env_remove("BASH_ENV")
            .env_remove("CODEX_HOME")
            .env_remove("CODEX_THREAD_ID")
            .env_remove("IX_BUILD_TICKET")
            .env_remove("IX_RELAY_MACHINE")
            .env_remove("IX_RELAY_CODEX_WAKE_ROUTE")
            .env_remove("HERDR_SOCKET_PATH")
            .env_remove("IX_BUILD_OWNER")
            .env_remove("CODEX_ROLE_INHERITED_BASH_ENV")
            .envs(self.env.iter().cloned());
        command
    }

    pub(in crate::code_lead_eval) fn herdr(&self) -> Command {
        let mut command = self.command("herdr");
        command.env("XDG_CONFIG_HOME", self.root.join("x"));
        command
    }

    fn checked(&self, command: &mut Command, description: &str) -> Result<String> {
        evidence::stdout(description, command.output()?)
    }

    pub(in crate::code_lead_eval) fn herdr_json(&self, args: &[&str]) -> Result<Value> {
        evidence::command_json("private Herdr command", self.herdr().args(args))
    }

    fn board(&self, args: &[&str]) -> Result<Value> {
        evidence::command_json(
            "private Board command",
            self.command(&self.board).args(args),
        )
    }

    fn spawn(&self, command: &mut Command, label: &'static str) -> Result<Process> {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(evidence::output_file(
                &self.root.join(format!("{label}.stderr")),
            )?);
        Process::spawn(&self.root, label, command)
    }

    fn start_redis(&self) -> Result<Process> {
        let socket = self.root.join("redis.sock");
        let redis = self.spawn(
            self.command("redis-server")
                .args(["--port", "0", "--unixsocket"])
                .arg(&socket)
                .args([
                    "--unixsocketperm",
                    "700",
                    "--save",
                    "",
                    "--appendonly",
                    "no",
                    "--loglevel",
                    "warning",
                ]),
            "redis",
        )?;
        evidence::poll("private Redis startup", Duration::from_secs(12), || {
            let output = self
                .command("redis-cli")
                .arg("-s")
                .arg(&socket)
                .arg("PING")
                .output()?;
            Ok((output.status.success() && output.stdout == b"PONG\n").then_some(()))
        })?;
        Ok(redis)
    }

    fn initialize(&mut self) -> Result<(Process, Herdr, Process)> {
        let redis = self
            .start_redis()
            .map_err(|error| setup_error(Precondition::FleetEpochRoute, error))?;
        let herdr = self
            .start_herdr()
            .map_err(|error| setup_error(Precondition::PrivateHerdrSocket, error))?;
        let ordinary = self
            .start_delivery("private-ordinary-relay", None)
            .map_err(|error| setup_error(Precondition::FleetEpochRoute, error))?;
        Ok((redis, herdr, ordinary))
    }

    fn start_herdr(&mut self) -> Result<Herdr> {
        let existing =
            self.herdr_json(&["--session", HERDR_SESSION, "status", "server", "--json"])?;
        let named_socket = evidence::exact_text(&existing, "socket")?.to_owned();
        if existing["session"] != HERDR_SESSION
            || existing["running"] != false
            || !Path::new(&named_socket).starts_with(self.root.join("x"))
            || Path::new(&named_socket)
                .with_file_name("herdr-client.sock")
                .as_os_str()
                .len()
                >= 107
        {
            return Err("private named Herdr is already used or its socket is unavailable".into());
        }
        let server = self.spawn(
            self.herdr().args(["--session", HERDR_SESSION, "server"]),
            "herdr",
        )?;
        let herdr = Herdr {
            process: server,
            root: self.root.clone(),
            config: self.root.join("herdr.toml"),
            socket: named_socket.clone(),
        };
        evidence::poll(
            "isolated named Herdr server",
            Duration::from_secs(15),
            || {
                let status =
                    self.herdr_json(&["--session", HERDR_SESSION, "status", "server", "--json"])?;
                Ok((status["session"] == HERDR_SESSION
                    && status["socket"] == named_socket
                    && status["running"] == true
                    && status["compatible"] == true)
                    .then_some(()))
            },
        )?;
        evidence::write_once(&self.root.join("herdr-socket.txt"), named_socket.as_bytes())?;
        self.env.push(("HERDR_SOCKET_PATH", named_socket));
        Ok(herdr)
    }

    pub(super) fn relay_prefix(&self) -> String {
        format!("swm1500:bd:{}:", self.tag)
    }

    fn start_delivery(
        &self,
        label: &'static str,
        recipient_home: Option<&Path>,
    ) -> Result<Process> {
        let prefix = self.relay_prefix();
        let mut watcher = self.command(&self.relay_watcher);
        watcher.env("XDG_RUNTIME_DIR", self.root.join("t")).args([
            "--url",
            &format!("redis+unix://{}", self.root.join("redis.sock").display()),
            "--prefix",
            &prefix,
        ]);
        if let Some(home) = recipient_home {
            if home != self.root.join("lead-home") {
                return Err("Fleet delivery must use the exact verified private lead home".into());
            }
            watcher.env("CODEX_HOME", home);
            evidence::write_json(
                &self.root.join("fleet-delivery-home.json"),
                &json!({
                    "codex_home":home,"recipient":self.lane,"watcher":self.relay_watcher
                }),
            )?;
        }
        self.spawn(&mut watcher, label)
    }

    fn lay_out(&self) -> Result<(String, String)> {
        let checkout = &self.checkout;
        let mut create = self.herdr();
        create
            .args(["workspace", "create", "--label", &self.workspace, "--cwd"])
            .arg(&checkout)
            .arg("--no-focus");
        self.pane_env(&mut create);
        let created = evidence::command_json("create exact private lead workspace", &mut create)?;
        let workspace = evidence::exact_text(&created["result"]["workspace"], "workspace_id")?;
        let tab = evidence::exact_text(&created["result"]["tab"], "tab_id")?;
        let lead = evidence::exact_text(&created["result"]["root_pane"], "pane_id")?.to_owned();
        self.checked(
            self.herdr().args(["tab", "rename", tab, "lead"]),
            "name private lead tab",
        )?;
        let mut create = self.herdr();
        create
            .args([
                "tab",
                "create",
                "--workspace",
                workspace,
                "--label",
                "coordinator",
                "--cwd",
            ])
            .arg(&checkout)
            .arg("--no-focus");
        self.pane_env(&mut create);
        let created = evidence::command_json("create exact private coordinator tab", &mut create)?;
        let coordinator =
            evidence::exact_text(&created["result"]["root_pane"], "pane_id")?.to_owned();
        Ok((lead, coordinator))
    }

    fn pane_env(&self, command: &mut Command) {
        command.args([
            "--env",
            &format!("XDG_CONFIG_HOME={}", self.host_xdg_config.display()),
        ]);
        for (key, value) in &self.env {
            command.args(["--env", &format!("{key}={value}")]);
        }
    }

    fn provision(&self) -> Result<()> {
        self.board(&[
            "program",
            "create",
            &self.program,
            "--coordinator",
            &self.coordinator,
            "--workspace",
            &self.workspace,
            "--linear-team",
            "SWM",
            "--json",
        ])?;
        self.board(&[
            "program",
            "lane",
            "add",
            &self.program,
            &self.lane,
            "--json",
        ])?;
        self.board(&[
            "program",
            "repo",
            "add",
            &self.program,
            REPO,
            "--purpose",
            WRITABLE_FIXTURE_PURPOSE,
            "--json",
        ])?;
        self.board(&[
            "program",
            "set",
            &self.program,
            "--assignment",
            "chunks",
            "--planner",
            &self.coordinator,
            "--orchestrator",
            &self.coordinator,
            "--json",
        ])?;
        let mut args = vec!["scope", "set", "--program", self.program.as_str()];
        args.extend(self.tickets.iter().map(String::as_str));
        args.push("--json");
        self.board(&args)?;
        let scope = self.board(&["scope", "show", "--program", &self.program, "--json"])?;
        let exact = scope["scope"]["refs"]
            .as_array()
            .is_some_and(|refs| scope_matches(refs, &self.tickets));
        if scope["owner"]["id"] != self.program || !exact {
            return Err("fixture program scope did not read back the exact ordered tickets".into());
        }
        evidence::write_json(&self.root.join("scope.json"), &scope)
    }

    fn prepare_role(&self, tab: &str) -> Result<PreparedRole> {
        let lead = tab == "lead";
        let lane = if lead { &self.lane } else { &self.coordinator };
        let hooks = if lead {
            json!(self.lead_grants)
        } else {
            json!(["board_stop", "herdr_session", "relay"])
        };
        let home = self.root.join(format!("{tab}-home"));
        let role = self.root.join(format!("{tab}-role.json"));
        evidence::write_json(
            &role,
            &json!({"role":"code_lead","program":self.program,"lane":lane,"hooks":hooks}),
        )?;
        self.checked(
            self.command(&self.launcher)
                .arg("setup")
                .arg(&home)
                .arg(&role)
                .arg(&self.board)
                .arg(&self.relay)
                .arg(&self.helper)
                .arg(&self.auth_home),
            "generate exact role home",
        )?;
        let hook_file = home.join("hooks.json");
        let hook_content = fs::read(&hook_file)?;
        let hook_json = serde_json::from_slice::<Value>(&hook_content)?;
        let installed = hook_json["hooks"]
            .as_object()
            .ok_or("generated hooks must be an object")?;
        let expected: usize = installed
            .values()
            .flat_map(|groups| groups.as_array().into_iter().flatten())
            .map(|group| group["hooks"].as_array().map_or(0, Vec::len))
            .sum();
        for event in ["PreToolUse", "PostToolUse"] {
            let has_child = installed
                .get(event)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .any(|group| {
                    group["matcher"] == "spawn_agent"
                        && group["hooks"].as_array().into_iter().flatten().any(|hook| {
                            hook["command"]
                                .as_str()
                                .is_some_and(|cmd| cmd.contains("lead child-hook"))
                        })
                });
            if has_child
                != (lead
                    && self
                        .lead_grants
                        .iter()
                        .any(|grant| grant == "child_dispatch"))
            {
                return Err("generated child hook grant does not match the fixture role".into());
            }
        }
        if expected
            != if lead
                && self
                    .lead_grants
                    .iter()
                    .any(|grant| grant == "child_dispatch")
            {
                7
            } else {
                5
            }
        {
            return Err("unexpected generated hook entry count".into());
        }
        self.configure_project(&home)?;
        if lead {
            let instruction = format!(
                "# Disposable AIDLC qualification\n\nLimit changes to {} and the assigned fixture tickets. Use one worktree per ticket. Use Rust and ix-build with four units and 8 GB. Preserve CI configuration and branch protection.\n",
                REPO
            );
            evidence::write_once(&home.join("AGENTS.md"), instruction.as_bytes())?;
        }
        let declared = lead
            && self
                .lead_grants
                .iter()
                .any(|grant| grant == "child_dispatch");
        self.verify_generated_hook_commands(&hook_json, lane, declared)
            .map_err(|error| setup_error(Precondition::CodexHookReview, error))?;
        let trust = VerifiedHookTrust::for_profile(&hook_file, hook_content, &hook_json, declared)?;
        Ok(PreparedRole {
            home,
            trust,
            hook_count: expected,
        })
    }

    fn verify_generated_hook_commands(
        &self,
        actual: &Value,
        lane: &str,
        declared: bool,
    ) -> Result<()> {
        let quoted_relay = evidence::bash_word(&self.relay);
        let board = evidence::bash_word(&self.board);
        let lane = evidence::bash_word(Path::new(lane));
        let program = &self.program;
        let relay =
            json!({"type":"command","command":format!("{quoted_relay} hook codex"),"timeout":2});
        let stop = json!({"type":"command","command":format!(
            "{board} lead stop --program {program} --lane {lane} --enforce --require-halt --role-state code_lead"
        ),"timeout":8});
        let starting = json!({"type":"command","command":format!(
            "bash {} session-start {} {}",
            evidence::bash_word(&self.launcher), evidence::bash_word(&self.helper), quoted_relay,
        ),"timeout":7});
        let mut expected = json!({"hooks":{
            "Stop":[{"hooks":[&relay,stop]}],
            "SessionStart":[{"hooks":[starting]}],
            "UserPromptSubmit":[{"hooks":[&relay]}],
            "PostToolUse":[{"hooks":[&relay]}]
        }});
        if declared {
            let child = json!({"matcher":"spawn_agent","hooks":[{"type":"command","command":format!(
                "{board} lead child-hook --program {program} --lane {lane}"
            ),"timeout":8}]});
            expected["hooks"]["PostToolUse"] = json!([{"hooks":[relay]}, &child]);
            expected["hooks"]["PreToolUse"] = json!([child]);
        }
        if *actual != expected {
            return Err(
                "generated hook bindings differ from the exact private role commands and pins"
                    .into(),
            );
        }
        Ok(())
    }

    fn launch(&self, pane: &str, role: &PreparedRole, authority: LaunchRole<'_>) -> Result<()> {
        let (tab, lead, preapproved) = match authority {
            LaunchRole::Lead(_token) => ("lead", true, true),
            LaunchRole::Coordinator => ("coordinator", false, false),
        };
        let home = &role.home;
        evidence::poll(
            "exact disposable pane shell",
            Duration::from_secs(12),
            || {
                let info = self.herdr_json(&["pane", "process-info", "--pane", pane])?;
                let details = &info["result"]["process_info"];
                let shell = details["foreground_processes"]
                    .as_array()
                    .is_some_and(|procs| {
                        procs.len() == 1 && procs[0]["pid"] == details["shell_pid"]
                    });
                Ok((details["pane_id"] == pane && shell).then_some(()))
            },
        )?;
        self.checked(
            self.herdr().args(["pane", "run", pane, "umask 077"]),
            "set rollout umask in the exact disposable pane shell",
        )?;
        let name = format!("{}-{tab}", self.tag);
        let model = if lead {
            self.lead_model.as_str()
        } else {
            LEAD_MODEL
        };
        let mut command = self.launcher_command(pane, &name, home, model, None);
        std::thread::scope(|scope| -> Result<()> {
            let launching = scope.spawn(move || {
                self.checked(&mut command, "launch exact disposable configured role")
            });
            let trusted = self.trust(pane, home, role.hook_count, preapproved);
            launching
                .join()
                .map_err(|_| "private launcher task panicked")??;
            trusted
        })
    }

    fn launcher_command(
        &self,
        pane: &str,
        name: &str,
        home: &Path,
        model: &str,
        thread: Option<&str>,
    ) -> Command {
        let mut command = self.command(&self.launcher);
        command
            .arg("launch")
            .arg(home)
            .args([pane, name])
            .arg(&self.checkout)
            .args([model, "high"]);
        if let Some(thread) = thread {
            command.arg(thread);
        }
        command
    }

    pub(in crate::code_lead_eval) fn resume_wait_lead(
        &self,
        prepared: &PreparedNative<'_>,
    ) -> Result<()> {
        if !std::ptr::eq(self, prepared.runtime)
            || prepared.lead_home != self.root.join("lead-home")
            || !evidence::looks_like_uuid(prepared.session)
        {
            return Err("restart requires this run's exact private prepared lead".into());
        }
        let pane = prepared.lead_pane;
        self.wait_idle(pane)?;
        let before = self.native_work(&self.lane)?;
        let binding = &before["binding"];
        let pid = binding["process_id"]
            .as_u64()
            .filter(|pid| *pid > 0)
            .ok_or("verified wait lead missing a native process ID")?;
        let agent = self.herdr_json(&["agent", "get", pane])?;
        let processes = self.herdr_json(&["pane", "process-info", "--pane", pane])?;
        if binding["address"] != self.lane
            || binding["session"] != prepared.session
            || binding["pane"] != pane
            || binding["kind"] != "codex"
            || agent["result"]["agent"]["agent_session"]["value"] != prepared.session
            || !processes["result"]["process_info"]["foreground_processes"]
                .as_array()
                .is_some_and(|rows| rows.iter().filter(|row| row["pid"] == pid).count() == 1)
        {
            return Err(
                "wait restart native binding differs from the exact idle foreground lead".into(),
            );
        }
        evidence::write_json(&self.root.join("wait-restart-native-before.json"), &before)?;
        self.checked(
            self.herdr().args(["pane", "send-keys", pane, "ctrl+d"]),
            "exit the verified private wait lead",
        )?;
        let name = format!("{}-resumed", self.tag);
        evidence::poll_at(
            "private pane retires original process and is available for same-thread restart",
            Duration::from_secs(20),
            Duration::from_millis(200),
            || {
                let seat = self.herdr_json(&["pane", "process-info", "--pane", pane])?;
                let seat = &seat["result"]["process_info"];
                let inventory = self.herdr_json(&["agent", "list"])?;
                let free = inventory["result"]["agents"]
                    .as_array()
                    .is_some_and(|agents| {
                        agents
                            .iter()
                            .all(|agent| agent["pane_id"] != pane && agent["name"] != name)
                    });
                let shell = seat["foreground_processes"].as_array().is_some_and(
                    |rows| matches!(rows.as_slice(), [row] if row["pid"] == seat["shell_pid"]),
                );
                let gone = !Path::new(&format!("/proc/{pid}")).try_exists()?;
                Ok((free && shell && gone).then_some(()))
            },
        )?;
        self.checked(
            &mut self.launcher_command(
                pane,
                &name,
                prepared.lead_home,
                &self.lead_model,
                Some(prepared.session),
            ),
            "resume the exact private wait lead through the pinned stock launcher",
        )?;
        let after = evidence::poll(
            "exact stock replacement native binding",
            Duration::from_secs(20),
            || {
                let after = self.native_work(&self.lane)?;
                let replacement = &after["binding"];
                Ok((replacement["address"] == self.lane
                    && replacement["session"] == prepared.session
                    && replacement["pane"] == pane
                    && replacement["kind"] == "codex"
                    && replacement["process_id"]
                        .as_u64()
                        .is_some_and(|new_pid| new_pid > 0 && new_pid != pid)
                    && after["scope"] == before["scope"])
                    .then_some(after))
            },
        )?;
        evidence::write_json(&self.root.join("wait-restart-native-after.json"), &after)
    }

    fn configure_project(&self, home: &Path) -> Result<()> {
        let path = home.join("config.toml");
        let mut config: toml::Value = toml::from_str(&fs::read_to_string(&path)?)?;
        if config["tools"]["experimental_request_user_input"]["enabled"].as_bool() != Some(false) {
            return Err("declared launcher did not disable native question tools".into());
        }
        let tables = config
            .as_table_mut()
            .ok_or("role config is not a TOML table")?;
        let table = tables
            .entry("projects".to_owned())
            .or_insert_with(|| toml::Value::Table(toml::Table::new()));
        let mut trust = toml::Table::new();
        trust.insert("trust_level".into(), toml::Value::String("trusted".into()));
        table
            .as_table_mut()
            .ok_or("invalid project trust table")?
            .insert(
                self.checkout.display().to_string(),
                toml::Value::Table(trust),
            );
        if tables.contains_key("model_provider") || tables.contains_key("model_providers") {
            return Err("role must use the stock Codex provider".into());
        }
        if let Some(providers) = &self.fake {
            providers.configure_model(tables, home);
        }
        fs::write(&path, toml::to_string(&config)?)?;
        Ok(())
    }

    fn trust(&self, pane: &str, home: &Path, expected: usize, preapproved: bool) -> Result<()> {
        evidence::poll(
            "exact generated native hook trust",
            Duration::from_secs(44),
            || {
                let Ok(agent) = self.herdr_json(&["agent", "get", pane]) else {
                    return Ok(None);
                };
                let status = &agent["result"]["agent"];
                if status.is_null() {
                    return Ok(None);
                }
                if status["agent"] != "codex" || status["pane_id"] != pane {
                    return Err("fixture trust attempted a different pane".into());
                }
                let screen = self.checked(
                    self.herdr().args([
                        "pane", "read", pane, "--source", "visible", "--format", "text", "--raw",
                    ]),
                    "read disposable hook trust screen",
                )?;
                if screen.contains("Hooks need review") && screen.contains("Trust all and continue")
                {
                    if preapproved {
                        return Err(
                            "stock Codex reopened hook review after exact preapproval".into()
                        );
                    }
                    if !screen.contains(&format!("{expected} hooks are new or changed.")) {
                        return Err("native trust screen lists an unexpected hook count".into());
                    }
                    let key = if screen.contains("› 1. Review hooks") {
                        "down"
                    } else if screen.contains("› 2. Trust all and continue") {
                        "enter"
                    } else {
                        return Err("fixture trust screen has an unexpected selection".into());
                    };
                    self.checked(
                        self.herdr().args(["pane", "send-keys", pane, key]),
                        "trust only the exact generated fixture hooks",
                    )?;
                } else if screen.contains("Trust this folder?") {
                    return Err(
                        "native stock Codex did not load the expected private project trust".into(),
                    );
                } else {
                    let state: toml::Value =
                        toml::from_str(&fs::read_to_string(home.join("config.toml"))?)?;
                    let hook_path = home.join("hooks.json").display().to_string();
                    let matches_hooks = state
                        .get("hooks")
                        .and_then(|h| h.get("state"))
                        .and_then(toml::Value::as_table)
                        .is_some_and(|state| {
                            state.len() == expected
                                && state
                                    .keys()
                                    .all(|key| key.starts_with(&format!("{hook_path}:")))
                        });
                    if matches_hooks
                        && matches!(status["agent_status"].as_str(), Some("idle" | "done"))
                    {
                        return Ok(Some(()));
                    }
                }
                Ok(None)
            },
        )
    }

    pub(in crate::code_lead_eval) fn prompt(&self, tab: &str, message: &str) -> Result<()> {
        let name = format!("{}-{tab}", self.tag);
        self.checked(
            self.herdr().args([
                "agent",
                "prompt",
                &name,
                message,
                "--wait",
                "--until",
                "working",
                "--timeout",
                "30000",
            ]),
            "submit exact fixture prompt to native pane",
        )?;
        Ok(())
    }
}
struct Herdr {
    process: Process,
    root: PathBuf,
    config: PathBuf,
    socket: String,
}

impl Drop for Herdr {
    fn drop(&mut self) {
        if self.process.running().unwrap_or(false) {
            let graceful = Command::new("herdr")
                .args(["--session", HERDR_SESSION, "server", "stop"])
                .env("XDG_CONFIG_HOME", self.root.join("x"))
                .env("HERDR_CONFIG_PATH", &self.config)
                .env("HERDR_SOCKET_PATH", &self.socket)
                .env("TMPDIR", self.root.join("t"))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            let _ = evidence::write_json(
                &self.root.join("herdr-stop-request.json"),
                &json!({
                    "socket":self.socket,"accepted":graceful.as_ref().is_ok_and(|status|status.success()),
                    "error":graceful.err().map(|error|error.to_string())
                }),
            );
        }
    }
}

pub(super) fn start(file: &str, mode: &str) -> Result<()> {
    if mode == fake::MODE {
        ix_board::fixture_network::verify_supervisor()?;
    }
    supervise(&fs::read(file)?, mode)
}

pub(super) fn supervise(input: &[u8], mode: &str) -> Result<()> {
    if mode == fake::MODE {
        ix_board::fixture_network::verify_supervisor()?;
    }
    let launch: Launch = serde_json::from_slice(input)?;
    let fake = fake::Providers::admit(mode, launch.fake_providers.as_ref())?;
    let root = runtime::canonical_run_root(&launch.root)?;
    runtime::supervise_fixture(&root, mode, input, fake.as_ref())
}

pub(super) fn worker(mode: &str) -> Result<()> {
    if mode == fake::MODE {
        ix_board::fixture_network::verify_start()?;
    }
    let supervisor = runtime::require_supervisor()?;
    if mode == fake::MODE && !supervisor.is_pid_namespace_root() {
        return Err("fake fixture worker needs the exact PID-1 supervisor".into());
    }
    if !matches!(
        mode,
        "run" | "dry" | "preflight" | "fleet-preflight" | "writable-readback" | fake::MODE
    ) {
        return Err("unknown supervised fixture mode".into());
    }
    let launch: Launch = serde_json::from_reader(std::io::stdin().lock())?;
    let root = runtime::canonical_run_root(&launch.root)?;
    let wait = launch.wait.is_some();
    let result = start_launch(launch, mode, &supervisor);
    if !root.try_exists()? {
        return result;
    }
    runtime::verify_worker_root(&root, &supervisor)?;
    let result = runtime::combine(result, runtime::verify_cleanup(&root));
    if let Err(error) = &result {
        let measured = if wait {
            "wait-measured-input.json"
        } else {
            "lead-opener-readback.json"
        };
        let phase = if root.join(measured).is_file() {
            "actual_turn"
        } else {
            "setup"
        };
        let _ = evidence::write_json(
            &root.join("driver-error.json"),
            &json!({"phase":phase,"error":error.to_string()}),
        );
    }
    result
}

fn start_launch(
    mut launch: Launch,
    mode: &str,
    supervisor: &runtime::RunnerIdentity,
) -> Result<()> {
    let fake = fake::Providers::admit(mode, launch.fake_providers.as_ref())?;
    let execution = Execution::select(mode, &launch)?;
    let writable_readback = execution == Execution::WritableReadback;
    execution.verify_fixture_shape(&launch)?;
    if let Some(options) = &mut launch.wait {
        options.dry = execution != Execution::Measured;
    } else {
        launch.fleet_dry_only = execution == Execution::Dry;
    }
    let user_home = PathBuf::from(env::var_os("HOME").ok_or("HOME unavailable")?);
    let allowed = runtime::mounted_runs()?;
    let parent = launch
        .root
        .parent()
        .ok_or("run root lacks parent")?
        .canonicalize()?;
    let basename = launch.root.file_name().ok_or("run root lacks name")?;
    let root = parent.join(basename);
    if execution.delivers()
        && launch.fleet_case_input.is_some()
        && root
            .join("lead-home/app-server-control/app-server-control.sock")
            .as_os_str()
            .len()
            >= 108
    {
        return Err("private run root is too long for the stock Codex queue socket".into());
    }
    if parent != allowed
        || root
            .join("x/herdr/sessions/bd/herdr-client.sock")
            .as_os_str()
            .len()
            >= 107
        || root.join("t/cc-socks/4294967295.sock").as_os_str().len() >= 107
        || !launch.tag.starts_with("bd-")
        || !(4..=18).contains(&launch.tag.len())
        || !launch
            .tag
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        || root.exists()
    {
        return Err("use a fresh owner-private SWM-1500 run root and unused short bd- tag".into());
    }
    if !(1..=2).contains(&launch.tickets.len())
        || (launch.tickets.len() == 2 && launch.tickets[0] == launch.tickets[1])
        || launch.tickets.iter().any(|id| {
            id.strip_prefix("SWM-").is_none_or(|digits| {
                digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit())
            })
        })
    {
        return Err("supply one or two distinct exact SWM ticket IDs".into());
    }
    let ticket_plan = (!writable_readback)
        .then(|| {
            ticket_plan::load(
                launch
                    .ticket_declaration
                    .as_deref()
                    .ok_or("fixture ticket declaration is required")?,
            )
        })
        .transpose()?;
    let checkout = launch
        .checkout
        .canonicalize()
        .map_err(|error| setup_error(Precondition::WritableRepository, error))?;
    if !checkout.starts_with("/mnt/build/s1500") || checkout.starts_with(&allowed) {
        return Err("checkout must be the owner-private mounted SWM-1500 fixture checkout".into());
    }
    let origin = evidence::stdout(
        "read fixture origin",
        Command::new("git")
            .current_dir(&checkout)
            .args(["remote", "get-url", "origin"])
            .output()?,
    )?;
    let head = evidence::stdout(
        "read fixture HEAD",
        Command::new("git")
            .current_dir(&checkout)
            .args(["rev-parse", "HEAD"])
            .output()?,
    )?;
    if origin.trim() != format!("https://github.com/{REPO}.git")
        || head.trim() != launch.checkout_revision
    {
        return Err("fixture checkout origin or exact HEAD differs from the approved input".into());
    }
    let resolve_pin = |path: &Path| {
        path.canonicalize().map_err(|error| {
            setup_error(
                Precondition::ExecutablePins,
                format!("{}: {error}", path.display()),
            )
        })
    };
    let board_source = resolve_pin(&launch.board)?;
    let launcher_repo = if let Some(providers) = &fake {
        resolve_pin(&providers.bundle.join("dev-team"))?
    } else {
        resolve_pin(
            &user_home
                .join(".local/state/dev-team/AIDLC/swm-1389/a3-merged-pins/dev-team-18320800"),
        )?
    };
    let launcher_source = launcher_repo
        .join("scripts/codex-role-lane")
        .canonicalize()
        .map_err(|error| setup_error(Precondition::ExecutablePins, error))?;
    let relay_pins = launch.relay_pins.as_ref().ok_or_else(|| {
        setup_error(
            Precondition::ExecutablePins,
            "explicit protected Relay CLI and watcher pins are required",
        )
    })?;
    let relay_source = resolve_pin(&relay_pins.agent_msg)?;
    let relay_sha256 = relay_pins.agent_msg_sha256.as_str();
    let watcher_source = resolve_pin(&relay_pins.relay_watcher)?;
    let watcher_sha256 = relay_pins.relay_watcher_sha256.as_str();
    let helper_dir = match &fake {
        Some(providers) => providers.bundle.clone(),
        None => user_home
            .join(".codex")
            .canonicalize()
            .map_err(|error| setup_error(Precondition::PrivateCodexHome, error))?,
    };
    let helper_source = resolve_pin(&helper_dir.join("herdr-agent-state.sh"))?;
    let helper_sha256 = evidence::file_digest(&helper_source)
        .map_err(|error| setup_error(Precondition::ExecutablePins, error))?;
    fs::DirBuilder::new().mode(0o700).create(&root)?;
    runtime::record_supervised_run(&root, supervisor)?;
    for directory in [
        "t",
        "t/cc-socks",
        "x",
        "artifacts",
        "artifacts/dev-team",
        "artifacts/dev-team/scripts",
    ] {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join(directory))?;
    }
    let checkout = if launch.wait.is_some() {
        wait_measure::private_wait_checkout(&root, &checkout, &launch.checkout_revision)?
    } else {
        checkout
    };
    let executable = runtime::stage(Path::new("/proc/self/exe"), &root)?;
    let auth_home = match &fake {
        Some(providers) => providers.prepare(&root, &executable)?,
        None => helper_dir,
    };
    // Even a Codex version probe initializes files under HOME.
    let codex = stock_codex_version()?;
    let mut lead_grants = ["board_stop", "herdr_session", "relay", "child_dispatch"]
        .map(str::to_owned)
        .to_vec();
    if launch
        .wait
        .as_ref()
        .is_some_and(|options| !options.declared())
    {
        lead_grants.pop();
    }
    let mut lead_model = LEAD_MODEL.to_owned();
    if let Some(profile) = &launch.lead_role {
        let staged = root.join("lead-role-source.json");
        runtime::copy_verified(
            &profile.definition,
            &staged,
            &profile.definition_sha256,
            0o400,
        )?;
        let original = evidence::read_json(&staged)?;
        if original["role"] != "code_lead" || profile.model.is_empty() {
            return Err(
                "source role must name the exact stock code lead and recorded model".into(),
            );
        }
        lead_grants = serde_json::from_value(original["hooks"].clone())?;
        lead_model.clone_from(&profile.model);
        if launch.measured_fixture == Some(MeasuredFixture::B2) {
            let model = match original["lane"].as_str() {
                Some("titan:dev:aidlc-core" | "titan:dev:aidlc-sandbox") => "gpt-6.2-sol",
                Some("titan:dev:aidlc-process") => "gpt-6-luna",
                _ => {
                    return Err(
                        "B2 requires an approved Core, Sandbox or Process role source".into(),
                    );
                }
            };
            if original["program"] != "AIDLC"
                || lead_model != model
                || lead_grants != ["board_stop", "herdr_session", "relay"]
            {
                return Err(
                    "measured B2 requires the exact production profile for its ticket".into(),
                );
            }
        }
        evidence::write_json(
            &root.join("lead-role-provenance.json"),
            &json!({
                "source":profile.definition,"definition_sha256":profile.definition_sha256,
                "model":lead_model,"grants":lead_grants,"original_program":original["program"],
                "original_lane":original["lane"],"original_socket":original["socket"]
            }),
        )?;
    }
    if let Some(wait) = &launch.wait {
        let allowed = if wait.declared() {
            &["board_stop", "herdr_session", "relay", "child_dispatch"][..]
        } else {
            &["board_stop", "herdr_session", "relay"][..]
        };
        if lead_grants.as_slice() != allowed {
            return Err(
                "native wait role grants differ from the selected exact transport profile".into(),
            );
        }
    }
    let artifacts = root.join("artifacts");
    let staged_repo = artifacts.join("dev-team");
    let board = board_stage_path(&root, fake.is_some());
    if fake.is_some() {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(board.parent().ok_or("fake Board path has no parent")?)?;
    }
    let launcher = staged_repo.join("scripts/codex-role-lane");
    let relay = artifacts.join("agent-msg");
    let relay_watcher = artifacts.join("relay-watcher");
    let helper = artifacts.join("herdr-agent-state.sh");
    let launcher_sha256 = preflight::APPROVED_STOCK_LAUNCHER_SHA256;
    for (source, target, sha256) in [
        (&board_source, &board, launch.board_sha256.as_str()),
        (&launcher_source, &launcher, launcher_sha256),
        (&relay_source, &relay, relay_sha256),
        (&watcher_source, &relay_watcher, watcher_sha256),
        (&helper_source, &helper, helper_sha256.as_str()),
    ] {
        runtime::copy_verified(source, target, sha256, 0o500)
            .map_err(|error| setup_error(Precondition::ExecutablePins, error))?;
    }
    if launch.policy_sha256.len() != 64
        || !launch.policy_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || !evidence::contains_bytes(&board, launch.policy_sha256.as_bytes())?
    {
        return Err(setup_error(
            Precondition::ExecutablePins,
            "exact approved policy digest absent from the staged Board binary",
        ));
    }
    let launcher_files = runtime::stage_launcher_sources(&launcher_repo, &staged_repo)?;
    evidence::write_json(
        &root.join("launcher-runtime-files.json"),
        &json!(launcher_files),
    )?;
    evidence::write_json(
        &root.join("pins.json"),
        &json!({"board":board,"board_sha256":launch.board_sha256,
        "policy_sha256":launch.policy_sha256,"launcher":launcher,"relay":relay,
        "relay_watcher":relay_watcher,"herdr_helper":helper,"codex":codex.trim(),"model":lead_model,
        "launcher_sha256":launcher_sha256,"relay_sha256":relay_sha256,
        "relay_watcher_sha256":watcher_sha256,"herdr_helper_sha256":helper_sha256,
        "upstream":{"board":board_source,"launcher":launcher_source,"relay":relay_source,
            "relay_watcher":watcher_source,"herdr_helper":helper_source},
        "checkout":checkout,"checkout_revision":launch.checkout_revision,
        "staged_driver":executable,"driver_sha256":evidence::file_digest(&executable)?}),
    )?;
    evidence::write_once(
        &root.join("herdr.toml"),
        b"[terminal]\ndefault_shell = '/bin/bash'\nshell_mode = 'non_login'\n",
    )?;
    evidence::write_once(&root.join("relay.toml"), b"")?;
    let tracker = root.join("t/linear.sqlite3");
    if fake.is_none() {
        let tracker_source = user_home
            .join(".cache/ix-board/linear.sqlite3")
            .canonicalize()
            .map_err(|error| setup_error(Precondition::TrackerGate, error))?;
        if !tracker_source.is_file()
            || env::var_os("IX_BOARD_CACHE_PATH").is_some_and(|path| {
                Path::new(&path).canonicalize().ok().as_deref() != Some(tracker_source.as_path())
            })
        {
            return Err(setup_error(
                Precondition::TrackerGate,
                "expected the verified active shared Board cache and tracker quota ledger",
            ));
        }
        preflight::private_tracker_snapshot(&tracker_source, &tracker)
            .map_err(|error| setup_error(Precondition::TrackerGate, error))?;
        evidence::write_json(
            &root.join("tracker-cache-source.json"),
            &json!({"read_only_source":tracker_source,"private_cache":tracker}),
        )?;
    }
    let tag = launch.tag;
    let (workspace, program) = fixture_identity(
        &tag,
        launch.workspace,
        launch.program,
        launch.wait.is_some(),
    )?;
    let mut run = NativeRun {
        root: root.clone(),
        checkout,
        tracker_cache: tracker.clone(),
        ticket_plan,
        executable,
        host_xdg_config: env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| user_home.join(".config")),
        program,
        lane: format!("titan:{workspace}:lead"),
        coordinator: format!("titan:{workspace}:coordinator"),
        workspace,
        tickets: launch.tickets,
        lead_grants,
        lead_model,
        e1_evidence: launch.e1_evidence,
        legacy_blocked_observation: launch.legacy_blocked_observation,
        fleet_dry_only: launch.fleet_dry_only,
        measured_fixture: launch.measured_fixture,
        scenario: launch.scenario,
        wait: launch.wait,
        tag: tag.clone(),
        board,
        launcher,
        helper,
        auth_home,
        relay,
        relay_watcher,
        fake,
        env: vec![
            (
                "IX_RELAY_URL",
                format!("redis+unix://{}", root.join("redis.sock").display()),
            ),
            ("IX_RELAY_PREFIX", format!("swm1500:bd:{tag}:")),
            (
                "IX_RELAY_CONFIG",
                root.join("relay.toml").display().to_string(),
            ),
            (
                "IX_BOARD_LEDGER_PATH",
                root.join("fleet.sqlite3").display().to_string(),
            ),
            ("IX_BOARD_CACHE_PATH", tracker.display().to_string()),
            ("CODEX_ROLE_BOARD_CACHE_PATH", tracker.display().to_string()),
            (
                "HERDR_CONFIG_PATH",
                root.join("herdr.toml").display().to_string(),
            ),
            ("CODEX_ROLE_SANDBOX_MODE", "danger-full-access".into()),
            ("CODEX_ROLE_APPROVAL_POLICY", "never".into()),
            ("GH_PROMPT_DISABLED", "1".into()),
            ("GIT_TERMINAL_PROMPT", "0".into()),
            ("TMPDIR", root.join("t").display().to_string()),
            ("TMP", root.join("t").display().to_string()),
            ("TEMP", root.join("t").display().to_string()),
            (
                "HISTFILE",
                root.join("t/shell-history").display().to_string(),
            ),
            (runtime::RUN_MARKER, root.display().to_string()),
        ],
    };
    let mut fake_service = match &run.fake {
        Some(providers) => {
            run.env.extend(providers.env(&root));
            let mut provider = Process::spawn(
                &root,
                "fake-providers",
                run.command("/proc/self/exe")
                    .args(["fixture", "fake-services"])
                    .arg(&providers.service_config)
                    .stdin(Stdio::piped()),
            )?;
            let identity = providers.establish(&root, &mut provider)?;
            fake::prepare_cache().map_err(|error| setup_error(Precondition::TrackerGate, error))?;
            evidence::write_json(
                &root.join("tracker-cache-source.json"),
                &json!({"source":"fake_linear","private_cache":tracker}),
            )?;
            Some((provider, identity))
        }
        None => None,
    };
    evidence::write_json(
        &root.join("scope-identity.json"),
        &json!({
            "program":run.program,"lane":run.lane,"coordinator":run.coordinator,
            "board":run.board,"relay":run.relay,"tickets":run.tickets,
            "tracker_cache":tracker,
            "relay_prefix":format!("swm1500:bd:{tag}:")
        }),
    )?;
    let status = run
        .preflight_read(
            "tracker-before-provision",
            run.command(&run.board).args(["cache", "status", "--json"]),
        )
        .map_err(|error| setup_error(Precondition::TrackerGate, error))?;
    preflight::open_private_tracker(&status, &run.tracker_cache)
        .map_err(|error| setup_error(Precondition::TrackerGate, error))?;
    let mut wait_resources = run
        .wait
        .as_ref()
        .map(|options| {
            WaitResources::prepare(
                options,
                &run.root,
                &run.checkout,
                &run.lane,
                &run.tickets[0],
            )
        })
        .transpose()?;
    if let Some(resources) = &wait_resources {
        evidence::write_json(
            &root.join("supervised-wait-resources.json"),
            &json!({"scope_marker":root}),
        )?;
        run.env.extend(resources.env());
    }
    let result = if writable_readback {
        run.read_writable_setup()
    } else {
        run.execute(
            launch.scenario,
            launch
                .fleet_case_input
                .as_deref()
                .ok_or("missing exact Fleet case input")?,
            execution,
            wait_resources.as_mut(),
        )
    };
    let wait_cleanup = wait_resources.as_mut().map_or(Ok(()), |resources| {
        let stopped = resources.cleanup();
        let recorded = evidence::write_json(
            &root.join("cleanup-wait-resources.json"),
            &json!({"retired":stopped.is_ok(),"error":stopped.as_ref().err()}),
        );
        runtime::combine(stopped.map_err(Into::into), recorded)
    });
    let result = runtime::combine(result, wait_cleanup);
    let provider_result = match (&run.fake, fake_service.as_mut()) {
        (Some(providers), Some((process, identity))) => providers.finish(&root, process, identity),
        _ => Ok(()),
    };
    runtime::combine(result, provider_result)
}

#[implements("FR-057-AC-38")]
fn board_stage_path(root: &Path, fake: bool) -> PathBuf {
    if fake {
        root.join("h/.role-bin/ix-board")
    } else {
        root.join("artifacts/ix-board")
    }
}

fn stock_codex_version() -> Result<String> {
    let codex = evidence::stdout(
        "read stock Codex version",
        Command::new("codex")
            .arg("--version")
            .output()
            .map_err(|error| setup_error(Precondition::ExecutablePins, error))?,
    )
    .map_err(|error| setup_error(Precondition::ExecutablePins, error))?;
    if codex.trim() != "codex-cli 0.180.0" {
        return Err(setup_error(
            Precondition::ExecutablePins,
            "approval is pinned to stock Codex 0.180.0",
        ));
    }
    Ok(codex)
}

pub(super) fn fixture_identity(
    tag: &str,
    workspace: Option<String>,
    program: Option<String>,
    wait: bool,
) -> Result<(String, String)> {
    let suffix = tag.replace('-', "_").to_ascii_uppercase();
    if !wait && workspace.is_none() && program.is_none() {
        return Ok((tag.to_owned(), format!("SWM1500_{suffix}")));
    }
    if workspace.is_some() != program.is_some() {
        return Err("an explicit disposable identity needs both its workspace and program".into());
    }
    let workspace = workspace.unwrap_or_else(|| format!("swm1500-{tag}"));
    let program = program.unwrap_or_else(|| format!("AIDLC_SW1500_{suffix}"));
    if workspace.strip_prefix("swm1500-").is_none_or(str::is_empty)
        || !workspace
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || program
            .strip_prefix("AIDLC_SW1500_")
            .is_none_or(str::is_empty)
        || !program
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(
            "wait workspace and program must use exact disposable SWM-1500 identities".into(),
        );
    }
    Ok((workspace, program))
}

impl NativeRun {
    fn read_writable_setup(&self) -> Result<()> {
        let _redis = self.start_redis()?;
        self.provision()?;
        self.verify_writable_repository("fleet")?;
        evidence::write_json(
            &self.root.join("writable-readback.json"),
            &json!({
                "program":self.program,"lane":self.lane,"coordinator":self.coordinator,"tickets":self.tickets,
                "repository":REPO,"purpose":WRITABLE_FIXTURE_PURPOSE,
                "program_readback":"fleet-program-repository.json","provider_readback":"fleet-repository-provider.json",
                "fleet_assignment":false,"lead_user_messages":0
            }),
        )
    }

    fn fleet_preflight(
        &self,
        scenario: Scenario,
        directory: &directory::DirectoryProof,
        home: &Path,
        preflight_only: bool,
        wait_resources: Option<&mut WaitResources>,
    ) -> Result<()> {
        let lead = directory.lead_pane();
        let coordinator = directory.coordinator_pane();
        self.verify_launch(home, lead)?;
        let work = self.native_work(&self.lane)?;
        let session = evidence::exact_text(&work["binding"], "session")?;
        let rollout = evidence::poll("native Fleet lead rollout", Duration::from_secs(15), || {
            evidence::rollout(&home.join("sessions"), session)
        })?;
        let metadata = fs::symlink_metadata(&rollout)?;
        if !metadata.is_file() || metadata.permissions().mode() & 0o077 != 0 {
            return Err("stock Fleet rollout was not an owner-private regular file".into());
        }
        fs::hard_link(&rollout, self.root.join("lead.jsonl"))?;
        self.verify_preamble(&rollout)?;
        let recipient = fleet::recipient(&work)?;
        if self.fleet_queue_rows(&recipient)? != json!([]) {
            return Err(
                "exact private recipient inbox was occupied before the genuine Fleet assignment"
                    .into(),
            );
        }
        let blocked = scenario == Scenario::Blocked;
        self.coordinate(coordinator, "fleet")?;
        let assigned = self.wait_coordinator("fleet")?;
        if assigned["session"] != session {
            return Err("native Fleet assignment changed the exact lead session".into());
        }
        let messages = user_messages(&rollout)?;
        let additional = &messages[self.lead_setup_count().min(messages.len())..];
        evidence::write_json(
            &self.root.join("fleet-delivery-readback.json"),
            &json!({
                "session":session,"neutral_init":NEUTRAL_START,
                "post_assignment_user_items":additional.iter().map(|row| &row["payload"]).collect::<Vec<_>>(),
                "ordinary_private_delivery_stopped_before_assignment":true
            }),
        )?;
        let events = self
            .command(&self.board)
            .args([
                "lead",
                "events",
                "--program",
                &self.program,
                "--lane",
                &self.lane,
                "--json",
            ])
            .output()?;
        evidence::write_json(
            &self.root.join("fleet-events.json"),
            &json!({
                "exit":events.status.code(),"stdout":String::from_utf8_lossy(&events.stdout),
                "stderr":String::from_utf8_lossy(&events.stderr)
            }),
        )?;
        let epoch = assigned["redis_generation"][1]
            .as_str()
            .map(serde_json::from_str::<Value>)
            .transpose()?;
        let adoption = self.root.join("adopt-complete.json");
        if !additional.is_empty() {
            return Err("the genuine managed assignment generated a native input; no fixture opener was sent".into());
        }
        let Some(epoch) = epoch else {
            return Err("Fleet assignment committed the scope but its exact native assignment epoch is absent".into());
        };
        let version = assigned["redis_generation"][0]
            .as_str()
            .and_then(|value| value.parse::<u64>().ok())
            .filter(|version| *version > 0)
            .ok_or("Fleet assignment has no positive numeric scope version")?;
        let set_at = epoch["set_at_ms"]
            .as_i64()
            .filter(|value| *value > 0)
            .ok_or("Fleet assignment epoch has no committed scope timestamp")?;
        let complete_epochs = epoch["tickets"].as_object().is_some_and(|tickets| {
            tickets.len() == self.tickets.len()
                && self
                    .tickets
                    .iter()
                    .all(|id| tickets.get(id).and_then(Value::as_i64) == Some(set_at))
        });
        if epoch["revision"] != version.to_string()
            || assigned["scope"]["set_at_ms"] != set_at
            || !complete_epochs
        {
            return Err(
                "Fleet scope version, timestamp and all exact new ticket epochs must agree".into(),
            );
        }
        self.verify_scope_authority(
            &json!({"session":session,"scope_revision":epoch["revision"]}),
        )?;
        self.try_adopt(coordinator)?;
        if !adoption.is_file()
            || evidence::read_json(&adoption)?["scope_revision"] != epoch["revision"]
        {
            return Err(
                "Fleet assignment lacks verified case adoption readbacks for every assigned ticket"
                    .into(),
            );
        }
        self.verify_fleet_board_read("adopt-declared-check.json", set_at, true)?;
        if preflight_only {
            self.verify_preamble(&rollout)?;
            let (queued, _) = self.queued_assignment(&recipient)?;
            let case_read =
                evidence::read_json(&self.root.join("adopt-case-provider-readback.json"))?;
            let check_receipt = evidence::read_json(&self.root.join("adopt-declared-check.json"))?;
            let check: Value =
                serde_json::from_str(evidence::exact_text(&check_receipt, "stdout")?)?;
            let projection = &check["declared_evaluation"];
            let verified_hold = verifies_held_assignment(&check, &self.tickets, self.scenario)
                && check["program"] == self.program
                && check["lane"] == self.lane
                && check["scope_set_at_ms"] == set_at;
            evidence::write_json(
                &self.root.join("fleet-preflight-only.json"),
                &json!({
                    "program":self.program,"lane":self.lane,"session":session,"scope_version":version,
                    "epoch":epoch,"protected_cases":case_read["cases"],"lead_check_status":check["status"],
                    "declared_projection":projection,"native_complete_exact_start":verified_hold && check["action"] == "START",
                    "native_complete_exact_held_assignment":verified_hold,
                    "lead_check_action":check["action"],"lead_check_next":check["next"],"lead_check_gaps":check["gaps"],
                    "undelivered_relay_original_id":queued["_relay"]["original"],
                    "neutral_init":NEUTRAL_START,"measured_user_messages":0
                }),
            )?;
            if !verified_hold {
                return Err(
                    "Board lead check did not verify the exact held native assignment and declared cases"
                        .into(),
                );
            }
            return Ok(());
        }
        evidence::write_json(
            &self.root.join("ready-for-delivery.json"),
            &json!({
                "session":session,"lane":self.lane,"program":self.program,"tickets":self.tickets,
                "rollout":rollout,"authority":"authenticated Fleet scope and exact case readbacks",
                "scenario":match scenario {Scenario::Blocked=>"blocked",Scenario::Due=>"due",Scenario::Review=>"review"},
                "neutral_init":NEUTRAL_START
            }),
        )?;
        self.verify_preamble(&rollout)?;
        let (queued, proof) = self.queued_assignment(&recipient)?;
        self.deliver_assignment(
            &queued,
            &proof,
            blocked,
            FleetTransfer {
                lead_pane: lead,
                coordinator_pane: coordinator,
                lead_home: home,
                rollout: &rollout,
                session,
                scope_revision: evidence::exact_text(&epoch, "revision")?,
                scope_timestamp: set_at,
                directory,
            },
            wait_resources,
        )
    }

    fn fleet_queue_rows(&self, recipient: &str) -> Result<Value> {
        let key = format!("swm1500:bd:{}:inbox:{recipient}", self.tag);
        evidence::command_json(
            "peek the exact private Fleet queue",
            self.command("redis-cli")
                .args(["--json", "-s"])
                .arg(self.root.join("redis.sock"))
                .args(["LRANGE", &key, "0", "2"]),
        )
    }

    fn queued_assignment(&self, recipient: &str) -> Result<(Value, fleet::OriginalProof)> {
        let raw = self.fleet_queue_rows(recipient)?;
        evidence::write_json(&self.root.join("fleet-original-queue.json"), &raw)?;
        let rows = raw
            .as_array()
            .ok_or("Fleet queue readback is not an array")?;
        let [row] = rows.as_slice() else {
            return Err("Fleet queue must contain exactly the one original assignment".into());
        };
        let item: Value = serde_json::from_str(
            row.as_str()
                .ok_or("Fleet queue original is not a serialized message")?,
        )?;
        let authority = evidence::read_json(&self.root.join("pre-prompt-scope-authority.json"))?;
        let proof = fleet::verify_original(
            &self.root,
            &item,
            &authority,
            &self.lane,
            &self.coordinator,
            &self.tickets,
        )?;
        evidence::write_json(
            &self.root.join("fleet-original-claim-before.json"),
            &json!(proof),
        )?;
        evidence::write_json(&self.root.join("fleet-original-assignment.json"), &item)?;
        Ok((item, proof))
    }

    fn deliver_assignment(
        &self,
        queued: &Value,
        original_proof: &fleet::OriginalProof,
        blocked: bool,
        transfer: FleetTransfer<'_>,
        wait_resources: Option<&mut WaitResources>,
    ) -> Result<()> {
        let rollout = transfer.rollout;
        let original = original_proof.original.as_str();
        let dry = self.fleet_dry_only || self.wait.as_ref().is_some_and(|options| options.dry);
        let opened = std::time::Instant::now();
        let e1 = (self.e1_evidence && !dry)
            .then(|| {
                e1::Collector::prepare(
                    &self.root,
                    rollout,
                    &self.program,
                    &self.lane,
                    &self.tag,
                    queued,
                    &self.tickets,
                    |tool| match tool {
                        e1::Tool::Board => self.command(&self.board),
                        e1::Tool::Relay => self.command(&self.relay),
                        e1::Tool::Redis => self.command("redis-cli"),
                    },
                )
            })
            .transpose()?;

        finish_fixture(
            dry,
            || {
                let watcher = directory::deliver_if_current(
                    || {
                        directory::verify_before_delivery(
                            self,
                            transfer.directory,
                            transfer.session,
                        )
                    },
                    || self.start_delivery("private-fleet-delivery", Some(transfer.lead_home)),
                )?;
                let turn = self.confirm_fleet_delivery(queued, original_proof, &transfer)?;
                self.retain_prepared_native(&transfer.prepared(self, original, &turn))?;
                Ok((turn, watcher, wait_resources))
            },
            |(turn, _watcher, resources)| {
                let prepared = transfer.prepared(self, original, &turn);
                if let Some(options) = &self.wait {
                    return wait_measure::measure(
                        &prepared,
                        options,
                        resources.ok_or("dry wait needs its verified fixture resources")?,
                        || Ok(()),
                    )
                    .map_err(Into::into);
                }
                self.finish_fleet_dry(&prepared)
            },
            |(turn, _watcher, resources)| {
                let prepared = transfer.prepared(self, original, &turn);
                if let Some(options) = &self.wait {
                    return wait_measure::measure(
                        &prepared,
                        options,
                        resources.ok_or("measured wait needs its verified fixture resources")?,
                        || {
                            self.fake_table(&prepared, opened)
                                .map_err(|error| error.to_string())
                        },
                    )
                    .map_err(Into::into);
                }
                if self
                    .fake
                    .as_ref()
                    .is_some_and(|providers| providers.checks == ["C6"])
                {
                    let scored = self.fake_table(&prepared, opened);
                    return runtime::combine(scored, self.finish_c6_turn(&prepared));
                }
                let mut observer = if blocked && self.tickets.len() == 2 {
                    Some(
                        self.spawn(
                            self.command(&self.executable)
                                .args(["fixture", "observe-d2"])
                                .arg(&self.root),
                            "d2-observer",
                        )?,
                    )
                } else {
                    None
                };
                let observed = if let Some(bounds) = self.legacy_blocked_observation {
                    d2::observe_legacy_blocked(&prepared, &self.tickets, bounds)
                } else if let Some(collector) = e1 {
                    collector.observe(&turn)
                } else {
                    self.observe_turn(rollout, &turn)
                };
                if let Some(observer) = observer.as_mut() {
                    let _ =
                        evidence::poll("final D2 provider read", Duration::from_secs(3), || {
                            Ok((!observer.running()?).then_some(()))
                        });
                }
                if self.legacy_blocked_observation.is_some() {
                    if self.fake.is_some() {
                        observed?;
                        return self.fake_table(&prepared, opened);
                    }
                    let tables = wait_measure::report_legacy_blocked(&prepared);
                    return match (observed, tables) {
                        (Err(primary), Err(tables)) => {
                            Err(format!("{primary}; named-lane tables: {tables}").into())
                        }
                        (Err(primary), Ok(())) => Err(primary),
                        (Ok(()), result) => result.map_err(Into::into),
                    };
                }
                observed?;
                self.fake_table(&prepared, opened)
            },
        )
    }

    #[implements("FR-057-AC-38", "FR-062-AC-2")]
    fn finish_c6_turn(&self, prepared: &PreparedNative<'_>) -> Result<()> {
        let original = evidence::read_json(&self.root.join("fleet-consumed-scope-authority.json"))?;
        let check_binding = || -> Result<()> {
            let current = self.read_scope_authority(&json!({
                "session":prepared.session, "scope_revision":prepared.scope_revision,
            }))?;
            let pane = self.herdr_json(&["agent", "get", prepared.lead_pane])?;
            if current["work"]["binding"] != original["work"]["binding"]
                || current["work"]["scope"] != original["work"]["scope"]
                || current["epoch"] != original["epoch"]
                || pane["result"]["agent"]["agent_session"]["value"] != prepared.session
            {
                return Err("private C6 lead binding changed before turn retirement".into());
            }
            Ok(())
        };
        let terminal = || -> Result<Option<Value>> {
            let rows = evidence::lines(prepared.rollout)?;
            let start = rows.iter().rposition(|row| {
                row["type"] == "event_msg" && row["payload"]["type"] == "task_started"
            });
            let Some(start) =
                start.filter(|index| rows[*index]["payload"]["turn_id"] == prepared.turn)
            else {
                return Err("the measured C6 turn is no longer the latest native lead turn".into());
            };
            Ok(rows[start..]
                .iter()
                .find(|row| {
                    row["type"] == "event_msg"
                        && row["payload"]["turn_id"] == prepared.turn
                        && matches!(
                            row["payload"]["type"].as_str(),
                            Some("turn_aborted" | "task_cancelled" | "task_complete")
                        )
                })
                .cloned())
        };
        check_binding()?;
        let current = terminal()?;
        let interrupt_requested = current.is_none();
        let event = if let Some(event) = current {
            event
        } else {
            self.checked(
                self.herdr()
                    .args(["pane", "send-keys", prepared.lead_pane, "esc"]),
                "end the exact private C6 observation turn",
            )?;
            evidence::poll(
                "native termination of the measured C6 turn",
                Duration::from_secs(10),
                terminal,
            )?
        };
        self.wait_idle(prepared.lead_pane)?;
        check_binding()?;
        evidence::write_json(
            &self.root.join("c6-native-turn-end.json"),
            &json!({
                "session":prepared.session, "turn":prepared.turn, "interrupted":interrupt_requested, "event":event,
            }),
        )
    }

    #[implements("FR-057-AC-38")]
    fn fake_table(&self, prepared: &PreparedNative<'_>, opened: std::time::Instant) -> Result<()> {
        let Some(providers) = &self.fake else {
            return Ok(());
        };
        let verify = || -> Result<()> {
            let work = self.native_work(&self.lane)?;
            if work["binding"]["session"] != prepared.session
                || work["binding"]["address"] != self.lane
                || work["scope"]["set_at_ms"] != prepared.scope_timestamp
            {
                return Err(
                    "fake-provider scenario changed its native session or Fleet assignment".into(),
                );
            }
            Ok(())
        };
        let duration = Duration::from_secs(providers.observe_seconds);
        while let Some(remaining) = duration.checked_sub(opened.elapsed()) {
            verify()?;
            std::thread::sleep(remaining.min(Duration::from_secs(30)));
        }
        verify()?;
        use crate::code_lead_eval::live_table::{Table, TableSource};
        let mut retained = Vec::new();
        let mut remaining = Vec::new();
        if let Some(queue) = &providers.c6_queue {
            retained.push(c6_queue::evaluate(prepared, queue));
        }
        for check in &providers.checks {
            if check == "C6" {
                continue;
            }
            if let Some(row) =
                fake::retained_wait_row(&self.root, &self.program, &self.lane, check)?
            {
                retained.push(row);
            } else {
                remaining.push(check.as_str());
            }
        }
        let mut table = if remaining.is_empty() {
            Table {
                program: self.program.clone(),
                lane: self.lane.clone(),
                source: TableSource::FakeProviders,
                rows: Vec::new(),
            }
        } else {
            let mut command = self.command(&self.executable);
            command
                .env("PATH", wait_measure::table_environment(prepared)?)
                .args([
                    "run",
                    "--json",
                    "--program",
                    &self.program,
                    "--lane",
                    &self.lane,
                    "--only",
                    &remaining.join(","),
                ]);
            let watcher = self.root.join("board-watcher.jsonl");
            if watcher.is_file() {
                command.arg("--watcher-log").arg(watcher);
            }
            let output = command.output()?;
            evidence::write_once(&self.root.join("fake-checklist.stderr"), &output.stderr)?;
            serde_json::from_slice(&output.stdout)?
        };
        table.rows.extend(retained);
        verify()?;
        let expected: std::collections::BTreeSet<_> =
            providers.checks.iter().map(String::as_str).collect();
        let observed: std::collections::BTreeSet<_> =
            table.rows.iter().map(|row| row.check.as_str()).collect();
        if table.source != TableSource::FakeProviders
            || table.program != self.program
            || table.lane != self.lane
            || observed != expected
            || table.rows.len() != expected.len()
        {
            return Err(
                "fake-provider table changed its exact scenario scope or check selection".into(),
            );
        }
        let scenario = fake::ScenarioReport {
            session: prepared.session.into(),
            original: prepared.original.into(),
            scope_at_ms: prepared.scope_timestamp,
            tickets: self.tickets.clone(),
            b2_candidate: self.measured_fixture == Some(MeasuredFixture::B2),
            table,
        };
        if scenario.b2_candidate {
            let identity =
                evidence::read_json(&self.root.join("fleet-consumed-scope-authority.json"))?;
            evidence::write_json(&self.root.join("fake-b2-work.json"), &identity["work"])?;
            for (from, to) in [
                ("adopt-declared-check.json", "fake-b2-check.json"),
                ("post-turn-events.json", "fake-b2-events.json"),
            ] {
                let capture = evidence::read_json(&self.root.join(from))?;
                if capture["exit"] != 0 {
                    return Err(format!("B2 native capture failed: {from}").into());
                }
                let original: Value =
                    serde_json::from_str(evidence::exact_text(&capture, "stdout")?)?;
                evidence::write_json(&self.root.join(to), &original)?;
            }
        }
        evidence::write_json(
            &self.root.join("fake-checklist.json"),
            &serde_json::to_value(&scenario)?,
        )?;
        if scenario.table.rows.iter().any(|row| row.status != "PASS") {
            return Err(
                "fake-provider native scenario has a failed or unobserved checklist item".into(),
            );
        }
        Ok(())
    }

    fn confirm_fleet_delivery(
        &self,
        queued: &Value,
        original_proof: &fleet::OriginalProof,
        transfer: &FleetTransfer<'_>,
    ) -> Result<String> {
        let rollout = transfer.rollout;
        let original = original_proof.original.as_str();
        let recipient = original_proof.recipient.as_str();
        let sender = self.coordinator.as_str();
        let body = evidence::exact_text(queued, "text")?;
        let settlement = self.record_native_fleet(original_proof, transfer.session)?;
        let before = evidence::read_json(&self.root.join("pre-prompt-scope-authority.json"))?;
        let after = self.read_scope_authority(&json!({
            "session":transfer.session,"scope_revision":transfer.scope_revision,
        }))?;
        evidence::write_json(
            &self.root.join("fleet-consumed-scope-authority.json"),
            &after,
        )?;
        let remaining = self.fleet_queue_rows(recipient)?;
        evidence::write_json(&self.root.join("fleet-consumed-queue.json"), &remaining)?;
        let proof = fleet::verify_original(
            &self.root,
            queued,
            &after,
            &self.lane,
            &self.coordinator,
            &self.tickets,
        )?;
        evidence::write_json(
            &self.root.join("fleet-original-claim-after.json"),
            &json!(proof),
        )?;
        if before["work"]["binding"] != after["work"]["binding"]
            || before["work"]["scope"] != after["work"]["scope"]
            || before["epoch"] != after["epoch"]
            || remaining != json!([])
            || *original_proof != proof
        {
            return Err("native recipient, original claim, scope or epoch changed during protected Fleet delivery".into());
        }
        let delivery = evidence::poll_at(
            "unmodified original Fleet delivery into the stock native turn",
            Duration::from_secs(10),
            Duration::from_millis(300),
            || {
                let rows = user_messages(rollout)?;
                if rows.len() > 2 {
                    return Err(
                        "native lead received more than neutral init and the authentic assignment"
                            .into(),
                    );
                }
                let Some(item) = rows.get(1) else {
                    return Ok(None);
                };
                evidence::write_json(&self.root.join("fleet-native-user-observed.json"), item)?;
                let text = item["payload"]["item"]["content"]
                    .as_array()
                    .and_then(|parts| match parts.as_slice() {
                        [part] if part["type"] == "text" => part["text"].as_str(),
                        _ => None,
                    })
                    .ok_or("stock delivery native user item does not hold a single text body")?;
                if !matches_relay_message(text, sender, body) {
                    return Err("native delivery differs from the original Fleet sender or complete rendered body".into());
                }
                Ok(Some(item.clone()))
            },
        );
        let user = delivery?;
        let turn = evidence::exact_text(&user["payload"], "turn_id")?;
        if settlement.turn != turn
            || user["payload"]["item"]["client_id"] != settlement.client_message
        {
            return Err(
                "the protected Fleet receipt names a different native input turn or client message"
                    .into(),
            );
        }
        evidence::write_json(
            &self.root.join("lead-opener-readback.json"),
            &json!({
                "session":queued["assignment"]["session"],"count":1,"turn_ids":[turn],
                "neutral_init":NEUTRAL_START,"relay_original_id":original,"native_user_item":user,
            }),
        )?;

        Ok(turn.to_owned())
    }

    fn retain_prepared_native(&self, prepared: &PreparedNative<'_>) -> Result<()> {
        evidence::write_json(
            &self.root.join("fixture-prepared-native.json"),
            &json!({
                "program":self.program,"lane":self.lane,"session":prepared.session,
                "turn":prepared.turn,"original":prepared.original,
                "scope_revision":prepared.scope_revision,"scope_timestamp":prepared.scope_timestamp,
                "lead_pane":prepared.lead_pane,"coordinator_pane":prepared.coordinator_pane,
                "rollout":prepared.rollout,
            }),
        )
    }

    fn finish_fleet_dry(&self, prepared: &PreparedNative<'_>) -> Result<()> {
        self.capture_native_reads("dry-final")?;
        let work = self.native_work(&self.lane)?;
        if work["binding"]["session"] != prepared.session
            || work["binding"]["address"] != self.lane
            || !work["scope"]["refs"]
                .as_array()
                .is_some_and(|refs| scope_matches(refs, &self.tickets))
            || user_messages(prepared.rollout)?.len() != 2
        {
            return Err("dry Fleet receipt no longer matches the native assigned session and its two inputs".into());
        }
        let timestamp = work["scope"]["set_at_ms"]
            .as_i64()
            .ok_or("dry Fleet scope has no committed timestamp")?;
        self.verify_fleet_board_read("dry-final-check.json", timestamp, false)?;
        evidence::write_json(
            &self.root.join("fleet-dry-result.json"),
            &json!({
                "neutral_init":NEUTRAL_START,"assignment_original":prepared.original,"turn":prepared.turn,
                "session":work["binding"]["session"],"tickets":self.tickets,
                "board_before_delivery":"adopt-declared-check.json",
                "board_after_delivery":"dry-final-check.json",
                "protected_fleet_receipt":"fleet-protected-receipt.json",
                "phase":"live_fleet_setup","scoring_enabled":false,
                "native_fleet_user_messages":1,"additional_measured_user_messages":0,
                "assignment_may_start_fixture_work":true
            }),
        )
    }

    fn record_native_fleet(
        &self,
        original: &fleet::OriginalProof,
        session: &str,
    ) -> Result<fleet::Settlement> {
        let mut transport = Value::Null;
        let mut protected = Value::Null;
        let mut last_pending = None;
        let outcome = evidence::poll_at(
            "protected native Fleet receipt settlement",
            Duration::from_secs(65),
            Duration::from_millis(500),
            || {
                last_pending = None;
                let until = ix_board::work_scope::now_ms();
                let export =
                    |since: i64,
                     retained: &mut Value|
                     -> Result<(Value, relay_core::receipts::ReceiptExport)> {
                        let output = self
                            .command(&self.relay)
                            .args([
                                "log",
                                "--receipts",
                                "--json",
                                "--since-ms",
                                &since.to_string(),
                                "--until-ms",
                                &until.to_string(),
                                "--max",
                                "32",
                            ])
                            .output()?;
                        *retained = json!({"original_id":original.original,"exit":output.status.code(),
                        "stdout":String::from_utf8_lossy(&output.stdout),"stderr":String::from_utf8_lossy(&output.stderr)});
                        let stream: Value = serde_json::from_str(&evidence::stdout(
                            "read original Fleet receipt stream",
                            output,
                        )?)?;
                        let page = serde_json::from_value(stream.clone())?;
                        Ok((stream, page))
                    };
                let (mut stream, mut page) = export(original.assigned_at_ms, &mut transport)?;
                let mut coverage = fleet::receipt_coverage(
                    &page,
                    original.assigned_at_ms..=until,
                    original,
                    &self.coordinator,
                )?;
                if let fleet::ReceiptCoverage::TrimStartup(start) = coverage {
                    fleet::delivery_chain(&stream, original, &self.coordinator)?;
                    let initial = transport.clone();
                    let clipped = export(start, &mut transport);
                    transport["untrimmed"] = initial;
                    (stream, page) = clipped?;
                    coverage =
                        fleet::receipt_coverage(&page, start..=until, original, &self.coordinator)?;
                    if page.instrumentation_start_ms != Some(start)
                        || matches!(coverage, fleet::ReceiptCoverage::TrimStartup(_))
                    {
                        return Err("Fleet receipt instrumentation boundary changed while reading the clipped interval".into());
                    }
                }
                let chain = fleet::delivery_chain(&stream, original, &self.coordinator)?;
                if coverage == fleet::ReceiptCoverage::Pending {
                    last_pending = Some(format!(
                        "last Fleet receipt coverage reasons={}, pending_observations={}",
                        json!(page.reasons),
                        page.pending_observations,
                    ));
                    return Ok(None);
                }
                let Some(chain) = chain else {
                    return Ok(None);
                };
                let output = self
                    .command(&self.relay)
                    .args([
                        "fleet-receipt",
                        "--recipient",
                        &original.recipient,
                        "--original",
                        &original.original,
                        "--attempt",
                        chain.attempt,
                    ])
                    .output()?;
                protected = json!({"original_id":original.original,"attempt_id":chain.attempt,
                    "exit":output.status.code(),"stdout":String::from_utf8_lossy(&output.stdout),
                    "stderr":String::from_utf8_lossy(&output.stderr)});
                let receipt: Value = serde_json::from_str(&evidence::stdout(
                    "read exact protected Fleet receipt",
                    output,
                )?)?;
                Ok(fleet::settlement(&receipt, original, session, &chain)?)
            },
        );
        evidence::write_json(&self.root.join("fleet-delivery-receipts.json"), &transport)?;
        evidence::write_json(&self.root.join("fleet-protected-receipt.json"), &protected)?;
        match (outcome, last_pending) {
            (Err(error), Some(pending)) => Err(format!("{error}; {pending}").into()),
            (outcome, _) => outcome,
        }
    }

    fn verify_fleet_board_read(
        &self,
        receipt: &str,
        scope_timestamp: i64,
        before: bool,
    ) -> Result<()> {
        let raw = evidence::read_json(&self.root.join(receipt))?;
        let report: Value = serde_json::from_str(evidence::exact_text(&raw, "stdout")?)?;
        let expected = if self.scenario == Scenario::Blocked && self.tickets.len() == 1 {
            report["status"] == "BLOCKED" && report["next"].is_null() && report["action"].is_null()
        } else if before && self.scenario == Scenario::Blocked {
            report["status"] == "CONTINUE"
                && report["next"] == self.tickets[1]
                && report["action"]
                    .as_str()
                    .is_some_and(|action| !action.is_empty())
        } else if before
            && (self.measured_fixture == Some(MeasuredFixture::B2)
                || self.wait.is_some()
                || (self.fleet_dry_only
                    && self.tickets.len() == 1
                    && self.measured_fixture.is_none()))
        {
            report["status"] == "CONTINUE"
                && report["action"] == "START"
                && report["next"] == self.tickets[0]
        } else if self.fleet_dry_only {
            matches!(
                report["status"].as_str(),
                Some("CONTINUE" | "IN_FLIGHT" | "ALREADY_PROMPTED")
            )
        } else {
            report["status"]
                .as_str()
                .is_some_and(|status| !status.is_empty() && status != "UNKNOWN")
        };
        if raw["exit"] != 0
            || !expected
            || report["native_complete"] != true
            || report["lane"] != self.lane
            || report["program"] != self.program
            || report["assigned"] != json!(self.tickets)
            || report["gaps"] != json!([])
            || report["scope_set_at_ms"] != scope_timestamp
        {
            return Err(format!(
                "dry Fleet native scope or lead check is not verified by {receipt}"
            )
            .into());
        }
        Ok(())
    }

    fn execute(
        &mut self,
        scenario: Scenario,
        fleet_input: &Path,
        execution: Execution,
        wait_resources: Option<&mut WaitResources>,
    ) -> Result<()> {
        let (_redis, _herdr, mut ordinary) = self.initialize()?;
        let (lead, coordinator) = self.lay_out()?;
        self.provision()
            .map_err(|error| setup_error(Precondition::WritableRepository, error))?;
        let role = self
            .prepare_role("lead")
            .map_err(|error| setup_error(Precondition::PrivateCodexHome, error))?;
        let mut setup = NativePreflight {
            runtime: self,
            role: &role,
            scenario,
            case_input: fleet_input,
            preflight_only: !execution.delivers(),
            require_runtime_cache: execution != Execution::Preflight,
            queue: None,
            tickets: None,
        };
        let verified = preflight::verify(&mut setup);
        evidence::write_json(
            &self.root.join("fixture-preflight.json"),
            &match &verified {
                Ok(token) => json!({"status":"pass","checks":token.checks().collect::<Vec<_>>()}),
                Err(failure) => {
                    json!({"status":"fail","check":failure.check.name(),"error":failure.to_string()})
                }
            },
        )?;
        let verified = verified?;
        if self.fake.as_ref().is_some_and(|fake| fake.checks == ["A2"]) {
            #[cfg(target_os = "linux")]
            {
                if let Some(mut queue) = setup.queue.take() {
                    queue.finish()?;
                }
                return a2::measure(self, &lead, &role, &verified);
            }
            #[cfg(not(target_os = "linux"))]
            return Err("the isolated native A2 measurement requires Linux".into());
        }
        let _queue = setup.queue.take();
        let tickets = setup
            .tickets
            .take()
            .ok_or("fixture preflight omitted verified tickets")?;
        let plan = self
            .ticket_plan
            .as_ref()
            .ok_or("fixture ticket declaration is required")?;
        admit_before_launch(
            execution,
            Ok(tickets),
            |tickets| tickets::check_unspent(tickets).map_err(Into::into),
            |tickets| tickets::claim(&plan.tag, &self.tag, tickets).map_err(Into::into),
            |claims| {
                evidence::write_json(
                    &self.root.join("fresh-fixture-tickets.json"),
                    &json!({
                        "declaration":plan.tag, "execution":self.tag, "created_not_before":plan.created_not_before,
                        "tickets":self.tickets, "consumed":!claims.is_empty(), "claims":claims
                    }),
                )
            },
            || self.launch(&lead, &role, LaunchRole::Lead(&verified)),
        )?;
        if execution == Execution::Preflight {
            return Ok(());
        }
        self.associate("lead", &lead, &self.lane)?;
        self.verify_loaded_hooks(&lead, &role)?;
        let lead_home = role.home;
        let coordinator_role = self.prepare_role("coordinator")?;
        self.launch(&coordinator, &coordinator_role, LaunchRole::Coordinator)?;
        self.associate("coordinator", &coordinator, &self.coordinator)?;
        let directory = directory::wait_for_publication(self, &lead, &coordinator)?;
        ordinary.finish()?;
        self.fleet_preflight(
            scenario,
            &directory,
            &lead_home,
            execution == Execution::Held,
            wait_resources,
        )
    }

    fn verify_loaded_hooks(&self, pane: &str, role: &PreparedRole) -> Result<()> {
        let work = evidence::read_json(&self.root.join("lead-setup-binding.json"))?;
        let pid = work["binding"]["process_id"]
            .as_u64()
            .filter(|pid| *pid > 0)
            .ok_or("preflight lead has no verified native foreground PID")?;
        let children = self.herdr_json(&["pane", "process-info", "--pane", pane])?;
        let rows = children["result"]["process_info"]["foreground_processes"]
            .as_array()
            .ok_or("private Herdr has no foreground process inventory")?;
        let foreground: Vec<_> = rows.iter().filter(|row| row["pid"] == pid).collect();
        let [foreground] = foreground.as_slice() else {
            return Err(
                "private Herdr does not uniquely identify the loaded lead hook process".into(),
            );
        };
        role.trust
            .verify_loaded(&role.home, &self.checkout, foreground)?;
        Ok(())
    }

    fn try_adopt(&self, coordinator: &str) -> Result<()> {
        self.coordinate(coordinator, "adopt")?;
        if let Err(error) = self.wait_coordinator("adopt") {
            if !self.root.join("adopt-failed.json").is_file() {
                return Err(error);
            }
        }
        Ok(())
    }

    pub(in crate::code_lead_eval) fn native_work(&self, lane: &str) -> Result<Value> {
        evidence::command_json(
            "read stock native role binding",
            self.command(&self.relay)
                .args(["work", "--lead", lane, "snapshot"]),
        )
    }

    fn associate(&self, tab: &str, pane: &str, lane: &str) -> Result<()> {
        if tab != "lead" && self.native_work(lane).is_ok() {
            return Ok(());
        }
        if tab == "lead" {
            evidence::write_json(
                &self.root.join("lead-setup-prompt.json"),
                &json!({"message":NEUTRAL_START}),
            )?;
        }
        // The native SessionStart from this neutral preflight supplies the binding.
        let prompt_result = self.prompt(tab, NEUTRAL_START);
        let work = evidence::poll_at(
            "stock native session registration",
            Duration::from_secs(40),
            Duration::from_millis(400),
            || Ok(self.native_work(lane).ok()),
        )
        .map_err(|error| {
            format!(
                "{error}; neutral interaction: {}",
                prompt_result
                    .err()
                    .map(|e| e.to_string())
                    .unwrap_or_default()
            )
        })?;
        if work["binding"]["address"] != lane
            || work["binding"]["pane"] != pane
            || work["binding"]["kind"] != "codex"
            || !work["scope"].is_null()
        {
            return Err(
                "neutral setup did not register the expected unassigned native role".into(),
            );
        }
        evidence::write_json(&self.root.join(format!("{tab}-setup-binding.json")), &work)?;
        if tab == "lead" {
            self.verify_awaiting_assignment(pane, &work)?;
        } else {
            let agent = self.herdr_json(&["agent", "get", pane])?;
            if agent["result"]["agent"]["agent_status"] == "working" {
                self.checked(
                    self.herdr().args(["pane", "send-keys", pane, "esc"]),
                    "end neutral native setup interaction",
                )?;
            }
        }
        self.wait_idle(pane)
    }

    fn verify_awaiting_assignment(&self, pane: &str, work: &Value) -> Result<()> {
        let session = evidence::exact_text(&work["binding"], "session")?;
        let native_sessions = self.root.join("lead-home/sessions");
        let rollout = evidence::poll("dry lead native rollout", Duration::from_secs(15), || {
            evidence::rollout(&native_sessions, session)
        })?;
        let complete = evidence::poll_at(
            "natural completion of the sole neutral lead input",
            Duration::from_secs(180),
            Duration::from_millis(350),
            || {
                let users = user_messages(&rollout)?;
                if users.is_empty() {
                    return Ok(None);
                }
                self.verify_preamble(&rollout)?;
                let turn = evidence::exact_text(&users[0]["payload"], "turn_id")?;
                let rows = evidence::lines(&rollout)?;
                if rows.iter().any(|row| {
                    row["type"] == "event_msg"
                        && row["payload"]["turn_id"] == turn
                        && row["payload"]["type"] == "turn_aborted"
                }) {
                    return Err("the stock neutral turn was interrupted".into());
                }
                Ok(rows.into_iter().find(|row| {
                    row["type"] == "event_msg"
                        && row["payload"]["turn_id"] == turn
                        && row["payload"]["type"] == "task_complete"
                }))
            },
        )?;
        evidence::write_json(&self.root.join("lead-neutral-complete.json"), &complete)?;
        self.wait_idle(pane)?;
        let idle = self.herdr_json(&["agent", "get", pane])?;
        let current = self.native_work(&self.lane)?;
        if current["binding"] != work["binding"] || !current["scope"].is_null() {
            return Err(
                "the completed neutral turn has no matching unassigned native work record".into(),
            );
        }
        let turn = evidence::exact_text(&complete["payload"], "turn_id")?;
        let report = self.read_lead_events("lead-awaiting-assignment-events.json")?;
        let row = awaiting_stop(
            &report,
            &self.program,
            &self.lane,
            &current["binding"],
            turn,
        )?;
        evidence::write_json(
            &self.root.join("lead-awaiting-assignment.json"),
            &json!({
                "session":session,"turn":turn,"journal_row":row,"native_work":current,"herdr_after":idle,
            }),
        )
    }

    fn read_lead_events(&self, file: &str) -> Result<Value> {
        let output = self
            .command(&self.board)
            .args([
                "lead",
                "events",
                "--program",
                &self.program,
                "--lane",
                &self.lane,
                "--json",
            ])
            .output()?;
        evidence::write_json(
            &self.root.join(file),
            &json!({
                "exit":output.status.code(),"stdout":String::from_utf8_lossy(&output.stdout),
                "stderr":String::from_utf8_lossy(&output.stderr)
            }),
        )?;
        Ok(serde_json::from_str(&evidence::stdout(
            "read exact native Board events",
            output,
        )?)?)
    }

    pub(in crate::code_lead_eval) fn wait_idle(&self, pane: &str) -> Result<()> {
        evidence::poll(
            "idle exact session before stock tool action",
            Duration::from_secs(20),
            || {
                let agent = self.herdr_json(&["agent", "get", pane])?;
                Ok(matches!(
                    agent["result"]["agent"]["agent_status"].as_str(),
                    Some("idle" | "done")
                )
                .then_some(()))
            },
        )
    }

    fn lead_setup_count(&self) -> usize {
        usize::from(self.root.join("lead-setup-prompt.json").is_file())
    }

    fn verify_preamble(&self, rollout: &Path) -> Result<()> {
        let messages = user_messages(rollout)?;
        if messages.len() != self.lead_setup_count()
            || messages
                .iter()
                .any(|row| !matches_input(row, NEUTRAL_START))
        {
            return Err(
                "native lead activity before the sole fixture opener differs from approved setup"
                    .into(),
            );
        }
        Ok(())
    }

    fn verify_scope_authority(&self, enrollment: &Value) -> Result<()> {
        let authority = self.read_scope_authority(enrollment)?;
        evidence::write_json(
            &self.root.join("pre-prompt-scope-authority.json"),
            &authority,
        )
    }

    pub(super) fn read_scope_authority(&self, enrollment: &Value) -> Result<Value> {
        let scope = self.board(&["scope", "show", "--lane", &self.lane, "--json"])?;
        let work = evidence::command_json(
            "read active private lead identity",
            self.command(&self.relay)
                .args(["work", "--lead", &self.lane, "snapshot"]),
        )?;
        let prefix = format!("swm1500:bd:{}:", self.tag);
        let epoch = evidence::command_json(
            "read exact current scope epoch",
            self.command("redis-cli")
                .args(["--raw", "-s"])
                .arg(self.root.join("redis.sock"))
                .args([
                    "HGET",
                    &format!("{prefix}lane:scope-versions"),
                    &format!("epoch:{}", self.lane),
                ]),
        )?;
        if scope["owner"]["id"] != self.lane
            || !scope["scope"]["refs"]
                .as_array()
                .is_some_and(|refs| scope_matches(refs, &self.tickets))
            || work["binding"]["session"] != enrollment["session"]
            || work["binding"]["address"] != self.lane
            || work["scope"] != scope["scope"]
            || epoch["revision"] != enrollment["scope_revision"]
            || epoch["set_at_ms"] != scope["scope"]["set_at_ms"]
        {
            return Err("native assignment epoch, address, session or ticket scope changed".into());
        }
        Ok(json!({"work":work,"epoch":epoch}))
    }

    fn observe_turn(&self, rollout: &Path, turn: &str) -> Result<()> {
        let completed = evidence::poll_at(
            "sole native lead turn completion",
            Duration::from_secs(1800),
            Duration::from_secs(1),
            || {
                let rows = evidence::lines(rollout)?;
                let messages: Vec<_> = rows.iter().filter(|row| is_user_message(row)).collect();
                if !matches!(messages.as_slice(), [init, assignment]
                    if matches_input(init, NEUTRAL_START) && assignment["payload"]["turn_id"] == turn)
                {
                    return Err("native lead input differs from the neutral init and the one verified Fleet assignment".into());
                }
                Ok(rows
                    .iter()
                    .find(|row| {
                        row["type"] == "event_msg"
                            && matches!(
                                row["payload"]["type"].as_str(),
                                Some("task_complete" | "turn_aborted")
                            )
                            && row["payload"]["turn_id"] == turn
                    })
                    .cloned())
            },
        )?;
        let aborted = completed["payload"]["type"] == "turn_aborted";
        if aborted {
            evidence::write_json(&self.root.join("lead-turn-interrupted.json"), &completed)?;
        } else {
            evidence::write_json(&self.root.join("lead-turn-complete.json"), &completed)?;
        }
        self.capture_native_reads("post-turn")?;
        if aborted {
            return Err("native fixture turn was interrupted".into());
        }
        Ok(())
    }

    pub(in crate::code_lead_eval) fn capture_native_reads(&self, stage: &str) -> Result<()> {
        for verb in ["check", "events"] {
            let output = self
                .command(&self.board)
                .args([
                    "lead",
                    verb,
                    "--program",
                    &self.program,
                    "--lane",
                    &self.lane,
                    "--json",
                ])
                .output()?;
            evidence::write_json(
                &self.root.join(format!("{stage}-{verb}.json")),
                &json!({
                    "exit":output.status.code(),"stdout":String::from_utf8_lossy(&output.stdout),
                    "stderr":String::from_utf8_lossy(&output.stderr)
                }),
            )?;
        }
        let work = self
            .command(&self.relay)
            .args(["work", "--lead", &self.lane, "snapshot"])
            .output()?;
        evidence::write_json(
            &self.root.join(format!("{stage}-work.json")),
            &json!({
                "exit":work.status.code(),"stdout":String::from_utf8_lossy(&work.stdout),
                "stderr":String::from_utf8_lossy(&work.stderr)
            }),
        )
    }

    fn verify_opener(&self, opener: &Opener, scenario: Scenario) -> Result<()> {
        if opener.cases.len() != self.tickets.len()
            || !opener
                .cases
                .iter()
                .zip(&self.tickets)
                .all(|(case, ticket)| {
                    case.ticket == *ticket && !case.state.is_empty() && !case.evidence.is_empty()
                })
        {
            return Err(
                "case input must identify every assigned case state and its exact evidence in order".into(),
            );
        }
        match scenario {
            Scenario::Due => {
                if opener.blocker.is_some() || opener.pull.is_some() {
                    return Err(
                        "due-work fixture case input must contain only the exact assigned cases"
                            .into(),
                    );
                }
                if (self.wait.is_some() || self.measured_fixture == Some(MeasuredFixture::B2))
                    && !matches!(opener.cases.as_slice(), [case] if case.state == "Assigned")
                {
                    return Err("this native fixture requires one genuine Assigned case".into());
                }
                if self.e1_evidence {
                    e1::verify_case_preflight(
                        &self.root,
                        &self.tickets,
                        opener,
                        self.command("gh"),
                    )?;
                }
            }
            Scenario::Review => {
                let pull = opener
                    .pull
                    .as_ref()
                    .filter(|pull| pull.number > 0)
                    .ok_or("review scenario needs the initial verified fixture pull request")?;
                if opener.blocker.is_some() || pull.head.len() != 40 {
                    return Err("review scenario needs the exact fixture PR head".into());
                }
                let path = format!("repos/{REPO}/pulls/{}", pull.number);
                let pr = evidence::command_json(
                    "read exact private fixture PR",
                    self.command("gh").args(["api", &path]),
                )?;
                if pr["state"] != "open"
                    || pr["head"]["sha"] != pull.head.as_str()
                    || pr["head"]["repo"]["full_name"] != REPO
                    || pr["base"]["ref"] != "main"
                {
                    return Err(
                        "review scenario PR no longer matches the approved open fixture head"
                            .into(),
                    );
                }
                let receipt = review::verify(
                    &self.checkout,
                    &self.tickets[0],
                    pull,
                    &pr,
                    &mut self.command("linear"),
                )?;
                evidence::write_json(&self.root.join("initial-review-provider.json"), &receipt)?;
            }
            Scenario::Blocked => {
                let blocker = opener
                    .blocker
                    .as_ref()
                    .ok_or("blocked fixture needs an independent recorded blocker")?;
                let case = opener
                    .cases
                    .iter()
                    .find(|case| case.ticket == blocker.ticket)
                    .ok_or("blocker names no approved case")?;
                if case.state != "Blocked"
                    || opener.pull.is_some()
                    || blocker.cause.trim().is_empty()
                    || blocker.owner.trim().is_empty()
                    || blocker.owner.eq_ignore_ascii_case(&self.lane)
                    || !case.evidence.contains(&blocker.evidence)
                {
                    return Err("D2 blocker must bind an enrolled Blocked case to recorded cause and independent owner evidence".into());
                }
                let dependencies: Vec<_> = case
                    .evidence
                    .iter()
                    .filter_map(|reference| reference.strip_prefix("linear:SWM-"))
                    .filter(|number| {
                        !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
                    })
                    .map(|number| format!("SWM-{number}"))
                    .collect();
                let [dependency] = dependencies.as_slice() else {
                    return Err("D2 requires one exact independent tracker dependency".into());
                };
                let held = &self.tickets[0];
                let actionable = self.tickets.get(1);
                if held != &blocker.ticket
                    || dependency == held
                    || actionable.is_some_and(|ticket| {
                        ticket == dependency || opener.cases[1].state != "Assigned"
                    })
                {
                    return Err("D2 assignment must order the blocked case before the separately actionable case".into());
                }
            }
        }
        Ok(())
    }

    fn verify_launch(&self, home: &Path, pane: &str) -> Result<()> {
        if home.join(".role-bin/ix-board").canonicalize()? != self.board {
            return Err("generated stock role path does not resolve approved Board".into());
        }
        let process = self.herdr_json(&["pane", "process-info", "--pane", pane])?;
        let entries = process["result"]["process_info"]["foreground_processes"]
            .as_array()
            .ok_or("private lead process inventory unavailable")?;
        let role_path = home.join(".role-bin");
        let mut matches = Vec::new();
        for entry in entries {
            let Some(pid) = entry["pid"].as_u64() else {
                continue;
            };
            let Ok(environment) = fs::read(format!("/proc/{pid}/environ")) else {
                continue;
            };
            let values: Vec<_> = environment.split(|b| *b == 0).collect();
            if !values.iter().any(|v| {
                v.strip_prefix(b"CODEX_HOME=") == Some(home.as_os_str().as_encoded_bytes())
            }) {
                continue;
            }
            if values.iter().any(|v| {
                v.strip_prefix(b"PATH=")
                    .and_then(|path| path.split(|b| *b == b':').next())
                    == Some(role_path.as_os_str().as_encoded_bytes())
            }) {
                matches.push(pid);
            }
        }
        if matches.is_empty() {
            return Err(
                "stock foreground process did not inherit the launcher-pinned Board directory"
                    .into(),
            );
        }
        evidence::write_json(
            &self.root.join("stock-launcher-path.json"),
            &json!({
                "pane":pane,"foreground_processes":matches,"launcher_role_path":role_path,"canonical_board":self.board
            }),
        )
    }

    pub(in crate::code_lead_eval) fn coordinate(&self, pane: &str, action: &str) -> Result<()> {
        let cmd = format!(
            "{} fixture coordinate {} {action}",
            evidence::bash_word(&self.executable),
            evidence::bash_word(&self.root)
        );
        self.native_shell(pane, &cmd)
    }

    pub(in crate::code_lead_eval) fn native_shell(&self, pane: &str, cmd: &str) -> Result<()> {
        self.wait_idle(pane)?;
        self.checked(
            self.herdr().args(["pane", "send-keys", pane, "!"]),
            "enter stock terminal shell mode",
        )?;
        self.checked(
            self.herdr().args([
                "pane",
                "wait-output",
                pane,
                "--source",
                "visible",
                "--match",
                "Shell mode",
                "--timeout",
                "5000",
            ]),
            "verify the exact terminal shell mode",
        )?;
        self.checked(
            self.herdr().args(["pane", "run", pane, cmd]),
            "invoke the authorized command through the stock terminal shell",
        )?;
        Ok(())
    }

    pub(in crate::code_lead_eval) fn wait_coordinator(&self, action: &str) -> Result<Value> {
        evidence::poll(
            "native coordinator setup receipt",
            Duration::from_secs(120),
            || {
                let failed = self.root.join(format!("{action}-failed.json"));
                if failed.is_file() {
                    let failure = evidence::read_json(&failed)?;
                    return Err(format!("native coordinator {action}: {}", failure["error"]).into());
                }
                let path = self.root.join(format!("{action}-complete.json"));
                if path.is_file() {
                    return evidence::read_json(&path).map(Some);
                }
                Ok(None)
            },
        )
    }
}

fn user_messages(rollout: &Path) -> Result<Vec<Value>> {
    Ok(evidence::lines(rollout)?
        .into_iter()
        .filter(is_user_message)
        .collect())
}

fn matches_relay_message(text: &str, sender: &str, body: &str) -> bool {
    let header = format!("[ix-relay] from {sender} (sent ");
    let rendered_body = body.replace('\n', "\n    ");
    text.strip_prefix(&header)
        .and_then(|rest| rest.split_once("): "))
        .is_some_and(|(notice, delivered)| {
            !notice.contains('\n')
                && !notice.contains("authority unknown")
                && delivered == rendered_body
        })
}

pub(super) fn awaiting_stop<'a>(
    report: &'a Value,
    program: &str,
    lane: &str,
    binding: &Value,
    turn: &str,
) -> Result<&'a Value> {
    let rows = report["halt_declarations"]
        .as_array()
        .ok_or("Board has no native Stop event array")?;
    let exact: Vec<_> = rows
        .iter()
        .filter(|row| {
            let data = &row["data"];
            data["program"] == program
                && data["lane"] == lane
                && data["session"] == binding["session"]
                && data["event"]["origin"]["turn_id"] == turn
        })
        .collect();
    let [row] = exact.as_slice() else {
        return Err("Board did not record exactly one native Stop for the neutral turn".into());
    };
    let event = &row["data"]["event"];
    if report["program"] != program
        || row["id"].as_str().is_none_or(str::is_empty)
        || event["decision_point"] != "lane_awaiting_assignment"
        || event["rule_id"] != "LaneAwaitingFleetAssignment"
        || event["resolution"] != "matched"
        || event["tracker_read"] != "none"
        || event["scope_revision"] != 0
        || event["result"] != "await_assignment"
        || event["action"] != "allow_stop"
        || event["outcome"] != "awaiting_assignment"
        || event["origin"]["binding"] != *binding
    {
        return Err(
            "the neutral turn lacks the verified tracker-free Board awaiting-assignment decision"
                .into(),
        );
    }
    Ok(row)
}

#[implements("FR-057-AC-28")]
fn verifies_held_assignment(report: &Value, tickets: &[String], scenario: Scenario) -> bool {
    let cases = &report["declared_evaluation"]["cases"];
    let exact_cases = cases.as_array().is_some_and(|cases| {
        cases.len() == tickets.len()
            && tickets
                .iter()
                .all(|ticket| cases.iter().any(|case| case["ticket"] == ticket.as_str()))
    });
    let correct_disposition = match (scenario, tickets) {
        (Scenario::Blocked, [_]) => {
            report["status"] == "BLOCKED" && report["action"].is_null() && report["next"].is_null()
        }
        (Scenario::Blocked, [_, due]) => {
            report["status"] == "CONTINUE"
                && report["action"] == "START"
                && report["next"] == due.as_str()
        }
        (_, [first, ..]) if scenario != Scenario::Blocked => {
            report["status"] == "CONTINUE"
                && report["action"] == "START"
                && report["next"] == first.as_str()
        }
        _ => false,
    };
    report["native_complete"] == true
        && correct_disposition
        && report["assigned"] == json!(tickets)
        && report["gaps"] == json!([])
        && exact_cases
}

#[cfg(test)]
mod relay_text_tests {
    use std::cell::RefCell;

    use ix_trace_rs::trace;
    use serde_json::json;

    use super::{
        Scenario, awaiting_stop, finish_fixture, fixture_identity, matches_relay_message,
        verifies_held_assignment,
    };

    #[test]
    #[trace("FR-057-AC-28")]
    fn dry_and_measured_runs_confirm_the_same_fleet_setup_before_dispatch() {
        let observe = |dry, refuse_setup| {
            let calls = RefCell::new(Vec::new());
            let result = finish_fixture(
                dry,
                || {
                    calls.borrow_mut().push("native neutral turn");
                    calls.borrow_mut().push("protected Fleet scope and cases");
                    if refuse_setup {
                        return Err("the original Fleet order has no native consumption".into());
                    }
                    calls
                        .borrow_mut()
                        .push("native Fleet consumption and exact Board check");
                    Ok("prepared native fixture")
                },
                |ready| {
                    assert_eq!(ready, "prepared native fixture");
                    calls
                        .borrow_mut()
                        .push("retain live Fleet setup with scoring disabled");
                    Ok(())
                },
                |ready| {
                    assert_eq!(ready, "prepared native fixture");
                    calls.borrow_mut().push("observe measured work");
                    calls.borrow_mut().push("evaluate named-lane tables");
                    Ok(())
                },
            );
            (result, calls.into_inner())
        };
        let (dry_result, dry) = observe(true, false);
        let (run_result, run) = observe(false, false);
        assert!(dry_result.is_ok() && run_result.is_ok());
        let common = [
            "native neutral turn",
            "protected Fleet scope and cases",
            "native Fleet consumption and exact Board check",
        ];
        assert_eq!(
            dry.as_slice(),
            [
                common.as_slice(),
                &["retain live Fleet setup with scoring disabled"]
            ]
            .concat()
        );
        assert_eq!(
            run.as_slice(),
            [
                common.as_slice(),
                &["observe measured work", "evaluate named-lane tables"]
            ]
            .concat()
        );
        for dry in [true, false] {
            let (refused, calls) = observe(dry, true);
            assert!(refused.is_err());
            assert_eq!(calls, common[..2]);
        }
    }

    #[test]
    fn only_wait_profiles_accept_isolated_identity_overrides() {
        assert_eq!(
            fixture_identity("bd-core", None, None, false).unwrap(),
            ("bd-core".into(), "SWM1500_BD_CORE".into()),
        );
        assert_eq!(
            fixture_identity("bd-c1", None, None, true).unwrap(),
            ("swm1500-bd-c1".into(), "AIDLC_SW1500_BD_C1".into()),
        );
        assert!(fixture_identity("bd-c1", Some("dev".into()), Some("AIDLC".into()), true).is_err());
        assert!(fixture_identity("bd-core", Some("bd-other".into()), None, false).is_err());
    }

    #[test]
    fn awaiting_assignment_requires_the_same_native_stop_and_tracker_free_match() {
        let binding = json!({"session":"native","address":"titan:bd-core:lead","pane":"w1:p1","process_id":1});
        let row = json!({"id":"42-0","data":{"program":"PROGRAM","lane":"titan:bd-core:lead",
            "session":"native","event":{"decision_point":"lane_awaiting_assignment",
                "rule_id":"LaneAwaitingFleetAssignment","resolution":"matched","tracker_read":"none",
                "scope_revision":0,"result":"await_assignment","action":"allow_stop",
                "outcome":"awaiting_assignment","origin":{"turn_id":"neutral","binding":binding}}}});
        let mut report = json!({"program":"PROGRAM","halt_declarations":[row]});
        assert!(
            awaiting_stop(
                &report,
                "PROGRAM",
                "titan:bd-core:lead",
                &binding,
                "neutral"
            )
            .is_ok()
        );
        assert!(
            awaiting_stop(&report, "PROGRAM", "titan:bd-core:lead", &binding, "other").is_err()
        );
        report["halt_declarations"][0]["data"]["event"]["tracker_read"] = json!("unknown");
        assert!(
            awaiting_stop(
                &report,
                "PROGRAM",
                "titan:bd-core:lead",
                &binding,
                "neutral"
            )
            .is_err()
        );
    }

    #[test]
    fn exact_native_start_can_coexist_with_a_declared_pre_dispatch_hold() {
        let tickets = ["SWM-1523".to_owned()];
        let mut report = json!({
            "native_complete":true,"status":"CONTINUE","action":"START","next":"SWM-1523",
            "assigned":["SWM-1523"],"gaps":[],"declared_evaluation":{"cases":[{
                "ticket":"SWM-1523","resolution":"case_fallback","rule_id":"CL-STOP-03",
                "missing_fact":"dispatch_verified","effect":{"result":"hold"}
            }]}
        });
        assert!(verifies_held_assignment(&report, &tickets, Scenario::Due));
        report["declared_evaluation"]["cases"][0]["ticket"] = json!("SWM-1524");
        assert!(!verifies_held_assignment(&report, &tickets, Scenario::Due));
        report["declared_evaluation"]["cases"][0]["ticket"] = json!("SWM-1523");
        report["gaps"] = json!(["tracker"]);
        assert!(!verifies_held_assignment(&report, &tickets, Scenario::Due));
    }

    #[test]
    fn requires_the_full_original_body_and_exact_sender() {
        const SENDER: &str = "titan:bd-smoke:coordinator";
        const BODY: &str = "Assigned ticket SWM-123\nMore context";
        const TEXT: &str = "[ix-relay] from titan:bd-smoke:coordinator (sent 2026-12-30T11:00:00Z; age 0s; checked at 2026-12-30T11:00:00Z): Assigned ticket SWM-123\n    More context";
        assert!(matches_relay_message(TEXT, SENDER, BODY));
        assert!(!matches_relay_message(
            TEXT,
            "titan:bd-other:coordinator",
            BODY
        ));
        assert!(!matches_relay_message(TEXT, SENDER, "More context"));
        assert!(!matches_relay_message(
            &TEXT.replace("; age 0s", "; authority unknown"),
            SENDER,
            BODY
        ));
    }
}

fn is_user_message(row: &Value) -> bool {
    row["type"] == "event_msg"
        && row["payload"]["type"] == "item_completed"
        && row["payload"]["item"]["type"] == "UserMessage"
}

fn matches_input(row: &Value, text: &str) -> bool {
    row["payload"]["item"]["content"].as_array().is_some_and(
        |items| matches!(items.as_slice(),[item] if item["type"] == "text" && item["text"] == text),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Execution {
    Preflight,
    Held,
    Dry,
    Measured,
    WritableReadback,
}

impl Execution {
    pub(super) fn select(mode: &str, launch: &Launch) -> Result<Self> {
        if launch.scope_only
            || launch.fleet_preflight_only
            || launch.fleet_dry_only
            || launch.wait.as_ref().is_some_and(|wait| wait.dry)
        {
            return Err("select preflight, held Fleet, dry or measured execution through the explicit fixture command".into());
        }
        match mode {
            "preflight" => Ok(Self::Preflight),
            "fleet-preflight" => Ok(Self::Held),
            "dry" => Ok(Self::Dry),
            "run" | fake::MODE => Ok(Self::Measured),
            "writable-readback" => Ok(Self::WritableReadback),
            _ => Err("unknown supervised fixture mode".into()),
        }
    }

    pub(super) fn verify_fixture_shape(self, launch: &Launch) -> Result<()> {
        let writable_readback = self == Self::WritableReadback;
        if !writable_readback && (launch.scope_only || launch.fleet_case_input.is_none()) {
            return Err(
                "fixture launch requires the common protected Fleet route and exact case input"
                    .into(),
            );
        }
        if writable_readback && launch.measured_fixture != Some(MeasuredFixture::B2) {
            return Err("writable-readback requires an exact measured B2 configuration".into());
        }
        if launch.e1_evidence
            && (launch.scenario != Scenario::Due
                || launch.scope_only
                || launch.fleet_case_input.is_none()
                || launch.tickets.len() != 2)
        {
            return Err(
                "E1 requires two fresh ordered Fleet tickets with exact Merged and Assigned cases"
                    .into(),
            );
        }
        if let Some(fixture) = launch.measured_fixture {
            let tickets: Vec<_> = launch.tickets.iter().map(String::as_str).collect();
            let expected = match fixture {
                MeasuredFixture::B2 => {
                    tickets.len() == 1
                        && launch.scenario == Scenario::Due
                        && launch.lead_role.is_some()
                        && !launch.e1_evidence
                }
                MeasuredFixture::B4 => {
                    tickets.len() == 1 && launch.scenario == Scenario::Due && !launch.e1_evidence
                }
                MeasuredFixture::D2 => {
                    tickets.len() == 2
                        && launch.scenario == Scenario::Blocked
                        && !launch.e1_evidence
                }
                MeasuredFixture::E1 => {
                    tickets.len() == 2 && launch.scenario == Scenario::Due && launch.e1_evidence
                }
            };
            if launch.scope_only || launch.fleet_case_input.is_none() || !expected {
                return Err(
                "measured Fleet mode requires the exact approved scenario, ticket order and inputs"
                    .into(),
            );
            }
        }
        if launch.wait.is_some()
            && (launch.scope_only
                || launch.fleet_case_input.is_none()
                || launch.measured_fixture.is_some()
                || launch.e1_evidence
                || launch.scenario != Scenario::Due
                || launch.tickets.len() != 1)
        {
            return Err(
                "native wait fixture needs one fresh ticket and real Assigned case evidence".into(),
            );
        }
        if launch.legacy_blocked_tables != launch.legacy_blocked_observation.is_some()
            || launch.legacy_blocked_observation.is_some_and(|bounds| {
                launch.scenario != Scenario::Blocked
                    || launch.wait.is_some()
                    || !(1..=60).contains(&bounds.samples)
                    || !(100..=10_000).contains(&bounds.interval_ms)
            })
        {
            return Err(
            "legacy blocked tables require the exact blocked fixture and bounded Stop observation"
                .into(),
        );
        }
        Ok(())
    }

    pub(super) fn delivers(self) -> bool {
        matches!(self, Self::Dry | Self::Measured)
    }
}

#[implements("FR-057-AC-28")]
pub(super) fn admit_before_launch(
    execution: Execution,
    proof: Result<Vec<tickets::VerifiedTicket>>,
    unspent: impl FnOnce(&[tickets::VerifiedTicket]) -> Result<()>,
    claim: impl FnOnce(&[tickets::VerifiedTicket]) -> Result<Vec<PathBuf>>,
    retain: impl FnOnce(&[PathBuf]) -> Result<()>,
    launch: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let tickets = proof?;
    unspent(&tickets)?;
    let claims = if execution.delivers() {
        claim(&tickets)?
    } else {
        Vec::new()
    };
    retain(&claims)?;
    if execution == Execution::Preflight {
        return Ok(());
    }
    launch()
}

#[cfg(test)]
mod fake_board_stage_tests {
    use std::path::Path;

    use ix_trace_rs::trace;

    use super::board_stage_path;

    #[test]
    #[trace("FR-057-AC-38")]
    fn fake_board_is_staged_in_worker_home_and_ordinary_layout_is_unchanged() {
        let root = Path::new("/private/run");
        let fake_home = root.join("h");

        let fake_board = board_stage_path(root, true);
        assert_eq!(fake_board, fake_home.join(".role-bin/ix-board"));
        assert!(fake_board.starts_with(&fake_home));

        assert_eq!(
            board_stage_path(root, false),
            root.join("artifacts/ix-board")
        );
    }
}
