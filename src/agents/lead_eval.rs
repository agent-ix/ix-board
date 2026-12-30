// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::Read,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
    process::Command,
    time::Duration,
};

use ix_trace_rs::implements;
use relay_work_wire::Binding;
use serde_json::Value;

use super::{
    Probe, RoleHomeScope,
    codex_recipient::CodexProcess,
    collect::{evaluation_interval, evaluation_rollouts},
};
use crate::lead::eval_sources::BoardRead;

pub(crate) fn role_files(
    binding: &Binding,
) -> Result<(PathBuf, PathBuf, PathBuf, Vec<PathBuf>), String> {
    let (process, owner_home, home, socket) = configured_role(binding)?;
    let role =
        RoleHomeScope::verified_environment(home.clone(), socket.clone(), binding.address.clone());
    let (parent, children) = evaluation_rollouts(&owner_home, &role, &binding.session, true)?;
    if !process.still_current() {
        return Err("verified Codex process changed during rollout discovery".into());
    }
    Ok((home, socket, parent, children))
}

/// Resolve only the verified native parent rollout for a hook that must not scan child trees.
pub(crate) fn parent_files(binding: &Binding) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    let (process, owner_home, home, socket) = configured_role(binding)?;
    let role =
        RoleHomeScope::verified_environment(home.clone(), socket.clone(), binding.address.clone());
    let (parent, _) = evaluation_rollouts(&owner_home, &role, &binding.session, false)?;
    if !process.still_current() {
        return Err("verified Codex process changed during parent rollout discovery".into());
    }
    Ok((home, socket, parent))
}

pub(crate) fn native_interval(binding: &Binding) -> Result<Probe, String> {
    let (process, owner_home, home, socket) = configured_role(binding)?;
    let role = RoleHomeScope::verified_environment(home, socket, binding.address.clone());
    let (parent, _) = evaluation_rollouts(&owner_home, &role, &binding.session, false)?;
    let probe = evaluation_interval(&parent, &binding.session)?;
    if !process.still_current() {
        return Err("verified Codex process changed during native interval collection".into());
    }
    Ok(probe)
}

/// Check the attached thread reported by the exact live role's Herdr server.
#[implements("FR-058-AC-5")]
pub(crate) fn verify_resume_attachment(
    program: Option<&str>,
    binding: &Binding,
) -> Result<(), &'static str> {
    let (process, _, home, socket) =
        configured_role(binding).map_err(|_| "replacement Codex role unavailable")?;
    if !herdr_has_resume_thread(binding, &socket)? {
        let configured_program = verify_declared_resume_role(binding, &home, &socket)?;
        if program.is_some_and(|program| program != configured_program) {
            return Err("replacement Codex role is outside the requested program");
        }
        let recipient = crate::lead::codex_wake::work_binding(binding)
            .ok_or("invalid retained Codex resume binding")?;
        let proof = relay_core::codex_resume::verify(&relay_core::codex_resume::ResumeSite {
            machine: &recipient.machine,
            lane: &recipient.address,
            pane: &recipient.pane,
            socket: &socket,
            process_id: recipient.process_id,
        })
        .map_err(|_| "protected Codex resume evidence unavailable")?
        .ok_or("protected Codex resume completion unavailable")?;
        if !resume_proof_matches(&proof, &recipient, &home, &configured_program) {
            return Err("protected Codex resume completion does not match the current role");
        }
    }
    process
        .still_current()
        .then_some(())
        .ok_or("replacement Codex process changed during native attachment verification")
}

fn resume_proof_matches(
    proof: &relay_core::codex_resume::VerifiedResume,
    recipient: &relay_core::work::WorkBinding,
    home: &Path,
    program: &str,
) -> bool {
    proof.session == recipient.session && proof.home == home && proof.program == program
}

