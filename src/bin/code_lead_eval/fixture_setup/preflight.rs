// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Admission gate for disposable code-lead measurements.

use std::{
    fmt,
    fs::{self, File},
    io,
    os::unix::{
        fs::{FileTypeExt, PermissionsExt},
        net::UnixStream,
    },
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use ix_trace_rs::implements;
use rusqlite::{
    Connection, OpenFlags,
    backup::{Backup, StepResult},
};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub(super) const APPROVED_STOCK_LAUNCHER_SHA256: &str =
    "287635b648dfb342983e2c1486bdda0abc9498225e4ba40b2719e8403f792e0d";

pub(super) struct ApprovedWaitWriter<'a> {
    pub(super) board_sha256: &'a str,
    pub(super) evidence_sha256: &'a str,
}

// Add a pair only after owner-approved native qualification of the product writer.
pub(super) const APPROVED_WAIT_WRITERS: &[ApprovedWaitWriter<'static>] = &[];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Precondition {
    ExecutablePins,
    PrivateCodexHome,
    CodexFolderTrust,
    CodexHookReview,
    PrivateHerdrSocket,
    WritableRepository,
    TrackerGate,
    BuildQueue,
    FleetEpochRoute,
}

const CHECKS: [Precondition; 9] = [
    Precondition::ExecutablePins,
    Precondition::PrivateCodexHome,
    Precondition::CodexFolderTrust,
    Precondition::CodexHookReview,
    Precondition::PrivateHerdrSocket,
    Precondition::WritableRepository,
    Precondition::TrackerGate,
    Precondition::BuildQueue,
    Precondition::FleetEpochRoute,
];

impl Precondition {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::ExecutablePins => "executable_pins",
            Self::PrivateCodexHome => "private_codex_home",
            Self::CodexFolderTrust => "codex_folder_trust",
            Self::CodexHookReview => "codex_hook_review",
            Self::PrivateHerdrSocket => "private_herdr_socket",
            Self::WritableRepository => "writable_repository",
            Self::TrackerGate => "tracker_gate",
            Self::BuildQueue => "build_queue",
            Self::FleetEpochRoute => "fleet_epoch_route",
        }
    }
}

pub(super) trait PreflightChecks {
    fn check(&mut self, check: Precondition) -> Result<(), String>;
}

#[derive(Debug)]
pub(super) struct PreflightFailure {
    pub(super) check: Precondition,
    reason: String,
}

impl fmt::Display for PreflightFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "fixture preflight {}: {}",
            self.check.name(),
            self.reason
        )
    }
}

impl std::error::Error for PreflightFailure {}

#[derive(Debug)]
pub(super) struct Verified(());

impl Verified {
    pub(super) fn checks(&self) -> impl Iterator<Item = &'static str> {
        CHECKS.into_iter().map(Precondition::name)
    }
}

#[implements("FR-057-AC-28")]
pub(super) fn verify(checks: &mut impl PreflightChecks) -> Result<Verified, PreflightFailure> {
    for check in CHECKS {
        checks
            .check(check)
            .map_err(|reason| PreflightFailure { check, reason })?;
    }
    Ok(Verified(()))
}

pub(super) fn executable_pin(path: &Path, sha256: &str) -> Result<(), String> {
    if !path.is_absolute()
        || sha256.len() != 64
        || !sha256
            .bytes()
            .all(|digit| digit.is_ascii_digit() || (b'a'..=b'f').contains(&digit))
    {
        return Err(format!(
            "{} requires an absolute path and a lowercase SHA-256 pin",
            path.display()
        ));
    }
    let mut file = File::open(path).map_err(|error| format!("open {}: {error}", path.display()))?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.permissions().mode() & 0o100 == 0 {
        return Err(format!(
            "{} is not an owner-executable regular file",
            path.display()
        ));
    }
    let mut digest = Sha256::new();
    io::copy(&mut file, &mut digest)
        .map_err(|error| format!("hash {}: {error}", path.display()))?;
    let actual = format!("{:x}", digest.finalize());
    if actual != sha256 {
        return Err(format!(
            "{} SHA-256 mismatch: expected {sha256}, observed {actual}",
            path.display()
        ));
    }
    Ok(())
}

