// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read-only source access for the code-lead evaluator.

pub mod guardrail_checks;
pub mod guardrail_coverage;
mod guardrail_scenarios;

use std::{
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};

use relay_work_wire::{AssignmentEpochs, Binding, Snapshot};
use serde_json::Value;

use super::epochs::{AssignmentRevision, read_assignment_revision};
use super::{Target, read_work};
use crate::agents::Probe;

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

/// Verify the coordinator, its target's native assignment, and the current protected epoch.
pub fn case_adoption_epoch(
    program: &str,
    lane: &str,
) -> Result<(String, Snapshot, AssignmentEpochs), &'static str> {
    use crate::fleet::{FleetConfig, WhenRelayUnreachable, ledger::declared_cases::adopt, live};

    let settings = crate::settings_value().map_err(|_| "Board settings unavailable")?;
    let (_, registered) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "registered program unavailable")?;
    let registered = registered.ok_or("registered program unavailable")?;
    let (_, caller) = live::relay_time_and_caller(Duration::from_secs(2))
        .map_err(|_| "coordinator identity unavailable")?;
    let caller = caller.ok_or("verified coordinator identity required")?;
    adopt::authorize(&registered, &caller, lane)?;
    let work = assignment(program, lane)?;
    let sample = super::native::observe(
        &work,
        false,
        false,
        Some(Instant::now() + Duration::from_secs(7)),
    )
    .ok_or("target native session unavailable")?
    .with_epochs(&work);
    let (current, generation) = verify_adoption_generation(&work, &sample, || {
        let current = assignment(program, lane)?;
        let generation = read_assignment_revision(&current)
            .ok_or("current target assignment revision unavailable")?;
        Ok((current, generation))
    })?;
    let epoch = AssignmentEpochs {
        revision: generation.revision,
        set_at_ms: generation.set_at_ms,
        tickets: generation.tickets,
    };
    Ok((caller, current, epoch))
}

fn verify_adoption_generation(
    work: &Snapshot,
    sample: &super::native::Evidence,
    read_current: impl FnOnce() -> Result<(Snapshot, AssignmentRevision), &'static str>,
) -> Result<(Snapshot, AssignmentRevision), &'static str> {
    let observed = sample
        .epochs_for_declared_child(work)?
        .assignment_revision(work)
        .ok_or("target native assignment revision unavailable")?;
    let (current, generation) = read_current()?;
    if work.binding != current.binding || work.scope != current.scope || observed != generation {
        return Err("target binding or assignment changed during epoch preflight");
    }
    Ok((current, generation))
}

/// Fixed read-only commands allowed against a configured role's Board.
#[derive(Clone, Copy)]
pub enum BoardRead<'a> {
    /// Current lane decision.
    Check,
    /// Recent decisions and wait records for the lane.
    Events,
    /// The given assigned issues and their attachments.
    Issues(&'a [&'a str]),
    /// The authoritative lane assignment.
    LaneScope,
    /// The program definition.
    Program,
    /// Expanded program tickets from its tracker cache.
    ProgramScope,
}

/// Read a lane judgment through the Board executable pinned by its verified role home.
#[cfg(target_os = "linux")]
pub fn deployed_board(
    program: &str,
    binding: &Binding,
    read: BoardRead<'_>,
) -> Result<Value, String> {
    crate::agents::lead_eval::read_deployed_board(program, binding, read)
}

/// Read a lane judgment through the Board executable pinned by its verified role home.
#[cfg(not(target_os = "linux"))]
pub fn deployed_board(_: &str, _: &Binding, _: BoardRead<'_>) -> Result<Value, String> {
    Err("deployed Board identity verification requires the matching local Linux host".into())
}

/// Read the native lifecycle from the exact live local Codex process.
#[cfg(target_os = "linux")]
pub fn native(binding: &Binding) -> Result<Probe, String> {
    crate::agents::lead_eval::native_interval(binding)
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

/// The parent-only native rollout needed by a managed hook.
pub struct ParentFiles {
    /// Configured Codex home of the selected process.
    pub home: PathBuf,
    /// Herdr socket of the selected process.
    pub socket: PathBuf,
    /// Parent Codex rollout of this session.
    pub parent: PathBuf,
}

/// Resolve only the verified native parent rollout, without enumerating child trees.
#[cfg(target_os = "linux")]
pub fn parent_files(binding: &Binding) -> Result<ParentFiles, String> {
    let (home, socket, parent) = crate::agents::lead_eval::parent_files(binding)?;
    Ok(ParentFiles {
        home,
        socket,
        parent,
    })
}

/// Resolve only the verified native parent rollout, without enumerating child trees.
#[cfg(not(target_os = "linux"))]
pub fn parent_files(_: &Binding) -> Result<ParentFiles, String> {
    Err("verified local Codex evaluation requires Linux".into())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lead::{epochs::Epochs, native, tests::fixture};

    #[test]
    fn matching_protected_epoch_does_not_replace_unavailable_native_assignment_revision() {
        let (_, work, _) = fixture();
        let protected: Epochs = serde_json::from_value(serde_json::json!({
            "revision": "1",
            "set_at_ms": 42,
            "tickets": {"QSL-1": 42, "QSL-3": 42, "QSL-2": 42}
        }))
        .unwrap();
        let generation = protected.assignment_revision(&work).unwrap();
        let read_current = || Ok((work.clone(), generation.clone()));
        let mut sample = native::fixture(&work, vec![]);

        assert!(matches!(
            verify_adoption_generation(&work, &sample, read_current),
            Err("verified native assignment revision unavailable")
        ));

        sample.epochs = protected;
        assert!(verify_adoption_generation(&work, &sample, read_current).is_ok());

        let mut newer = generation.clone();
        newer.revision = "2".into();
        assert!(matches!(
            verify_adoption_generation(&work, &sample, || Ok((work.clone(), newer))),
            Err("target binding or assignment changed during epoch preflight")
        ));
    }
}