fn herdr_has_resume_thread(binding: &Binding, socket: &Path) -> Result<bool, &'static str> {
    let raw = super::run_with_output_limit(
        Command::new("herdr")
            .env("HERDR_SOCKET_PATH", socket)
            .args(["agent", "list"]),
        None,
        Duration::from_millis(500),
        1024 * 1024,
    )
    .map_err(|_| "replacement Herdr attachment unavailable")?;
    let agents =
        super::parse_agents(&raw).map_err(|_| "replacement Herdr attachment unavailable")?;
    resume_thread_report(binding, &agents)
}

fn resume_thread_report(
    binding: &Binding,
    agents: &[super::HerdrAgent],
) -> Result<bool, &'static str> {
    let mut matching = agents.iter().filter(|agent| {
        agent.pane_id == binding.pane || agent.session_id() == Some(binding.session.as_str())
    });
    let agent = matching
        .next()
        .ok_or("replacement Codex pane is absent from Herdr")?;
    if agent.pane_id != binding.pane
        || agent.agent != "codex"
        || agent.has_non_native_session_report()
        || matching.next().is_some()
        || agent
            .session_id()
            .is_some_and(|reported| reported != binding.session)
    {
        return Err("replacement Codex thread is not uniquely attached to the verified Herdr pane");
    }
    Ok(agent.session_id().is_some())
}

#[implements("FR-058-AC-5")]
pub(crate) fn verify_declared_wake_caller(binding: &Binding) -> Result<(), &'static str> {
    let (process, _, home, socket) =
        configured_role(binding).map_err(|_| "declared build readback role unavailable")?;
    let start = process
        .start_ticks()
        .ok_or("declared readback process generation unavailable")?;
    let native_thread = std::env::var_os("CODEX_THREAD_ID");
    if native_thread.as_deref() != Some(OsStr::new(&binding.session))
        || !callback_context_matches(binding, &home, &socket, |name| std::env::var_os(name))
        || !process.owns_callback(start)
    {
        return Err("declared build readback did not originate inside the exact Codex process");
    }
    Ok(())
}

fn verify_declared_resume_role(
    binding: &Binding,
    home: &Path,
    socket: &Path,
) -> Result<String, &'static str> {
    let role = read_role_json(&home.join(".codex-role-lane.json"), 4096)
        .map_err(|_| "replacement Codex role manifest unavailable")?;
    let program = role["program"]
        .as_str()
        .filter(|program| relay_core::program::is_program_name(program))
        .ok_or("replacement Codex role program unavailable")?;
    role_child_dispatch(&role, program, &binding.address, socket)?
        .then(|| program.to_owned())
        .ok_or("replacement Codex role has no declared resume authority")
}

#[implements("FR-058-AC-5")]
pub(crate) fn prepare_resume(
    recipient: &relay_core::work::WorkBinding,
    probe: &str,
) -> Result<String, String> {
    let binding = crate::lead::resume::native_binding(recipient);
    let (process, owner_home, home, socket) = configured_role(&binding)?;
    let program = verify_declared_resume_role(&binding, &home, &socket)?;
    if herdr_has_resume_thread(&binding, &socket)? {
        return Err("Codex already has a native Herdr session report".into());
    }
    let (rollout_home, rollout_socket, rollout) = parent_files(&binding)?;
    if rollout_home != home || rollout_socket != socket || !process.still_current() {
        return Err("replacement Codex process changed during resume preparation".into());
    }
    let hooks = read_role_json(&home.join("hooks.json"), 64 * 1024)?;
    let pin = board_pin(&hooks, &program, &binding.address)?;
    let (board, expected) = executable_identity(pin, &owner_home)?;
    let running = std::env::current_exe().map_err(|error| error.to_string())?;
    if executable_identity(&running, &owner_home)?.1 != expected {
        return Err("resume preparation requires the Board executable pinned in the role".into());
    }
    relay_core::codex_resume::prepare(recipient, &socket, &rollout, &board, probe)
        .map_err(|error| error.to_string())
}

fn configured_role(binding: &Binding) -> Result<(CodexProcess, PathBuf, PathBuf, PathBuf), String> {
    optional_configured_role(binding)?
        .ok_or_else(|| "verified Codex process has no configured role home".into())
}

