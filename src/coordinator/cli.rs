// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded command dispatch and Claude's local Stop adapter (FR-054).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::{Command as ProcessCommand, ExitCode, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use clap::Subcommand;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::store::Store;
use super::{GuardError, Inventory, Observation, Program, Report, ResultKind, SCHEMA_VERSION};
use crate::role_state::{Declaration, Move as RoleMove, Role, State, TurnResult};

const MAX_REPORT_BYTES: u64 = 8 * 1024 * 1024;
const HOOK_INPUT_TIMEOUT: Duration = Duration::from_millis(300);

/// Shared coordinator commands; the hook dispatches before normal network initialization.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Install an operator-published reader revision by its original identity.
    EnrollReaders {
        #[arg(long)]
        program: String,
        #[arg(long)]
        original: String,
    },
    /// Claim a due, independently selected M11 intervention by exact action.
    ClaimDuty {
        #[arg(long)]
        program: String,
        #[arg(long)]
        subject: String,
        #[arg(long)]
        payload: String,
        #[arg(long)]
        executor: String,
    },
    /// Recheck the live E086 original immediately before executor dispatch.
    VerifyIntervention {
        #[arg(long)]
        program: String,
        #[arg(long)]
        claim: String,
        #[arg(long)]
        payload: String,
        #[arg(long)]
        executor: String,
    },
    /// Publish a Board original as the operator-delegated owner of that port.
    PublishOriginal {
        #[arg(long)]
        program: String,
        #[arg(long)]
        input: String,
    },
    /// Apply an independently retained owner operation to the current program.
    Advance {
        #[arg(long)]
        program: String,
        /// Owner occurrence as ISSUER:ID, or a bare Controller original ID.
        #[arg(long)]
        original: String,
        /// Read the retained send for E076:ID as an authenticated M17 reader.
        #[arg(long)]
        read_send: bool,
    },
    /// Read the M12-owned E163 v2 case binding for one exact current assignment member.
    CaseBindingV2 {
        #[arg(long)]
        program: String,
        /// JSON QualifiedRef lookup coordinate for the M12 assignment.
        #[arg(long)]
        assignment: String,
        /// JSON SubjectRevision lookup coordinate for the exact case member.
        #[arg(long)]
        case: String,
    },
    /// Refresh scoped evidence and cache the coordinator's current obligations.
    Check {
        /// Registered program; by default the one listing the caller, else the one using its workspace.
        #[arg(long)]
        program: Option<String>,
        /// Total refresh deadline, including source processes and state writes.
        #[arg(long, default_value = "30s", value_parser = parse_timeout)]
        timeout: u64,
        /// Internal process boundary used by the total-deadline supervisor.
        #[arg(long, hide = true)]
        deadline_worker: bool,
    },
    /// Read Claude Stop input and atomically claim at most one cached reminder.
    Hook {
        /// Registered program; by default the one listing the caller, else the one using its workspace.
        #[arg(long)]
        program: Option<String>,
        /// Refresh bounded scoped evidence after exact native caller preflight.
        #[arg(long)]
        refresh: bool,
        /// Require verified completion or a recorded blocker on every main Stop.
        #[arg(long, requires_all = ["refresh", "program"])]
        require_complete: bool,
        /// Verify and record the final halt declarations for the coordinator's assignments.
        #[arg(long, requires = "require_complete")]
        require_halt: bool,
        /// Total refresh deadline; the Claude hook timeout must be longer.
        #[arg(long, default_value = "30s", value_parser = parse_timeout)]
        timeout: u64,
    },
    /// Explicit operator retry of one unresolved escalated condition.
    Retry {
        /// Registered program; by default the one listing the caller, else the one using its workspace.
        #[arg(long)]
        program: Option<String>,
        /// Stable condition ID from the report.
        #[arg(long)]
        condition: String,
    },
}

#[implements("FR-054-AC-8")]
fn parse_timeout(value: &str) -> Result<u64, String> {
    let seconds = crate::agents::parse_duration(value)?;
    if seconds > 120 {
        return Err("coordinator timeout must be between 1s and 120s".into());
    }
    Ok(seconds)
}

#[implements("FR-054-AC-29")]
pub(crate) fn published(program: &str) -> Option<Report> {
    let (config, name, entry) = super::load(program).ok()?;
    let store = Store::open(&config.state_path).ok()?;
    published_at(&store, &name, &entry)
}
pub(super) fn published_at(store: &Store, name: &str, entry: &super::Program) -> Option<Report> {
    let report = store.read_current(&entry.coordinator, name).ok()??;
    (report.scope_revision == entry.scope.report_revision()
        && (0..=super::CACHE_MAX_AGE_MS)
            .contains(&super::now_ms().saturating_sub(report.observed_ms))
        && store.is_published(&report).ok()?)
    .then_some(report)
}

/// The named program, else the registered program whose Herdr workspace is the caller's.
#[implements("FR-055-AC-9")]
fn program_name(
    explicit: Option<String>,
) -> Result<String, crate::program_registry::RegistryError> {
    match explicit {
        Some(program) => Ok(program),
        None => crate::program_registry::select_configured(None)
            .map(|program| program.name().to_owned()),
    }
}

/// [`program_name`] for `check` and `retry`: no program for the caller's workspace exits 2,
/// with `{"error":"no_program","workspace":…}` on stdout under `--json`; any other selection
/// failure exits 3.
#[implements("FR-055-AC-16")]
fn program_or_exit(explicit: Option<String>, json: bool) -> Result<String, ExitCode> {
    program_name(explicit).map_err(|error| {
        eprintln!("{error}");
        match error {
            crate::program_registry::RegistryError::NoProgram { workspace, .. } => {
                if json {
                    println!(
                        "{}",
                        serde_json::json!({"error": "no_program", "workspace": workspace})
                    );
                }
                ExitCode::from(2)
            }
            crate::program_registry::RegistryError::NoIdentity { .. } => {
                if json {
                    println!(
                        "{}",
                        serde_json::json!({"error": "no_program", "workspace": ""})
                    );
                }
                ExitCode::from(2)
            }
            _ => ExitCode::from(3),
        }
    })
}

