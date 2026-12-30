// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit recorded adoption from a program coordinator's verified session.

use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

use clap::Args;
use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::{Target, declared_policy, native};
use crate::{
    fleet::{
        FleetConfig, WhenRelayUnreachable,
        ledger::declared_cases::{CaseStore, adopt},
        live,
    },
    program_registry::{connect_within, fetch},
};

#[derive(Debug, Args)]
pub struct AdoptArgs {
    #[command(flatten)]
    target: Target,
    #[arg(long)]
    ticket: String,
    /// Exact state name from the declared lifecycle.
    #[arg(long)]
    state: String,
    /// Traceable evidence identifier such as a URL or ix-build request.
    #[arg(long, required = true)]
    evidence: Vec<String>,
}

#[implements("FR-057-AC-23")]
pub(crate) fn run(args: AdoptArgs) -> ExitCode {
    match adopt(args) {
        Ok(receipt) => {
            println!("{receipt}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("Declared case adoption refused. {reason}");
            ExitCode::from(1)
        }
    }
}

fn adopt(args: AdoptArgs) -> Result<Value, String> {
    let policy = declared_policy::embedded().map_err(|error| error.to_string())?;
    let request = adopt::Request {
        lane: &args.target.lane,
        ticket: &args.ticket,
        state: &args.state,
        evidence: &args.evidence,
    };
    adopt::validate_request(policy, &request)?;
    let settings = crate::settings_value().map_err(|_| "Board settings unavailable")?;
    let (fleet, program) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(&args.target.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "registered program unavailable")?;
    let program = program.ok_or("registered program unavailable")?;
    let timeout = Duration::from_secs(2);
    let (_, original_caller) =
        live::relay_time_and_caller(timeout).map_err(|_| "coordinator identity unavailable")?;
    let original_caller = original_caller.ok_or("verified coordinator identity required")?;
    adopt::authorize(&program, &original_caller, request.lane)?;

    let work = super::read_work_with_timeout(&args.target, None, timeout)?;
    let sample = native::observe(
        &work,
        false,
        false,
        Some(Instant::now() + Duration::from_secs(7)),
    )
    .ok_or("target native session unavailable")?
    .with_epochs(&work);
    let observed_assignment = sample
        .epochs_for_declared_child(&work)?
        .assignment_revision(&work)
        .ok_or("target native assignment revision unavailable")?;
    let current = super::read_work_with_timeout(&args.target, None, timeout)?;
    let assignment = super::epochs::read_assignment_revision(&current)
        .ok_or("current target assignment revision unavailable")?;
    if work.binding != current.binding
        || work.scope != current.scope
        || observed_assignment != assignment
    {
        return Err("target binding or assignment changed during adoption".into());
    }

    let mut relay = connect_within(timeout).map_err(|_| "program registry unavailable")?;
    let latest = fetch(&mut relay, program.name()).map_err(|_| "registered program unavailable")?;
    if latest.revision() != program.revision() {
        return Err("program authority changed during adoption".into());
    }
    let (now_ms, caller) =
        live::relay_time_and_caller(timeout).map_err(|_| "coordinator identity unavailable")?;
    let caller = caller.ok_or("verified coordinator identity required")?;
    if !caller.eq_ignore_ascii_case(&original_caller) {
        return Err("coordinator identity changed during adoption".into());
    }
    let target = adopt::VerifiedTarget {
        work: &current,
        native: &sample,
        assignment: &assignment,
        now_ms,
    };
    let record =
        CaseStore::for_fleet(&fleet)?.adopt_case(policy, &latest, &caller, &request, &target)?;
    Ok(json!({
        "case_id": record.case_id, "program": record.program, "lane": record.lane,
        "ticket": record.ticket, "state": record.state, "revision": record.revision,
        "scope_revision": record.scope_revision, "actor": record.transition.actor,
        "operation": record.transition.operation
    }))
}
