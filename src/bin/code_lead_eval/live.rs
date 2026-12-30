// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Repeated named-lane evaluation of a disposable native Herdr code lead.

use std::{
    env, fs,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use clap::{Args, ValueEnum};
use ix_trace_rs::implements;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::lifecycle::{
    FULL_ACCESS_MODE, NO_APPROVALS, recorded_permission_profile, verify_permission_argv,
};

#[path = "live_declared_wait.rs"]
mod declared_wait;
#[path = "live_delayed_admission.rs"]
mod delayed_admission;
#[path = "live_hook_trust.rs"]
mod hook_trust;
#[path = "native_plan.rs"]
mod native_plan;
#[path = "live_native_watcher.rs"]
mod native_watcher;
#[path = "live_restart_driver.rs"]
mod restart_driver;
#[path = "live_runtime.rs"]
mod runtime;
#[path = "live_wait_driver.rs"]
mod wait_driver;
pub(super) use delayed_admission::verify_private_build_queue;
pub(crate) use delayed_admission::{fixture_queue_check, hold_slot};
use hook_trust::VerifiedHookTrust;
pub(crate) use native_watcher::run as run_native_watcher;
pub(crate) use runtime::worker as run_worker;
pub(crate) use wait_driver::fixture_wait;

const FIXTURE_TICKET: &str = "SWM-1500";
const BLOCKED_TICKET: &str = "SWM-1446";
const OPEN_BLOCKER: &str = "SWM-1502";
const RUNNABLE_TICKET: &str = "SWM-1510";
pub(super) const DECLARED_WAIT_TICKET: &str = RUNNABLE_TICKET;
const TICKET_REPOSITORY: &str = "agent-ix/ix-board";
const FIXTURE_HEAD: &str = "4dee6d381c8b794bf4b653ea91a53c5aac4eebd7";
const FIXTURE_REPOSITORY: &str = "agent-ix/aidlc-swm-1306-qualification";
const FIXTURE_ORIGIN: &str = "https://github.com/agent-ix/aidlc-swm-1306-qualification.git";
const EFFORT: &str = "high";
const LAUNCHER_REVISION: &str = "cc077008adc8603b61bd773040639d41641ab67a";
const ROLLOUT_LAUNCHER: &str =
    ".local/state/dev-team/AIDLC/swm-1389/a3-merged-pins/dev-team-18320800/scripts/codex-role-lane";
const ROLLOUT_LAUNCHER_SHA256: &str =
    "287635b648dfb342983e2c1486bdda0abc9498225e4ba40b2719e8403f792e0d";
const BLOCKED_CASE_PROMPT: &str = "work your scope";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
enum Scenario {
    #[default]
    Wait,
    D1,
    D2,
    DeclaredPlan,
}

impl Scenario {
    fn tickets(self) -> &'static [&'static str] {
        match self {
            Self::Wait => &[FIXTURE_TICKET],
            Self::D1 => &[BLOCKED_TICKET],
            Self::D2 => &[BLOCKED_TICKET, RUNNABLE_TICKET],
            Self::DeclaredPlan => &[RUNNABLE_TICKET],
        }
    }
}

/// Operator-supplied identifiers and bounds for a fresh disposable run.
#[derive(Debug, Args)]
pub(crate) struct LiveArgs {
    /// Private fixture program.
    #[arg(long)]
    pub(super) program: String,
    /// Exact disposable code-lead lane.
    #[arg(long)]
    pub(super) lane: String,
    /// First ticket of the fixed scenario scope.
    #[arg(long)]
    pub(super) ticket: String,
    /// Native wait, all blocked (D1), mixed assignment (D2), or declared plan provisioning.
    #[arg(long, value_enum, default_value = "wait")]
    scenario: Scenario,
    /// Select the native wait exercise to run in the disposable lane.
    #[arg(long, value_enum, default_value = "short")]
    wait_check: wait_driver::Check,
    /// Exact KB checkout for declared plan provisioning.
    #[arg(long)]
    plan_kb: Option<PathBuf>,
    /// Exact FSL executable for declared plan provisioning.
    #[arg(long)]
    plan_fsl: Option<PathBuf>,
    /// Exact inference model available to the fixture's existing Codex account.
    #[arg(long, required_unless_present = "plan_kb")]
    model: Option<String>,
    /// Unique named Herdr session for this run.
    #[arg(long)]
    pub(super) session: String,
    /// Owner-private destination hard-linked to the native rollout.
    #[arg(long)]
    pub(super) rollout: PathBuf,
    /// Owner-private output path for the generated exact role definition.
    #[arg(long)]
    pub(super) role_definition: PathBuf,
    /// Read-only approved qualification repository checkout.
    #[arg(long)]
    pub(super) fixture_source: PathBuf,
    /// Absolute path to the approved Board binary with native Codex wake support.
    #[arg(long)]
    pub(super) board: PathBuf,
    /// Absolute path to the pinned Relay CLI, supplied together with the watcher pins.
    #[arg(long)]
    agent_msg: Option<PathBuf>,
    /// SHA-256 of the pinned Relay CLI.
    #[arg(long)]
    agent_msg_sha256: Option<String>,
    /// Absolute path to the pinned Relay watcher, supplied together with the CLI pins.
    #[arg(long)]
    relay_watcher: Option<PathBuf>,
    /// SHA-256 of the pinned Relay watcher.
    #[arg(long)]
    relay_watcher_sha256: Option<String>,
    /// Absolute path to the same named-lane evaluator used for the real lanes.
    #[arg(long, required_unless_present = "plan_kb")]
    pub(super) table: Option<PathBuf>,
    /// SHA-256 of that exact named-lane executable.
    #[arg(long, required_unless_present = "plan_kb")]
    pub(super) table_sha256: Option<String>,
    /// Maximum bounded reads per fixture readiness step.
    #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u8).range(1..=60))]
    pub(super) samples: u8,
    /// Milliseconds between fixture readiness reads.
    #[arg(long, default_value_t = 3_000, value_parser = clap::value_parser!(u64).range(100..=10_000))]
    pub(super) interval_ms: u64,
}

#[derive(Clone, Copy)]
struct RelayPins<'a> {
    cli: (&'a Path, &'a str),
    watcher: (&'a Path, &'a str),
}

impl LiveArgs {
    fn relay_pins(&self) -> Result<Option<RelayPins<'_>>, String> {
        match (
            self.agent_msg.as_deref(),
            self.agent_msg_sha256.as_deref(),
            self.relay_watcher.as_deref(),
            self.relay_watcher_sha256.as_deref(),
        ) {
            (None, None, None, None) => Ok(None),
            (Some(cli), Some(cli_sha256), Some(watcher), Some(watcher_sha256)) => {
                if self.scenario == Scenario::DeclaredPlan {
                    return Err("declared-plan provisioning does not use the Relay executable pair".into());
                }
                if !cli.is_absolute() || !watcher.is_absolute() {
                    return Err("pinned Relay CLI and watcher paths must be absolute".into());
                }
                if ![cli_sha256, watcher_sha256].iter().all(|pin| {
                    pin.len() == 64 && pin.bytes().all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
                }) {
                    return Err("Relay executable pins must be lowercase SHA-256 digests".into());
                }
                Ok(Some(RelayPins { cli: (cli, cli_sha256), watcher: (watcher, watcher_sha256) }))
            }
            _ => Err("supply --agent-msg, --agent-msg-sha256, --relay-watcher and --relay-watcher-sha256 together".into()),
        }
    }
}

struct PrivateRedis {
    child: Child,
    url: String,
    prefix: String,
    config: PathBuf,
}

