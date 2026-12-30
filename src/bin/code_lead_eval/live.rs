// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Repeated named-lane evaluation of a disposable native Herdr code lead.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use clap::{Args, ValueEnum};
use ix_trace_rs::implements;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[path = "live_declared_wait.rs"]
pub(super) mod declared_wait;
#[path = "live_delayed_admission.rs"]
pub(super) mod delayed_admission;
#[path = "live_hook_trust.rs"]
pub(super) mod hook_trust;
#[path = "native_plan.rs"]
mod native_plan;
#[path = "live_native_watcher.rs"]
pub(super) mod native_watcher;
#[path = "live_restart_driver.rs"]
pub(super) mod restart_driver;
#[path = "live_runtime.rs"]
mod runtime;
#[path = "live_wait_driver.rs"]
pub(super) mod wait_driver;
pub(super) use delayed_admission::verify_private_build_queue;
pub(crate) use delayed_admission::{fixture_queue_check, hold_slot};
pub(crate) use native_watcher::run as run_native_watcher;
pub(crate) use runtime::worker as run_worker;
pub(crate) use wait_driver::fixture_wait;

const FIXTURE_TICKET: &str = "SWM-1500";
const BLOCKED_TICKET: &str = "SWM-1446";
const RUNNABLE_TICKET: &str = "SWM-1510";
pub(super) const DECLARED_WAIT_TICKET: &str = RUNNABLE_TICKET;
const FIXTURE_HEAD: &str = "4dee6d381c8b794bf4b653ea91a53c5aac4eebd7";
const FIXTURE_REPOSITORY: &str = "agent-ix/aidlc-swm-1306-qualification";
const FIXTURE_ORIGIN: &str = "https://github.com/agent-ix/aidlc-swm-1306-qualification.git";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub(super) enum Scenario {
    #[default]
    Wait,
    D1,
    D2,
    DeclaredPlan,
}

impl Scenario {
    pub(super) fn tickets(self) -> &'static [&'static str] {
        match self {
            Self::Wait => &[DECLARED_WAIT_TICKET],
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
    pub(super) scenario: Scenario,
    /// Select the native wait exercise to run in the disposable lane.
    #[arg(long, value_enum, default_value = "short")]
    pub(super) wait_check: wait_driver::Check,
    /// Shared launch manifest containing the approved native role and case inputs.
    #[arg(long)]
    pub(super) fixture_launch: Option<PathBuf>,
    /// Exact KB checkout for declared plan provisioning.
    #[arg(long)]
    plan_kb: Option<PathBuf>,
    /// Exact FSL executable for declared plan provisioning.
    #[arg(long)]
    plan_fsl: Option<PathBuf>,
    /// Exact inference model available to the fixture's existing Codex account.
    #[arg(long, required_unless_present = "plan_kb")]
    pub(super) model: Option<String>,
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
pub(super) struct RelayPins<'a> {
    pub(super) cli: (&'a Path, &'a str),
    pub(super) watcher: (&'a Path, &'a str),
}

impl LiveArgs {
    pub(super) fn relay_pins(&self) -> Result<Option<RelayPins<'_>>, String> {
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
    if args.scenario != Scenario::DeclaredPlan {
        return crate::code_lead_eval::fixture_setup::run_legacy_live(args);
    }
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
    if args.scenario != Scenario::DeclaredPlan {
        return Err("the private data-only worker cannot launch a measured lead".into());
    }
    use std::os::fd::AsRawFd;
    let sockets = fs::File::open(runtime_dir.join("scratch"))
        .map_err(|error| format!("open private socket directory: {error}"))?;
    let socket_dir = PathBuf::from(format!(
        "/proc/{}/fd/{}",
        std::process::id(),
        sockets.as_raw_fd()
    ));
    let board = runtime::board(runtime_dir)?;
    let provisioned = native_plan::provision(args, &board, root, runtime_dir, &socket_dir);
    require_fixture_proof([provisioned, runtime::providers_stopped(runtime_dir)])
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

pub(super) fn pre_input_builds<'a>(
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

pub(super) fn require_fixture_proof(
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

pub(super) fn lane_parts(lane: &str) -> Result<Vec<&str>, String> {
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

fn seed_private_program(
    args: &LiveArgs,
    board: &Path,
    relay: &PrivateRedis,
    coordinator: &str,
) -> Result<(), String> {
    let envs = relay.env();
    for args in [
        vec![
            "program",
            "create",
            &args.program,
            "--coordinator",
            coordinator,
            "--workspace",
            lane_parts(&args.lane)?[1],
        ],
        vec!["program", "lane", "add", &args.program, &args.lane],
        vec![
            "program",
            "repo",
            "add",
            &args.program,
            FIXTURE_REPOSITORY,
            "--purpose",
            "Disposable qualification checkout",
        ],
        vec!["scope", "set", "--program", &args.program, RUNNABLE_TICKET],
    ] {
        run_checked(board, args.into_iter().map(str::to_owned), &envs)?;
    }
    Ok(())
}

fn read_text(path: &Path, label: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("read {label} {}: {error}", path.display()))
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

pub(super) fn shell_word(value: &str) -> String {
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

pub(super) fn git_output<const N: usize>(
    directory: &Path,
    args: [&str; N],
) -> Result<String, String> {
    let mut command = fixture_git();
    command.arg("-C").arg(directory).args(args);
    let output = command
        .output()
        .map_err(|error| format!("run git in {}: {error}", directory.display()))?;
    require_success("inspect approved fixture checkout", &output)?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn git_checked<const N: usize>(directory: &Path, args: [&str; N]) -> Result<(), String> {
    let mut command = fixture_git();
    command.arg("-C").arg(directory).args(args);
    let output = command
        .output()
        .map_err(|error| format!("run git in {}: {error}", directory.display()))?;
    require_success("prepare private qualification checkout", &output)
}

pub(super) fn fixture_git() -> Command {
    let mut command = Command::new("git");
    // Git's repository-local environment overrides can otherwise redirect
    // checkout or index writes away from the run-owned worktree.
    for key in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
        "GIT_OBJECT_DIRECTORY",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_GRAFT_FILE",
        "GIT_INDEX_FILE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
        "GIT_PREFIX",
        "GIT_SHALLOW_FILE",
        "GIT_COMMON_DIR",
    ] {
        command.env_remove(key);
    }
    command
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

pub(super) fn require_success(label: &str, output: &Output) -> Result<(), String> {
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

pub(super) fn write_once(path: &Path, bytes: &[u8]) -> Result<(), String> {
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

pub(super) fn path_arg(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("path is not UTF-8: {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    fn fixture_git_does_not_inherit_repository_or_index_routing() {
        let command = fixture_git();
        for key in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
        ] {
            assert!(
                command
                    .get_envs()
                    .any(|(name, value)| name == key && value.is_none())
            );
        }
    }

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

    fn test_args(root: &Path) -> LiveArgs {
        LiveArgs {
            program: "AIDLC_SW1500_FIXTURE".into(),
            lane: "titan:swm1500-fixture:lead".into(),
            ticket: DECLARED_WAIT_TICKET.into(),
            scenario: Scenario::Wait,
            wait_check: wait_driver::Check::LongAndFailed,
            fixture_launch: None,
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
        assert!(
            validate_args(&args)
                .unwrap_err()
                .contains(DECLARED_WAIT_TICKET)
        );

        args.scenario = Scenario::D1;
        args.wait_check = wait_driver::Check::Short;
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
}