/// Run an already parsed coordinator command with stable JSON and exit semantics.
#[implements("FR-054-AC-1", "FR-054-AC-7", "FR-054-AC-8")]
pub fn run(command: Command, json: bool) -> ExitCode {
    match command {
        Command::EnrollReaders { program, original } => {
            match crate::plan::authority::coordination::install_readers(&program, &original) {
                Ok(()) => ExitCode::SUCCESS,
                Err(hold) => {
                    eprintln!("enrollment held: {hold:?}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::ClaimDuty {
            program,
            subject,
            payload,
            executor,
        } => match crate::plan::authority::coordination::intervention::reminder(
            &program,
            &subject,
            &payload,
            &executor,
            super::now_ms(),
        ) {
            Ok(receipt) => {
                println!("{receipt}");
                ExitCode::SUCCESS
            }
            Err(_) => ExitCode::FAILURE,
        },
        Command::VerifyIntervention {
            program,
            claim,
            payload,
            executor,
        } => match crate::plan::authority::coordination::intervention::recheck(
            &program, &claim, &payload, &executor,
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        },
        Command::PublishOriginal { program, input } => {
            match crate::plan::authority::coordination::ingress::publish(&program, &input) {
                Ok(()) => ExitCode::SUCCESS,
                Err(hold) => {
                    eprintln!("publication held {hold:?}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Advance {
            program,
            original,
            read_send: false,
        } => match crate::plan::authority::coordination::ingress::advance(&program, &original) {
            Ok(()) => ExitCode::SUCCESS,
            Err(hold) => {
                eprintln!("coordination held: {hold:?}");
                ExitCode::FAILURE
            }
        },
        Command::Advance {
            program,
            original,
            read_send: true,
        } => match crate::plan::authority::coordination::handoff::read_send(&program, &original) {
            Ok(receipt) => {
                println!("{receipt}");
                ExitCode::SUCCESS
            }
            Err(hold) => {
                eprintln!("handoff send read held: {hold:?}");
                ExitCode::FAILURE
            }
        },
        Command::CaseBindingV2 {
            program,
            assignment,
            case,
        } => {
            let (assignment, case) = match (
                serde_json::from_str(&assignment),
                serde_json::from_str(&case),
            ) {
                (Ok(assignment), Ok(case)) => (assignment, case),
                _ => return ExitCode::FAILURE,
            };
            match crate::plan::authority::coordination::assignment::read_case_binding_v2(
                &program, assignment, case,
            ) {
                Ok(binding) => match serde_json::to_string(&binding) {
                    Ok(binding) => {
                        println!("{binding}");
                        ExitCode::SUCCESS
                    }
                    Err(_) => ExitCode::FAILURE,
                },
                Err(hold) => {
                    eprintln!("M12 case binding read held: {hold:?}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Hook {
            program,
            refresh,
            require_complete,
            require_halt,
            timeout,
        } => {
            let output = match hook(
                program,
                refresh,
                require_complete,
                require_halt,
                Duration::from_secs(timeout),
            ) {
                Ok(output) => output,
                Err(error) => {
                    eprintln!("{error}");
                    HookOutput::default()
                }
            };
            let _ = serde_json::to_writer(std::io::stdout().lock(), &output);
            println!();
            ExitCode::SUCCESS
        }
        Command::Check {
            program,
            timeout,
            deadline_worker,
        } => {
            let program = match program_or_exit(program, json) {
                Ok(program) => program,
                Err(code) => return code,
            };
            let timeout = Duration::from_secs(timeout);
            let report = if deadline_worker {
                refresh(&program, timeout)
                    .unwrap_or_else(|error| failure_report(&program, &error.to_string()))
            } else {
                supervise(&program, timeout)
                    .unwrap_or_else(|error| failure_report(&program, &error.to_string()))
            };
            emit_report(&report, json);
            ExitCode::from(report.exit_code())
        }
        Command::Retry { program, condition } => {
            let program = match program_or_exit(program, json) {
                Ok(program) => program,
                Err(code) => return code,
            };
            match retry(&program, &condition) {
                Ok(report) => {
                    emit_report(&report, json);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    let report = failure_report(&program, &error.to_string());
                    emit_report(&report, json);
                    ExitCode::from(1)
                }
            }
        }
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-2", "FR-054-AC-8")]
fn refresh(program: &str, timeout: Duration) -> Result<Report, GuardError> {
    let (config, name, entry) = super::load(program)?;
    let attempt = std::env::var("IX_BOARD_COORDINATOR_ATTEMPT")
        .map_err(|_| GuardError::Source("check worker has no refresh generation".into()))?;
    let mut store = Store::open(&config.state_path)?;
    store.collecting(&attempt, &entry, &name)?;
    let observation = super::live::collect(&name, &entry, worker_budget(timeout))?;
    store.seal(&attempt, &entry, &name, &observation)?;
    store.observe_attempt(&name, &entry, observation, &attempt)
}

#[implements("FR-054-AC-6")]
fn retry(program: &str, condition: &str) -> Result<Report, GuardError> {
    let (config, name, entry) = super::load(program)?;
    let mut store = Store::open(&config.state_path)?;
    store.retry(&entry.coordinator, &name, condition)?;
    store
        .read(&entry.coordinator, &name)?
        .ok_or_else(|| GuardError::State("retry report unavailable".into()))
}

#[implements("FR-054-AC-1", "FR-054-AC-8")]
fn failure_observation(reason: &str) -> Observation {
    let observed_ms = super::now_ms();
    Observation {
        observed_ms,
        scope_revision: "unavailable".into(),
        binding: None,
        lanes: Vec::new(),
        inventory: Inventory {
            observed_ms,
            member_tickets: std::collections::BTreeSet::new(),
            membership_read: false,
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            actionable_tickets: Default::default(),
            terminal_tickets: BTreeMap::new(),
            evidence_complete: false,
            unavailable: vec![reason.to_owned()],
        },
        faults: BTreeMap::from([("check_deadline_or_source".into(), reason.to_owned())]),
        assignment: Default::default(),
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-6", "FR-054-AC-8")]
fn failure_report(program: &str, reason: &str) -> Report {
    eprintln!("coordinator check: {reason}");
    let observation = failure_observation(reason);
    if let Ok((config, name, entry)) = super::load(program) {
        match Store::open(&config.state_path).and_then(|mut store| {
            match std::env::var("IX_BOARD_COORDINATOR_ATTEMPT") {
                Ok(attempt) => store.observe_attempt(&name, &entry, observation.clone(), &attempt),
                Err(_) => store.observe(&name, &entry, observation.clone()),
            }
        }) {
            Ok(mut report) => {
                report.result = ResultKind::Unknown;
                return report;
            }
            Err(error) => eprintln!("coordinator cache invalidation failed: {error}"),
        }
    }
    Report {
        schema_version: SCHEMA_VERSION,
        generation: None,
        program: program.to_lowercase(),
        coordinator: String::new(),
        scope_revision: observation.scope_revision,
        observed_ms: observation.observed_ms,
        evidence_complete: false,
        result: ResultKind::Unknown,
        assignment: observation.assignment,
        binding: None,
        lanes: Vec::new(),
        inventory: observation.inventory,
        findings: Vec::new(),
        parked: Vec::new(),
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-16", "FR-054-AC-17", "FR-059-AC-3")]
fn emit_report(report: &Report, json: bool) {
    if json {
        let _ = serde_json::to_writer(std::io::stdout().lock(), report);
        println!();
    } else {
        println!(
            "{}: {:?} (evidence_complete={})",
            report.program, report.result, report.evidence_complete
        );
        for finding in &report.findings {
            println!(
                "{} [{}]: {} (suppressed={:?}, escalated={})",
                finding.lane, finding.id, finding.action, finding.suppressed, finding.escalated
            );
        }
        for pause in &report.parked {
            println!(
                "parked {} until_ms={} by={}: {}",
                pause.lane,
                pause
                    .until_ms
                    .map_or_else(|| "-".to_owned(), |until| until.to_string()),
                pause.by,
                pause.reason.as_deref().unwrap_or("-")
            );
        }
        for lane in &report.lanes {
            if let Some(signals) = &lane.signals {
                println!("{}: {signals}", lane.lane);
            }
            if let Some(check) = &lane.out_of_scope {
                println!("{}: {check}", lane.lane);
            }
        }
        for reason in &report.inventory.unavailable {
            eprintln!("coordinator source unavailable: {reason}");
        }
    }
}

#[derive(Deserialize)]
struct HookInput {
    hook_event_name: String,
    session_id: String,
    #[serde(default)]
    stop_hook_active: bool,
    #[serde(default)]
    agent_id: Option<String>,
    #[serde(flatten)]
    halt: crate::halt::Input,
}

#[derive(Default, Serialize)]
struct HookOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    decision: Option<HookDecision>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    #[serde(rename = "systemMessage", skip_serializing_if = "Option::is_none")]
    system_message: Option<String>,
}

impl HookOutput {
    fn block(reason: String) -> Self {
        Self {
            decision: Some(HookDecision::Block),
            reason: Some(reason),
            system_message: coordinator_state(State::Blocked, TurnResult::Unknown, None),
        }
    }

    fn state(result: super::ResultKind, hold: Option<&str>) -> Self {
        Self {
            system_message: coordinator_state_for_result(result, hold),
            ..Self::default()
        }
    }

    fn declared_state(declaration: &Declaration) -> Self {
        Self {
            system_message: declaration.line().ok(),
            ..Self::default()
        }
    }

    fn block_with_state(reason: String, result: super::ResultKind, hold: Option<&str>) -> Self {
        Self {
            decision: Some(HookDecision::Block),
            reason: Some(reason),
            system_message: coordinator_state_for_result(result, hold),
        }
    }

    fn completion_unverified(error: GuardError) -> Self {
        Self::block(format!(
            "Coordinator completion is unverified. {error}. Resolve the source or wait for its recorded reevaluation. Do not push work using unknown evidence."
        ))
    }
}

#[implements("FR-054-AC-25")]
fn coordinator_state_for_result(result: ResultKind, hold: Option<&str>) -> Option<String> {
    let (state, result, next_move) = match result {
        ResultKind::Clear if hold.is_none() => (State::Settled, TurnResult::Terminal, None),
        ResultKind::Waiting | ResultKind::NoReadyWork if hold.is_none() => {
            (State::Waiting, TurnResult::Waiting, None)
        }
        ResultKind::Unknown => (State::Blocked, TurnResult::Unknown, None),
        ResultKind::ActionRequired
        | ResultKind::Clear
        | ResultKind::Waiting
        | ResultKind::NoReadyWork => (
            State::Working,
            TurnResult::Move,
            Some(RoleMove::RecordProgress),
        ),
    };
    coordinator_state(state, result, next_move)
}

#[implements("FR-054-AC-25", "FR-057-AC-20")]
fn coordinator_state(
    state: State,
    result: TurnResult,
    next_move: Option<RoleMove>,
) -> Option<String> {
    Declaration {
        role: Role::Coordinator,
        state,
        result,
        next_move,
    }
    .line()
    .ok()
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum HookDecision {
    Block,
}

#[implements("FR-054-AC-7", "FR-054-AC-8")]
fn read_hook_input(reader: impl Read + Send + 'static) -> Result<HookInput, GuardError> {
    crate::hook_input::read(reader, HOOK_INPUT_TIMEOUT).map_err(GuardError::Input)
}

#[implements("FR-054-AC-7", "FR-054-AC-8")]
fn local_revision(entry: &Program) -> Result<String, GuardError> {
    Ok(entry.scope.report_revision())
}

#[implements("FR-054-AC-7")]
fn is_main_stop(input: &HookInput) -> bool {
    input.hook_event_name == "Stop"
        && input
            .agent_id
            .as_deref()
            .is_none_or(|id| id.trim().is_empty())
}

#[implements("FR-054-AC-5", "FR-054-AC-7", "FR-054-AC-25")]
fn hook(
    program: Option<String>,
    refresh: bool,
    require_complete: bool,
    require_halt: bool,
    timeout: Duration,
) -> Result<HookOutput, GuardError> {
    let input = match read_hook_input(std::io::stdin()) {
        Ok(input) => input,
        Err(error) if require_complete => {
            if require_halt {
                let _ = crate::halt::Input::default().check(
                    &crate::halt::Context {
                        program: program.as_deref().unwrap_or("unverified"),
                        lane: "",
                        session: "",
                        child: None,
                    },
                    None,
                    None,
                );
            }
            return Ok(HookOutput::completion_unverified(error));
        }
        Err(error) => return Err(error),
    };
    // A continuation of a scoped refresh has a verified completion check even
    // when its first Stop used the reminder path. A spent reminder cannot
    // authorize that continuation to end.
    let require_complete =
        require_complete || (input.stop_hook_active && refresh && program.is_some());
    if !is_main_stop(&input) || (input.stop_hook_active && !require_complete) {
        return Ok(HookOutput::default());
    }
    let unknown_context = crate::halt::Context {
        program: program.as_deref().unwrap_or("unverified"),
        lane: "",
        session: &input.session_id,
        child: None,
    };
    if require_halt && input.halt.observe(&unknown_context).is_err() {
        return Ok(HookOutput::block_with_state(
            "Halt event journal unavailable. Keep the assignment open.".into(),
            super::ResultKind::Unknown,
            None,
        ));
    }
    let result = main_stop(
        program.clone(),
        refresh,
        require_complete,
        timeout,
        &input,
        require_halt.then_some(&input.halt),
    );
    if require_halt && result.is_err() {
        let _ = input.halt.check(&unknown_context, None, None);
    }
    if require_complete {
        return Ok(result.unwrap_or_else(HookOutput::completion_unverified));
    }
    result
}

#[implements("FR-054-AC-7", "FR-054-AC-25")]
fn main_stop(
    program: Option<String>,
    refresh: bool,
    require_complete: bool,
    timeout: Duration,
    input: &HookInput,
    halt: Option<&crate::halt::Input>,
) -> Result<HookOutput, GuardError> {
    // The program read shares the hook's deadline with the refresh.
    let started = Instant::now();
    if require_complete && input.session_id.trim().is_empty() {
        return Err(GuardError::Input(
            "native coordinator session ID unavailable".into(),
        ));
    }
    let program =
        program_name(program).map_err(|error| GuardError::Configuration(error.to_string()))?;
    let (config, name, entry) =
        super::load_within(&program, timeout.saturating_sub(started.elapsed()))?;
    if !entry.enforce {
        if halt.is_some() {
            return Err(GuardError::Configuration(
                "the scoped coordinator Stop hook requires program enforcement".into(),
            ));
        }
        return Ok(HookOutput::default());
    }
    let local_machine =
        relay_core::machine_name().map_err(|error| GuardError::Configuration(error.to_string()))?;
    if entry.coordinator.split(':').next() != Some(local_machine.as_str()) {
        if require_complete && halt.is_none() {
            return Ok(HookOutput::default());
        }
        return Err(GuardError::Configuration(
            "coordinator is not on this verified local host".into(),
        ));
    }
    let pane = std::env::var("HERDR_PANE_ID")
        .map_err(|_| GuardError::Configuration("HERDR_PANE_ID unavailable".into()))?;
    let revision = local_revision(&entry)?;
    let caller = HookCaller {
        session_id: &input.session_id,
        pane: &pane,
        revision: &revision,
        halt,
    };
    let timeout = timeout.saturating_sub(started.elapsed());
    let refresh_worker = |program: &str, timeout| {
        supervise_with_caller(
            program,
            timeout,
            refresh.then_some("coordinator.hook.refresh"),
        )
    };
    let reads = HookReads {
        refresh: &refresh_worker,
        verify: &super::live::verified_coordinator_binding,
    };
    if require_complete {
        return require_completion(
            &name,
            &config,
            &entry,
            &caller,
            timeout,
            &reads,
            &super::now_ms,
        );
    }
    claim_for_caller(
        &name,
        &config,
        &entry,
        &caller,
        refresh.then_some(timeout),
        &reads,
        &super::now_ms,
    )
}

struct HookCaller<'a> {
    session_id: &'a str,
    pane: &'a str,
    revision: &'a str,
    halt: Option<&'a crate::halt::Input>,
}

struct HookReads<'a, R, V> {
    refresh: &'a R,
    verify: &'a V,
}

#[implements("FR-054-AC-25")]
fn require_completion(
    name: &str,
    config: &super::Config,
    entry: &Program,
    caller: &HookCaller<'_>,
    timeout: Duration,
    reads: &HookReads<
        '_,
        impl Fn(&str, Duration) -> Result<Report, GuardError>,
        impl Fn(&Program, Duration) -> Result<Option<super::Binding>, GuardError>,
    >,
    clock: &impl Fn() -> i64,
) -> Result<HookOutput, GuardError> {
    require_completion_with_halt_evidence(
        name,
        config,
        entry,
        caller,
        timeout,
        reads,
        clock,
        &coordinator_halt_evidence,
    )
}

#[implements("FR-054-AC-28", "FR-054-AC-25", "FR-054-AC-26")]
fn require_completion_with_halt_evidence(
    name: &str,
    config: &super::Config,
    entry: &Program,
    caller: &HookCaller<'_>,
    timeout: Duration,
    reads: &HookReads<
        '_,
        impl Fn(&str, Duration) -> Result<Report, GuardError>,
        impl Fn(&Program, Duration) -> Result<Option<super::Binding>, GuardError>,
    >,
    clock: &impl Fn() -> i64,
    halt_evidence: &impl Fn(
        &Report,
        i64,
    ) -> Option<(crate::halt::Facts, std::collections::BTreeSet<String>)>,
) -> Result<HookOutput, GuardError> {
    let started = Instant::now();
    let matches = |binding: &super::Binding, now: i64| {
        binding.session_id == caller.session_id
            && binding.pane == caller.pane
            && (0..=super::CACHE_MAX_AGE_MS).contains(&now.saturating_sub(binding.verified_at_ms))
    };
    let binding = (reads.verify)(entry, timeout.min(Duration::from_secs(3)))?
        .filter(|binding| {
            (0..=super::CACHE_MAX_AGE_MS).contains(&clock().saturating_sub(binding.verified_at_ms))
        })
        .ok_or_else(|| GuardError::Source("fresh coordinator identity unavailable".into()))?;
    if !matches(&binding, clock()) {
        if caller.halt.is_some() {
            return Err(GuardError::Source(
                "the scoped Stop caller does not match the coordinator binding".into(),
            ));
        }
        return Ok(HookOutput::default());
    }
    let has_current_evidence = |report: &Report, now: i64| {
        report.scope_revision == caller.revision
            && (0..=super::CACHE_MAX_AGE_MS).contains(&now.saturating_sub(report.observed_ms))
            && report
                .binding
                .as_ref()
                .is_some_and(|binding| matches(binding, now))
    };
    let check = || -> Result<HookOutput, GuardError> {
        let remaining = timeout.saturating_sub(started.elapsed());
        if remaining < Duration::from_secs(1) {
            return Err(GuardError::Source(
                "Stop verification deadline exhausted".into(),
            ));
        }
        // Completion Stop is an admission decision, so every attempt refreshes
        // scoped lane assignments and blocker evidence before reading the report.
        // A currently-clear cache can be stale after a lane receives new work.
        (reads.refresh)(&entry.scope.program, remaining)?;
        let mut store = Store::open(&config.state_path)?;
        let cached = store.read_current(&entry.coordinator, name)?;
        if started.elapsed() >= timeout {
            return Err(GuardError::Source(
                "Stop verification deadline exhausted".into(),
            ));
        }
        let now = clock();
        let report = cached
            .filter(|report| has_current_evidence(report, now))
            .ok_or_else(|| GuardError::Source("fresh coordinator report unavailable".into()))?;
        if entry.scope.protected() {
            let remaining = timeout.saturating_sub(started.elapsed());
            let mut owner = crate::program_store::RelayStore::connect(remaining)
                .map_err(|e| GuardError::Source(e.to_string()))?;
            let program = crate::program_registry::fetch(&mut owner, &entry.scope.program)
                .map_err(|e| GuardError::Source(e.to_string()))?;
            if program.scope().report_revision() != caller.revision
                || !crate::plan::authority::coordination::pass::stop_permitted(
                    &mut owner,
                    &program,
                    caller.session_id,
                    &report,
                )
                .map_err(|_| GuardError::Source("M07 settlement readback unavailable".into()))?
                || started.elapsed() >= timeout
            {
                return Err(GuardError::Source(
                    "No current settled coordinator pass".into(),
                ));
            }
            if caller.halt.is_none() {
                return Ok(HookOutput::state(report.result, None));
            }
        }
        if let Some(input) = caller.halt {
            let context = crate::halt::Context {
                program: name,
                lane: &entry.coordinator,
                session: caller.session_id,
                child: None,
            };
            let evidence = halt_evidence(&report, now);
            let obligation = coordinator_open_obligation(
                &report,
                now,
                evidence.as_ref().map(|(_, eligible)| eligible),
            );
            let reason = input.check(
                &context,
                evidence.as_ref().map(|(facts, _)| facts),
                obligation.as_deref(),
            );
            let halt_verified = reason.is_none() && obligation.is_none();
            let completion_hold = (!halt_verified)
                .then(|| report.completion_hold(now))
                .flatten();
            let hold = reason.clone().or(obligation).or(completion_hold);
            let result = if hold.is_some() && report.result != super::ResultKind::Unknown {
                super::ResultKind::ActionRequired
            } else {
                report.result
            };
            return Ok(match reason {
                Some(reason) => HookOutput::block_with_state(reason, result, hold.as_deref()),
                None => caller
                    .halt
                    .and_then(|input| {
                        Declaration::parse_final_message(
                            input.last_assistant_message(),
                            Role::Coordinator,
                        )
                        .ok()
                    })
                    .as_ref()
                    .map_or_else(
                        || HookOutput::state(result, hold.as_deref()),
                        HookOutput::declared_state,
                    ),
            });
        }
        let hold = report.completion_hold(now);
        let result = if hold.is_some() && report.result != super::ResultKind::Unknown {
            super::ResultKind::ActionRequired
        } else {
            report.result
        };
        let Some(mut reason) = hold else {
            return Ok(HookOutput::state(result, None));
        };
        // Notification claims remain bounded. A suppressed or escalated reminder
        // cannot clear the completion obligation.
        if let Some(prompt) = store.claim(name, entry, &binding, caller.revision, now)? {
            reason.push('\n');
            reason.push_str(&prompt);
        }
        Ok(HookOutput::block_with_state(
            reason.clone(),
            result,
            Some(&reason),
        ))
    };
    Ok(check().unwrap_or_else(|error| {
        if let Some(input) = caller.halt {
            let _ = input.check(
                &crate::halt::Context {
                    program: name,
                    lane: &entry.coordinator,
                    session: caller.session_id,
                    child: None,
                },
                None,
                None,
            );
        }
        HookOutput::completion_unverified(error)
    }))
}

#[implements("FR-054-AC-26")]
fn coordinator_open_obligation(
    report: &Report,
    now: i64,
    eligible: Option<&std::collections::BTreeSet<String>>,
) -> Option<String> {
    let eligible = eligible.filter(|_| {
        report.result != super::ResultKind::Unknown
            && report.evidence_complete
            && report.inventory.evidence_complete
            && (0..=super::CACHE_MAX_AGE_MS)
                .contains(&now.saturating_sub(report.inventory.observed_ms))
            && report.lanes.iter().all(|lane| lane.assignments.is_some())
    });
    let Some(eligible) = eligible else {
        let inventory_current = (0..=super::CACHE_MAX_AGE_MS)
            .contains(&now.saturating_sub(report.inventory.observed_ms));
        let known_open = |ticket: &str| {
            let ticket = ticket.to_ascii_uppercase();
            inventory_current
                && !report.inventory.terminal_tickets.contains_key(&ticket)
                && (report.inventory.open_tickets.contains_key(&ticket)
                    || report.inventory.actionable_tickets.contains(&ticket))
        };
        let open_assignment = report.lanes.iter().find_map(|lane| {
            if lane.class != crate::fleet::ClassKind::Idle
                || lane.unavailable.is_some()
                || lane.pause.is_some()
            {
                return None;
            }
            lane.assignments
                .as_ref()?
                .iter()
                .find(|ticket| known_open(ticket))
                .map(|ticket| (lane, ticket))
        });
        if let Some((lane, ticket)) = open_assignment {
            return Some(format!(
                "Coordinator source evidence is incomplete; recorded assignment {ticket} is on idle lane {}. Resolve the source findings before stopping.",
                lane.lane
            ));
        }
        let idle = report.lanes.iter().find(|lane| {
            lane.class == crate::fleet::ClassKind::Idle
                && lane.unavailable.is_none()
                && lane.pause.is_none()
                && lane
                    .assignments
                    .as_ref()
                    .is_some_and(|assignments| !assignments.is_empty())
        });
        if let Some(lane) = idle {
            return Some(format!(
                "Coordinator source evidence is incomplete; idle lane {} has recorded assignments, but ticket state could not be verified. Resolve the source findings before stopping.",
                lane.lane
            ));
        }
        return Some("Coordinator staffing evidence is unavailable. Run the current coordinator check and resolve its source findings.".into());
    };
    let serviced = |ticket: &str| {
        report.lanes.iter().any(|lane| {
            lane.assignments
                .as_ref()
                .is_some_and(|assigned| assigned.iter().any(|id| id.eq_ignore_ascii_case(ticket)))
                && (working_session(lane, ticket).is_some() || active_operator_pause(lane, now))
        })
    };
    if let Some(ticket) = report
        .inventory
        .ready
        .iter()
        .chain(eligible.iter())
        .find(|ticket| eligible.contains(&ticket.to_ascii_uppercase()) && !serviced(ticket))
    {
        if let Some(lane) = report.lanes.iter().find(|lane| {
            lane.class == crate::fleet::ClassKind::Idle
                && lane.assignments.as_ref().is_some_and(|assigned| {
                    assigned.iter().any(|id| id.eq_ignore_ascii_case(ticket))
                })
        }) {
            return Some(format!(
                "{ticket} has eligible work assigned to idle lane {}. Run the current coordinator check to route that duty.",
                lane.lane
            ));
        }
        return Some(format!(
            "{ticket} has eligible work without a verified working lane. Run the current coordinator check to route that duty."
        ));
    }
    report
        .findings
        .iter()
        .find(|finding| {
            (finding.eligible || finding.escalated)
                && (finding.kind != super::ConditionKind::AssignedIdle
                    || finding.ticket.as_ref().is_none_or(|ticket| {
                        eligible.contains(&ticket.to_ascii_uppercase())
                            && !report.lanes.iter().any(|lane| {
                                lane.assignments.as_ref().is_some_and(|assigned| {
                                    assigned.iter().any(|id| id.eq_ignore_ascii_case(ticket))
                                }) && active_operator_pause(lane, now)
                            })
                    }))
        })
        .map(|finding| {
            format!(
                "Coordinator action remains open for {}. {}",
                finding.lane, finding.action
            )
        })
}

#[implements("FR-054-AC-26")]
fn active_operator_pause(lane: &super::LaneObservation, now: i64) -> bool {
    lane.pause.as_ref().is_some_and(|pause| {
        pause.at_ms <= now
            && pause.until_ms.is_none_or(|end| end > now)
            && !pause.by.eq_ignore_ascii_case(&lane.lane)
            && pause
                .reason
                .as_deref()
                .is_some_and(|reason| !reason.trim().is_empty())
    })
}

#[implements("FR-054-AC-26")]
fn working_session<'a>(lane: &'a super::LaneObservation, ticket: &str) -> Option<&'a str> {
    if lane.unavailable.is_some()
        || lane.pause.is_some()
        || lane.class != crate::fleet::ClassKind::Working
        || !lane
            .observed
            .as_deref()
            .is_some_and(|id| id.eq_ignore_ascii_case(ticket))
    {
        return None;
    }
    let signals = lane.signals.as_ref()?;
    let continuation = signals.continuation.as_ref()?;
    (signals.turn_open == Some(true) && continuation.native_complete)
        .then_some(continuation.session.as_deref())
        .flatten()
        .filter(|session| !session.trim().is_empty())
}

#[implements("FR-054-AC-26")]
fn coordinator_halt_evidence(
    report: &Report,
    now: i64,
) -> Option<(crate::halt::Facts, std::collections::BTreeSet<String>)> {
    if !report.evidence_complete || !report.inventory.evidence_complete {
        return None;
    }
    #[cfg(feature = "test-support")]
    if let Some(fixture) = super::live::test_source_fixture().ok().flatten() {
        return coordinator_halt_evidence_from_snapshot(report, &fixture.snapshot, now);
    }
    let snapshot = crate::LinearGraphQlSource::from_env()
        .and_then(crate::ReadService::open_default)
        .ok()
        .and_then(|service| service.cached_workspace_snapshot().ok().flatten())?;
    coordinator_halt_evidence_from_snapshot(report, &snapshot, now)
}

#[implements("FR-054-AC-26")]
fn coordinator_halt_evidence_from_snapshot(
    report: &Report,
    snapshot: &crate::WorkspaceSnapshot,
    now: i64,
) -> Option<(crate::halt::Facts, std::collections::BTreeSet<String>)> {
    if snapshot.fetched_at.saturating_mul(1000) != report.inventory.observed_ms {
        return None;
    }
    let issues = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    // The dispatch inventory retains all started duties for their owners.
    // Stop staffing must distinguish eligible work from a recorded dependency.
    let mut eligible = report.inventory.actionable_tickets.clone();
    for issue in &snapshot.issues {
        let ticket = issue.identifier.to_ascii_uppercase();
        if !eligible.contains(&ticket) {
            continue;
        }
        let paused = issue.project_id.as_ref().is_some_and(|id| {
            snapshot
                .projects
                .iter()
                .any(|project| &project.id == id && project.status.eq_ignore_ascii_case("paused"))
        });
        let blockers = crate::unresolved_blockers(issue, &issues).ok()?;
        if blockers
            .iter()
            .any(|blocker| !crate::work_scope::is_ticket_identifier(blocker))
        {
            return None;
        }
        if paused || !blockers.is_empty() {
            eligible.remove(&ticket);
        }
    }
    let mut facts = crate::halt::Facts::default();
    for lane in &report.lanes {
        let tickets = lane.assignments.as_ref()?;
        facts.since_ms = facts
            .since_ms
            .max(lane.scope.as_ref().map_or(0, |scope| scope.set_at_ms));
        for ticket in tickets {
            let ticket = ticket.to_ascii_uppercase();
            let item = facts.tickets.entry(ticket.clone()).or_default();
            if let Some(issue) = snapshot
                .issues
                .iter()
                .find(|issue| issue.identifier.eq_ignore_ascii_case(&ticket))
            {
                item.record_dependencies(issue, &issues);
                if issue.state_type == crate::WorkflowStateType::Completed
                    && report.inventory.terminal_tickets.get(&ticket) == Some(&issue.state_type)
                    && issue.attachments_complete
                    && issue.pull_requests.is_empty()
                    && issue.attachment_urls.is_empty()
                {
                    item.done.insert(format!("linear:{ticket}"));
                }
            }
            if let Some(session) = working_session(lane, &ticket) {
                item.builds.insert(format!("session:{session}"));
                item.builds_available = true;
            }
            if let Some(pause) = &lane.pause
                && pause.at_ms <= now
                && pause.until_ms.is_none_or(|end| end > now)
                && !pause.by.eq_ignore_ascii_case(&lane.lane)
                && pause
                    .reason
                    .as_deref()
                    .is_some_and(|reason| !reason.trim().is_empty())
            {
                item.blockers
                    .insert("OPERATOR-PAUSE".into(), format!("pause:{}", pause.at_ms));
            }
        }
    }
    Some((facts, eligible))
}

#[implements("FR-054-AC-7", "FR-054-AC-8", "FR-054-AC-12")]
fn claim_for_caller(
    name: &str,
    config: &super::Config,
    entry: &Program,
    caller: &HookCaller<'_>,
    refresh_timeout: Option<Duration>,
    reads: &HookReads<
        '_,
        impl Fn(&str, Duration) -> Result<Report, GuardError>,
        impl Fn(&Program, Duration) -> Result<Option<super::Binding>, GuardError>,
    >,
    clock: &impl Fn() -> i64,
) -> Result<HookOutput, GuardError> {
    let mut store = Store::open(&config.state_path)?;
    if let Some(timeout) = refresh_timeout {
        let started = Instant::now();
        let hint_matches = store
            .binding_hint(&entry.coordinator, name)?
            .is_some_and(|hint| hint.session_id == caller.session_id && hint.pane == caller.pane);
        let fresh = store.read(&entry.coordinator, name)?.is_some_and(|report| {
            report.scope_revision == caller.revision
                && report.binding.as_ref().is_some_and(|binding| {
                    binding.session_id == caller.session_id
                        && binding.pane == caller.pane
                        && clock() >= binding.verified_at_ms
                        && clock().saturating_sub(binding.verified_at_ms) <= super::CACHE_MAX_AGE_MS
                })
                && clock() >= report.observed_ms
                && clock().saturating_sub(report.observed_ms) <= super::CACHE_MAX_AGE_MS
        });
        if !fresh {
            if store.refresh_recent(&entry.coordinator, name, clock())? {
                return Ok(HookOutput::default());
            }
            if !hint_matches {
                let verified = (reads.verify)(entry, timeout.min(Duration::from_secs(3)))?;
                if !verified.is_some_and(|binding| {
                    binding.session_id == caller.session_id
                        && binding.pane == caller.pane
                        && clock() >= binding.verified_at_ms
                        && clock().saturating_sub(binding.verified_at_ms) <= super::CACHE_MAX_AGE_MS
                }) {
                    return Ok(HookOutput::default());
                }
            }
            let remaining = timeout.saturating_sub(started.elapsed());
            if remaining < Duration::from_secs(1) {
                return Ok(HookOutput::default());
            }
            drop(store);
            if let Err(error) = (reads.refresh)(name, remaining) {
                let _ = failure_report(name, &error.to_string());
                return Ok(HookOutput::default());
            }
            store = Store::open(&config.state_path)?;
        }
    }
    let Some(report) = store.read(&entry.coordinator, name)? else {
        return Ok(HookOutput::default());
    };
    let Some(binding) = report.binding else {
        return Ok(HookOutput::default());
    };
    let now = clock();
    if binding.session_id != caller.session_id
        || binding.pane != caller.pane
        || now < binding.verified_at_ms
        || now.saturating_sub(binding.verified_at_ms) > super::CACHE_MAX_AGE_MS
    {
        return Ok(HookOutput::default());
    }
    let Some(reason) = store.claim(name, entry, &binding, caller.revision, now)? else {
        return Ok(HookOutput::default());
    };
    Ok(HookOutput {
        decision: Some(HookDecision::Block),
        reason: Some(reason),
        system_message: coordinator_state(State::Blocked, TurnResult::Unknown, None),
    })
}

#[implements("FR-054-AC-8")]
fn capture(reader: impl Read + Send + 'static) -> mpsc::Receiver<Result<Vec<u8>, String>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = reader
            .take(MAX_REPORT_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())
            .and_then(|_| {
                if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_REPORT_BYTES {
                    Err("coordinator worker output exceeds 8 MiB".into())
                } else {
                    Ok(bytes)
                }
            });
        let _ = sender.send(result);
    });
    receiver
}

#[implements("FR-054-AC-8")]
fn supervise(program: &str, timeout: Duration) -> Result<Report, GuardError> {
    supervise_with_caller(program, timeout, None)
}

#[implements("FR-054-AC-8")]
fn supervise_with_caller(
    program: &str,
    timeout: Duration,
    request_caller: Option<&str>,
) -> Result<Report, GuardError> {
    let started = Instant::now();
    let (config, name, entry) = super::load_within(program, timeout)?;
    let kind = if request_caller.is_some() {
        "hook"
    } else {
        "check"
    };
    let mut store = Store::open(&config.state_path)?;
    let attempt = match store.collection(
        &entry,
        &name,
        kind,
        timeout.saturating_sub(started.elapsed()),
    )? {
        super::store::Collection::Start(id) => id,
        super::store::Collection::Join(id) => {
            return store.joined(&id, timeout.saturating_sub(started.elapsed()));
        }
    };
    let executable =
        std::env::current_exe().map_err(|error| GuardError::Source(error.to_string()))?;
    let timeout = timeout.saturating_sub(started.elapsed());
    if timeout < Duration::from_secs(1) {
        store.failed(&attempt)?;
        return Err(GuardError::Source(
            "check deadline exhausted before source worker launch".into(),
        ));
    }
    let mut command = worker_command(executable, program, timeout, request_caller);
    command.env("IX_BOARD_COORDINATOR_ATTEMPT", &attempt);
    let outcome = supervise_command(command, timeout);
    if outcome.as_ref().is_err()
        || outcome
            .as_ref()
            .is_ok_and(|report| report.generation.as_ref() != Some(&attempt))
    {
        store.failed(&attempt)?;
    }
    outcome
}

fn worker_command(
    executable: std::path::PathBuf,
    program: &str,
    timeout: Duration,
    request_caller: Option<&str>,
) -> ProcessCommand {
    let mut command = ProcessCommand::new(executable);
    command.args(worker_args(program, timeout));
    command.env_remove("IX_BOARD_REQUEST_CALLER");
    if let Some(request_caller) = request_caller {
        command.env("IX_BOARD_REQUEST_CALLER", request_caller);
    }
    command
}

/// The command line of the check worker the supervisor starts: its `--timeout` is the worker
/// budget, not the supervisor's deadline.
#[implements("FR-054-AC-8")]
fn worker_args(program: &str, timeout: Duration) -> Vec<String> {
    [
        "coordinator",
        "check",
        "--program",
        program,
        "--timeout",
        &format!("{}s", worker_budget(timeout).as_secs()),
        "--deadline-worker",
        "--json",
    ]
    .map(str::to_owned)
    .to_vec()
}

/// The bounded phase budget leaves a reserve of a sixth (at most five seconds) for the enclosing
/// worker or supervisor to write and return its report before the outer deadline.
#[implements("FR-054-AC-8")]
fn worker_budget(timeout: Duration) -> Duration {
    let reserve = (timeout / 6).min(Duration::from_secs(5));
    timeout
        .saturating_sub(reserve)
        .max(Duration::from_secs(1))
        .min(timeout)
}

#[implements("FR-054-AC-8")]
fn supervise_command(command: ProcessCommand, timeout: Duration) -> Result<Report, GuardError> {
    let output = supervise_output(command, timeout)?;
    let report: Report = serde_json::from_slice(&output.stdout)
        .map_err(|error| GuardError::Source(format!("worker report invalid: {error}")))?;
    if report.schema_version != SCHEMA_VERSION || output.code != Some(i32::from(report.exit_code()))
    {
        return Err(GuardError::Source(
            "worker report schema or exit contract mismatch".into(),
        ));
    }
    Ok(report)
}

struct WorkerOutput {
    code: Option<i32>,
    stdout: Vec<u8>,
}

#[implements("FR-054-AC-8", "FR-054-AC-11")]
fn supervise_output(
    mut command: ProcessCommand,
    timeout: Duration,
) -> Result<WorkerOutput, GuardError> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or_else(|| GuardError::Source("deadline outside supported clock range".into()))?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .spawn()
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let stdout = capture(
        child
            .stdout
            .take()
            .ok_or_else(|| GuardError::Source("worker stdout unavailable".into()))?,
    );
    let stderr = capture(
        child
            .stderr
            .take()
            .ok_or_else(|| GuardError::Source("worker stderr unavailable".into()))?,
    );
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                kill_group(child.id());
                let out = stdout.recv_timeout(deadline.saturating_duration_since(Instant::now()));
                let err = stderr.recv_timeout(deadline.saturating_duration_since(Instant::now()));
                let stderr = err
                    .map_err(|_| {
                        GuardError::Source("worker diagnostics incomplete before deadline".into())
                    })?
                    .map_err(GuardError::Source)?;
                let _ = std::io::stderr().write_all(&stderr);
                let stdout = match out {
                    Ok(Ok(stdout)) => stdout,
                    _ => {
                        return Err(GuardError::Source(
                            "worker output incomplete before deadline".into(),
                        ));
                    }
                };
                return Ok(WorkerOutput {
                    code: status.code(),
                    stdout,
                });
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => break,
        }
    }
    kill_group(child.id());
    let _ = child.kill();
    let _ = child.wait();
    if let Ok(Ok(stderr)) = stderr.recv_timeout(Duration::from_millis(250)) {
        let _ = std::io::stderr().write_all(&stderr);
    }
    Err(GuardError::Source(
        "check deadline exceeded; sources incomplete".into(),
    ))
}

#[implements("FR-054-AC-8")]
fn kill_group(id: u32) {
    #[cfg(unix)]
    if let Ok(raw) = i32::try_from(id)
        && let Some(pid) = rustix::process::Pid::from_raw(raw)
    {
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook_input::MAX_HOOK_BYTES;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-054-AC-8")]
    fn the_worker_budget_leaves_the_supervisor_time_to_receive_the_report() {
        assert_eq!(
            worker_budget(Duration::from_secs(30)),
            Duration::from_secs(25)
        );
        assert_eq!(
            worker_budget(Duration::from_secs(120)),
            Duration::from_secs(115)
        );
        assert_eq!(
            worker_budget(Duration::from_secs(12)),
            Duration::from_secs(10)
        );
        let source_budget = worker_budget(Duration::from_secs(25));
        assert!(
            source_budget > Duration::from_secs(20) && source_budget < Duration::from_secs(21),
            "source collection leaves the worker time to report a bounded failure"
        );
        assert_eq!(
            worker_budget(Duration::from_secs(1)),
            Duration::from_secs(1)
        );
        let args = worker_args("QSL", Duration::from_secs(30));
        let at = args.iter().position(|arg| arg == "--timeout").unwrap();
        assert_eq!(
            args[at + 1],
            "25s",
            "the worker is not given the whole deadline"
        );
    }

    #[test]
    #[trace("FR-054-AC-8")]
    fn only_hook_refresh_workers_receive_the_hook_request_caller_label() {
        let executable = std::path::PathBuf::from("ix-board-test");
        let hook = worker_command(
            executable.clone(),
            "AIDLC",
            Duration::from_secs(30),
            Some("coordinator.hook.refresh"),
        );
        assert_eq!(
            hook.get_envs()
                .find(|(key, _)| *key == "IX_BOARD_REQUEST_CALLER")
                .and_then(|(_, value)| value),
            Some(std::ffi::OsStr::new("coordinator.hook.refresh"))
        );

        let check = worker_command(executable, "AIDLC", Duration::from_secs(30), None);
        assert_eq!(
            check
                .get_envs()
                .find(|(key, _)| *key == "IX_BOARD_REQUEST_CALLER")
                .and_then(|(_, value)| value),
            None
        );
    }

    #[test]
    #[trace("FR-054-AC-7", "FR-054-AC-8")]
    fn hook_accepts_additive_common_fields_but_refuses_bad_input() {
        let input = br#"{"hook_event_name":"Stop","session_id":"session","stop_hook_active":true,"cwd":"/scope","permission_mode":"default","future_field":{}}"#;
        let parsed = read_hook_input(std::io::Cursor::new(input.to_vec()))
            .expect("additive Claude envelope");
        assert!(parsed.stop_hook_active);
        assert_eq!(parsed.session_id, "session");
        assert!(read_hook_input(std::io::Cursor::new(b"{not-json}".to_vec())).is_err());
        assert!(
            read_hook_input(std::io::Cursor::new(vec![
                b'x';
                usize::try_from(
                    MAX_HOOK_BYTES + 1
                )
                .expect("small input bound")
            ]))
            .is_err()
        );
    }

    #[test]
    #[trace("FR-054-AC-8")]
    fn supervisor_cancels_a_nonresponsive_source_process() {
        let mut command = ProcessCommand::new("sleep");
        command.arg("30");
        assert!(matches!(
            supervise_command(command, Duration::from_millis(40)),
            Err(GuardError::Source(_))
        ));
    }

    #[test]
    #[trace("FR-054-AC-7", "FR-054-AC-8")]
    fn an_open_stdin_pipe_cannot_hold_the_stop_hook() {
        struct OpenPipe(mpsc::Receiver<()>);
        impl Read for OpenPipe {
            fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
                let _ = self.0.recv();
                Ok(0)
            }
        }
        let (release, blocked) = mpsc::sync_channel(1);
        let result = read_hook_input(OpenPipe(blocked));
        drop(release);
        assert!(matches!(result, Err(GuardError::Input(_))));
    }

    #[test]
    #[trace("FR-054-AC-7")]
    fn a_main_custom_agent_reaches_identity_checks_but_a_subagent_does_not() {
        for agent_id in [None, Some("")] {
            let input = serde_json::json!({
                "hook_event_name": "Stop",
                "session_id": "coordinator-session",
                "agent_type": "program-manager",
                "agent_id": agent_id,
                "stop_hook_active": false,
            });
            let parsed = read_hook_input(std::io::Cursor::new(input.to_string().into_bytes()))
                .expect("main --agent hook envelope");
            assert!(
                is_main_stop(&parsed),
                "agent_type labels a main custom agent too"
            );
        }
        let input = br#"{"hook_event_name":"Stop","session_id":"coordinator-session","agent_type":"worker","agent_id":"child-session"}"#;
        let parsed =
            read_hook_input(std::io::Cursor::new(input.to_vec())).expect("subagent envelope");
        assert!(
            !is_main_stop(&parsed),
            "child identity cannot claim the coordinator reminder"
        );
    }
}

#[cfg(test)]
#[path = "refresh_tests.rs"]
mod refresh_tests;