fn optional_configured_role(
    binding: &Binding,
) -> Result<Option<(CodexProcess, PathBuf, PathBuf, PathBuf)>, String> {
    if binding.kind != "codex"
        || !relay_core::machine_name()
            .is_ok_and(|machine| machine.as_str().eq_ignore_ascii_case(&binding.machine))
    {
        return Err("native role files require the matching local Codex/Herdr host".into());
    }
    let process = CodexProcess::open(binding).ok_or("verified Codex process disappeared")?;
    let Some(environment) = process.role_environment(&binding.pane)? else {
        return process
            .still_current()
            .then_some(None)
            .ok_or_else(|| "verified Codex process changed during role inspection".into());
    };
    let home = PathBuf::from(environment.home);
    let socket = PathBuf::from(environment.socket);
    let owner_home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("home is unavailable")?;
    let role =
        RoleHomeScope::verified_environment(home.clone(), socket.clone(), binding.address.clone());
    if !RoleHomeScope::matches_home(&owner_home, &role) {
        return Err("native Codex process does not have the exact verified lane role home".into());
    }
    Ok(Some((process, owner_home, home, socket)))
}

pub(crate) fn read_deployed_board(
    program: &str,
    binding: &Binding,
    read: BoardRead<'_>,
) -> Result<Value, String> {
    let (process, owner_home, home, socket) = configured_role(binding)?;
    let role = read_role_json(&home.join(".codex-role-lane.json"), 4096)?;
    if role["program"] != program
        || role["lane"] != binding.address
        || role["role"] != "code_lead"
        || role["socket"].as_str().map(Path::new) != Some(socket.as_path())
        || !role["hooks"]
            .as_array()
            .is_some_and(|hooks| hooks.iter().any(|hook| hook == "board_stop"))
    {
        return Err(
            "deployed role manifest does not bind the requested program, lane and code-lead Stop"
                .into(),
        );
    }
    let hooks = read_role_json(&home.join("hooks.json"), 64 * 1024)?;
    let configured = board_pin(&hooks, program, &binding.address)?;
    let (path, identity) = executable_identity(configured, &owner_home)?;
    let cache = match read {
        BoardRead::Check | BoardRead::Issues(_) | BoardRead::ProgramScope => {
            let configured_cache = process.board_cache(&owner_home)?;
            let (path, identity) = cache_identity(&configured_cache)?;
            Some((configured_cache, path, identity))
        }
        BoardRead::Events | BoardRead::LaneScope | BoardRead::Program => None,
    };
    let check = matches!(read, BoardRead::Check);
    let mut command = Command::new(&path);
    command
        .env("HERDR_SOCKET_PATH", &socket)
        .env_remove("IX_BOARD_CACHE_PATH");
    if let Some((_, path, _)) = &cache {
        command.env("IX_BOARD_CACHE_PATH", path);
    }
    match read {
        BoardRead::Check => command.args([
            "lead",
            "check",
            "--program",
            program,
            "--lane",
            &binding.address,
            "--json",
        ]),
        BoardRead::Events => command.args([
            "lead",
            "events",
            "--program",
            program,
            "--lane",
            &binding.address,
            "--limit",
            "100",
            "--json",
        ]),
        BoardRead::Issues(tickets)
            if !tickets.is_empty()
                && tickets
                    .iter()
                    .all(|ticket| crate::work_scope::is_ticket_identifier(ticket)) =>
        {
            command.args(["issues", "--json"]).args(tickets)
        }
        BoardRead::Issues(_) => return Err("tracker read needs verified ticket identifiers".into()),
        BoardRead::LaneScope => {
            command.args(["scope", "show", "--lane", &binding.address, "--json"])
        }
        BoardRead::Program => command.args(["program", "show", program, "--json"]),
        BoardRead::ProgramScope => {
            command.args(["scope", "expand", "--program", program, "--json"])
        }
    };
    let (stdout, exit) = super::probe::run_with_output_status(
        &mut command,
        None,
        Duration::from_secs(13),
        1024 * 1024,
        |code| code.success() || (check && code.code() == Some(1)),
    )
    .map_err(|error| match error {
        super::AgentsError::Timeout { .. } => "deployed Board lane check exceeded its deadline",
        super::AgentsError::OutputLimitExceeded { .. } => {
            "deployed Board lane check exceeded its output bound"
        }
        _ => "deployed Board lane check could not be executed",
    })?;
    let report: Value = serde_json::from_str(&stdout)
        .map_err(|_| "deployed Board did not return a valid JSON lane report")?;
    if !exit.success() && report["status"] != "UNKNOWN" {
        return Err(
            "deployed Board returned an unsuccessful exit without an UNKNOWN judgment".into(),
        );
    }
    if !process.still_current() || executable_identity(configured, &owner_home)? != (path, identity)
    {
        return Err(
            "verified role process or deployed Board pin changed during the lane check".into(),
        );
    }
    if let Some((configured, path, identity)) = cache
        && cache_identity(&configured)? != (path, identity)
    {
        return Err("verified role tracker cache changed during the lane read".into());
    }
    Ok(report)
}