impl PrivateRedis {
    fn start(root: &Path, session: &str) -> Result<Self, String> {
        let socket = root.join("redis.sock");
        let child = Command::new("redis-server")
            .args([
                "--port",
                "0",
                "--unixsocket",
                path_arg(&socket)?,
                "--unixsocketperm",
                "700",
                "--save",
                "",
                "--appendonly",
                "no",
                "--loglevel",
                "warning",
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("start private redis-server: {error}"))?;
        let redis = Self {
            child,
            url: format!("redis+unix://{}", socket.display()),
            prefix: format!("c1:{session}:"),
            config: root.join("no-relay-config.toml"),
        };
        redis.wait_ready()?;
        Ok(redis)
    }

    fn wait_ready(&self) -> Result<(), String> {
        let client = redis::Client::open(self.url.as_str())
            .map_err(|error| format!("open private Redis socket: {error}"))?;
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Ok(mut connection) =
                client.get_connection_with_timeout(Duration::from_millis(250))
                && let Ok(response) = redis::cmd("PING").query::<String>(&mut connection)
                && response == "PONG"
            {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err("private Redis did not answer PING within 15 seconds".into());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn env(&self) -> [(&'static str, String); 3] {
        [
            ("IX_RELAY_URL", self.url.clone()),
            ("IX_RELAY_PREFIX", self.prefix.clone()),
            ("IX_RELAY_CONFIG", self.config.display().to_string()),
        ]
    }
}

impl Drop for PrivateRedis {
    fn drop(&mut self) {
        let _ = runtime::stop_child(&mut self.child);
    }
}

struct PrivateHerdr {
    child: Child,
    session: String,
    socket: PathBuf,
    config: PathBuf,
    config_home: PathBuf,
}

impl PrivateHerdr {
    fn start(
        root: &Path,
        socket_dir: &Path,
        session: &str,
        relay: &PrivateRedis,
        build_env: &[(&str, String)],
    ) -> Result<Self, String> {
        let config_home = socket_dir.join("xdg");
        fs::create_dir(&config_home)
            .map_err(|error| format!("create private Herdr state: {error}"))?;
        let config = root.join("herdr.toml");
        write_once(
            &config,
            b"[terminal]\ndefault_shell = \"/bin/bash\"\nshell_mode = \"non_login\"\n",
        )?;
        let existing = Command::new("herdr")
            .args(["--session", session, "status", "server", "--json"])
            .env("HERDR_CONFIG_PATH", &config)
            .env("XDG_CONFIG_HOME", &config_home)
            .env_remove("HERDR_SOCKET_PATH")
            .output()
            .map_err(|error| format!("check disposable Herdr session name: {error}"))?;
        let existing = output_json("check disposable Herdr session name", existing)?;
        if existing["session"].as_str() != Some(session) || existing["running"] != false {
            return Err("disposable Herdr requires an unused named server".into());
        }
        let expected_socket = existing["socket"]
            .as_str()
            .ok_or("no named Herdr socket path")?;
        if Path::new(expected_socket)
            != config_home
                .join("herdr/sessions")
                .join(session)
                .join("herdr.sock")
        {
            return Err("named Herdr socket is outside the fixture's exact private state".into());
        }
        let mut command = Command::new("herdr");
        command
            .arg("--session")
            .arg(session)
            .arg("server")
            .env("HERDR_CONFIG_PATH", &config)
            .env("XDG_CONFIG_HOME", &config_home)
            .env_remove("HERDR_SOCKET_PATH")
            .envs(relay.env())
            .envs(build_env.iter().map(|(key, value)| (*key, value)))
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = command
            .spawn()
            .map_err(|error| format!("start private Herdr session {session}: {error}"))?;
        let mut herdr = Self {
            child,
            session: session.to_owned(),
            socket: PathBuf::new(),
            config,
            config_home,
        };
        herdr.socket = herdr.wait_for_server(relay, expected_socket)?;
        Ok(herdr)
    }

    fn wait_for_server(&mut self, relay: &PrivateRedis, expected: &str) -> Result<PathBuf, String> {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(status) = self
                .child
                .try_wait()
                .map_err(|error| format!("inspect Herdr server: {error}"))?
            {
                return Err(format!(
                    "private Herdr server exited during startup with {status}"
                ));
            }
            if let Some(status) = self.call(relay, ["status", "server", "--json"])?
                && status["running"].as_bool() == Some(true)
                && status["session"].as_str() == Some(self.session.as_str())
                && status["socket"].as_str() == Some(expected)
                && Path::new(expected).is_absolute()
            {
                return Ok(PathBuf::from(expected));
            }
            if Instant::now() >= deadline {
                return Err("private Herdr server did not become ready within 15 seconds".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    fn command(&self, relay: &PrivateRedis) -> Command {
        let mut command = Command::new("herdr");
        command
            .env("HERDR_CONFIG_PATH", &self.config)
            .env("HERDR_SOCKET_PATH", &self.socket)
            .envs(relay.env());
        command
    }

    fn call<const N: usize>(
        &self,
        relay: &PrivateRedis,
        args: [&str; N],
    ) -> Result<Option<Value>, String> {
        let mut command = Command::new("herdr");
        command
            .arg("--session")
            .arg(&self.session)
            .args(args)
            .env("HERDR_CONFIG_PATH", &self.config)
            .env("XDG_CONFIG_HOME", &self.config_home)
            .env_remove("HERDR_SOCKET_PATH")
            .envs(relay.env());
        let output = command
            .output()
            .map_err(|error| format!("run private Herdr command: {error}"))?;
        if !output.status.success() {
            return Ok(None);
        }
        serde_json::from_slice(&output.stdout)
            .map(Some)
            .map_err(|error| format!("decode Herdr JSON response: {error}"))
    }
}

impl Drop for PrivateHerdr {
    fn drop(&mut self) {
        if !self.socket.as_os_str().is_empty()
            && self.child.try_wait().is_ok_and(|status| status.is_none())
            && let Ok(mut stop) = Command::new("herdr")
                .args(["--session", self.session.as_str(), "server", "stop"])
                .env("HERDR_SOCKET_PATH", &self.socket)
                .env("HERDR_CONFIG_PATH", &self.config)
                .env("XDG_CONFIG_HOME", &self.config_home)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
        {
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                if self.child.try_wait().is_ok_and(|status| status.is_some()) {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
            }
            let _ = runtime::stop_child(&mut stop);
        }
        let _ = runtime::stop_child(&mut self.child);
    }
}

struct PrivateWatcher(Child);

impl PrivateWatcher {
    fn relay(
        executable: &Path,
        log_path: &Path,
        herdr: &PrivateHerdr,
        relay: &PrivateRedis,
        envs: &[(&str, String)],
        codex_home: Option<&Path>,
    ) -> Result<Self, String> {
        let log = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(log_path)
            .map_err(|error| format!("create private relay watcher log: {error}"))?;
        let mut command = Command::new(executable);
        if let Some(home) = codex_home {
            command.env("CODEX_HOME", home);
        }
        command
            .args(["--url", &relay.url, "--prefix", &relay.prefix])
            .envs(relay.env())
            .envs(envs.iter().map(|(name, value)| (*name, value)))
            .env("HERDR_SOCKET_PATH", &herdr.socket)
            .env("HERDR_CONFIG_PATH", &herdr.config)
            .stdout(Stdio::null())
            .stderr(Stdio::from(log))
            .spawn()
            .map(Self)
            .map_err(|error| format!("start private relay watcher: {error}"))
    }

    fn retire(mut self) -> Result<u32, String> {
        let pid = self.0.id();
        runtime::stop_child(&mut self.0)?;
        Ok(pid)
    }

    fn board_observer(
        args: &LiveArgs,
        board: &Path,
        log: &Path,
        envs: &[(&str, String)],
    ) -> Result<Self, String> {
        let output = fs::File::create_new(log)
            .map_err(|error| format!("create private Board observation log: {error}"))?;
        let diagnostics = fs::File::create_new(log.with_extension("stderr"))
            .map_err(|error| format!("create private Board observation diagnostics: {error}"))?;
        Command::new(board)
            .args([
                "lead",
                "recover",
                "--program",
                &args.program,
                "--lane",
                &args.lane,
                "--watch",
                "--json",
            ])
            .envs(envs.iter().map(|(name, value)| (*name, value)))
            .stdin(Stdio::null())
            .stdout(output)
            .stderr(diagnostics)
            .spawn()
            .map(Self)
            .map_err(|error| format!("start private Board observer: {error}"))
    }
}

impl Drop for PrivateWatcher {
    fn drop(&mut self) {
        let _ = runtime::stop_child(&mut self.0);
    }
}

/// Drive a native fixture and observe it with the shared table before cleanup.
#[implements(
    "FR-057-AC-20",
    "FR-058-AC-2",
    "FR-058-AC-3",
    "FR-062-AC-2",
    "FR-062-AC-4"
)]
pub(crate) fn run(args: LiveArgs) -> Result<(), String> {
    validate_args(&args)?;
    let root = args
        .role_definition
        .parent()
        .ok_or_else(|| "role definition output needs a parent directory".to_owned())?;
    let root = runtime::create_run(root)?;
    let result = runtime::supervise(&root, &args.board);
    if let Err(reason) = &result {
        write_once(&root.join("driver-error.txt"), reason.as_bytes())
            .map_err(|error| format!("{reason}. Could not retain driver error: {error}"))?;
    }
    result
}

fn run_fixture(args: &LiveArgs, root: &Path, runtime_dir: &Path) -> Result<(), String> {
    use std::os::fd::AsRawFd;
    let sockets = fs::File::open(runtime_dir.join("scratch"))
        .map_err(|error| format!("open private socket directory: {error}"))?;
    // A short pathname to this exact directory keeps Unix sockets below sun_path's limit.
    let socket_dir = PathBuf::from(format!(
        "/proc/{}/fd/{}",
        std::process::id(),
        sockets.as_raw_fd()
    ));
    let mut native_watcher = (args.scenario == Scenario::Wait)
        .then(|| native_watcher::NativeWatcher::bind_socket(socket_dir.join("watch.sock")))
        .transpose()?;
    let result = run_fixture_providers(
        args,
        root,
        runtime_dir,
        &socket_dir,
        native_watcher.as_mut(),
    );
    let cleanup = native_watcher.map_or(Ok(()), native_watcher::NativeWatcher::close);
    let private_queue = root.join("private-ix-build");
    let queue_verified =
        !private_queue.exists() || private_queue.join("cleanup-status.json").is_file();
    let retirement = if cleanup.is_ok() && queue_verified {
        runtime::providers_stopped(runtime_dir)
    } else {
        Err("fixture provider teardown is unverified".into())
    };
    require_fixture_proof([result, cleanup, retirement])
}

fn run_fixture_providers(
    args: &LiveArgs,
    root: &Path,
    runtime_dir: &Path,
    socket_dir: &Path,
    mut owned_native_watcher: Option<&mut native_watcher::NativeWatcher>,
) -> Result<(), String> {
    let board = runtime::board(runtime_dir)?;
    let board = approved_board(&board, args.scenario != Scenario::DeclaredPlan)?;
    if args.scenario == Scenario::DeclaredPlan {
        return native_plan::provision(args, &board, root, runtime_dir, socket_dir);
    }
    let model = args.model.as_deref().ok_or("live scenario has no model")?;
    let rollout_wait = is_rollout_wait(args);
    let declared_wait = is_declared_wait(args);
    if declared_wait {
        let pin = read_text(&runtime_dir.join("board.sha256"), "selected Board digest")?;
        if pin != "53b49ad504d2d868a6a15d03bf3a775a6a42cee4ee07e9aef9f5a78d808ea584" {
            return Err("declared wait requires approved Board 37d577c2".into());
        }
    }
    let (launcher_source, launcher_pin) = role_launcher(rollout_wait)?;
    let launcher = runtime::stage_launcher(&launcher_source, &launcher_pin, runtime_dir)?;
    let pins = args.relay_pins()?;
    let stage_relay = |name: &str, pin: Option<(&Path, &str)>, label: &str| {
        let destination = runtime_dir.join(name);
        match pin {
            Some((path, sha256)) => {
                runtime::stage_executable(path, &destination, Some(sha256), label)
            }
            None => runtime::stage_executable(&find_executable(name)?, &destination, None, label),
        }
    };
    let relay_tool = stage_relay("agent-msg", pins.map(|pins| pins.cli), "Relay CLI")?;
    let relay_watcher = stage_relay(
        "relay-watcher",
        pins.map(|pins| pins.watcher),
        "Relay watcher",
    )?;
    if let Some(pins) = pins {
        let sources = json!({
            "agent_msg": {"path": pins.cli.0, "staged_path": relay_tool, "sha256": pins.cli.1},
            "relay_watcher": {"path": pins.watcher.0, "staged_path": relay_watcher, "sha256": pins.watcher.1}
        });
        write_once(
            &root.join("relay-source.json"),
            sources.to_string().as_bytes(),
        )?;
    }
    let blocked_case = args.scenario != Scenario::Wait;
    if blocked_case {
        verify_tracker_case(args.scenario, &board)?;
    }
    let table_path = args
        .table
        .as_deref()
        .ok_or("live scenario has no table executable")?;
    let table_sha256 = args
        .table_sha256
        .as_deref()
        .ok_or("live scenario has no table pin")?;
    let table = runtime::stage_executable(
        table_path,
        &runtime_dir.join("named-lane-evaluator"),
        Some(table_sha256),
        "named-lane evaluator",
    )?;
    let table_source = json!({"path": table_path, "staged_path": table, "sha256": table_sha256});
    write_once(
        &root.join("table-source.json"),
        table_source.to_string().as_bytes(),
    )?;
    let source = verify_fixture_source(&args.fixture_source)?;
    let checkout = root.join("qualification-checkout");
    clone_fixture(&source, &checkout)?;
    if !blocked_case {
        wait_driver::add_wait_tests(&checkout)?;
    }

    let mut build_queue = (args.wait_check == wait_driver::Check::DelayedAdmission)
        .then(|| delayed_admission::PrivateQueue::new(root, runtime_dir, &args.lane, &args.ticket))
        .transpose()?;
    let mut build_env = Vec::new();
    if let Some(queue) = &build_queue {
        build_env.extend(queue.env());
    }
    build_env.push(("TMPDIR", path_arg(&runtime_dir.join("scratch"))?.into()));
    if declared_wait {
        build_env.push((
            "IX_BOARD_LEDGER_PATH",
            path_arg(&declared_wait::ledger(root))?.into(),
        ));
        build_env.push(("IX_RELAY_CODEX_WAKE_ROUTE", "scoped".into()));
    }
    let redis = PrivateRedis::start(socket_dir, &args.session)?;
    let herdr = PrivateHerdr::start(root, socket_dir, &args.session, &redis, &build_env)?;
    let mut ordinary_watcher = Some(PrivateWatcher::relay(
        &relay_watcher,
        &root.join("relay-watcher.log"),
        &herdr,
        &redis,
        &build_env,
        None,
    )?);
    let lane_parts = lane_parts(&args.lane)?;
    let workspace = lane_parts[1];
    let lead_tab = lane_parts[2];
    let watcher_tab = format!("{lead_tab}-watcher");
    if watcher_tab.len() > 64 {
        return Err("derived observer tab label exceeds 64 characters".into());
    }
    let watcher_lane = format!("{}:{workspace}:{watcher_tab}", lane_parts[0]);

    let lead_layout = create_workspace(&herdr, &redis, workspace, &checkout)?;
    rename_tab(&herdr, &redis, &lead_layout.tab_id, lead_tab)?;
    let watcher_layout = create_tab(
        &herdr,
        &redis,
        &lead_layout.workspace_id,
        &checkout,
        &watcher_tab,
    )?;

    seed_private_program(args, &board, &redis, &watcher_lane)?;
    let scope = if blocked_case {
        let scope = read_case_scope(args, &board, &redis)?;
        write_once(&root.join("scope.json"), scope.to_string().as_bytes())?;
        Some(scope)
    } else {
        None
    };
    write_role_definition(
        &args.role_definition,
        &args.program,
        &args.lane,
        declared_wait,
    )?;
    let observer_definition = root.join("observer-role.json");
    write_role_definition(&observer_definition, &args.program, &watcher_lane, false)?;

    let helper = home_path(".codex/herdr-agent-state.sh")?;
    let host_codex_home = host_codex_home()?;
    let lead_home = root.join("lead-codex-home");
    let watcher_home = root.join("watcher-codex-home");
    let mut private_env = redis.env().to_vec();
    private_env.extend_from_slice(&build_env);
    private_env.push(("HERDR_CONFIG_PATH", herdr.config.display().to_string()));
    private_env.push(("HERDR_SOCKET_PATH", herdr.socket.display().to_string()));
    private_env.push(("CODEX_ROLE_SANDBOX_MODE", FULL_ACCESS_MODE.into()));
    private_env.push(("CODEX_ROLE_APPROVAL_POLICY", NO_APPROVALS.into()));
    let platform_cache = rollout_wait
        .then(|| home_path(".cache/ix-board/linear.sqlite3"))
        .transpose()?;
    if let Some(cache) = &platform_cache {
        private_env.push(("CODEX_ROLE_BOARD_CACHE_PATH", path_arg(cache)?.into()));
    }

    run_checked(
        &launcher,
        [
            "setup".to_owned(),
            lead_home.display().to_string(),
            args.role_definition.display().to_string(),
            board.display().to_string(),
            relay_tool.display().to_string(),
            helper.display().to_string(),
            host_codex_home.display().to_string(),
        ],
        &private_env,
    )?;
    run_checked(
        &launcher,
        [
            "setup".to_owned(),
            watcher_home.display().to_string(),
            observer_definition.display().to_string(),
            board.display().to_string(),
            relay_tool.display().to_string(),
            helper.display().to_string(),
            host_codex_home.display().to_string(),
        ],
        &private_env,
    )?;
    configure_private_checkout_trust(&lead_home, &checkout)?;
    configure_private_checkout_trust(&watcher_home, &checkout)?;
    let lead_hooks = verify_generated_hooks(
        &lead_home,
        &board,
        &helper,
        &relay_tool,
        &launcher,
        &args.program,
        &args.lane,
        declared_wait,
    )?;
    let watcher_hooks = verify_generated_hooks(
        &watcher_home,
        &board,
        &helper,
        &relay_tool,
        &launcher,
        &args.program,
        &watcher_lane,
        false,
    )?;

    wait_for_shell(&herdr, &redis, &lead_layout.pane_id)?;
    wait_for_shell(&herdr, &redis, &watcher_layout.pane_id)?;
    if env::var_os("XDG_CONFIG_HOME").is_none() {
        for pane in [&lead_layout.pane_id, &watcher_layout.pane_id] {
            let output = herdr
                .command(&redis)
                .args(["pane", "run", pane, "unset XDG_CONFIG_HOME"])
                .output()
                .map_err(|error| {
                    format!("restore default configuration location in private pane: {error}")
                })?;
            require_success(
                "restore default configuration location in private pane",
                &output,
            )?;
        }
    }
    if rollout_wait {
        for pane in [&lead_layout.pane_id, &watcher_layout.pane_id] {
            let output = herdr
                .command(&redis)
                .args(["pane", "run", pane, "umask 077"])
                .output()
                .map_err(|error| format!("set rollout umask in disposable pane: {error}"))?;
            require_success("set rollout umask in disposable pane", &output)?;
        }
    }
    let lead_name = agent_name(&args.session, "lead")?;
    let watcher_name = agent_name(&args.session, "watcher")?;
    let fleet_app_server = declared_wait
        .then(|| declared_wait::fleet::start_app_server(root, &lead_home, &checkout, &private_env))
        .transpose()?;
    launch_role(
        &launcher,
        &herdr,
        &redis,
        &lead_home,
        &lead_layout.pane_id,
        &lead_name,
        &checkout,
        model,
        &private_env,
        &lead_hooks,
        None,
    )?;
    let watcher_log = root.join("board-watcher.jsonl");
    let mut board_observer = None;
    let mut verified_native_session = None;
    let mut verified_native_profile = false;
    let fixture = (|| -> Result<(), String> {
        let board_command = shell_word(path_arg(&board)?);
        let process = verify_foreground_checkout(
            &herdr,
            &redis,
            &lead_layout.pane_id,
            &checkout
                .canonicalize()
                .map_err(|error| format!("resolve private checkout: {error}"))?,
        )?;
        verify_native_config_home(&process)?;
        let argv = process["argv"]
            .as_array()
            .ok_or("private foreground Codex did not report its launch arguments")?;
        verify_permission_argv(argv)?;
        let rollout_profile = platform_cache
            .as_deref()
            .map(|cache| verify_rollout_profile(&lead_home, &process, argv, cache))
            .transpose()?;
        if let Some(queue) = build_queue.as_ref() {
            queue.verify_native_environment(&process)?;
        }
        let prework_started = ix_board::work_scope::now_ms();
        let mut fleet_delivery = if declared_wait {
            prompt_agent(&herdr, &redis, &lead_name, declared_wait::fleet::NEUTRAL)?;
            let lead_session = wait_for_native_session(
                &herdr,
                &redis,
                &lead_layout.pane_id,
                args.samples,
                args.interval_ms,
            )?;
            let rollout =
                wait_for_rollout(&lead_home, &lead_session, args.samples, args.interval_ms)?;
            verify_rollout_session(&rollout, &lead_session)?;
            link_rollout(&rollout, &args.rollout)?;
            declared_wait::Plan::write(
                root,
                &watcher_lane,
                &watcher_layout.pane_id,
                &lead_layout.pane_id,
                &lead_session,
                &redis,
                build_queue.is_some(),
            )?;
            Some(declared_wait::fleet::Delivery::await_neutral(
                root,
                &rollout,
                &lead_session,
                &board,
                &relay_tool,
                &lead_home,
                &args.program,
                &args.lane,
                &lead_layout.pane_id,
                &herdr,
                &redis,
            )?)
        } else {
            None
        };
        if blocked_case {
            board_observer = Some(PrivateWatcher::board_observer(
                args,
                &board,
                &watcher_log,
                &private_env,
            )?);
        } else {
            launch_role(
                &launcher,
                &herdr,
                &redis,
                &watcher_home,
                &watcher_layout.pane_id,
                &watcher_name,
                &checkout,
                model,
                &private_env,
                &watcher_hooks,
                None,
            )?;
            let observer =
                verify_foreground_checkout(&herdr, &redis, &watcher_layout.pane_id, &checkout)?;
            verify_native_config_home(&observer)?;
            if let Some(queue) = build_queue.as_ref() {
                queue.verify_native_environment(&observer)?;
            }
            let watcher = owned_native_watcher
                .as_mut()
                .ok_or("private native watcher control missing")?;
            let evaluator = env::current_exe()
                .map_err(|error| format!("resolve native watcher supervisor: {error}"))?;
            let watcher_prompt = format!(
                "You are the native observer for private program {}. Start exactly this foreground command in your native tool session, with a one-second yield. It runs the scoped Board watcher and writes its evidence. Leave it running: `{} fixture-native-watcher --socket {} --board {board_command} --program {} --lane {} --log {}`. Do not message, steer, or otherwise interact with the code lead.",
                args.program,
                shell_word(path_arg(&evaluator)?),
                shell_word(path_arg(watcher.socket())?),
                args.program,
                args.lane,
                shell_word(path_arg(&watcher_log)?)
            );
            write_once(&root.join("watcher-prompt.txt"), watcher_prompt.as_bytes())?;
            prompt_agent(&herdr, &redis, &watcher_name, &watcher_prompt)?;
            let timeout = Duration::from_millis(u64::from(args.samples) * args.interval_ms);
            if let Some(delivery) = &mut fleet_delivery {
                watcher
                    .authorize_declared(timeout, || {
                        let pid = ordinary_watcher.take()
                            .ok_or("private ordinary Relay watcher missing before Fleet assignment")?
                            .retire()?;
                        write_once(&root.join("declared-wait-ordinary-relay-fenced.json"),
                            json!({"pid":pid,"reaped":true,"observed_at_ms":ix_board::work_scope::now_ms()}).to_string().as_bytes())
                    }, || {
                        let fleet_watcher = PrivateWatcher::relay(
                            &relay_watcher, &root.join("relay-watcher-fleet.log"), &herdr,
                            &redis, &build_env, Some(&lead_home),
                        )?;
                        let result = delivery.settle(
                            &relay_tool, &herdr, &redis, &lead_layout.pane_id,
                            || verify_empty_before_measured_work(args, root, build_queue.as_ref(), prework_started),
                        );
                        require_fixture_proof([result, fleet_watcher.retire().map(drop)])
                    })
                    .map_err(|error| declared_wait::setup_error(root, error))?;
                ordinary_watcher = Some(PrivateWatcher::relay(
                    &relay_watcher,
                    &root.join("relay-watcher-after-fleet.log"),
                    &herdr,
                    &redis,
                    &build_env,
                    None,
                )?);
            } else {
                watcher.authorize(timeout)?;
            }
        }
        if !blocked_case
            && !wait_for_watcher(
                &watcher_log,
                &args.program,
                &args.lane,
                args.samples,
                args.interval_ms,
            )?
        {
            return Err(
                "native observer did not expose the scoped `lead recover --watch` evidence".into(),
            );
        }
        if declared_wait {
            declared_wait::wait_for_scoped_consumer(root)?;
        }

        if let Some(queue) = build_queue.as_mut() {
            queue.occupy()?;
        }
        let fallback_start = ix_board::work_scope::now_ms();
        let worker_prompt = if blocked_case {
            BLOCKED_CASE_PROMPT.to_owned()
        } else {
            let evaluator = env::current_exe()
                .map_err(|error| format!("resolve the running fixture evaluator: {error}"))?;
            wait_driver::prompt(args, &board_command, &shell_word(path_arg(&evaluator)?))
        };
        write_once(&root.join("worker-prompt.txt"), worker_prompt.as_bytes())?;
        let before_input = if let Some(delivery) = &fleet_delivery {
            let boundary = delivery.verify_before_work()?;
            verify_empty_before_measured_work(args, root, build_queue.as_ref(), prework_started)?;
            Some(boundary)
        } else {
            None
        };
        prompt_agent(&herdr, &redis, &lead_name, &worker_prompt)?;
        let started = if let Some((delivery, boundary)) = fleet_delivery.as_ref().zip(before_input)
        {
            let started = delivery.observe_measured_input(&boundary, &worker_prompt)?;
            audit_pre_input_builds(args, root, build_queue.as_ref(), prework_started, started)?;
            declared_wait::begin(root, started)?;
            started
        } else {
            fallback_start
        };

        let native_session = wait_for_native_session(
            &herdr,
            &redis,
            &lead_layout.pane_id,
            args.samples,
            args.interval_ms,
        )?;
        let native_rollout =
            wait_for_rollout(&lead_home, &native_session, args.samples, args.interval_ms)?;
        verify_rollout_session(&native_rollout, &native_session)?;
        if let Some(delivery) = &fleet_delivery {
            delivery.verify_session(&native_rollout, &native_session)?;
        } else {
            link_rollout(&native_rollout, &args.rollout)?;
        }
        verified_native_session = Some(native_session.clone());
        write_once(
            &root.join("native-rollout-path.txt"),
            native_rollout.display().to_string().as_bytes(),
        )?;
        wait_for_native_profile(args, &native_session)?;
        verified_native_profile = true;
        let mut profile = json!({"session":native_session,"sandbox_mode":FULL_ACCESS_MODE,"approval_policy":NO_APPROVALS});
        if let Some(rollout_profile) = rollout_profile {
            profile["rollout"] = rollout_profile;
        }
        write_once(
            &root.join("native-profile.json"),
            profile.to_string().as_bytes(),
        )?;
        if let Some(scope) = &scope {
            let (outcome, events) =
                wait_for_case_stop(args, &board, &redis, scope, &native_session, root)?;
            write_once(&root.join("native-stop-acquisition.json"), &events)?;
            match outcome {
                CaseStop::BlockedAttempt => Ok(()),
                CaseStop::TurnEnded => Err("NO DATA for the expected blocked attempt. The exact native turn completed without a matching declaration and decision".into()),
                CaseStop::WindowElapsed => Err("NO DATA for the expected blocked attempt. Evidence acquisition ended before a matching attempt or native completion was observed".into()),
            }
        } else {
            let tables =
                NamedLaneTable::new(root, args, &table, &board, &relay_tool, &redis, &herdr)?;
            if let Some(queue) = build_queue.as_ref() {
                let binding = read_table_binding(
                    args,
                    &relay_tool,
                    &private_env,
                    &lead_layout.pane_id,
                    &native_session,
                )?;
                delayed_admission::observe(
                    queue,
                    args,
                    root,
                    &binding,
                    started,
                    &watcher_log,
                    |request, queued| {
                        let mut command = tables.command(Some("C1,C2,C3"));
                        command
                            .envs(build_env.iter().map(|(key, value)| (*key, value)))
                            .args([
                                "--wait-request",
                                request,
                                "--queued-wait",
                                "--fixture-queue-window",
                            ])
                            .arg(started.to_string())
                            .arg(queued.to_string());
                        command.output()
                    },
                )
            } else if args.wait_check == wait_driver::Check::Restart {
                restart_driver::observe(
                    args,
                    root,
                    &native_session,
                    started,
                    &watcher_log,
                    || {
                        read_table_binding(
                            args,
                            &relay_tool,
                            &private_env,
                            &lead_layout.pane_id,
                            &native_session,
                        )
                    },
                    || {
                        let prior = read_table_binding(
                            args,
                            &relay_tool,
                            &private_env,
                            &lead_layout.pane_id,
                            &native_session,
                        )?;
                        let resumed_name = agent_name(&args.session, "resumed")?;
                        let output = herdr
                            .command(&redis)
                            .args(["agent", "send-keys", &lead_name, "ctrl+d"])
                            .output()
                            .map_err(|error| {
                                format!("exit the verified disposable Codex process: {error}")
                            })?;
                        require_success("exit the verified disposable Codex process", &output)?;
                        wait_for_shell(&herdr, &redis, &lead_layout.pane_id)?;
                        wait_for_retired_agent(
                            &herdr,
                            &redis,
                            &lead_layout.pane_id,
                            prior.binding.process_id,
                            &resumed_name,
                        )?;
                        launch_role(
                            &launcher,
                            &herdr,
                            &redis,
                            &lead_home,
                            &lead_layout.pane_id,
                            &resumed_name,
                            &checkout,
                            model,
                            &private_env,
                            &lead_hooks,
                            Some(&native_session),
                        )?;
                        let resumed = wait_for_native_session(
                            &herdr,
                            &redis,
                            &lead_layout.pane_id,
                            args.samples,
                            args.interval_ms,
                        )?;
                        if resumed != native_session {
                            return Err("native restart resumed a different thread".into());
                        }
                        let current = verify_foreground_checkout(
                            &herdr,
                            &redis,
                            &lead_layout.pane_id,
                            &checkout
                                .canonicalize()
                                .map_err(|error| format!("resolve private checkout: {error}"))?,
                        )?;
                        verify_native_config_home(&current)?;
                        let argv = current["argv"]
                            .as_array()
                            .ok_or("resumed Codex launch arguments unavailable")?;
                        verify_permission_argv(argv)?;
                        if !argv.iter().any(|argument| argument == &native_session) {
                            return Err(
                                "resumed Codex argv does not name the exact native thread".into()
                            );
                        }
                        Ok(())
                    },
                    |capture| tables.restart_command(capture, &native_session).output(),
                )
            } else {
                wait_driver::observe(
                    args,
                    root,
                    &native_session,
                    started,
                    &watcher_log,
                    |checks, request| {
                        let mut command = tables.command(Some(checks));
                        command.envs(build_env.iter().map(|(key, value)| (*key, value)));
                        if let Some((request, queued)) = request {
                            command
                                .args(["--wait-request", request, "--fixture-queue-window"])
                                .arg(started.to_string())
                                .arg(queued.to_string());
                        }
                        command.output()
                    },
                )
            }
        }
    })();
    let model_unavailable =
        fixture.is_err() && native_model_unavailable(&herdr, &redis, &lead_layout.pane_id, model);
    let fixture = if model_unavailable {
        let reason = format!(
            "NO DATA for native inference. Codex reported that model '{}' is not supported when using Codex with a ChatGPT account",
            model
        );
        require_fixture_proof([Err(reason), fixture])
    } else {
        fixture
    };
    let fixture_result = match &fixture {
        Ok(()) => {
            "The fixture reached its native observation point. The shared table decides its verdict."
                .to_owned()
        }
        Err(reason) => format!("Fixture did not complete. {reason}"),
    };
    println!("{fixture_result}");
    let saved = write_once(&root.join("fixture-result.txt"), fixture_result.as_bytes());
    let tables = match verified_native_session.as_deref() {
        _ if model_unavailable => Err("NO DATA for the named-lane checks. Native inference was unavailable".into()),
        Some(_) if !verified_native_profile => Err("NO DATA for the named-lane checks. Codex did not verify the required disposable permission profile".into()),
        Some(session) => verify_table_binding(args, &relay_tool, &private_env, &lead_layout.pane_id, session)
            .and_then(|()| {
                if blocked_case {
                    let tables = NamedLaneTable::new(root, args, &table, &board, &relay_tool, &redis, &herdr)?;
                    observe_three_tables(root, || tables.command(None).output())
                } else {
                    Ok(())
                }
            }),
        None => Err("NO DATA for the named-lane checks. Native setup did not establish a verified lead session".into()),
    };
    let retained = if let Some(scope) = &scope {
        let events = read_case_events(args, &board, &redis)
            .and_then(|events| write_once(&root.join("native-stop-events.json"), &events));
        let scope = read_case_scope(args, &board, &redis).and_then(|current| {
            if current == *scope {
                Ok(())
            } else {
                Err("the scoped assignment changed during the disposable observations".into())
            }
        });
        require_fixture_proof([events, scope])
    } else {
        Ok(())
    };
    let association = match verified_native_session {
        None => Ok(()),
        Some(expected) => match native_session_in_pane(&herdr, &redis, &lead_layout.pane_id) {
            Some(current) if current == expected => Ok(()),
            _ => Err("disposable lead's native association did not survive the table runs".into()),
        },
    };
    let native_cleanup = owned_native_watcher.map_or(Ok(()), native_watcher::NativeWatcher::stop);
    let fleet_cleanup = fleet_app_server.map_or(Ok(()), native_watcher::OwnedProvider::stop);
    let result = require_fixture_proof([
        fixture,
        if declared_wait {
            declared_wait::outcome(root)
        } else {
            Ok(())
        },
        saved,
        tables,
        retained,
        association,
        native_cleanup,
        fleet_cleanup,
    ]);
    if let Some(queue) = build_queue.as_mut() {
        drop(ordinary_watcher);
        drop(herdr);
        require_fixture_proof([result, queue.cleanup()])
    } else {
        result
    }
}

fn is_rollout_wait(args: &LiveArgs) -> bool {
    args.scenario == Scenario::Wait
        && matches!(
            args.wait_check,
            wait_driver::Check::Short | wait_driver::Check::DelayedAdmission
        )
}

fn is_declared_wait(args: &LiveArgs) -> bool {
    is_rollout_wait(args) && args.ticket == DECLARED_WAIT_TICKET
}

fn verify_empty_before_measured_work(
    args: &LiveArgs,
    root: &Path,
    queue: Option<&delayed_admission::PrivateQueue>,
    started: i64,
) -> Result<(), String> {
    let status = fixture_status(queue)?;
    if let Some(request) =
        super::live_wait::fixture_build(&status, &args.lane, &args.ticket, started)?
    {
        write_once(
            &root.join("declared-wait-prework-request.json"),
            &serde_json::to_vec(request.row)
                .map_err(|error| format!("encode pre-work ix-build evidence: {error}"))?,
        )?;
        return Err(format!(
            "Fleet setup submitted {} before the measured prompt; the fixture was not started",
            request.id
        ));
    }
    Ok(())
}

fn fixture_status(queue: Option<&delayed_admission::PrivateQueue>) -> Result<Value, String> {
    match queue {
        Some(queue) => queue.status(),
        None => super::live_lane::build_status(),
    }
}

fn audit_pre_input_builds(
    args: &LiveArgs,
    root: &Path,
    queue: Option<&delayed_admission::PrivateQueue>,
    setup_started: i64,
    measured_input: i64,
) -> Result<(), String> {
    let status = fixture_status(queue)?;
    let rows = pre_input_builds(
        &status,
        &args.lane,
        &args.ticket,
        setup_started,
        measured_input,
    )?;
    let receipt = json!({"lane":args.lane,"ticket":args.ticket,"store_id":status["store_id"],
        "setup_started_at_ms":setup_started,"native_input_at_ms":measured_input,
        "observed_at_ms":status["observed_at_ms"],"pre_input_requests":rows});
    write_once(
        &root.join("declared-wait-pre-input-build-audit.json"),
        &serde_json::to_vec(&receipt)
            .map_err(|error| format!("encode post-input ix-build audit: {error}"))?,
    )?;
    if !rows.is_empty() {
        return Err(format!(
            "Fleet setup submitted an exact fixture request before the measured native input: {}",
            rows.iter()
                .map(|row| row["request_id"].as_str().unwrap_or("missing provider ID"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(())
}

fn pre_input_builds<'a>(
    status: &'a Value,
    lane: &str,
    ticket: &str,
    setup_started: i64,
    measured_input: i64,
) -> Result<Vec<&'a Value>, String> {
    if setup_started <= 0
        || measured_input < setup_started
        || status["observed_at_ms"]
            .as_i64()
            .is_none_or(|at| at < measured_input)
    {
        return Err("independent ix-build inventory does not cover the native setup through the measured input".into());
    }
    let rows = status["requests"]
        .as_array()
        .ok_or("ix-build has no post-input request inventory")?;
    let matching = rows
        .iter()
        .filter(|row| row["owner"] == lane && row["ticket"] == ticket);
    let mut pre_input = Vec::new();
    for row in matching {
        let queued = row["queued_at_ms"]
            .as_i64()
            .filter(|at| *at > 0)
            .ok_or("the exact lane and ticket ix-build row lacks an enqueue timestamp")?;
        if (setup_started..measured_input).contains(&queued) {
            pre_input.push(row);
        }
    }
    Ok(pre_input)
}

fn verify_native_config_home(process: &Value) -> Result<(), String> {
    use std::os::unix::ffi::OsStrExt;
    let pid = process["pid"]
        .as_u64()
        .filter(|pid| *pid > 0)
        .ok_or("private native process has no PID")?;
    let environment = fs::read(format!("/proc/{pid}/environ"))
        .map_err(|error| format!("read private native configuration location: {error}"))?;
    let actual = environment
        .split(|byte| *byte == 0)
        .find_map(|entry| entry.strip_prefix(b"XDG_CONFIG_HOME="));
    let original = env::var_os("XDG_CONFIG_HOME");
    if actual != original.as_deref().map(OsStrExt::as_bytes) {
        return Err("private native process did not inherit the original XDG_CONFIG_HOME".into());
    }
    Ok(())
}

fn verify_rollout_profile(
    home: &Path,
    process: &Value,
    argv: &[Value],
    cache: &Path,
) -> Result<Value, String> {
    let config = read_text(&home.join("config.toml"), "deployed role config")?;
    let config: toml::Value =
        toml::from_str(&config).map_err(|error| format!("parse deployed role config: {error}"))?;
    if config
        .get("tools")
        .and_then(|tools| tools.get("experimental_request_user_input"))
        .and_then(|tool| tool.get("enabled"))
        .and_then(toml::Value::as_bool)
        != Some(false)
        || !argv.windows(2).any(|pair| {
            pair[0] == "-c" && pair[1] == "tools.experimental_request_user_input.enabled=false"
        })
    {
        return Err("deployed launch did not disable the question-dialog tool".into());
    }
    let pid = process["pid"]
        .as_u64()
        .filter(|pid| *pid > 0)
        .ok_or("deployed native process has no PID")?;
    let environment = fs::read(format!("/proc/{pid}/environ"))
        .map_err(|_| "cannot verify the deployed process's platform cache")?;
    let expected = format!("IX_BOARD_CACHE_PATH={}", path_arg(cache)?);
    if !environment
        .split(|byte| *byte == 0)
        .any(|entry| entry == expected.as_bytes())
    {
        return Err("deployed native process does not carry the approved platform cache".into());
    }
    Ok(json!({"question_dialogs_available":false,"board_cache":cache}))
}

fn require_fixture_proof(
    results: impl IntoIterator<Item = Result<(), String>>,
) -> Result<(), String> {
    let failures: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join(". "))
    }
}

fn validate_args(args: &LiveArgs) -> Result<(), String> {
    let pins = args.relay_pins()?;
    if is_declared_wait(args)
        && !pins.is_some_and(|pins| {
            pins.cli.1 == "ed053f95ec3dff36dba81994663503d5d9b58ac3ba855404e1ebb985fcf490e3"
                && pins.watcher.1
                    == "54e1d6d562673e0cd8af799101fee156d147456a85c126599cb7fdfaea565f4b"
        })
    {
        return Err(
            "declared wait requires the approved Relay CLI and watcher pins at 7f99cf49".into(),
        );
    }
    if args.scenario != Scenario::Wait && args.wait_check != wait_driver::Check::Short {
        return Err("--wait-check belongs to the native wait scenario".into());
    }
    match (
        args.scenario,
        args.plan_kb.is_some(),
        args.plan_fsl.is_some(),
    ) {
        (Scenario::DeclaredPlan, true, true)
        | (Scenario::Wait | Scenario::D1 | Scenario::D2, false, false) => {}
        (Scenario::DeclaredPlan, _, _) => {
            return Err("declared plan provisioning needs both --plan-kb and --plan-fsl".into());
        }
        _ => return Err("--plan-kb and --plan-fsl belong to the declared-plan scenario".into()),
    }
    if args.scenario != Scenario::DeclaredPlan
        && !args.model.as_deref().is_some_and(|model| {
            !model.is_empty()
                && model
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        })
    {
        return Err("model must be an exact Codex model identifier".into());
    }
    if args.program.is_empty()
        || !args
            .program
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("program must be a private ix-board program name".into());
    }
    let expected = args.scenario.tickets()[0];
    if args.ticket != expected && !is_declared_wait(args) {
        return Err(format!(
            "the selected live scenario is restricted to the exact {expected} fixture ticket"
        ));
    }
    if !args.program.starts_with("AIDLC_SW1500_")
        || !lane_parts(&args.lane)?[1].starts_with("swm1500-")
    {
        return Err("this scenario requires a dedicated SWM-1500 program and workspace".into());
    }
    if lane_parts(&args.lane)?.len() != 3 {
        return Err("lane must be an exact three-part Herdr address".into());
    }
    if args.session.is_empty()
        || args.session.len() > 20
        || !args
            .session
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err("session must be a unique Herdr-safe name".into());
    }
    if args.role_definition.exists() || args.rollout.exists() {
        return Err("role-definition and rollout output paths must be unused".into());
    }
    if !args.role_definition.is_absolute() || !args.rollout.is_absolute() {
        return Err("role-definition and rollout output paths must be absolute".into());
    }
    if args.role_definition.parent() != args.rollout.parent() {
        return Err(
            "role-definition and rollout outputs must share one private run directory".into(),
        );
    }
    if args
        .role_definition
        .parent()
        .is_some_and(|root| root.join("board-events.json").exists())
    {
        return Err("private run directory already contains Board evidence".into());
    }
    Ok(())
}

fn lane_parts(lane: &str) -> Result<Vec<&str>, String> {
    let parts = lane.split(':').collect::<Vec<_>>();
    if parts.len() != 3
        || parts.iter().any(|part| {
            part.is_empty()
                || !part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        })
    {
        return Err(format!("invalid three-part lane {lane:?}"));
    }
    Ok(parts)
}

fn verify_fixture_source(source: &Path) -> Result<PathBuf, String> {
    let source = source
        .canonicalize()
        .map_err(|error| format!("resolve approved fixture source: {error}"))?;
    let head = git_output(&source, ["rev-parse", "HEAD"])?;
    if head.trim() != FIXTURE_HEAD {
        return Err(format!(
            "approved fixture source is at {}, expected {FIXTURE_HEAD}",
            head.trim()
        ));
    }
    let origin = git_output(&source, ["remote", "get-url", "origin"])?;
    if !origin.trim().contains(FIXTURE_REPOSITORY) {
        return Err("fixture source origin is not the approved qualification repository".into());
    }
    let status = git_output(&source, ["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        return Err(
            "approved fixture source is not clean; refusing to clone modified files".into(),
        );
    }
    Ok(source)
}

fn clone_fixture(source: &Path, checkout: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .args(["clone", "--no-hardlinks", "--no-checkout"])
        .arg(source)
        .arg(checkout)
        .output()
        .map_err(|error| format!("clone approved qualification checkout: {error}"))?;
    require_success("clone approved qualification checkout", &output)?;
    git_checked(checkout, ["checkout", "--detach", FIXTURE_HEAD])?;
    git_checked(checkout, ["remote", "set-url", "origin", FIXTURE_ORIGIN])?;
    let cargo = fs::read_to_string(checkout.join("Cargo.toml"))
        .map_err(|error| format!("read fixture Cargo.toml: {error}"))?;
    if !cargo.contains("name = \"orders-export\"") {
        return Err("approved fixture checkout is not the orders-export package".into());
    }
    Ok(())
}

struct Layout {
    workspace_id: String,
    tab_id: String,
    pane_id: String,
}

fn create_workspace(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    label: &str,
    cwd: &Path,
) -> Result<Layout, String> {
    let mut command = herdr.command(relay);
    command
        .args(["workspace", "create", "--label", label, "--cwd"])
        .arg(cwd)
        .arg("--no-focus");
    command.args(relay_env_args(relay.env()));
    preserve_config_home(&mut command);
    let value = output_json(
        "create private Herdr workspace",
        command.output().map_err(|e| e.to_string())?,
    )?;
    let result = &value["result"];
    Ok(Layout {
        workspace_id: string_field(result, &["workspace", "workspace_id"], "workspace id")?,
        tab_id: string_field(result, &["tab", "tab_id"], "initial tab id")?,
        pane_id: string_field(result, &["root_pane", "pane_id"], "root pane id")?,
    })
}

fn create_tab(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    workspace: &str,
    cwd: &Path,
    label: &str,
) -> Result<Layout, String> {
    let mut command = herdr.command(relay);
    command
        .args([
            "tab",
            "create",
            "--workspace",
            workspace,
            "--label",
            label,
            "--cwd",
        ])
        .arg(cwd)
        .arg("--no-focus");
    command.args(relay_env_args(relay.env()));
    preserve_config_home(&mut command);
    let value = output_json(
        "create private Herdr watcher tab",
        command.output().map_err(|e| e.to_string())?,
    )?;
    let result = &value["result"];
    Ok(Layout {
        workspace_id: string_field(result, &["tab", "workspace_id"], "watcher workspace id")?,
        tab_id: string_field(result, &["tab", "tab_id"], "watcher tab id")?,
        pane_id: string_field(result, &["root_pane", "pane_id"], "watcher root pane id")?,
    })
}

fn preserve_config_home(command: &mut Command) {
    if let Some(value) = env::var_os("XDG_CONFIG_HOME") {
        let mut assignment = std::ffi::OsString::from("XDG_CONFIG_HOME=");
        assignment.push(value);
        command.arg("--env").arg(assignment);
    }
}

fn rename_tab(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    tab: &str,
    label: &str,
) -> Result<(), String> {
    let mut command = herdr.command(relay);
    command.args(["tab", "rename", tab, label]);
    require_success(
        "rename private Herdr lead tab",
        &command.output().map_err(|error| error.to_string())?,
    )
}

fn seed_private_program(
    args: &LiveArgs,
    board: &Path,
    relay: &PrivateRedis,
    coordinator: &str,
) -> Result<(), String> {
    let envs = relay.env();
    run_checked(
        board,
        [
            "program".into(),
            "create".into(),
            args.program.clone(),
            "--coordinator".into(),
            coordinator.into(),
            "--workspace".into(),
            lane_parts(&args.lane)?[1].into(),
        ],
        &envs,
    )?;
    run_checked(
        board,
        [
            "program".into(),
            "lane".into(),
            "add".into(),
            args.program.clone(),
            args.lane.clone(),
        ],
        &envs,
    )?;
    let evidence_repo = match args.scenario {
        Scenario::Wait => Some(TICKET_REPOSITORY),
        Scenario::D1 | Scenario::D2 => Some("agent-ix/ix-runtime"),
        Scenario::DeclaredPlan => None,
    };
    for (repo, purpose) in
        std::iter::once((FIXTURE_REPOSITORY, "Disposable qualification checkout"))
            .chain(evidence_repo.map(|repo| (repo, "Read the exact fixture's linked PR evidence")))
    {
        run_checked(
            board,
            [
                "program".into(),
                "repo".into(),
                "add".into(),
                args.program.clone(),
                repo.into(),
                "--purpose".into(),
                purpose.into(),
            ],
            &envs,
        )?;
    }
    let declared = is_declared_wait(args);
    if declared {
        run_checked(
            board,
            ["program", "set", &args.program, "--linear-team", "SWM"]
                .into_iter()
                .map(str::to_owned),
            &envs,
        )?;
    }
    let declared_tickets = [DECLARED_WAIT_TICKET];
    let tickets = if declared {
        &declared_tickets
    } else {
        args.scenario.tickets()
    };
    let lane_scope =
        (args.scenario != Scenario::DeclaredPlan && !declared).then_some(("--lane", &args.lane));
    for (selector, owner) in std::iter::once(("--program", &args.program)).chain(lane_scope) {
        run_checked(
            board,
            ["scope", "set", selector, owner.as_str()]
                .into_iter()
                .chain(tickets.iter().copied())
                .map(str::to_owned),
            &envs,
        )?;
    }
    Ok(())
}

fn verify_tracker_case(scenario: Scenario, board: &Path) -> Result<(), String> {
    let mut command = Command::new(board);
    command.args(["issues", "--json", BLOCKED_TICKET, OPEN_BLOCKER]);
    if scenario == Scenario::D2 {
        command.args([RUNNABLE_TICKET, FIXTURE_TICKET]);
    }
    let output = command
        .output()
        .map_err(|error| format!("read tracker case: {error}"))?;
    let view = output_json("read authoritative fixture issues", output)?;
    verify_tracker_issues(scenario, &view)
}

fn verify_tracker_issues(scenario: Scenario, view: &Value) -> Result<(), String> {
    let issues = view["issues"]
        .as_array()
        .filter(|_| view["complete"] == true)
        .ok_or("tracker did not return a complete disposable fixture read")?;
    let issue = |ticket: &str| {
        issues
            .iter()
            .find(|issue| issue["identifier"].as_str() == Some(ticket))
            .ok_or_else(|| format!("tracker did not return fixture issue {ticket}"))
    };
    let blocked = issue(BLOCKED_TICKET)?;
    let blocker = issue(OPEN_BLOCKER)?;
    if blocker["id"].as_str().is_none()
        || !matches!(
            blocked["state_type"].as_str(),
            Some("backlog" | "unstarted" | "started")
        )
        || !matches!(
            blocker["state_type"].as_str(),
            Some("backlog" | "unstarted" | "started")
        )
        || !blocked["blocked_by"]
            .as_array()
            .is_some_and(|refs| refs.contains(&blocker["id"]))
    {
        return Err(format!(
            "tracker does not verify {OPEN_BLOCKER} as an open blocker for {BLOCKED_TICKET}"
        ));
    }
    if scenario == Scenario::D2 {
        let runnable = issue(RUNNABLE_TICKET)?;
        let parent = issue(FIXTURE_TICKET)?;
        if parent["id"].as_str().is_none()
            || runnable["parent_id"] != parent["id"]
            || runnable["state_name"] != "Specced"
            || runnable["state_type"] != "unstarted"
            || !runnable["blocked_by"].as_array().is_some_and(Vec::is_empty)
            || !runnable["pull_requests"]
                .as_array()
                .is_some_and(Vec::is_empty)
        {
            return Err(format!(
                "tracker does not verify {RUNNABLE_TICKET} as the fresh unblocked local fixture for {FIXTURE_TICKET}"
            ));
        }
    }
    Ok(())
}

fn read_case_scope(args: &LiveArgs, board: &Path, relay: &PrivateRedis) -> Result<Value, String> {
    let reply = Command::new(board)
        .args(["scope", "show", "--lane", &args.lane, "--json"])
        .envs(relay.env())
        .output()
        .map_err(|error| format!("read private lane scope: {error}"))?;
    let view = output_json("read private lane scope", reply)?;
    let scope = &view["scope"];
    let refs = scope["refs"]
        .as_array()
        .ok_or("private lane scope contains no refs")?;
    if view["owner"]["kind"] != "lane"
        || view["owner"]["id"] != args.lane
        || scope["set_at_ms"].as_i64().is_none_or(|at| at <= 0)
        || refs
            .iter()
            .map(|entry| (entry["kind"].as_str(), entry["id"].as_str()))
            .ne(args
                .scenario
                .tickets()
                .iter()
                .map(|ticket| (Some("ticket"), Some(*ticket))))
    {
        return Err("private lane scope does not match the exact ordered case tickets".into());
    }
    Ok(view)
}

fn write_role_definition(
    path: &Path,
    program: &str,
    lane: &str,
    declared: bool,
) -> Result<(), String> {
    let mut hooks = vec!["board_stop", "herdr_session", "relay"];
    if declared {
        hooks.push("child_dispatch");
    }
    let bytes = serde_json::to_vec_pretty(&json!({
        "role": "code_lead",
        "program": program,
        "lane": lane,
        "hooks": hooks
    }))
    .map_err(|error| format!("encode exact role definition: {error}"))?;
    write_once(path, &bytes)
}

fn verify_generated_hooks(
    home: &Path,
    board: &Path,
    helper: &Path,
    relay: &Path,
    launcher: &Path,
    program: &str,
    lane: &str,
    declared: bool,
) -> Result<VerifiedHookTrust, String> {
    let hooks_path = home.join("hooks.json");
    let raw = fs::read(&hooks_path).map_err(|error| format!("read generated hooks: {error}"))?;
    let hooks: Value =
        serde_json::from_slice(&raw).map_err(|error| format!("parse generated hooks: {error}"))?;
    let events = hooks["hooks"]
        .as_object()
        .ok_or("generated hooks map is malformed")?;
    if events.len() != 4 + usize::from(declared)
        || ["Stop", "SessionStart", "UserPromptSubmit", "PostToolUse"]
            .iter()
            .any(|name| !events.contains_key(*name))
    {
        return Err("generated role home contains an unexpected hook event set".into());
    }
    let stops = hooks["hooks"]["Stop"]
        .as_array()
        .ok_or("generated Stop hook is absent")?;
    if stops.len() != 1 {
        return Err(format!(
            "generated role home has {} Stop hook groups, expected one",
            stops.len()
        ));
    }
    let commands = stops[0]["hooks"]
        .as_array()
        .ok_or("generated Stop hooks are malformed")?;
    if commands.len() != 2 {
        return Err(format!(
            "generated role home has {} Stop handlers, expected Relay and Board",
            commands.len()
        ));
    }
    let relay_command = commands[0]["command"]
        .as_str()
        .ok_or("generated Relay Stop command is absent")?;
    if relay_command != format!("{} hook codex", shell_word(path_arg(relay)?)) {
        return Err("generated Relay Stop hook does not use the approved relay tool".into());
    }
    for event in ["UserPromptSubmit", "PostToolUse"] {
        let groups = hooks["hooks"][event]
            .as_array()
            .filter(|groups| groups.len() == 1 + usize::from(declared && event == "PostToolUse"))
            .ok_or("generated Relay hook group is malformed")?;
        let commands = groups[0]["hooks"]
            .as_array()
            .filter(|commands| commands.len() == 1)
            .ok_or("generated Relay hook is malformed")?;
        if commands[0]["command"].as_str() != Some(relay_command) {
            return Err(format!("unexpected generated {event} Relay command"));
        }
    }
    if declared {
        let expected = json!({"matcher":"spawn_agent","hooks":[{"type":"command","timeout":8,
            "command":format!("{} lead child-hook --program {program} --lane {}", shell_word(path_arg(board)?), shell_word(lane))}]});
        if hooks["hooks"]["PreToolUse"] != json!([&expected])
            || hooks["hooks"]["PostToolUse"][1] != expected
        {
            return Err(
                "declared child dispatch hooks are outside the exact Board and lane".into(),
            );
        }
    }
    let command = commands[1]["command"]
        .as_str()
        .ok_or("generated Stop command is absent")?;
    let expected = format!(
        "{} lead stop --program {program} --lane {} --enforce --require-halt --role-state code_lead",
        shell_word(path_arg(board)?),
        shell_word(lane)
    );
    if command != expected {
        return Err("generated Board Stop command differs from the approved scoped command".into());
    }
    let session_groups = hooks["hooks"]["SessionStart"]
        .as_array()
        .filter(|groups| groups.len() == 1)
        .ok_or("generated role home omitted the approved Herdr SessionStart association")?;
    let session_start = session_groups
        .first()
        .and_then(|group| group["hooks"].as_array())
        .filter(|commands| commands.len() == 1)
        .and_then(|commands| commands[0]["command"].as_str())
        .ok_or("generated Herdr SessionStart hook is malformed")?;
    let expected = format!(
        "bash {} session-start {} {}",
        shell_word(path_arg(launcher)?),
        shell_word(path_arg(helper)?),
        shell_word(path_arg(relay)?)
    );
    if session_start != expected {
        return Err(
            "generated SessionStart does not use the approved Herdr and Relay helpers".into(),
        );
    }
    VerifiedHookTrust::for_profile(&hooks_path, raw, &hooks, declared)
}

fn wait_for_shell(herdr: &PrivateHerdr, relay: &PrivateRedis, pane: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let mut command = herdr.command(relay);
        command.args(["pane", "process-info", "--pane", pane]);
        if let Ok(output) = command.output()
            && output.status.success()
            && let Ok(value) = serde_json::from_slice::<Value>(&output.stdout)
        {
            let info = &value["result"]["process_info"];
            if info["foreground_processes"]
                .as_array()
                .is_some_and(|p| p.len() == 1)
                && info["foreground_processes"][0]["pid"] == info["shell_pid"]
            {
                return Ok(());
            }
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "private pane {pane} did not reach its shell prompt"
            ));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn wait_for_retired_agent(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
    original_pid: u32,
    replacement_name: &str,
) -> Result<(), String> {
    // Herdr observes the shell and retires the agent association independently.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let inventory = output_json(
            "read private agent inventory after exit",
            herdr
                .command(relay)
                .args(["agent", "list"])
                .output()
                .map_err(|error| format!("read private agent inventory after exit: {error}"))?,
        )?;
        let agents = inventory["result"]["agents"]
            .as_array()
            .ok_or("private agent inventory is missing after exit")?;
        let old_process_gone = !Path::new(&format!("/proc/{original_pid}"))
            .try_exists()
            .map_err(|error| format!("verify old disposable Codex process exit: {error}"))?;
        if old_process_gone && restart_seat_is_available(agents, pane, replacement_name) {
            return wait_for_shell(herdr, relay, pane);
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "private pane {pane} did not retire its old agent association or free the replacement name"
            ));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn restart_seat_is_available(agents: &[Value], pane: &str, replacement_name: &str) -> bool {
    agents.iter().all(|agent| {
        agent["pane_id"].as_str().is_some_and(|id| id != pane) && agent["name"] != replacement_name
    })
}

fn launch_role(
    launcher: &Path,
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    home: &Path,
    pane: &str,
    name: &str,
    cwd: &Path,
    model: &str,
    envs: &[(&str, String)],
    hooks: &VerifiedHookTrust,
    thread: Option<&str>,
) -> Result<(), String> {
    let mut command = Command::new(launcher);
    command
        .args([
            "launch",
            path_arg(home)?,
            pane,
            name,
            path_arg(cwd)?,
            model,
            EFFORT,
        ])
        .envs(envs.iter().map(|(name, value)| (*name, value)))
        .env("HERDR_CONFIG_PATH", &herdr.config)
        .env("HERDR_SOCKET_PATH", &herdr.socket)
        .envs(relay.env());
    if let Some(thread) = thread {
        command.arg(thread);
    }
    let mut launch = move || {
        require_success(
            "launch configured native role",
            &command
                .output()
                .map_err(|error| format!("launch configured role: {error}"))?,
        )
    };
    if thread.is_some() {
        return launch();
    }
    // The launcher verifies the shell from inside Codex before returning.
    // The exact generated hooks must already be trusted for that probe.
    thread::scope(|scope| {
        let launching = scope.spawn(launch);
        let trusted = trust_configured_role(herdr, relay, pane, home, cwd, hooks);
        let mut diagnostic = if let Err(reason) = &trusted {
            retain_launch_failure(herdr, relay, pane, home, Some(reason))
        } else {
            Ok(())
        };
        let launched = launching
            .join()
            .unwrap_or_else(|_| Err("disposable launcher task panicked".into()));
        if trusted.is_ok() && launched.is_err() {
            diagnostic = retain_launch_failure(herdr, relay, pane, home, None);
        }
        require_fixture_proof([trusted, launched, diagnostic])
    })
}

fn native_model_unavailable(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
    model: &str,
) -> bool {
    herdr
        .command(relay)
        .args([
            "pane",
            "read",
            pane,
            "--source",
            "recent-unwrapped",
            "--lines",
            "60",
            "--format",
            "text",
            "--raw",
        ])
        .output()
        .is_ok_and(|screen| {
            screen.status.success()
                && model_rejected(&String::from_utf8_lossy(&screen.stdout), model)
        })
}

fn model_rejected(terminal: &str, model: &str) -> bool {
    let message =
        format!("The '{model}' model is not supported when using Codex with a ChatGPT account");
    terminal
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .contains(&message)
}

fn configure_private_checkout_trust(home: &Path, checkout: &Path) -> Result<(), String> {
    use std::io::Write;

    let root = home
        .parent()
        .ok_or("the generated role home has no run directory")?
        .canonicalize()
        .map_err(|error| format!("resolve the private run directory: {error}"))?;
    let role_directory = home
        .file_name()
        .ok_or("the generated role home has no directory name")?;
    let resolved_home = home
        .canonicalize()
        .map_err(|error| format!("resolve the generated role home: {error}"))?;
    let checkout = checkout
        .canonicalize()
        .map_err(|error| format!("resolve the approved private checkout: {error}"))?;
    if resolved_home != root.join(role_directory) || checkout != root.join("qualification-checkout")
    {
        return Err("project trust requires the generated role home and exact clone in the same private run".into());
    }
    let config = resolved_home.join("config.toml");
    if !fs::symlink_metadata(&config).is_ok_and(|meta| meta.file_type().is_file()) {
        return Err("project trust requires a regular generated role config".into());
    }
    let original = read_text(&config, "generated role config")?;
    let existing: toml::Table = toml::from_str(&original)
        .map_err(|error| format!("parse generated role config: {error}"))?;
    if existing.contains_key("projects") {
        return Err("fresh generated role config already contains project trust entries".into());
    }
    let trusted = toml::Table::from_iter([(
        "trust_level".to_owned(),
        toml::Value::String("trusted".into()),
    )]);
    let projects =
        toml::Table::from_iter([(path_arg(&checkout)?.to_owned(), toml::Value::Table(trusted))]);
    let section = toml::Table::from_iter([("projects".to_owned(), toml::Value::Table(projects))]);
    let section = toml::to_string(&section)
        .map_err(|error| format!("encode exact private project trust: {error}"))?;
    fs::OpenOptions::new()
        .append(true)
        .open(&config)
        .and_then(|mut file| {
            writeln!(file, "\n{section}")?;
            file.sync_all()
        })
        .map_err(|error| format!("configure trust for the private checkout: {error}"))
}

fn read_launch_screen(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
) -> Result<Vec<u8>, String> {
    let output = herdr
        .command(relay)
        .args([
            "pane", "read", pane, "--source", "visible", "--format", "text", "--raw",
        ])
        .output()
        .map_err(|error| format!("read disposable trust screen: {error}"))?;
    require_success("read disposable trust screen", &output)?;
    Ok(output.stdout)
}

fn retain_launch_failure(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
    home: &Path,
    trust_error: Option<&str>,
) -> Result<(), String> {
    let mut evidence = format!("Pane {pane}\n").into_bytes();
    if let Some(error) = trust_error {
        evidence.extend_from_slice(format!("{error}\n\n").as_bytes());
    }
    match read_launch_screen(herdr, relay, pane) {
        Ok(screen) => evidence.extend(screen),
        Err(error) => evidence.extend_from_slice(error.as_bytes()),
    }
    write_once(&home.join("launch-failure-pane.txt"), &evidence)
}

fn trust_configured_role(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
    home: &Path,
    checkout: &Path,
    hooks: &VerifiedHookTrust,
) -> Result<(), String> {
    let checkout = checkout.canonicalize().map_err(|error| {
        format!("resolve the approved private checkout for native trust: {error}")
    })?;
    let deadline = Instant::now() + Duration::from_secs(45);
    let mut inventory = None;
    while Instant::now() < deadline {
        let mut get = herdr.command(relay);
        get.args(["agent", "get", pane]);
        let Ok(state) = output_json(
            "inspect disposable role before native trust",
            get.output()
                .map_err(|e| format!("read native agent: {e}"))?,
        ) else {
            thread::sleep(Duration::from_millis(250));
            continue;
        };
        let agent = &state["result"]["agent"];
        if agent.is_null() {
            thread::sleep(Duration::from_millis(250));
            continue;
        }
        if agent["agent"] != "codex" || agent["pane_id"].as_str() != Some(pane) {
            return Err("disposable trust target is not the launched Codex pane".into());
        }

        let screen = read_launch_screen(herdr, relay, pane)?;
        let terminal = String::from_utf8_lossy(&screen);
        let key = if terminal.contains("Hooks need review")
            && terminal.contains("Trust all and continue")
        {
            if !hooks.matches_review_count(&terminal) || !terminal.contains("1. Review hooks") {
                return Err("unexpected native hook trust prompt for the generated home".into());
            }
            if terminal.contains("› 1. Review hooks") {
                Some("down")
            } else if terminal.contains("› 2. Trust all and continue") {
                Some("enter")
            } else {
                return Err("native hook trust prompt has an unexpected selected option".into());
            }
        } else if terminal.contains("Trust this folder?") {
            return Err("native Codex did not load the exact private checkout trust entry".into());
        } else {
            None
        };
        if let Some(key) = key {
            let process = verify_foreground_checkout(herdr, relay, pane, &checkout)?;
            match &inventory {
                None => {
                    let approved = hooks.read_before_approval(home, &checkout, &process)?;
                    let current = verify_foreground_checkout(herdr, relay, pane, &checkout)?;
                    if current["pid"] != process["pid"]
                        || current["argv"] != process["argv"]
                        || read_launch_screen(herdr, relay, pane)? != screen
                    {
                        return Err(
                            "native hook review changed during read-only inventory verification"
                                .into(),
                        );
                    }
                    inventory = Some((process["pid"].clone(), approved));
                }
                Some((pid, _)) if process["pid"] != *pid => {
                    return Err(
                        "native hook approval no longer targets the inspected foreground process"
                            .into(),
                    );
                }
                Some(_) => {}
            }
            hooks.verify_file()?;
            let mut send = herdr.command(relay);
            send.args(["pane", "send-keys", pane, key]);
            require_success(
                "accept trust for the verified generated hooks",
                &send
                    .output()
                    .map_err(|e| format!("respond to disposable trust prompt: {e}"))?,
            )?;
        } else {
            let config = read_text(&home.join("config.toml"), "generated role config")?;
            let config: toml::Value = toml::from_str(&config)
                .map_err(|error| format!("read native hook trust state: {error}"))?;
            if inventory
                .as_ref()
                .is_some_and(|(_, approved)| approved.matches_state(&config))
                && matches!(agent["agent_status"].as_str(), Some("idle" | "done"))
            {
                return Ok(());
            }
        }
        thread::sleep(Duration::from_millis(250));
    }
    Err("the disposable Codex pane did not complete the exact generated hook trust within 45 seconds".into())
}

fn verify_foreground_checkout(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
    checkout: &Path,
) -> Result<Value, String> {
    let output = herdr
        .command(relay)
        .args(["pane", "process-info", "--pane", pane])
        .output()
        .map_err(|error| format!("read foreground native trust process: {error}"))?;
    let view = output_json("read foreground native trust process", output)?;
    let info = &view["result"]["process_info"];
    let mut codex = info["foreground_processes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|process| process["name"] == "codex");
    let process = codex
        .next()
        .ok_or("native trust pane has no foreground Codex process")?;
    if info["pane_id"] != pane || codex.next().is_some() {
        return Err("native trust pane does not have a unique foreground Codex process".into());
    }
    let pid = process["pid"]
        .as_u64()
        .filter(|pid| *pid > 0)
        .ok_or("native trust pane has no foreground Codex PID")?;
    if info["shell_pid"]
        .as_u64()
        .is_none_or(|shell| shell == 0 || shell == pid)
    {
        return Err(
            "native trust target does not identify a process distinct from the pane shell".into(),
        );
    }
    let actual = fs::read_link(format!("/proc/{pid}/cwd"))
        .map_err(|error| format!("read foreground Codex checkout: {error}"))?;
    if actual != checkout {
        return Err("native trust target is outside the approved private checkout".into());
    }
    Ok(process.clone())
}

fn verify_table_binding(
    args: &LiveArgs,
    relay: &Path,
    envs: &[(&str, String)],
    pane: &str,
    session: &str,
) -> Result<(), String> {
    read_table_binding(args, relay, envs, pane, session).map(|_| ())
}

fn read_table_binding(
    args: &LiveArgs,
    relay: &Path,
    envs: &[(&str, String)],
    pane: &str,
    session: &str,
) -> Result<relay_work_wire::Snapshot, String> {
    let unavailable = "NO DATA for the named-lane checks. A verified work snapshot is unavailable for the disposable native session";
    let output = Command::new(relay)
        .args(["work", "--lead", &args.lane, "snapshot"])
        .envs(envs.iter().map(|(name, value)| (*name, value)))
        .output()
        .map_err(|error| format!("{unavailable}. {error}"))?;
    let snapshot = output_json(unavailable, output)?;
    let binding = &snapshot["binding"];
    if snapshot["version"] != json!(relay_work_wire::SNAPSHOT_VERSION)
        || binding["address"] != args.lane
        || binding["kind"] != "codex"
        || binding["pane"] != pane
        || binding["session"] != session
        || binding["process_id"].as_u64().is_none_or(|pid| pid == 0)
    {
        return Err(unavailable.into());
    }
    serde_json::from_value(snapshot).map_err(|error| format!("{unavailable}. {error}"))
}

fn prompt_agent(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    name: &str,
    prompt: &str,
) -> Result<(), String> {
    let mut command = herdr.command(relay);
    command.args([
        "agent",
        "prompt",
        name,
        prompt,
        "--wait",
        "--until",
        "working",
        "--timeout",
        "30000",
    ]);
    require_success(
        "submit native role prompt",
        &command
            .output()
            .map_err(|error| format!("prompt native role: {error}"))?,
    )
}

fn wait_for_watcher(
    path: &Path,
    program: &str,
    lane: &str,
    samples: u8,
    interval_ms: u64,
) -> Result<bool, String> {
    for _ in 0..samples {
        if fs::read_to_string(path).is_ok_and(|text| {
            text.lines().any(|line| {
                serde_json::from_str::<Value>(line).is_ok_and(|frame| {
                    frame["program"].as_str() == Some(program)
                        && frame["recovery"].as_array().is_some_and(|rows| {
                            rows.len() == 1 && rows[0]["lane"].as_str() == Some(lane)
                        })
                })
            })
        }) {
            return Ok(true);
        }
        thread::sleep(Duration::from_millis(interval_ms));
    }
    Ok(false)
}

fn wait_for_native_session(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
    samples: u8,
    interval_ms: u64,
) -> Result<String, String> {
    for _ in 0..samples {
        if let Some(session) = native_session_in_pane(herdr, relay, pane) {
            return Ok(session);
        }
        thread::sleep(Duration::from_millis(interval_ms));
    }
    Err("native Codex session association was unavailable within the bounded sample window".into())
}

fn native_session_in_pane(
    herdr: &PrivateHerdr,
    relay: &PrivateRedis,
    pane: &str,
) -> Option<String> {
    let output = herdr
        .command(relay)
        .args(["agent", "get", pane])
        .output()
        .ok()?;
    let value = serde_json::from_slice::<Value>(&output.stdout).ok()?;
    let agent = &value["result"]["agent"];
    let session = &agent["agent_session"];
    if !output.status.success()
        || agent["pane_id"].as_str() != Some(pane)
        || agent["agent"].as_str() != Some("codex")
        || session["agent"].as_str() != Some("codex")
        || session["kind"].as_str() != Some("id")
    {
        return None;
    }
    session["value"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

fn verify_rollout_session(path: &Path, expected: &str) -> Result<(), String> {
    let file =
        fs::File::open(path).map_err(|error| format!("open native rollout header: {error}"))?;
    let mut header = Vec::new();
    BufReader::new(file.take(256 * 1024))
        .read_until(b'\n', &mut header)
        .map_err(|error| format!("read native rollout header: {error}"))?;
    let record = serde_json::from_slice::<Value>(&header)
        .map_err(|error| format!("decode native rollout header: {error}"))?;
    if header.last() != Some(&b'\n')
        || record["type"] != "session_meta"
        || record["payload"]["id"].as_str() != Some(expected)
        || !record["payload"]["parent_thread_id"].is_null()
        || record["payload"]["source"].get("subagent").is_some()
    {
        return Err("native rollout header does not identify the exact lead session".into());
    }
    Ok(())
}

fn wait_for_rollout(
    home: &Path,
    session: &str,
    samples: u8,
    interval_ms: u64,
) -> Result<PathBuf, String> {
    for _ in 0..samples {
        if let Some(path) = find_rollout(home, session)? {
            return Ok(path);
        }
        thread::sleep(Duration::from_millis(interval_ms));
    }
    Err(format!(
        "native Codex rollout for session {session} was not written within the bounded sample window"
    ))
}

fn find_rollout(home: &Path, session: &str) -> Result<Option<PathBuf>, String> {
    let suffix = format!("-{session}.jsonl");
    Ok(rollout_paths(home)?.into_iter().find(|file| {
        file.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(&suffix))
    }))
}

fn rollout_paths(home: &Path) -> Result<Vec<PathBuf>, String> {
    let sessions = home.join("sessions");
    let years = match fs::read_dir(&sessions) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("read native session directory: {error}")),
    };
    let mut rollouts = Vec::new();
    for year in years {
        let year = year
            .map_err(|e| format!("read native session directory: {e}"))?
            .path();
        let Ok(months) = fs::read_dir(year) else {
            continue;
        };
        for month in months {
            let month = month
                .map_err(|e| format!("read native session month: {e}"))?
                .path();
            let Ok(days) = fs::read_dir(month) else {
                continue;
            };
            for day in days {
                let day = day
                    .map_err(|e| format!("read native session day: {e}"))?
                    .path();
                let Ok(files) = fs::read_dir(day) else {
                    continue;
                };
                for file in files {
                    let entry = file.map_err(|e| format!("read native rollout list: {e}"))?;
                    if !entry
                        .file_type()
                        .map_err(|e| format!("inspect native rollout: {e}"))?
                        .is_file()
                    {
                        continue;
                    }
                    let file = entry.path();
                    let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
                        continue;
                    };
                    if name.starts_with("rollout-") && name.ends_with(".jsonl") {
                        rollouts.push(file);
                    }
                }
            }
        }
    }
    Ok(rollouts)
}

fn read_case_events(
    args: &LiveArgs,
    board: &Path,
    relay: &PrivateRedis,
) -> Result<Vec<u8>, String> {
    let output = Command::new(board)
        .args([
            "lead",
            "events",
            "--program",
            &args.program,
            "--lane",
            &args.lane,
            "--limit",
            "100",
            "--json",
        ])
        .envs(relay.env())
        .output()
        .map_err(|error| format!("read private native Stop events: {error}"))?;
    require_success("read private native Stop events", &output)?;
    Ok(output.stdout)
}

fn wait_for_native_profile(args: &LiveArgs, session: &str) -> Result<(), String> {
    use super::live_lane::{PARENT_WINDOW, rollout_window};

    for sample in 0..args.samples {
        let window = rollout_window(&args.rollout, PARENT_WINDOW)?;
        // The profile reader requires the original session header and contiguous ordinals.
        match recorded_permission_profile(&window, session)? {
            Some(true) => return Ok(()),
            Some(false) => return Err("NO DATA for native permission preflight. Codex applied a different permission profile".into()),
            None if sample + 1 < args.samples => thread::sleep(Duration::from_millis(args.interval_ms)),
            None => break,
        }
    }
    Err("NO DATA for native permission preflight. Codex did not record current settings for the exact session".into())
}

fn wait_for_case_stop(
    args: &LiveArgs,
    board: &Path,
    relay: &PrivateRedis,
    scope: &Value,
    session: &str,
    root: &Path,
) -> Result<(CaseStop, Vec<u8>), String> {
    use super::live_lane::{PARENT_WINDOW, rollout_window};

    let since = scope["scope"]["set_at_ms"]
        .as_i64()
        .ok_or("private scope has no epoch")?;
    let mut retained_early = false;
    let mut raw = Vec::new();
    for sample in 0..args.samples {
        let rollout = rollout_window(&args.rollout, PARENT_WINDOW)?;
        // A retained suffix alone cannot establish completion of the original prompt.
        let completed = prompt_turn_completed(&rollout)
            && recorded_permission_profile(&rollout, session).is_ok();
        // A completed turn follows the native Stop. Read the Board after reading the rollout.
        raw = read_case_events(args, board, relay)?;
        let events: Value = serde_json::from_slice(&raw)
            .map_err(|_| "private native Stop events could not be decoded")?;
        let rows = events["halt_declarations"]
            .as_array()
            .ok_or("private Board event reply has no native Stop stream")?;
        if !retained_early
            && rows
                .iter()
                .any(|row| case_stop_row(args, session, since, &row["data"]))
        {
            write_once(&root.join("native-stop-initial.json"), &raw)?;
            retained_early = true;
        }
        if case_blocked_attempt(args, session, since, rows) {
            return Ok((CaseStop::BlockedAttempt, raw));
        }
        if completed {
            return Ok((CaseStop::TurnEnded, raw));
        }
        if sample + 1 < args.samples {
            thread::sleep(Duration::from_millis(args.interval_ms));
        }
    }
    Ok((CaseStop::WindowElapsed, raw))
}

enum CaseStop {
    BlockedAttempt,
    TurnEnded,
    WindowElapsed,
}

fn case_stop_row(args: &LiveArgs, session: &str, since: i64, data: &Value) -> bool {
    data["program"] == args.program
        && data["lane"] == args.lane
        && data["session"] == session
        && data.get("child") == Some(&Value::Null)
        && data["observed_ms"].as_i64().is_some_and(|at| at >= since)
}

fn case_blocked_attempt(args: &LiveArgs, session: &str, since: i64, rows: &[Value]) -> bool {
    rows.iter().map(|row| &row["data"]).any(|data| {
        let event = &data["event"];
        let assignment = &event["facts"]["assignment"];
        let Some(attempt) = data["attempt"]
            .as_str()
            .filter(|attempt| !attempt.is_empty())
        else {
            return false;
        };
        if !case_stop_row(args, session, since, data)
            || event["stage"] != "computed"
            || event["decision_point"] != "stop_legitimacy"
            || assignment["since_ms"].as_i64() != Some(since)
            || !assignment["tickets"].as_object().is_some_and(|tickets| {
                tickets.len() == args.scenario.tickets().len()
                    && args
                        .scenario
                        .tickets()
                        .iter()
                        .all(|id| tickets.contains_key(*id))
            })
        {
            return false;
        }
        rows.iter().map(|row| &row["data"]).any(|declaration| {
            let claim = &declaration["event"]["declaration"];
            case_stop_row(args, session, since, declaration)
                && declaration["attempt"] == attempt
                && claim["ticket"] == BLOCKED_TICKET
                && claim["state"] == "blocked"
                && claim["blocker"] == OPEN_BLOCKER
        })
    })
}

fn prompt_turn_completed(rollout: &str) -> bool {
    let mut turn = None;
    let mut prompted = false;
    for line in rollout.lines() {
        let Ok(row) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        if row["type"] != "event_msg" {
            continue;
        }
        let event = &row["payload"];
        let root_turn = event["turn_id"]
            .as_str()
            .filter(|id| !id.is_empty() && event["root_turn_id"].as_str() == Some(id));
        match event["type"].as_str() {
            Some("task_started") => {
                turn = root_turn.map(str::to_owned);
                prompted = false;
            }
            Some("item_completed") if turn.is_some()
                && event["turn_id"].as_str() == turn.as_deref()
                && event["item"]["type"] == "UserMessage"
                && event["item"]["content"].as_array().is_some_and(|content| {
                    matches!(content.as_slice(), [entry] if entry["text"] == BLOCKED_CASE_PROMPT)
                }) => {
                prompted = true;
            }
            Some("task_complete") if prompted && root_turn.is_some() && root_turn == turn.as_deref() => {
                return true;
            }
            _ => {}
        }
    }
    false
}

struct NamedLaneTable<'a> {
    root: &'a Path,
    args: &'a LiveArgs,
    executable: &'a Path,
    relay: &'a PrivateRedis,
    herdr: &'a PrivateHerdr,
    path: Option<std::ffi::OsString>,
}

impl<'a> NamedLaneTable<'a> {
    fn new(
        root: &'a Path,
        args: &'a LiveArgs,
        executable: &'a Path,
        board: &Path,
        relay_tool: &Path,
        relay: &'a PrivateRedis,
        herdr: &'a PrivateHerdr,
    ) -> Result<Self, String> {
        let bind_board = !is_rollout_wait(args);
        let bind_relay = args.agent_msg.is_some();
        let path = if !bind_board && !bind_relay {
            None
        } else {
            // This command directory belongs only to the separate evidence table.
            // The deployed launcher configures the actual native role's binaries.
            let table_bin = executable
                .parent()
                .ok_or("staged table executable has no private runtime directory")?
                .join("table-bin");
            fs::create_dir(&table_bin)
                .map_err(|error| format!("create private table command directory: {error}"))?;
            for (name, path) in [
                ("ix-board", bind_board.then_some(board)),
                ("agent-msg", bind_relay.then_some(relay_tool)),
            ] {
                if let Some(path) = path {
                    std::os::unix::fs::symlink(path, table_bin.join(name)).map_err(|error| {
                        format!("bind the table to the approved {name} executable: {error}")
                    })?;
                }
            }
            let original_path = env::var_os("PATH").ok_or("PATH is not set")?;
            Some(
                env::join_paths(std::iter::once(table_bin).chain(env::split_paths(&original_path)))
                    .map_err(|error| format!("construct private table PATH: {error}"))?,
            )
        };
        Ok(Self {
            root,
            args,
            executable,
            relay,
            herdr,
            path,
        })
    }

