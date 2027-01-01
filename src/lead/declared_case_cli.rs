// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit recorded adoption and close from verified native role sessions.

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

#[cfg(target_os = "linux")]
#[derive(Debug, Args)]
pub struct CloseArgs {
    #[command(flatten)]
    target: Target,
    /// Exact current case selected by the declared close decision.
    #[arg(long)]
    case_id: String,
    #[arg(long)]
    ticket: String,
    /// Exact authenticated M48 original selected for this case.
    #[arg(long)]
    original: Option<String>,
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
    let sample = native::case_sample(
        program.name(),
        &work,
        Some(Instant::now() + Duration::from_secs(7)),
    )?;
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

#[cfg(target_os = "linux")]
pub(crate) fn run_close(args: CloseArgs) -> ExitCode {
    match close(args) {
        Ok(receipt) => {
            println!("{receipt}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{}", json!({"status":"UNKNOWN","reason":reason}));
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "linux")]
#[implements("FR-1691-AC-2")]
fn close(args: CloseArgs) -> Result<Value, String> {
    let policy = declared_policy::embedded().map_err(|error| error.to_string())?;
    let ticket = args.ticket.to_ascii_uppercase();
    if !crate::work_scope::is_ticket_identifier(&ticket) {
        return Err("case closure requires an exact ticket identifier".into());
    }
    let settings = crate::settings_value().map_err(|_| "Board settings unavailable")?;
    let (fleet, program) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(&args.target.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| "registered program unavailable")?;
    let program = program.ok_or("registered program unavailable")?;
    if program
        .scope()
        .lanes
        .iter()
        .filter(|lane| lane.address.eq_ignore_ascii_case(&args.target.lane))
        .count()
        != 1
    {
        return Err("case closure target is not an exact registered program lane".into());
    }
    let timeout = Duration::from_secs(2);
    let (_, caller) =
        live::relay_time_and_caller(timeout).map_err(|_| "code lead identity unavailable")?;
    let caller = caller
        .filter(|caller| caller.eq_ignore_ascii_case(&args.target.lane))
        .ok_or("case closure requires the verified target-lane caller")?;
    let work = super::read_work_with_timeout(&args.target, None, timeout)?;
    if std::env::var("CODEX_THREAD_ID").as_deref() != Ok(work.binding.session.as_str()) {
        return Err("case closure requires the exact current native thread".into());
    }
    let (native_caller, declared) =
        crate::agents::lead_eval::lead_stop_caller(program.name(), &work.binding)?;
    if !declared {
        return Err("the verified native code lead is outside the declared lifecycle".into());
    }
    let sample = native::observe(&work, false, false, Some(Instant::now() + timeout))
        .ok_or("the current native code lead session could not be verified")?;
    let assignment = super::epochs::read_assignment_revision(&work)
        .ok_or("current target assignment revision unavailable")?;
    let mut store = CaseStore::for_fleet(&fleet)?;
    let view = store.project(
        policy,
        program.name(),
        &args.target.lane,
        &work,
        &sample,
        &assignment,
        crate::work_scope::now_ms(),
    )?;
    let case = view
        .cases
        .iter()
        .find(|case| case.case_id == args.case_id && case.ticket == ticket)
        .ok_or("the exact case and ticket are outside the current native assignment")?;
    let check_authority = || -> Result<(), String> {
        native_caller.check_current()?;
        let latest_work = super::read_work_with_timeout(&args.target, None, timeout)?;
        if latest_work.binding != work.binding
            || latest_work.scope != work.scope
            || super::epochs::read_assignment_revision(&latest_work).as_ref() != Some(&assignment)
        {
            return Err("case closure native binding or assignment changed".into());
        }
        let mut relay = connect_within(timeout).map_err(|_| "program registry unavailable")?;
        let latest =
            fetch(&mut relay, program.name()).map_err(|_| "registered program unavailable")?;
        if latest.revision() != program.revision() {
            return Err("program authority changed during case closure".into());
        }
        super::codex_wake::verify_case_resumes_settled(case)
    };
    if let Some(original) = args.original.as_deref() {
        check_authority()?;
        let mut relay = connect_within(timeout).map_err(|_| "program registry unavailable")?;
        return record_original_closure(&mut relay, &program, original, &case.case_id, &ticket);
    }
    if program.scope().lifecycle.is_some() {
        return Err("M48 requires the authenticated original for this case".into());
    }
    let planned = governed_plan_close(&program, case, timeout)?;
    let closed = store.close_exact_case(
        policy,
        case,
        &caller,
        planned,
        adopt::CloseSources {
            check_authority,
            read_tracker: || read_tracker_close(&ticket),
            complete_tracker: |issue_id: &str, until_ms: i64| {
                send_tracker_close(issue_id, &ticket, until_ms)
            },
            now_ms: crate::work_scope::now_ms,
        },
    )?;
    Ok(json!({
        "status":"CLOSED", "case_id":closed.case_id, "ticket":closed.ticket,
        "program":closed.program, "lane":closed.lane, "revision":closed.revision,
        "scope_revision":closed.scope_revision, "actor":closed.transition.actor,
        "operation":closed.transition.operation
    }))
}

#[cfg(target_os = "linux")]
#[ix_trace_rs::implements("FR-1691-AC-1", "FR-1691-AC-2", "FR-1691-AC-3")]
fn record_original_closure(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &crate::program_registry::ProgramDefinition,
    original: &str,
    case: &str,
    ticket: &str,
) -> Result<serde_json::Value, String> {
    let revision = crate::plan::authority::delivery::advance(
        store,
        program,
        Some(program.revision()),
        original,
        &[crate::plan::authority::delivery::Machine::Closure],
        Some((case, ticket)),
    )
    .map_err(|reason| format!("M48 held: {reason:?}"))?;
    Ok(json!({"status":"RECORDED","original":original,"revision":revision}))
}

#[cfg(all(test, target_os = "linux"))]
mod delivery_tests {
    use super::*;

    #[test]
    #[ix_trace_rs::trace("FR-1691-AC-1", "FR-1691-AC-3")]
    fn lead_case_close_records_only_the_matching_case_and_ticket_original() {
        use crate::program_store::ProgramStore;

        let (mut store, program, original, case) =
            crate::plan::authority::delivery::tests::closure_command_fixture();
        let before = store.event_lines(program.name()).unwrap();
        assert!(record_original_closure(&mut store, &program, &original, "other", &case).is_err());
        assert!(record_original_closure(&mut store, &program, &original, &case, "T-999").is_err());
        assert_eq!(store.event_lines(program.name()).unwrap(), before);
        let response =
            record_original_closure(&mut store, &program, &original, &case, &case).unwrap();
        let revision = program.revision() + 1;
        assert_eq!(
            response,
            json!({"status":"RECORDED","original":original,"revision":revision})
        );
        let current = crate::program_registry::fetch(&mut store, program.name()).unwrap();
        assert_eq!(
            record_original_closure(&mut store, &current, &original, &case, &case),
            Ok(response)
        );
        assert_eq!(
            store.event_lines(program.name()).unwrap().len(),
            before.len() + 1
        );
    }
}

#[cfg(target_os = "linux")]
fn governed_plan_close(
    program: &crate::program_registry::ProgramDefinition,
    case: &crate::fleet::ledger::declared_cases::CaseRecord,
    timeout: Duration,
) -> Result<Option<adopt::PlanClose>, String> {
    use std::path::PathBuf;

    use crate::{
        factory::{log::FactoryLog, model::ProgramId},
        plan::{
            controller::governed_close_operation,
            rules::{Fsl, PackDirs, Rules},
        },
    };

    if adopt::verified_close_for_case(case) {
        return Ok(None);
    }
    let plan = &program.scope().plan;
    let mut uses = plan
        .handoffs
        .uses
        .iter()
        .filter(|usage| {
            usage.operation.change == case.ticket && usage.operation.subject.is_change()
        })
        .peekable();
    if uses.peek().is_none() {
        return Ok(None);
    }
    if uses.any(|usage| plan.handoffs.output(&usage.input).is_none()) {
        return Err("a named plan input for this case has no protected declaration".into());
    }
    let change = plan
        .change(&case.ticket)
        .ok_or("the governing plan has no current exact change")?;
    let dirs = PackDirs {
        change_pack: std::env::var_os("IX_BOARD_PLAN_CHANGE_PACK").map(PathBuf::from),
        batch_pack: None,
        landing_pack: None,
        fsl: PathBuf::from("fsl"),
    };
    let rules =
        Rules::load(&dirs, Box::new(Fsl(dirs.fsl.clone()))).map_err(|error| error.to_string())?;
    let Some(operation) = governed_close_operation(plan, &rules, &case.ticket)? else {
        return Ok(None);
    };
    let mut relay = connect_within(timeout).map_err(|error| error.to_string())?;
    let program_id = ProgramId::new(program.name()).map_err(|error| error.to_string())?;
    let events = FactoryLog::new(&mut relay, &program_id)
        .read()
        .map_err(|error| error.to_string())?;
    adopt::planned_close(case, change, &operation, &events).map(Some)
}

#[cfg(target_os = "linux")]
fn tracker_close_source() -> Result<crate::LinearGraphQlSource, String> {
    crate::LinearGraphQlSource::from_env()
        .map(crate::LinearGraphQlSource::for_action)
        .map_err(|error| error.to_string())
}

#[cfg(target_os = "linux")]
fn read_tracker_close(ticket: &str) -> Result<crate::tracker::ExactCompletion, String> {
    use crate::{
        read_bound::Deadline,
        tracker::{BoundedLinear, LinearTracker},
    };
    let source = tracker_close_source()?;
    let deadline = Deadline::start(&crate::SystemClock, Duration::from_secs(5));
    LinearTracker(BoundedLinear(source, &deadline)).exact_completion(ticket)
}

#[cfg(target_os = "linux")]
fn send_tracker_close(
    issue_id: &str,
    ticket: &str,
    until_ms: i64,
) -> Result<crate::tracker::ExactCloseAcknowledgment, String> {
    use crate::{
        read_bound::Deadline,
        tracker::{BoundedLinear, LinearTracker},
    };
    let source = tracker_close_source()?;
    let left = u64::try_from(until_ms.saturating_sub(crate::work_scope::now_ms()))
        .ok()
        .filter(|left| *left > 0)
        .ok_or("the exact tracker close attempt expired")?;
    let deadline = Deadline::start(&crate::SystemClock, Duration::from_millis(left));
    LinearTracker(BoundedLinear(source, &deadline)).complete_exact_with_date(issue_id, ticket)
}