/// Verify the explicit child-dispatch capability on the native process's own
/// generated role manifest. The caller's environment is never consulted.
pub(crate) fn child_dispatch_granted(program: &str, binding: &Binding) -> Result<(), String> {
    if child_dispatch_enabled(program, binding)? {
        return Ok(());
    }
    Err(
        "native role manifest does not grant declared child dispatch for this program and lane"
            .into(),
    )
}

/// The held Codex incarnation behind an authenticated stock hook callback.
pub(crate) struct NativeChildHookCaller {
    process: CodexProcess,
    start_ticks: u64,
}

impl NativeChildHookCaller {
    pub(crate) fn working_directory(&self) -> Result<PathBuf, &'static str> {
        self.check_current()?;
        let directory = self
            .process
            .working_directory()
            .ok_or("native Codex working directory is unavailable")?;
        self.check_current()?;
        Ok(directory)
    }

    pub(crate) fn generation(&self) -> u64 {
        self.start_ticks
    }

    pub(crate) fn check_current(&self) -> Result<(), &'static str> {
        self.process
            .owns_callback(self.start_ticks)
            .then_some(())
            .ok_or("native child callback lacks the current Codex parent process ancestry")
    }
}

/// Authenticate a stock callback without relying on a model shell's thread environment.
#[implements("FR-057-AC-24")]
pub(crate) fn child_hook_caller(
    program: &str,
    binding: &Binding,
) -> Result<NativeChildHookCaller, &'static str> {
    let (caller, role, socket) = managed_hook_caller(binding)?;
    if !role_child_dispatch(&role, program, &binding.address, &socket)? {
        return Err("declared child dispatch is not granted by the exact native role manifest");
    }
    caller.check_current()?;
    Ok(caller)
}

#[cfg(target_os = "linux")]
#[implements("FR-057-AC-25")]
pub(crate) fn lead_stop_caller(
    program: &str,
    binding: &Binding,
) -> Result<(NativeChildHookCaller, bool), &'static str> {
    let (caller, role, socket) = managed_hook_caller(binding)?;
    if role["role"] != "code_lead" {
        return Err("native Stop does not belong to a configured code lead");
    }
    let child_dispatch = role_child_dispatch(&role, program, &binding.address, &socket)?;
    caller.check_current()?;
    Ok((caller, child_dispatch))
}

fn managed_hook_caller(
    binding: &Binding,
) -> Result<(NativeChildHookCaller, Value, PathBuf), &'static str> {
    let (process, _, home, socket) = configured_role(binding)
        .map_err(|_| "native callback lacks the verified local Codex role process")?;
    let start_ticks = process
        .start_ticks()
        .ok_or("native Codex parent generation is unavailable")?;
    let caller = NativeChildHookCaller {
        process,
        start_ticks,
    };
    caller.check_current()?;
    if !callback_context_matches(binding, &home, &socket, |name| std::env::var_os(name)) {
        return Err("native callback context does not match the verified parent role");
    }
    let role = read_role_json(&home.join(".codex-role-lane.json"), 4096)
        .map_err(|_| "native callback role configuration is unavailable")?;
    Ok((caller, role, socket))
}