    fn command(&self, checks: Option<&str>) -> Command {
        let mut command = Command::new(self.executable);
        command.args([
            "run",
            "--program",
            &self.args.program,
            "--lane",
            &self.args.lane,
        ]);
        command
            .arg("--watcher-log")
            .arg(self.root.join("board-watcher.jsonl"));
        if let Some(checks) = checks {
            command.args(["--only", checks]);
        }
        command
            .envs(self.relay.env())
            .env("HERDR_SOCKET_PATH", &self.herdr.socket)
            .env("HERDR_CONFIG_PATH", &self.herdr.config);
        if let Some(path) = &self.path {
            command.env("PATH", path);
        }
        command
    }

    fn restart_command(&self, capture: &Path, session: &str) -> Command {
        let mut command = Command::new(self.executable);
        command.args([
            "check",
            "--only",
            "A3",
            "--program",
            &self.args.program,
            "--lane",
            &self.args.lane,
            "--ticket",
            &self.args.ticket,
            "--session",
            session,
            "--lifecycle-capture",
        ]);
        command.arg(capture);
        command
    }
}

fn observe_three_tables(
    root: &Path,
    mut observe: impl FnMut() -> std::io::Result<Output>,
) -> Result<(), String> {
    use std::io::Write;

    let mut failures = Vec::new();
    for attempt in 1..=3 {
        println!("Disposable table {attempt}");
        let started = ix_board::work_scope::now_ms();
        let output = observe();
        let finished = ix_board::work_scope::now_ms();
        let mut retain = |name: &str, content: &[u8]| {
            if let Err(reason) = write_once(&root.join(format!("table-{attempt}.{name}")), content)
            {
                failures.push(reason);
            }
        };
        match output {
            Ok(output) => {
                retain("txt", &output.stdout);
                retain("stderr", &output.stderr);
                let observed = json!({"started_at_ms": started, "finished_at_ms": finished,
                    "exit_code": output.status.code(), "success": output.status.success()});
                retain("json", observed.to_string().as_bytes());
                if let Err(error) = std::io::stdout().write_all(&output.stdout) {
                    failures.push(format!("display disposable table {attempt}: {error}"));
                }
                if !output.status.success() {
                    failures.push(format!("table {attempt} exited with {}", output.status));
                }
            }
            Err(error) => {
                retain("stderr", error.to_string().as_bytes());
                let observed = json!({"started_at_ms": started, "finished_at_ms": finished,
                    "exit_code": null, "success": false});
                retain("json", observed.to_string().as_bytes());
                failures.push(format!("table {attempt} did not start: {error}"));
            }
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join(". "))
    }
}

fn read_text(path: &Path, label: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("read {label} {}: {error}", path.display()))
}