pub(super) fn private_codex_home(root: &Path, home: &Path) -> Result<(), String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("resolve fixture root: {error}"))?;
    let canonical = home
        .canonicalize()
        .map_err(|error| format!("resolve Codex home: {error}"))?;
    let metadata =
        fs::symlink_metadata(home).map_err(|error| format!("read Codex home: {error}"))?;
    if !metadata.is_dir()
        || metadata.permissions().mode() & 0o077 != 0
        || !canonical.starts_with(&root)
        || canonical == root
    {
        return Err("Codex home must be a visible owner-private directory inside this run".into());
    }
    let config = home.join("config.toml");
    if !fs::symlink_metadata(&config).is_ok_and(|entry| entry.is_file()) {
        return Err("private Codex config is not a regular file".into());
    }
    File::open(config).map_err(|error| format!("open private Codex config: {error}"))?;
    Ok(())
}

pub(super) fn trusted_folder(config: &str, checkout: &Path) -> Result<(), String> {
    let path = checkout
        .to_str()
        .filter(|_| checkout.is_absolute())
        .ok_or("Codex trust requires the exact absolute checkout path")?;
    let config: toml::Value = config
        .parse()
        .map_err(|error| format!("decode Codex config: {error}"))?;
    if config
        .get("projects")
        .and_then(|projects| projects.get(path))
        .and_then(|project| project.get("trust_level"))
        .and_then(toml::Value::as_str)
        != Some("trusted")
    {
        return Err(format!("Codex does not trust checkout {path}"));
    }
    Ok(())
}

pub(super) fn private_herdr_socket(root: &Path, socket: &Path) -> Result<(), String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("resolve fixture root: {error}"))?;
    let endpoint = socket
        .canonicalize()
        .map_err(|error| format!("resolve Herdr socket: {error}"))?;
    if !endpoint.starts_with(root)
        || !fs::symlink_metadata(socket).is_ok_and(|entry| entry.file_type().is_socket())
    {
        return Err("Herdr endpoint must be the Unix socket inside this run".into());
    }
    UnixStream::connect(socket)
        .map_err(|error| format!("connect to private Herdr socket: {error}"))?;
    Ok(())
}

pub(super) fn private_herdr_command(
    command: &Command,
    socket: &Path,
    config: &Path,
) -> Result<(), String> {
    for (name, expected) in [("HERDR_SOCKET_PATH", socket), ("HERDR_CONFIG_PATH", config)] {
        let actual = command
            .get_envs()
            .find_map(|(key, value)| (key == name).then_some(value).flatten())
            .map(Path::new);
        if actual != Some(expected) {
            return Err(format!(
                "{} does not use the exact private {name}",
                command.get_program().to_string_lossy()
            ));
        }
    }
    Ok(())
}

pub(super) fn writable_repository(
    program: &Value,
    github: &Value,
    repo: &str,
    purpose: &str,
) -> Result<(), String> {
    let repos = program["repos"]
        .as_array()
        .ok_or("Board program has no repository list")?;
    if !matches!(repos.as_slice(), [entry] if entry["name"] == repo && entry["purpose"] == purpose)
        || purpose.trim().is_empty()
        || purpose.to_ascii_lowercase().contains("read-only")
    {
        return Err(format!(
            "Board program did not register {repo} with the approved writable purpose"
        ));
    }
    let push = github["permissions"]["push"]
        .as_bool()
        .or_else(|| github["push"].as_bool());
    if github["full_name"] != repo
        || github["private"] != true
        || github["archived"] != false
        || push != Some(true)
    {
        return Err(format!(
            "authenticated GitHub read did not verify push access to unarchived private {repo}"
        ));
    }
    Ok(())
}