fn callback_context_matches(
    binding: &Binding,
    home: &Path,
    socket: &Path,
    mut value: impl FnMut(&str) -> Option<OsString>,
) -> bool {
    value("HERDR_PANE_ID").as_deref() == Some(OsStr::new(&binding.pane))
        && value("CODEX_HOME").as_deref() == Some(home.as_os_str())
        && value("HERDR_SOCKET_PATH").as_deref() == Some(socket.as_os_str())
        && value("CODEX_THREAD_ID").is_none_or(|thread| thread == binding.session.as_str())
}

/// Read whether the exact native lane opted in. A failed verification is not a legacy role.
pub(crate) fn child_dispatch_enabled(program: &str, binding: &Binding) -> Result<bool, String> {
    if binding.kind != "codex" {
        return Ok(false);
    }
    // A qualified runtime needs host-local authority for the declared mode.
    if !cfg!(feature = "declared-lead-policy")
        && relay_core::machine_name()
            .is_ok_and(|machine| !machine.as_str().eq_ignore_ascii_case(&binding.machine))
    {
        return Ok(false);
    }
    let Some((process, _owner_home, home, socket)) = optional_configured_role(binding)? else {
        return Ok(false);
    };
    let role = read_role_json(&home.join(".codex-role-lane.json"), 4096)?;
    let declared = role_child_dispatch(&role, program, &binding.address, &socket)?;
    if !process.still_current() {
        return Err("verified Codex process changed during child-dispatch authorization".into());
    }
    Ok(declared)
}

fn role_child_dispatch(
    role: &Value,
    program: &str,
    lane: &str,
    socket: &Path,
) -> Result<bool, &'static str> {
    if role["program"] != program
        || role["lane"] != lane
        || role["socket"].as_str().map(Path::new) != Some(socket)
    {
        return Err("generated role configuration does not match the native assignment");
    }
    let role_name = role["role"].as_str();
    if !matches!(role_name, Some("code_lead" | "coder" | "reviewer")) {
        return Err("native role identity is unavailable");
    }
    let entries = role["hooks"]
        .as_array()
        .ok_or("native role hook grants are unavailable")?;
    let mut hooks = std::collections::BTreeSet::new();
    for entry in entries {
        let hook = entry.as_str().ok_or("native role hook grant is invalid")?;
        if !matches!(
            hook,
            "board_stop" | "herdr_session" | "relay" | "child_dispatch"
        ) {
            return Err("native role hook grant is invalid");
        }
        if !hooks.insert(hook) {
            return Err("native role hook grants are ambiguous");
        }
    }
    if !hooks.contains("board_stop")
        || (hooks.contains("child_dispatch") && role_name != Some("code_lead"))
    {
        return Err("native role hook grants conflict with the configured role");
    }
    Ok(hooks.contains("child_dispatch"))
}

fn cache_identity(configured: &Path) -> Result<(PathBuf, (u64, u64)), String> {
    let path = configured
        .canonicalize()
        .map_err(|_| "verified role tracker cache cannot be resolved")?;
    let metadata = fs::metadata(&path).map_err(|_| "verified role tracker cache is unavailable")?;
    if !metadata.is_file()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o022 != 0
    {
        return Err("verified role tracker cache is not an owner-controlled file".into());
    }
    Ok((path, (metadata.dev(), metadata.ino())))
}