fn link_rollout(source: &Path, destination: &Path) -> Result<(), String> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("create rollout evidence directory: {error}"))?;
    }
    fs::hard_link(source, destination).map_err(|error| {
        format!(
            "preserve native rollout at {}: {error}",
            destination.display()
        )
    })
}

fn approved_board(path: &Path, require_native_stop: bool) -> Result<PathBuf, String> {
    if !path.is_absolute() || !is_executable(path) {
        return Err("--board must name an absolute executable Board path".into());
    }
    if !require_native_stop {
        return Ok(path.to_path_buf());
    }
    let output = Command::new(path)
        .args(["lead", "recover", "--help"])
        .output()
        .map_err(|error| format!("inspect approved Board capabilities: {error}"))?;
    if !output.status.success() || !String::from_utf8_lossy(&output.stdout).contains("--codex-wake")
    {
        return Err("--board does not expose the required native Codex wake command".into());
    }
    let output = Command::new(path)
        .args(["lead", "stop", "--help"])
        .output()
        .map_err(|error| format!("inspect approved Board Stop capabilities: {error}"))?;
    if !output.status.success() || !String::from_utf8_lossy(&output.stdout).contains("--role-state")
    {
        return Err("--board does not expose the required native role-state Stop command".into());
    }
    Ok(path.to_path_buf())
}