pub(super) fn open_tracker(status: &Value) -> Result<(), String> {
    // Board 37d577c2 has one quota decision. Later Boards expose the decisions
    // for operator and background callers separately.
    let Some(admission) = status.get("admission") else {
        let decision = &status["decision"];
        if decision["state"] == "available" && decision["blockers"] == serde_json::json!([]) {
            return Ok(());
        }
        let reason = decision["state"].as_str().unwrap_or("unknown");
        return Err(format!("tracker admission is {reason}"));
    };
    let admission = admission
        .as_array()
        .ok_or("Board cache status has no admission decisions")?;
    for class in ["operator", "background"] {
        let mut rows = admission.iter().filter(|row| row["class"] == class);
        let row = rows
            .next()
            .filter(|_| rows.next().is_none())
            .ok_or_else(|| format!("Board cache status needs one {class} admission decision"))?;
        if row["admitted"] != true {
            let reason = row["decision"]["state"].as_str().unwrap_or("unknown");
            return Err(format!("tracker {class} admission is {reason}"));
        }
    }
    Ok(())
}

pub(super) fn private_tracker_snapshot(source: &Path, destination: &Path) -> super::Result<()> {
    let source = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    super::evidence::output_file(destination)?;
    let mut destination = Connection::open(destination)?;
    let backup = Backup::new(&source, &mut destination)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match backup.step(128)? {
            StepResult::Done => return Ok(()),
            StepResult::More => {}
            _ => thread::sleep(Duration::from_millis(25)),
        }
        if Instant::now() >= deadline {
            return Err("timed out taking a read-only tracker cache snapshot".into());
        }
    }
}

pub(super) fn open_private_tracker(status: &Value, private_cache: &Path) -> Result<(), String> {
    let actual = status["cache_path"]
        .as_str()
        .map(Path::new)
        .ok_or("Board cache status did not identify its quota ledger")?
        .canonicalize()
        .map_err(|error| format!("resolve observed tracker quota ledger: {error}"))?;
    let expected = private_cache
        .canonicalize()
        .map_err(|error| format!("resolve private tracker cache: {error}"))?;
    if actual != expected {
        return Err(format!(
            "Board used {} instead of the run's private tracker cache {}",
            actual.display(),
            expected.display()
        ));
    }
    open_tracker(status)
}

pub(super) fn fleet_epoch_route(
    document: &Value,
    program: &str,
    coordinator: &str,
    lane: &str,
    assign_help: &str,
    receipt_help: &str,
) -> Result<(), String> {
    let lanes = document["lanes"]
        .as_array()
        .ok_or("private Board program has no lane roster")?;
    if document["program"] != program
        || document["coordinator"] != coordinator
        || coordinator == lane
        || !matches!(lanes.as_slice(), [entry] if entry["address"] == lane)
    {
        return Err(
            "Board program does not bind the exact private Fleet coordinator and lane".into(),
        );
    }
    if !assign_help.contains("ix-board fleet assign")
        || !assign_help.contains("--program <PROGRAM>")
        || !receipt_help.contains("agent-msg fleet-receipt")
        || ![
            "--recipient <RECIPIENT>",
            "--original <ORIGINAL>",
            "--attempt <ATTEMPT>",
        ]
        .into_iter()
        .all(|argument| receipt_help.contains(argument))
    {
        return Err(
            "pinned executables do not expose the protected Fleet assignment and receipt route"
                .into(),
        );
    }
    Ok(())
}

pub(super) fn reachable_build_queue(status: &Value) -> Result<(), String> {
    if let Some(reason) = status["source_error"].as_str() {
        return Err(reason.into());
    }
    if !status.get("source_error").is_some_and(Value::is_null)
        || status["store"]["available"] != true
        || !status["capacity_units"]
            .as_u64()
            .is_some_and(|units| units >= 4)
    {
        return Err(
            "ix-build did not report a reachable state with capacity for a four-unit fixture"
                .into(),
        );
    }
    if !status.get("queue_hold").is_some_and(Value::is_null) {
        return Err("ix-build admission is held".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
