// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Normal submission for a protected native Assigned case.

mod provider;

use std::{
    path::PathBuf,
    process::ExitCode,
    time::{Duration, Instant},
};

use clap::Args;
use ix_trace_rs::implements;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Target, declared_policy, epochs, native};
use crate::{
    fleet::{
        FleetConfig, WhenRelayUnreachable,
        ledger::declared_cases::{
            CaseRecord, CaseStore,
            adopt::{BuildStartBinding, BuildStartSources},
        },
        live,
    },
    program_registry::{ProgramDefinition, connect_within, fetch},
};
use provider::BuildTool;

const TIMEOUT: Duration = Duration::from_secs(3);
const UNKNOWN: &str = "build_start_evidence_required";
const CONFLICT: &str = "build_start_request_conflict";
const AMBIGUOUS: &str = "build_start_request_ambiguous";

#[derive(Debug, Args)]
pub struct StartArgs {
    #[command(flatten)]
    target: Target,
    #[arg(long)]
    ticket: String,
    #[arg(long)]
    case_id: String,
    #[arg(long)]
    class: String,
    /// Build command in the current managed checkout, after `--`.
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

#[implements("FR-057-AC-28")]
pub(super) fn run(args: StartArgs) -> ExitCode {
    match start(args) {
        Ok(receipt) => {
            println!("{receipt}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{}", json!({"status":"REFUSED","reason":reason}));
            ExitCode::FAILURE
        }
    }
}

fn start(args: StartArgs) -> Result<Value, String> {
    let policy = declared_policy::embedded().map_err(|_| UNKNOWN)?;
    if !policy.has_managed_build_start() || !crate::work_scope::is_ticket_identifier(&args.ticket) {
        return Err(UNKNOWN.into());
    }
    let settings = crate::settings_value().map_err(|_| UNKNOWN)?;
    let (fleet, program) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(&args.target.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| UNKNOWN)?;
    let program = program.ok_or(UNKNOWN)?;
    let caller = live::relay_time_and_caller(TIMEOUT)
        .map_err(|_| UNKNOWN)?
        .1
        .ok_or(UNKNOWN)?;
    if caller != args.target.lane || !program.lane_addresses().contains(&caller) {
        return Err(CONFLICT.into());
    }
    let work = super::read_work_with_timeout(&args.target, None, TIMEOUT).map_err(|_| UNKNOWN)?;
    let (caller, declared) =
        crate::agents::lead_eval::lead_stop_caller(program.name(), &work.binding)
            .map_err(|_| UNKNOWN)?;
    if !declared || std::env::var("CODEX_THREAD_ID").as_deref() != Ok(work.binding.session.as_str())
    {
        return Err(CONFLICT.into());
    }
    let sample =
        native::observe(&work, false, false, Some(Instant::now() + TIMEOUT)).ok_or(UNKNOWN)?;
    let assignment = epochs::read_assignment_revision(&work).ok_or(UNKNOWN)?;
    let mut store = CaseStore::existing_writer_for_fleet(&fleet).map_err(|_| UNKNOWN)?;
    let view = store
        .project(
            policy,
            program.name(),
            &args.target.lane,
            &work,
            &sample,
            &assignment,
            crate::work_scope::now_ms(),
        )
        .map_err(|_| UNKNOWN)?;
    let case = view
        .cases
        .iter()
        .find(|case| case.case_id == args.case_id && case.ticket == args.ticket)
        .ok_or(CONFLICT)?;
    let check_authority = || -> Result<(), String> {
        caller.check_current().map_err(|_| CONFLICT)?;
        let current =
            super::read_work_with_timeout(&args.target, None, TIMEOUT).map_err(|_| UNKNOWN)?;
        if current.binding != work.binding
            || current.scope != work.scope
            || epochs::read_assignment_revision(&current).as_ref() != Some(&assignment)
        {
            return Err(CONFLICT.into());
        }
        let mut relay = connect_within(TIMEOUT).map_err(|_| UNKNOWN)?;
        let current = fetch(&mut relay, program.name()).map_err(|_| UNKNOWN)?;
        if current.revision() != program.revision() {
            return Err(CONFLICT.into());
        }
        verify_handoff(&current, case)
    };
    check_authority()?;
    let tool = BuildTool::configured(settings.as_ref())?;
    let provider = tool.provider(&work.binding.machine)?;
    let checkout = std::env::current_dir()
        .map_err(|_| UNKNOWN)?
        .canonicalize()
        .map_err(|_| UNKNOWN)?;
    let command =
        serde_json::to_vec(&(&checkout, &args.class, &args.command)).map_err(|_| UNKNOWN)?;
    let command_sha256 = format!("{:x}", Sha256::digest(command));
    let next = store.start_managed_build(
        policy,
        case,
        provider,
        command_sha256,
        BuildStartSources {
            check_authority: &check_authority,
            submit: || tool.submit(&checkout, &args),
            read_request: |request_id: &str| tool.request(request_id),
            commit_fence: |binding: &BuildStartBinding| {
                commit_fence(&program, case, &assignment, binding, &check_authority)
            },
        },
    )?;
    let binding = next.build_start.as_ref().ok_or(UNKNOWN)?;
    Ok(
        json!({"status":"BUILDING", "case_id":next.case_id, "ticket":next.ticket,
        "previous_case_revision":next.revision.checked_sub(1).ok_or(CONFLICT)?,
        "case_revision":next.revision, "request_id":binding.request_id()}),
    )
}

fn verify_handoff(program: &ProgramDefinition, case: &CaseRecord) -> Result<(), String> {
    use crate::plan::{
        handoff,
        rules::{Fsl, PackDirs, Rules},
    };
    let plan = &program.scope().plan;
    let operations = plan
        .handoffs
        .uses
        .iter()
        .filter(|usage| {
            usage.operation.subject.is_change()
                && usage.operation.change == case.ticket
                && usage.operation.operation == "start_build"
        })
        .map(|usage| &usage.operation)
        .collect::<std::collections::BTreeSet<_>>();
    let mut operations = operations.into_iter();
    let Some(operation) = operations.next() else {
        return Ok(());
    };
    if operations.next().is_some() || plan.handoffs.path(&case.ticket).is_none() {
        return Err(CONFLICT.into());
    }
    let dirs = PackDirs {
        change_pack: std::env::var_os("IX_BOARD_PLAN_CHANGE_PACK").map(PathBuf::from),
        batch_pack: None,
        landing_pack: None,
        fsl: PathBuf::from("fsl"),
    };
    let rules = Rules::load(&dirs, Box::new(Fsl(dirs.fsl.clone()))).map_err(|_| UNKNOWN)?;
    handoff::check(plan, &rules, operation, crate::work_scope::now_ms())
        .map_err(|hold| format!("{CONFLICT}: {hold}"))
}

fn commit_fence(
    program: &ProgramDefinition,
    case: &CaseRecord,
    assignment: &epochs::AssignmentRevision,
    binding: &BuildStartBinding,
    check_authority: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let (prefix, mut connection) = crate::halt::connect().map_err(|_| UNKNOWN)?;
    let scope_versions = epochs::scope_versions_key(&prefix);
    let program_key = format!("{prefix}program:{}", program.name());
    let key = format!(
        "{prefix}board:build-start:v1:{}:{}",
        case.case_id, case.revision
    );
    redis::cmd("WATCH")
        .arg(&[
            format!("{prefix}lane:scope"),
            scope_versions.clone(),
            program_key.clone(),
            format!("{prefix}agents"),
            key.clone(),
        ])
        .exec(&mut connection)
        .map_err(|_| UNKNOWN)?;
    check_authority()?;
    let revision: Option<u64> = redis::cmd("HGET")
        .arg(&program_key)
        .arg("revision")
        .query(&mut connection)
        .map_err(|_| UNKNOWN)?;
    let (scope, tickets) = epochs::read_scope_version(&mut connection, &scope_versions, &case.lane)
        .map_err(|_| UNKNOWN)?;
    if revision != Some(program.revision())
        || !assignment.matches_scope_version(scope.as_deref(), tickets.as_deref())
    {
        return Err(CONFLICT.into());
    }
    let payload = serde_json::to_string(binding).map_err(|_| UNKNOWN)?;
    let prior: Option<String> = redis::cmd("GET")
        .arg(&key)
        .query(&mut connection)
        .map_err(|_| UNKNOWN)?;
    if prior.as_ref().is_some_and(|prior| prior != &payload) {
        return Err(CONFLICT.into());
    }
    // The exact case revision is locked in the caller's SQLite transaction.
    // The assignment-fenced publication is replayable if the local projection
    // has not committed yet.
    let committed: Option<()> = redis::pipe()
        .atomic()
        .cmd("SET")
        .arg(&key)
        .arg(payload)
        .ignore()
        .query(&mut connection)
        .map_err(|_| UNKNOWN)?;
    committed.ok_or_else(|| CONFLICT.into())
}