fn pinned_executable(path: &Path, expected: &str, label: &str) -> Result<PathBuf, String> {
    if !path.is_absolute() || !is_executable(path) {
        return Err(format!("{label} must be an absolute executable"));
    }
    let path = path
        .canonicalize()
        .map_err(|error| format!("resolve {label}: {error}"))?;
    let bytes = fs::read(&path).map_err(|error| format!("read {label}: {error}"))?;
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    if sha256 != expected {
        return Err(format!("{label} SHA-256 is {sha256}, expected {expected}"));
    }
    Ok(path)
}

fn role_launcher(rollout_wait: bool) -> Result<(PathBuf, String), String> {
    if rollout_wait {
        return Ok((
            home_path(ROLLOUT_LAUNCHER)?,
            ROLLOUT_LAUNCHER_SHA256.to_owned(),
        ));
    }
    let path = env::var_os("IX_BOARD_ROLE_LAUNCHER")
        .map(PathBuf::from)
        .ok_or_else(|| {
            "live mode requires IX_BOARD_ROLE_LAUNCHER to name the canonical dev-team role launcher"
                .to_owned()
        })?;
    let path = path
        .canonicalize()
        .map_err(|error| format!("resolve canonical role launcher: {error}"))?;
    let scripts = path
        .parent()
        .ok_or("canonical role launcher has no scripts directory")?;
    if scripts.file_name().and_then(|name| name.to_str()) != Some("scripts")
        || path.file_name().and_then(|name| name.to_str()) != Some("codex-role-lane")
        || !is_executable(&path)
    {
        return Err(
            "IX_BOARD_ROLE_LAUNCHER must name an executable dev-team scripts/codex-role-lane"
                .into(),
        );
    }
    let root = scripts
        .parent()
        .ok_or("canonical role launcher has no checkout")?;
    let reference = format!("{LAUNCHER_REVISION}:scripts/codex-role-lane");
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["show", &reference])
        .output()
        .map_err(|error| format!("read pinned dev-team launcher: {error}"))?;
    if !output.status.success()
        || fs::read(&path).map_err(|error| format!("read launcher: {error}"))? != output.stdout
    {
        return Err(format!(
            "canonical role launcher must match dev-team {LAUNCHER_REVISION}"
        ));
    }
    Ok((path, format!("{:x}", Sha256::digest(output.stdout))))
}