fn read_role_json(path: &Path, limit: u64) -> Result<Value, String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|_| "generated role configuration is unavailable")?;
    if !metadata.is_file()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o077 != 0
        || metadata.len() > limit
    {
        return Err("generated role configuration is not a protected bounded file".into());
    }
    let file = File::open(path).map_err(|_| "generated role configuration could not be opened")?;
    let opened = file
        .metadata()
        .map_err(|_| "generated role configuration identity is unavailable")?;
    if (opened.dev(), opened.ino()) != (metadata.dev(), metadata.ino()) {
        return Err("generated role configuration changed during collection".into());
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "generated role configuration could not be read")?;
    if bytes.len() as u64 > limit {
        return Err("generated role configuration exceeds its collection bound".into());
    }
    serde_json::from_slice(&bytes)
        .map_err(|_| "generated role configuration is not valid JSON".into())
}

fn board_pin<'a>(hooks: &'a Value, program: &str, lane: &str) -> Result<&'a Path, &'static str> {
    let suffix = format!(
        " lead stop --program {program} --lane '{lane}' --enforce --require-halt --role-state code_lead"
    );
    let mut pins = hooks["hooks"]["Stop"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|group| group["hooks"].as_array().into_iter().flatten())
        .filter(|handler| handler["type"] == "command")
        .filter_map(|handler| {
            let path = handler["command"]
                .as_str()?
                .strip_suffix(&suffix)?
                .strip_prefix('\'')?
                .strip_suffix('\'')?;
            let candidate = Path::new(path);
            (candidate.is_absolute()
                && !path.contains('\'')
                && !path.chars().any(char::is_control)
                && !candidate
                    .components()
                    .any(|part| part == Component::ParentDir))
            .then_some(candidate)
        });
    let path = pins
        .next()
        .ok_or("generated role home does not identify an exact code-lead Board Stop pin")?;
    if pins.next().is_some() {
        return Err("generated role home has competing exact code-lead Board Stop pins");
    }
    Ok(path)
}

