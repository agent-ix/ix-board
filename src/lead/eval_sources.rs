// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read-only source access for the code-lead evaluator.

use std::{path::PathBuf, process::Command, time::Duration};

use relay_work_wire::{Binding, Snapshot};
use serde_json::Value;

use super::{CHECK_TIMEOUT, Target, inspect_with_native, read_work};
use crate::agents::{HarnessKind, Probe, ProbeRequest, SessionQuery, SystemHost};

/// Read the current lane assignment from the verified relay/Herdr source.
pub fn assignment(program: &str, lane: &str) -> Result<Snapshot, &'static str> {
    let target = Target {
        program: program.into(),
        lane: lane.into(),
    };
    let work = read_work(&target, None)?;
    if work.version != relay_work_wire::SNAPSHOT_VERSION
        || work.binding.address != lane
        || work.binding.kind != "codex"
        || work.binding.session.is_empty()
        || work.binding.pane.is_empty()
        || work.binding.process_id == 0
    {
        return Err("verified work snapshot has a different lane or no native Codex binding");
    }
    Ok(work)
}

/// Run the existing Board check and retain its exact verified binding.
pub fn check(program: &str, lane: &str) -> Result<(Value, Binding), &'static str> {
    let target = Target {
        program: program.into(),
        lane: lane.into(),
    };
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut age = None;
        let mut event = None;
        let result = inspect_with_native(&target, false, None, None, &mut age, None, &mut event)
            .and_then(|mut report| {
                super::recovery::annotate(&mut report);
                super::recovery::present_recipient_wake(&mut report);
                let value = serde_json::to_value(&report)
                    .map_err(|_| "cannot encode current lead check")?;
                Ok((value, report.binding))
            });
        let _ = sender.send(result);
    });
    receiver
        .recv_timeout(CHECK_TIMEOUT)
        .map_err(|_| "Board lead check exceeded its deadline")?
}

/// Read a lane judgment through the Board executable pinned by its verified role home.
#[cfg(target_os = "linux")]
pub fn deployed_board_check(program: &str, binding: &Binding) -> Result<Value, String> {
    crate::agents::lead_eval::check_deployed_board(program, binding)
}

/// Read a lane judgment through the Board executable pinned by its verified role home.
#[cfg(not(target_os = "linux"))]
pub fn deployed_board_check(_: &str, _: &Binding) -> Result<Value, String> {
    Err("deployed Board identity verification requires the matching local Linux host".into())
}

/// Read the native lifecycle from the exact live local Codex process.
#[cfg(target_os = "linux")]
pub fn native(binding: &Binding) -> Result<Probe, String> {
    if !relay_core::machine_name()
        .is_ok_and(|machine| machine.as_str().eq_ignore_ascii_case(&binding.machine))
    {
        return Err("run the native evaluation on the matching Herdr host".into());
    }
    let request = ProbeRequest {
        sessions: vec![SessionQuery {
            kind: HarnessKind::Codex,
            session_id: binding.session.clone(),
        }],
        ..ProbeRequest::default()
    };
    SystemHost::local()
        .with_timeout(Duration::from_secs(9))
        .probe_codex_recipient(binding, &request)
}

/// Read the native lifecycle from the exact live local Codex process.
#[cfg(not(target_os = "linux"))]
pub fn native(_: &Binding) -> Result<Probe, String> {
    Err("verified local Codex evaluation requires Linux".into())
}

/// Existing rollout files for the verified native incarnation.
pub struct RoleFiles {
    /// Configured Codex home of the selected process.
    pub home: PathBuf,
    /// Herdr socket of the selected process.
    pub socket: PathBuf,
    /// Parent Codex rollout of this session.
    pub parent: PathBuf,
    /// Direct child rollouts of the same native session.
    pub children: Vec<PathBuf>,
}

/// Resolve native sources using the role home from the verified resident process.
#[cfg(target_os = "linux")]
pub fn role_files(binding: &Binding) -> Result<RoleFiles, String> {
    let (home, socket, parent, children) = crate::agents::lead_eval::role_files(binding)?;
    Ok(RoleFiles {
        home,
        socket,
        parent,
        children,
    })
}

/// Resolve native sources using the role home from the verified resident process.
#[cfg(not(target_os = "linux"))]
pub fn role_files(_: &Binding) -> Result<RoleFiles, String> {
    Err("verified local Codex evaluation requires Linux".into())
}

/// Read one bounded JSON response without retaining source diagnostics in reports.
pub fn read_json(binary: &str, args: &[&str]) -> Result<Value, String> {
    let stdout = crate::agents::run_command(
        Command::new(binary).args(args),
        None,
        Duration::from_secs(6),
    )
    .map_err(|_| {
        format!(
            "{binary} {} read unavailable",
            args.first().copied().unwrap_or("")
        )
    })?;
    serde_json::from_str(&stdout).map_err(|_| format!("{binary} returned malformed JSON"))
}