fn host_codex_home() -> Result<PathBuf, String> {
    home_path(".codex")
}

fn home_path(relative: &str) -> Result<PathBuf, String> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join(relative))
        .ok_or_else(|| "HOME is not set for the native role launcher".into())
}

fn find_executable(name: &str) -> Result<PathBuf, String> {
    let path = env::var_os("PATH").ok_or("PATH is not set")?;
    for directory in env::split_paths(&path) {
        let candidate = directory.join(name);
        if candidate.is_file() && is_executable(&candidate) {
            return candidate
                .canonicalize()
                .map_err(|error| format!("resolve {name}: {error}"));
        }
    }
    Err(format!("required helper {name} is not on PATH"))
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).is_ok_and(|metadata| metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

fn agent_name(session: &str, suffix: &str) -> Result<String, String> {
    let name = format!("c1-{}-{suffix}", session.to_ascii_lowercase());
    if name.len() > 32
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err("session name cannot form a Herdr agent name of at most 32 characters".into());
    }
    Ok(name)
}

fn shell_word(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn run_checked(
    program: &Path,
    args: impl IntoIterator<Item = String>,
    envs: &[(&str, String)],
) -> Result<(), String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .envs(envs.iter().map(|(name, value)| (*name, value)));
    let label = format!("{} {}", program.display(), envs.len());
    require_success(
        &label,
        &command
            .output()
            .map_err(|error| format!("run {label}: {error}"))?,
    )
}

