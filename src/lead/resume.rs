// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit commands for recording a verified local Codex resume.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
use relay_core::work::WorkBinding;
use relay_core::{PaneId, SessionId};

#[derive(Debug, clap::Args)]
pub struct SiteArgs {
    #[arg(long)]
    lane: String,
    #[arg(long)]
    pane: PaneId,
    #[arg(long)]
    thread: SessionId,
    #[arg(long)]
    pid: u32,
}

#[derive(Debug, clap::Args)]
pub struct PrepareArgs {
    #[command(flatten)]
    site: SiteArgs,
    #[arg(long)]
    probe: String,
}

#[derive(Debug, clap::Args)]
pub struct AttestArgs {
    #[arg(long)]
    nonce: String,
    #[arg(long)]
    pid: u32,
}

impl SiteArgs {
    #[cfg(target_os = "linux")]
    fn binding(self) -> Result<WorkBinding, String> {
        let machine = relay_core::machine_name().map_err(|error| error.to_string())?;
        let lane: relay_core::Address = self
            .lane
            .parse()
            .map_err(|_| "invalid native Codex resume lane")?;
        if self.pid == 0 || !lane.server().eq_ignore_ascii_case(machine.as_str()) {
            return Err("native Codex resume requires a local process and lane".into());
        }
        Ok(WorkBinding {
            machine,
            pane: self.pane,
            session: self.thread,
            process_id: self.pid,
            kind: "codex".into(),
            address: self.lane,
        })
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn native_binding(binding: &WorkBinding) -> relay_work_wire::Binding {
    relay_work_wire::Binding {
        machine: binding.machine.to_string(),
        pane: binding.pane.to_string(),
        session: binding.session.to_string(),
        process_id: binding.process_id,
        kind: binding.kind.clone(),
        address: binding.address.clone(),
    }
}

pub(super) fn prepare(args: PrepareArgs) -> ExitCode {
    #[cfg(target_os = "linux")]
    let result = args
        .site
        .binding()
        .and_then(|binding| crate::agents::lead_eval::prepare_resume(&binding, &args.probe))
        .map(|command| println!("{command}"));
    #[cfg(not(target_os = "linux"))]
    let result = {
        let _ = args;
        Err("verified native Codex resume preparation requires Linux".into())
    };
    finish(result)
}

pub(super) fn attest(args: AttestArgs) -> ExitCode {
    finish(
        relay_core::codex_resume::attest(&args.nonce, args.pid).map_err(|error| error.to_string()),
    )
}

pub(super) fn verify(args: SiteArgs) -> ExitCode {
    #[cfg(target_os = "linux")]
    let result = args.binding().and_then(|binding| {
        crate::agents::lead_eval::verify_resume_attachment(None, &native_binding(&binding))
            .map_err(str::to_owned)
    });
    #[cfg(not(target_os = "linux"))]
    let result = {
        let _ = args;
        Err("verified native Codex resume readback requires Linux".into())
    };
    finish(result)
}

fn finish(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}
