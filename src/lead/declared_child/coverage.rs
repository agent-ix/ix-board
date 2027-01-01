// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Native role and SessionStart evidence for protected child coverage.

use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use relay_work_wire::{Binding, Snapshot};
use serde::Deserialize;

use super::{NativeChildHookCaller, digest, read_parent_records, store, verify_role_manifest};

const SPAWN: &str = "spawn_agent";
const CLOSE: &str = "multi_agent_v1close_agent";
const RESUME: &str = "multi_agent_v1resume_agent";
const INPUT: &str = "multi_agent_v1send_input";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StartSource {
    Startup,
    Resume,
}

#[derive(Debug, Deserialize)]
struct Start {
    session_id: String,
    transcript_path: PathBuf,
    source: StartSource,
}

pub(super) struct Role {
    pub(super) digest: String,
    pub(super) rollout: PathBuf,
    wrapper: Vec<String>,
}

#[cfg(target_os = "linux")]
pub(super) fn role(program: &str, binding: &Binding) -> Result<Role, String> {
    use serde_json::json;

    verify_role_manifest(program, binding, false)?;
    let files = crate::lead::eval_sources::parent_files(binding)?;
    let role_bin = files.home.join(".role-bin");
    let pins =
        crate::agents::lead_eval::read_role_json(&role_bin.join("codex-bash-env.relay"), 4096)?;
    let pin = |key: &str| {
        pins[key]
            .as_str()
            .filter(|path| Path::new(path).is_absolute())
            .ok_or("native child hook executable pin is missing")
    };
    let launcher = pin("launcher")?;
    let association = pin("association")?;
    let relay = pin("relay")?;
    let relay_link = std::fs::read_link(role_bin.join("agent-msg"))
        .map_err(|_| "native child hook Relay pin is unavailable")?;
    let board_link = std::fs::read_link(role_bin.join("ix-board"))
        .map_err(|_| "native child hook Board pin is unavailable")?;
    let board = board_link
        .to_str()
        .filter(|path| Path::new(path).is_absolute())
        .ok_or("native child hook Board pin is invalid")?;
    let binary = std::fs::canonicalize(&board_link)
        .map_err(|_| "native child hook Board pin is unavailable")?;
    if relay_link != Path::new(relay) || std::env::current_exe().ok().as_ref() != Some(&binary) {
        return Err("native child hook executable pin changed".into());
    }

    let quote = |arg: &str| format!("'{}'", arg.replace('\'', "'\\''"));
    let relay_hook = format!("{} hook codex", quote(relay));
    let child = format!(
        "{} lead child-hook --program {} --lane {}",
        quote(board),
        program,
        quote(&binding.address)
    );
    let start = format!(
        "bash {} session-start {} {} {} {} {}",
        quote(launcher),
        quote(association),
        quote(relay),
        quote(board),
        quote(program),
        quote(&binding.address),
    );
    let command =
        |cmd: &str, timeout| json!({"type": "command", "command": cmd, "timeout": timeout});
    let matcher = |tool| json!({"matcher": tool, "hooks": [command(&child, 8)]});
    let hooks =
        crate::agents::lead_eval::read_role_json(&files.home.join("hooks.json"), 16 * 1024)?;
    let actual = &hooks["hooks"];
    if actual["SessionStart"] != json!([{"hooks": [command(&start, 7)]}])
        || actual["PreToolUse"]
            != json!([
                matcher(SPAWN),
                matcher(CLOSE),
                matcher(RESUME),
                matcher(INPUT)
            ])
        || actual["PostToolUse"]
            != json!([
                {"hooks": [command(&relay_hook, 2)]},
                matcher(SPAWN),
                matcher(CLOSE),
                matcher(RESUME)
            ])
    {
        return Err("native child handler coverage is unverified".into());
    }
    let proof = serde_json::to_vec(&(&files.home, &files.socket, hooks))
        .map_err(|_| "native child handler coverage cannot be encoded")?;
    Ok(Role {
        digest: digest(&proof),
        rollout: files.parent,
        wrapper: [
            "bash",
            launcher,
            "session-start",
            association,
            relay,
            board,
            program,
            &binding.address,
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    })
}

#[cfg(not(target_os = "linux"))]
pub(super) fn role(_: &str, _: &Binding) -> Result<Role, String> {
    Err("native child coverage requires a verified local Linux role".into())
}

#[cfg(target_os = "linux")]
fn verify_wrapper(expected: &[String]) -> Result<(), &'static str> {
    use std::io::Read;

    let pid = rustix::process::getppid().ok_or("native SessionStart wrapper is unavailable")?;
    let proc = PathBuf::from(format!("/proc/{}", pid.as_raw_nonzero()));
    let generation = || {
        std::fs::read_to_string(proc.join("stat"))
            .ok()
            .and_then(|record| relay_core::socket_status::start_time_from_stat(&record))
    };
    let before = generation().ok_or("native SessionStart wrapper is unavailable")?;
    let mut bytes = Vec::new();
    std::fs::File::open(proc.join("cmdline"))
        .and_then(|file| file.take(16 * 1024 + 1).read_to_end(&mut bytes))
        .map_err(|_| "native SessionStart wrapper is unavailable")?;
    let argv = bytes
        .strip_suffix(&[0])
        .ok_or("native SessionStart wrapper is unavailable")?;
    if bytes.len() > 16 * 1024
        || !argv
            .split(|byte| *byte == 0)
            .eq(expected.iter().map(|arg| arg.as_bytes()))
        || generation().as_deref() != Some(before.as_str())
    {
        return Err("native SessionStart wrapper does not match the verified role");
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn verify_wrapper(_: &[String]) -> Result<(), &'static str> {
    Err("native SessionStart requires a verified local Linux wrapper")
}

#[implements("FR-057-AC-30")]
pub(in crate::lead) fn session_start(
    program: &str,
    work: &Snapshot,
    callback: &NativeChildHookCaller,
    raw: &[u8],
) -> Result<(), String> {
    let event: Start =
        serde_json::from_slice(raw).map_err(|_| "native SessionStart is malformed")?;
    let verified = role(program, &work.binding)?;
    if event.session_id != work.binding.session || event.transcript_path != verified.rollout {
        return Err("native SessionStart does not match the verified parent thread".into());
    }
    verify_wrapper(&verified.wrapper)?;
    let coverage = super::journal::Coverage {
        program: program.to_owned(),
        binding: work.binding.clone(),
        hook_digest: verified.digest.clone(),
        established_at_ms: crate::work_scope::now_ms(),
    };
    callback.check_current()?;
    match event.source {
        StartSource::Startup => {
            if work.scope.is_some() {
                return Err("fresh native coverage requires initially absent assignment".into());
            }
            let initial = read_parent_records(&verified.rollout)?;
            if !initial.first().is_some_and(|record| {
                record["type"] == "session_meta" && record["payload"]["id"] == event.session_id
            }) || initial.iter().any(|record| {
                record["type"] == "response_item"
                    && (matches!(
                        record["payload"]["type"].as_str(),
                        Some("function_call" | "custom_tool_call")
                    ) || record["payload"]["role"] == "assistant")
            }) {
                return Err("native SessionStart does not prove a fresh parent thread".into());
            }
            store::establish(coverage, || {
                callback.check_current()?;
                let current = role(program, &work.binding)
                    .map_err(|_| "native child role coverage changed before publication")?;
                if current.digest != verified.digest
                    || current.rollout != verified.rollout
                    || read_parent_records(&current.rollout)? != initial
                {
                    return Err("native child role coverage changed before publication");
                }
                Ok(())
            })
        }
        StartSource::Resume => {
            store::resume(&coverage)?;
            if work.scope.is_none() {
                return Ok(());
            }
            let epochs = super::Epochs::read(work)
                .ok_or("current reconciliation assignment is unavailable")?;
            let (parent, _) = super::verified_parent(program, work, &epochs, true)?;
            store::reconcile(&coverage, &parent, || {
                callback.check_current()?;
                let current = role(program, &work.binding)
                    .map_err(|_| "native reconciliation role is unavailable")?;
                if current.digest != verified.digest || current.rollout != verified.rollout {
                    return Err("native reconciliation role changed");
                }
                Ok(())
            })
        }
    }
}