fn executable_identity(
    configured: &Path,
    owner_home: &Path,
) -> Result<(PathBuf, (u64, u64)), String> {
    let path = configured
        .canonicalize()
        .map_err(|_| "deployed Board pin cannot be resolved")?;
    let metadata = fs::metadata(&path).map_err(|_| "deployed Board executable is unavailable")?;
    let board_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name == "ix-board"
                || name.strip_prefix("ix-board-").is_some_and(|suffix| {
                    !suffix.is_empty()
                        && suffix
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                })
        });
    if !board_name
        || !path.starts_with(owner_home)
        || !metadata.is_file()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o022 != 0
        || metadata.mode() & 0o100 == 0
    {
        return Err("deployed Board pin is outside the verified owner executables".into());
    }
    Ok((path, (metadata.dev(), metadata.ino())))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::role_child_dispatch;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-058-AC-5")]
    fn only_a_unique_codex_pane_with_a_missing_report_may_consult_resume_proof() {
        let binding = relay_work_wire::Binding {
            machine: "titan".into(),
            pane: "w1:p1".into(),
            session: "thread".into(),
            process_id: 123,
            kind: "codex".into(),
            address: "titan:dev:lead".into(),
        };
        let classify = |agents: serde_json::Value| {
            let agents = super::super::parse_agents(
                &serde_json::json!({"result":{"agents":agents}}).to_string(),
            )
            .unwrap();
            super::resume_thread_report(&binding, &agents)
        };
        let row = |pane: &str, session: Option<&str>| {
            serde_json::json!({
                "pane_id":pane,"agent":"codex","agent_status":"idle",
                "agent_session":session.map(|value| serde_json::json!({"value":value}))
            })
        };
        assert_eq!(
            classify(serde_json::json!([row("w1:p1", Some("thread"))])),
            Ok(true)
        );
        assert_eq!(classify(serde_json::json!([row("w1:p1", None)])), Ok(false));
        assert!(classify(serde_json::json!([row("w1:p1", Some("other"))])).is_err());
        let mut labelled = row("w1:p1", Some("thread"));
        labelled["agent_session"]["kind"] = serde_json::json!("label");
        assert!(classify(serde_json::json!([labelled])).is_err());
        assert!(
            classify(serde_json::json!([
                row("w1:p1", None),
                row("w1:p2", Some("thread"))
            ]))
            .is_err()
        );
    }

    #[test]
    #[trace("FR-058-AC-5")]
    fn protected_resume_requires_the_exact_configured_program() {
        let binding = relay_core::work::WorkBinding {
            machine: "titan".parse().unwrap(),
            pane: "w1:p1".parse().unwrap(),
            session: "thread".parse().unwrap(),
            process_id: 123,
            kind: "codex".into(),
            address: "titan:dev:lead".into(),
        };
        let home = Path::new("/roles/lead");
        let proof = relay_core::codex_resume::VerifiedResume {
            session: binding.session.clone(),
            home: home.into(),
            program: "AIDLC".into(),
            turn_id: "native-turn".into(),
        };
        assert!(super::resume_proof_matches(&proof, &binding, home, "AIDLC"));
        assert!(!super::resume_proof_matches(&proof, &binding, home, "DEV"));
    }

    #[test]
    #[trace("FR-057-AC-24")]
    fn stock_native_callback_context_allows_missing_shell_thread_and_requires_exact_binding() {
        use std::collections::BTreeMap;

        let binding = relay_work_wire::Binding {
            machine: "titan".into(),
            pane: "w1:p1".into(),
            session: "current-thread".into(),
            process_id: 123,
            kind: "codex".into(),
            address: "titan:dev:lead".into(),
        };
        let home = Path::new("/roles/lead");
        let socket = Path::new("/run/herdr.sock");
        let mut environment = BTreeMap::from([
            ("HERDR_PANE_ID", "w1:p1"),
            ("CODEX_HOME", "/roles/lead"),
            ("HERDR_SOCKET_PATH", "/run/herdr.sock"),
        ]);
        let matches = |environment: &BTreeMap<&str, &str>| {
            super::callback_context_matches(&binding, home, socket, |name| {
                environment.get(name).map(|value| (*value).into())
            })
        };
        assert!(matches(&environment));
        environment.insert("CODEX_THREAD_ID", "foreign-thread");
        assert!(!matches(&environment));
        environment.remove("CODEX_THREAD_ID");
        environment.insert("HERDR_PANE_ID", "w1:p2");
        assert!(!matches(&environment));
    }

    #[test]
    #[trace("FR-057-AC-22")]
    fn child_dispatch_requires_exact_code_lead_program_lane_socket_and_grants() {
        let role = serde_json::json!({
            "program":"AIDLC",
            "lane":"titan:dev:lead",
            "role":"code_lead",
            "socket":"/run/herdr.sock",
            "hooks":["board_stop", "child_dispatch"]
        });

        assert_eq!(
            role_child_dispatch(
                &role,
                "AIDLC",
                "titan:dev:lead",
                Path::new("/run/herdr.sock")
            ),
            Ok(true)
        );
        assert!(
            role_child_dispatch(
                &role,
                "OTHER",
                "titan:dev:lead",
                Path::new("/run/herdr.sock")
            )
            .is_err()
        );
        assert!(
            role_child_dispatch(
                &role,
                "AIDLC",
                "titan:dev:other",
                Path::new("/run/herdr.sock")
            )
            .is_err()
        );
        let mut missing_grant = role.clone();
        missing_grant["hooks"] = serde_json::json!(["board_stop"]);
        assert_eq!(
            role_child_dispatch(
                &missing_grant,
                "AIDLC",
                "titan:dev:lead",
                Path::new("/run/herdr.sock")
            ),
            Ok(false)
        );
        missing_grant["hooks"] = serde_json::Value::Null;
        assert!(
            role_child_dispatch(
                &missing_grant,
                "AIDLC",
                "titan:dev:lead",
                Path::new("/run/herdr.sock")
            )
            .is_err()
        );
        let mut wrong_role = role.clone();
        wrong_role["role"] = serde_json::json!("coder");
        assert!(
            role_child_dispatch(
                &wrong_role,
                "AIDLC",
                "titan:dev:lead",
                Path::new("/run/herdr.sock")
            )
            .is_err()
        );
    }
}
