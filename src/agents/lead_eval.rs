// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::PathBuf;

use relay_work_wire::Binding;

use super::{RoleHomeScope, codex_recipient::CodexProcess, collect::evaluation_rollouts};

pub(crate) fn role_files(
    binding: &Binding,
) -> Result<(PathBuf, PathBuf, PathBuf, Vec<PathBuf>), String> {
    if binding.kind != "codex"
        || !relay_core::machine_name()
            .is_ok_and(|machine| machine.as_str().eq_ignore_ascii_case(&binding.machine))
    {
        return Err("native role files require the matching local Codex/Herdr host".into());
    }
    let process = CodexProcess::open(binding).ok_or("verified Codex process disappeared")?;
    let environment = process
        .role_environment(&binding.pane)?
        .ok_or("verified Codex process has no configured role home")?;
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
    let (parent, children) = evaluation_rollouts(&owner_home, &role, &binding.session)?;
    if !process.still_current() {
        return Err("verified Codex process changed during rollout discovery".into());
    }
    Ok((home, socket, parent, children))
}