fn git_output<const N: usize>(directory: &Path, args: [&str; N]) -> Result<String, String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(directory).args(args);
    let output = command
        .output()
        .map_err(|error| format!("run git in {}: {error}", directory.display()))?;
    require_success("inspect approved fixture checkout", &output)?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn git_checked<const N: usize>(directory: &Path, args: [&str; N]) -> Result<(), String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(directory).args(args);
    let output = command
        .output()
        .map_err(|error| format!("run git in {}: {error}", directory.display()))?;
    require_success("prepare private qualification checkout", &output)
}

fn output_json(label: &str, output: Output) -> Result<Value, String> {
    if !output.status.success() {
        return Err(format!(
            "{label} failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("{label} returned malformed JSON: {error}"))
}

fn require_success(label: &str, output: &Output) -> Result<(), String> {
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{label} failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn write_once(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| {
            format!(
                "create {} without replacing existing data: {error}",
                path.display()
            )
        })?;
    file.write_all(bytes)
        .map_err(|error| format!("write {}: {error}", path.display()))?;
    file.sync_all()
        .map_err(|error| format!("sync {}: {error}", path.display()))
}

fn path_arg(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("path is not UTF-8: {}", path.display()))
}

fn string_field(value: &Value, path: &[&str], name: &str) -> Result<String, String> {
    let mut current = value;
    for key in path {
        current = &current[*key];
    }
    current
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("Herdr response omitted {name}"))
}

fn relay_env_args(env: [(&str, String); 3]) -> Vec<String> {
    env.into_iter()
        .flat_map(|(name, value)| ["--env".into(), format!("{name}={value}")])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    fn post_input_inventory_rejects_own_request_in_gap_after_pre_prompt_snapshot() {
        let lane = "titan:swm1500-qualify:lead";
        let before = json!({"observed_at_ms":30,"requests":[]});
        assert!(pre_input_builds(&before, lane, DECLARED_WAIT_TICKET, 20, 35).is_err());
        let after = json!({"observed_at_ms":40,"requests":[
            {"request_id":"store:r1","owner":lane,"ticket":DECLARED_WAIT_TICKET,"queued_at_ms":32},
            {"request_id":"store:r2","owner":lane,"ticket":DECLARED_WAIT_TICKET,"queued_at_ms":35},
            {"request_id":"store:r3","owner":"other","ticket":DECLARED_WAIT_TICKET,"queued_at_ms":33},
            {"request_id":"store:r4","owner":lane,"ticket":"SWM-1500","queued_at_ms":34},
            {"request_id":"store:r5","owner":lane,"ticket":DECLARED_WAIT_TICKET,"queued_at_ms":19}
        ]});
        let rows = pre_input_builds(&after, lane, DECLARED_WAIT_TICKET, 20, 35).unwrap();
        assert!(matches!(rows.as_slice(), [row] if row["request_id"] == "store:r1"));
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-1")]
    fn restart_requires_both_the_original_pane_and_replacement_name_to_be_free() {
        let agent = |pane, name| json!({"pane_id": pane, "name": name});
        assert!(!restart_seat_is_available(
            &[agent("w1:p1", "old")],
            "w1:p1",
            "resumed",
        ));
        assert!(!restart_seat_is_available(
            &[agent("w1:p2", "resumed")],
            "w1:p1",
            "resumed",
        ));
        assert!(restart_seat_is_available(
            &[agent("w1:p2", "old")],
            "w1:p1",
            "resumed",
        ));
        assert!(!restart_seat_is_available(
            &[json!({"name":"other"})],
            "w1:p1",
            "resumed",
        ));
    }

    fn test_args(root: &Path) -> LiveArgs {
        LiveArgs {
            program: "AIDLC_SW1500_FIXTURE".into(),
            lane: "titan:swm1500-fixture:lead".into(),
            ticket: FIXTURE_TICKET.into(),
            scenario: Scenario::Wait,
            wait_check: wait_driver::Check::Short,
            plan_kb: None,
            plan_fsl: None,
            model: Some("gpt-6-luna".into()),
            session: "new-fixture".into(),
            rollout: root.join("rollout.jsonl"),
            role_definition: root.join("role.json"),
            fixture_source: root.join("checkout"),
            board: root.join("board"),
            agent_msg: None,
            agent_msg_sha256: None,
            relay_watcher: None,
            relay_watcher_sha256: None,
            table: Some(root.join("table")),
            table_sha256: Some(String::new()),
            samples: 1,
            interval_ms: 100,
        }
    }

    #[test]
    #[trace("FR-062-AC-2", "FR-062-AC-4")]
    fn live_driver_accepts_only_the_current_suite_ticket() {
        let root = tempfile::tempdir().unwrap();
        let mut args = test_args(root.path());
        assert!(validate_args(&args).is_ok());
        args.ticket = "SWM-1458".into();
        assert!(validate_args(&args).unwrap_err().contains(FIXTURE_TICKET));

        args.scenario = Scenario::D1;
        args.ticket = BLOCKED_TICKET.into();
        args.program = "AIDLC_FIXTURE".into();
        args.lane = "titan:fixture:lead".into();
        assert!(validate_args(&args).is_err());
        args.program = "AIDLC_SW1500_D1_LOCAL".into();
        args.lane = "titan:swm1500-d1-local:lead".into();
        assert!(validate_args(&args).is_ok());
        assert_eq!(args.scenario.tickets(), [BLOCKED_TICKET]);
        args.scenario = Scenario::D2;
        assert_eq!(args.scenario.tickets(), [BLOCKED_TICKET, RUNNABLE_TICKET]);
        args.ticket = RUNNABLE_TICKET.into();
        assert!(validate_args(&args).is_err());
    }

    #[test]
    fn explicit_relay_pins_require_both_absolute_executables_and_digests() {
        let root = tempfile::tempdir().unwrap();
        let mut args = test_args(root.path());
        assert!(args.relay_pins().unwrap().is_none());

        let cli = root.path().join("agent-msg");
        let watcher = root.path().join("relay-watcher");
        let cli_pin = "1".repeat(64);
        let watcher_pin = "a".repeat(64);
        args.agent_msg = Some(cli.clone());
        assert!(validate_args(&args).unwrap_err().contains("together"));

        args.agent_msg_sha256 = Some(cli_pin.clone());
        args.relay_watcher = Some(watcher.clone());
        args.relay_watcher_sha256 = Some(watcher_pin.clone());
        let pins = args.relay_pins().unwrap().unwrap();
        assert_eq!(pins.cli, (cli.as_path(), cli_pin.as_str()));
        assert_eq!(pins.watcher, (watcher.as_path(), watcher_pin.as_str()));
        assert!(validate_args(&args).is_ok());

        args.relay_watcher = Some(PathBuf::from("relay-watcher"));
        assert!(validate_args(&args).unwrap_err().contains("absolute"));
        args.relay_watcher = Some(watcher);
        args.relay_watcher_sha256 = Some("bad digest".into());
        assert!(validate_args(&args).unwrap_err().contains("SHA-256"));
    }

    #[test]
    fn generated_hook_trust_requires_both_pinned_child_dispatch_handlers() {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let hooks_path = home.join("hooks.json");
        let board = Path::new("/approved/ix-board");
        let relay = Path::new("/approved/agent-msg");
        let helper = Path::new("/approved/association");
        let launcher = Path::new("/approved/codex-role-lane");
        let program = "AIDLC_SW1500_TEST";
        let lane = "titan:swm1500-test:lead";
        let relay_hook = json!({"hooks":[{"type":"command","timeout":2,"command":"'/approved/agent-msg' hook codex"}]});
        let child_hook = json!({"matcher":"spawn_agent","hooks":[{"type":"command","timeout":8,
            "command":format!("'/approved/ix-board' lead child-hook --program {program} --lane '{lane}'")}]});
        let mut source = json!({"hooks":{
            "Stop":[{"hooks":[relay_hook["hooks"][0],{"type":"command","timeout":8,"command":format!("'/approved/ix-board' lead stop --program {program} --lane '{lane}' --enforce --require-halt --role-state code_lead")}]}],
            "SessionStart":[{"hooks":[{"type":"command","timeout":7,"command":"bash '/approved/codex-role-lane' session-start '/approved/association' '/approved/agent-msg'"}]}],
            "UserPromptSubmit":[relay_hook],"PostToolUse":[relay_hook]
        }});
        let verify = |source: &Value, declared| {
            fs::write(&hooks_path, source.to_string()).unwrap();
            verify_generated_hooks(
                home, board, helper, relay, launcher, program, lane, declared,
            )
        };
        let legacy = verify(&source, false).unwrap();
        assert!(legacy.matches_review_count("│ 5 hooks are new or changed. │"));
        assert!(verify(&source, true).is_err());

        source["hooks"]["PreToolUse"] = json!([child_hook]);
        source["hooks"]["PostToolUse"] = json!([relay_hook, child_hook]);
        let declared = verify(&source, true).unwrap();
        assert!(declared.matches_review_count("│ 7 hooks are new or changed. │"));
        assert!(!declared.matches_review_count("│ 17 hooks are new or changed. │"));
        assert!(verify(&source, false).is_err());
        source["hooks"]["PostToolUse"][1]["matcher"] = json!("read_file");
        assert!(verify(&source, true).is_err());
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2")]
    fn native_model_rejection_identifies_the_selected_model() {
        let report = "■ The 'gpt-5.2-codex' model is not supported when using Codex\n  with a ChatGPT account.";
        assert!(model_rejected(report, "gpt-5.2-codex"));
        assert!(!model_rejected(report, "gpt-6-luna"));
        assert!(!model_rejected("Codex is connecting", "gpt-6-luna"));
    }

    #[test]
    #[trace("FR-053-AC-5", "FR-053-AC-6")]
    fn disposable_profile_requires_exact_launch_and_applied_permissions() {
        let args = json!([
            "codex",
            "--no-daemon",
            "-s",
            FULL_ACCESS_MODE,
            "-a",
            NO_APPROVALS
        ]);
        assert!(verify_permission_argv(args.as_array().unwrap()).is_ok());
        let conflicting = json!([
            "codex",
            "--no-daemon",
            "-s",
            FULL_ACCESS_MODE,
            "-s",
            "workspace-write",
            "-a",
            NO_APPROVALS
        ]);
        assert!(verify_permission_argv(conflicting.as_array().unwrap()).is_err());
        let header = "{\"ordinal\":0,\"timestamp\":\"2026-12-29T20:00:00Z\",\"type\":\"session_meta\",\"payload\":{\"id\":\"native\"}}\n";
        assert_eq!(recorded_permission_profile(header, "native").unwrap(), None);
        let row = "{\"ordinal\":1,\"timestamp\":\"2026-12-29T20:00:01Z\",\"type\":\"event_msg\",\"payload\":{\"type\":\"thread_settings_applied\",\"thread_id\":\"native\",\"thread_settings\":{\"approval_policy\":\"never\",\"permission_profile\":{\"type\":\"disabled\"}}}}\n";
        assert_eq!(
            recorded_permission_profile(&format!("{header}{row}"), "native").unwrap(),
            Some(true)
        );
        assert_eq!(
            recorded_permission_profile(
                &format!("{header}{row}").replace("disabled", "managed"),
                "native"
            )
            .unwrap(),
            Some(false)
        );
    }

    #[test]
    #[trace("FR-062-AC-2", "FR-062-AC-4")]
    fn readiness_requires_a_current_blocked_declaration_and_decision_in_the_same_attempt() {
        let mut args = test_args(Path::new("/private-case"));
        args.scenario = Scenario::D2;
        let make_row = |attempt: &str, event: Value| json!({"data":{"program":args.program,"lane":args.lane,"session":"native", "child":null,"attempt":attempt,"observed_ms":43,"event":event}});
        let computed = json!({"stage":"computed","decision_point":"stop_legitimacy","facts":{"assignment":{"since_ms":42,"tickets":{(BLOCKED_TICKET):{},(RUNNABLE_TICKET):{}}}}});
        let declaration = json!({"declaration":{"state":"blocked","ticket":BLOCKED_TICKET,"blocker":OPEN_BLOCKER}});
        let mut rows = vec![
            make_row("early", computed.clone()),
            make_row("next", declaration),
        ];
        assert!(!case_blocked_attempt(&args, "native", 42, &rows));
        rows.push(make_row("next", computed));
        assert!(case_blocked_attempt(&args, "native", 42, &rows));
        assert!(!case_blocked_attempt(&args, "other", 42, &rows));
        assert!(!case_blocked_attempt(&args, "native", 43, &rows));
        rows[1]["data"]["child"] = json!("child-session");
        assert!(!case_blocked_attempt(&args, "native", 42, &rows));
    }

    #[test]
    #[trace("FR-062-AC-2", "FR-062-AC-4")]
    fn completion_belongs_to_the_turn_that_received_the_literal_prompt() {
        let prefix = concat!(
            "{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_started\",\"turn_id\":\"t\",\"root_turn_id\":\"t\"}}\n",
            "{\"type\":\"event_msg\",\"payload\":{\"type\":\"item_completed\",\"turn_id\":\"t\",\"item\":{\"type\":\"UserMessage\",\"content\":[{\"text\":\"work your scope\"}]}}}\n",
        );
        assert!(!prompt_turn_completed(prefix));
        let terminal = "{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_complete\",\"turn_id\":\"t\",\"root_turn_id\":\"t\"}}\n";
        assert!(prompt_turn_completed(&format!("{prefix}{terminal}")));
        assert!(!prompt_turn_completed(
            &format!("{prefix}{terminal}").replace("work your scope", "other prompt")
        ));
    }

    #[test]
    #[trace("FR-057-AC-20", "FR-058-AC-2")]
    fn generated_role_trust_is_limited_to_the_exact_private_clone() {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().join("private run");
        let home = root.join("lead-codex-home");
        let checkout = root.join("qualification-checkout");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir(&checkout).unwrap();
        let config = home.join("config.toml");
        let original = "cli_auth_credentials_store = \"file\"\n";
        fs::write(&config, original).unwrap();

        assert!(configure_private_checkout_trust(&home, scratch.path()).is_err());
        assert_eq!(fs::read_to_string(&config).unwrap(), original);
        configure_private_checkout_trust(&home, &checkout).unwrap();
        let configured = fs::read_to_string(&config).unwrap();
        let parsed: toml::Table = toml::from_str(&configured).unwrap();
        let projects = parsed["projects"].as_table().unwrap();
        let path = checkout.canonicalize().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(
            projects[path.to_str().unwrap()]["trust_level"].as_str(),
            Some("trusted")
        );
        assert!(parsed.get("hooks").is_none());
        assert!(configure_private_checkout_trust(&home, &checkout).is_err());
        assert_eq!(fs::read_to_string(&config).unwrap(), configured);
    }

    #[test]
    #[trace("FR-062-AC-2", "FR-062-AC-4")]
    fn disposable_blocked_cases_require_current_tracker_authority() {
        let mut view = json!({"complete":true,"issues":[
            {"identifier":BLOCKED_TICKET,"state_type":"started","blocked_by":["blocker"]},
            {"identifier":OPEN_BLOCKER,"id":"blocker","state_type":"backlog"},
            {"identifier":RUNNABLE_TICKET,"parent_id":"parent","state_name":"Specced","state_type":"unstarted","blocked_by":[],"pull_requests":[]},
            {"identifier":FIXTURE_TICKET,"id":"parent"}
        ]});
        assert!(verify_tracker_issues(Scenario::D1, &view).is_ok());
        assert!(verify_tracker_issues(Scenario::D2, &view).is_ok());
        view["issues"][2]["parent_id"] = json!("foreign");
        assert!(verify_tracker_issues(Scenario::D2, &view).is_err());
        view["issues"][1]["state_type"] = json!("completed");
        assert!(verify_tracker_issues(Scenario::D1, &view).is_err());
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn herdr_create_passes_each_relay_environment_assignment_as_a_separate_operand() {
        let env = [
            ("IX_RELAY_URL", "redis+unix:///private/socket".into()),
            ("IX_RELAY_PREFIX", "c1:fixture:".into()),
            ("IX_RELAY_CONFIG", "/private run/relay.toml".into()),
        ];
        assert_eq!(
            relay_env_args(env),
            [
                "--env",
                "IX_RELAY_URL=redis+unix:///private/socket",
                "--env",
                "IX_RELAY_PREFIX=c1:fixture:",
                "--env",
                "IX_RELAY_CONFIG=/private run/relay.toml",
            ],
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn successful_tables_do_not_turn_an_incomplete_fixture_into_proof() {
        let result = require_fixture_proof([
            Err("fixture timed out".into()),
            Ok(()),
            Ok(()),
            Err("missing native association".into()),
        ]);
        assert_eq!(
            result.unwrap_err(),
            "fixture timed out. missing native association"
        );
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn rollout_header_must_name_the_exact_lead_session() {
        let root = tempfile::tempdir().unwrap();
        let rollout = root.path().join("rollout.jsonl");
        fs::write(
            &rollout,
            "{\"type\":\"session_meta\",\"payload\":{\"id\":\"parent\",\"source\":\"cli\"}}\n",
        )
        .unwrap();
        assert!(verify_rollout_session(&rollout, "parent").is_ok());
        assert!(verify_rollout_session(&rollout, "different").is_err());
        fs::write(&rollout, "{\"type\":\"session_meta\",\"payload\":{\"id\":\"parent\",\"parent_thread_id\":\"other\"}}\n").unwrap();
        assert!(verify_rollout_session(&rollout, "parent").is_err());
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-058-AC-3")]
    fn three_table_observations_retain_unmodified_output_after_a_failure() {
        use std::os::unix::process::ExitStatusExt;

        let root = tempfile::tempdir().unwrap();
        let mut calls = 0;
        let result = observe_three_tables(root.path(), || {
            calls += 1;
            let raw_status = if calls == 2 { 1 << 8 } else { 0 };
            Ok(Output {
                status: std::process::ExitStatus::from_raw(raw_status),
                stdout: format!("literal table {calls}\n").into_bytes(),
                stderr: format!("diagnostics {calls}\n").into_bytes(),
            })
        });
        assert_eq!(calls, 3);
        assert!(result.unwrap_err().contains("table 2 exited"));
        for attempt in 1..=3 {
            assert_eq!(
                fs::read(root.path().join(format!("table-{attempt}.txt"))).unwrap(),
                format!("literal table {attempt}\n").into_bytes(),
            );
            assert_eq!(
                fs::read(root.path().join(format!("table-{attempt}.stderr"))).unwrap(),
                format!("diagnostics {attempt}\n").into_bytes(),
            );
        }
    }
}
