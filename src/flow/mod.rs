// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow check` and `flow replay` (FR-071).
//!
//! Two layers. [`pack`], [`fsl`], [`evaluate`] and [`replay`] take any rule pack and any facts
//! and know neither a rule nor a fact by name; [`evaluate::evaluate`] is the entry. `observe`
//! is one fact source, a program's pull requests; the program's plan adds the facts it holds
//! ([`crate::plan::facts`]). Another source fills
//! [`evaluate::Subject`]s and calls the same function.

pub mod batch_report;
pub mod check;
pub mod evaluate;
pub mod extract;
pub mod fsl;
mod hosts;
pub mod log;
pub mod measured;
#[cfg(test)]
mod measured_tests;
pub mod measures;
pub mod metrics;
pub(crate) mod observe;
pub mod pack;
mod path_evidence;
pub mod replay;
pub mod report;
pub(crate) mod review_evidence;
pub mod round;
pub(crate) mod samples;
pub(crate) mod sources;
#[cfg(test)]
mod tests;
pub mod ticket_report;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Subcommand};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use fsl::Evaluator;
use pack::Pack;

/// Why a flow command stopped without a result.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowCode {
    /// The rule pack or a case is missing or malformed.
    Pack,
    /// The `fsl` binary cannot be run.
    Evaluator,
    /// The program cannot be resolved.
    Program,
    /// An `fsl` run gave no answer.
    Run,
    /// No repository could be read.
    Source,
    /// The observation log could not be read or written.
    Log,
}

impl FlowCode {
    /// The process exit status, per the exit table of FR-071.
    #[must_use]
    pub fn exit(self) -> u8 {
        match self {
            Self::Pack | Self::Evaluator | Self::Program => 3,
            Self::Run | Self::Source | Self::Log => 4,
        }
    }
}

/// A failure with its stable code.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct FlowError {
    /// Stable code.
    #[serde(rename = "error")]
    pub code: FlowCode,
    /// What happened.
    pub message: String,
}

impl FlowError {
    pub(crate) fn new(code: FlowCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// The name of ix-build's durable records as a source.
pub(crate) const BUILD_RECORDS: &str = "builds.jsonl";
/// The name of the collector's durable token records as a source.
pub(crate) const TOKEN_RECORDS: &str = "durable token records";
/// The name of the tracker's review records as a source.
pub(crate) const REVIEW_RECORDS: &str = "review records";
/// The name of the pull requests attached to a ticket as a source.
pub(crate) const TICKET_PULLS: &str = "ticket attachments";
/// The name of the observation log as a source.
pub(crate) const OBSERVATION_LOG: &str = "observation log";

/// A source that could not be read.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Unavailable {
    /// The source.
    pub source: String,
    /// Why it was not read.
    pub reason: String,
}

/// What a command that cannot do without a pack says when none is named.
pub(crate) const NO_PACK: &str = "no rule pack: name its directory with --pack or IX_BOARD_FLOW_PACK, or declare `[flow] pack` in the configuration file";

const EXIT_HELP: &str = "\
Exit status:
  0  replay: every result matched   check: every rule holds and every source was read
  1  replay: a result differs       check: a rule is broken or cannot be told, or a source
                                           was not read
  3  the pack, a case, the program or the fsl binary is missing or invalid
  4  an fsl run failed, no repository could be read, or the log could not be written";

/// Flow rule commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run the pack's rules on its recorded cases and compare with the results they expect.
    #[command(after_help = EXIT_HELP)]
    Replay(PackArgs),
    /// Report which open and recently merged changes of a program break a rule of the pack.
    #[command(after_help = EXIT_HELP)]
    Check(CheckArgs),
    /// Print the pack's measures against their targets, the bottlenecks and each owner's standing from a log.
    #[command(after_help = report::EXIT_HELP)]
    Report(report::ReportArgs),
    /// Print each ticket's time per stage, builds, review rounds and tokens, with "not recorded" where there is no record.
    #[command(after_help = ticket_report::EXIT_HELP)]
    TicketReport(ticket_report::TicketReportArgs),
    /// Print each batch of a program's plan: time, builds, reviews, tokens, files and risk level, planned next to actual.
    #[command(after_help = batch_report::EXIT_HELP)]
    BatchReport(batch_report::BatchReportArgs),
    /// Make one improvement round of a program: measures by risk level, logjams, re-plans and rule-change proposals with their evidence, and the effect of the earlier round's; append it to the store with --record.
    #[command(after_help = round::EXIT_HELP)]
    Round(round::RoundArgs),
    /// Read a program's general metrics over the last window, compare each with the program's own baseline, flag one that is worse than its limit and tighten the limits that better work has held; append the reading to the store with --record.
    #[command(after_help = metrics::EXIT_HELP)]
    Metrics(metrics::MetricsArgs),
    /// Check saved Prometheus query results and nightly trace extracts against the pack's rules.
    #[command(after_help = EXIT_HELP)]
    Snapshot(SnapshotArgs),
    /// Write the nightly trace extract of a program's coordinator from its check-in log.
    #[command(after_help = EXIT_HELP)]
    ExtractTraces(extract::ExtractArgs),
}

/// `flow snapshot` inputs.
#[derive(Args, Debug)]
pub struct SnapshotArgs {
    /// A `flow-metrics/1` file of saved Prometheus instant-query responses; repeatable.
    #[arg(long, value_name = "FILE")]
    pub metrics: Vec<PathBuf>,
    /// A `flow-traces/1` nightly trace extract; repeatable.
    #[arg(long, value_name = "FILE")]
    pub traces: Vec<PathBuf>,
    /// Record observation-only judgements in this program's private audit stream.
    #[arg(long, value_name = "PROGRAM")]
    pub audit_program: Option<String>,
    /// The pack and the evaluator.
    #[command(flatten)]
    pub pack: PackArgs,
}

/// Where the pack is, for every command that reads one.
#[derive(Args, Clone, Debug, Default)]
pub struct PackDir {
    /// Rule pack directory.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_FLOW_PACK")]
    pub pack: Option<PathBuf>,
}

impl PackDir {
    /// Loads the pack the flag or the environment names, else the one the configuration file
    /// declares (`[flow] pack = "<dir>"`); `None` when none does.
    ///
    /// # Errors
    ///
    /// The named pack is missing or malformed, or the configuration file is unreadable or
    /// declares `[flow] pack` as something other than a directory name.
    #[implements("FR-071-AC-1", "FR-067-AC-9", "FR-067-AC-13")]
    pub fn load(&self) -> Result<Option<Pack>, FlowError> {
        self.load_with(declared_config)
    }

    /// [`Self::load`] with the configuration file read by `config`, which is called only when
    /// neither the flag nor the environment names a pack.
    fn load_with(
        &self,
        config: impl FnOnce() -> Result<Option<toml::Value>, FlowError>,
    ) -> Result<Option<Pack>, FlowError> {
        let config = if self.pack.is_some() { None } else { config()? };
        self.resolved(config.as_ref())?
            .as_deref()
            .map(Pack::load)
            .transpose()
    }

    /// The directory of the pack: the flag or environment, else `[flow] pack` of `config`.
    fn resolved(&self, config: Option<&toml::Value>) -> Result<Option<PathBuf>, FlowError> {
        if self.pack.is_some() {
            return Ok(self.pack.clone());
        }
        let Some(declared) = config.and_then(|config| config.get("flow")?.get("pack")) else {
            return Ok(None);
        };
        declared
            .as_str()
            .map(|dir| Some(PathBuf::from(dir)))
            .ok_or_else(|| {
                FlowError::new(
                    FlowCode::Pack,
                    "[flow] pack in the configuration file must be a directory name",
                )
            })
    }
}

/// The configuration file. Unit tests read none, so a host's own settings never change them.
#[cfg(not(test))]
fn declared_config() -> Result<Option<toml::Value>, FlowError> {
    crate::settings::load().map_err(|error| FlowError::new(FlowCode::Pack, error.to_string()))
}

#[cfg(test)]
#[allow(clippy::unnecessary_wraps)]
fn declared_config() -> Result<Option<toml::Value>, FlowError> {
    Ok(None)
}

/// Where the pack and the evaluator are.
#[derive(Args, Debug)]
pub struct PackArgs {
    /// The pack.
    #[command(flatten)]
    pub dir: PackDir,
    /// The fsl binary: a path, or a name on PATH.
    #[arg(long, value_name = "PATH", env = "IX_BOARD_FSL", default_value = "fsl")]
    pub fsl: PathBuf,
}

/// `flow check` inputs.
#[derive(Args, Debug)]
pub struct CheckArgs {
    /// The program whose repositories are checked.
    #[arg(long)]
    pub program: String,
    /// Also check changes merged within this time, such as 24h.
    #[arg(long, default_value = "24h", value_parser = crate::agents::parse_duration)]
    pub merged_within: u64,
    /// Record observation-only judgements in the program's private audit stream.
    #[arg(long)]
    pub audit: bool,
    /// The pack and the evaluator.
    #[command(flatten)]
    pub pack: PackArgs,
}

impl PackArgs {
    /// Loads the pack the flag or the environment names, and finds the evaluator.
    #[implements("FR-071-AC-1")]
    fn open(&self) -> Result<(Pack, Evaluator), FlowError> {
        let pack = self
            .dir
            .load()?
            .ok_or_else(|| FlowError::new(FlowCode::Pack, NO_PACK))?;
        Ok((pack, Evaluator::open(&self.fsl)?))
    }
}

#[implements(
    "FR-071-AC-1",
    "FR-071-AC-8",
    "FR-071-AC-9",
    "FR-073-AC-5",
    "FR-075-AC-15"
)]
fn check_live(args: &CheckArgs, json: bool) -> Result<bool, FlowError> {
    let started = std::time::Instant::now();
    let (pack, evaluator) = match args.pack.open() {
        Ok(opened) => opened,
        Err(error) => {
            if args.audit
                && let Ok(program) = resolve_program(&args.program)
            {
                log::SnapshotAudit::new(&program, "live_program").record_failure(&error);
            }
            return Err(error);
        }
    };
    let mut store = crate::program_registry::connect()
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))?;
    let program = crate::program_registry::fetch(&mut store, &args.program)
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))?;
    let mut audit = args
        .audit
        .then(|| log::SnapshotAudit::new(&program, "live_program"));
    let result = (|| {
        let report = live_report(args, &mut store, &program, &pack, evaluator)?;
        if let Some(audit) = &mut audit {
            audit.input_verified = report.unavailable.is_empty();
            log::audit_snapshot(
                audit,
                &pack,
                &report.evaluator,
                &report.assessment,
                &report.unavailable,
                &report.observed_at,
                started.elapsed(),
            )?;
        }
        print(&report, report.render_text(), json);
        Ok(report.clean()
            && (!args.audit || (!pack.rules.is_empty() && !report.assessment.subjects.is_empty())))
    })();
    if let (Some(audit), Err(error)) = (audit, &result) {
        audit.record_failure(error);
    }
    result
}

#[implements("FR-071-AC-8", "FR-071-AC-9", "FR-075-AC-15")]
fn live_report(
    args: &CheckArgs,
    store: &mut dyn crate::program_store::ProgramStore,
    program: &crate::program_registry::ProgramDefinition,
    pack: &Pack,
    evaluator: Evaluator,
) -> Result<check::CheckReport, FlowError> {
    let program_id = crate::factory::model::ProgramId::new(program.name())
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))?;
    let events = crate::factory::log::FactoryLog::new(store, &program_id)
        .read()
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let observed_at = crate::work_scope::now_ms().div_euclid(1000);
    let window = i64::try_from(args.merged_within).unwrap_or(i64::MAX);
    let repositories = program.repositories();
    let mut unavailable = Vec::new();
    let github = sources::github();
    let evidence = sources::live(
        &github,
        &repositories,
        observed_at,
        window,
        false,
        None,
        None,
        &mut unavailable,
    )?;
    let required = crate::review::ready::declared(pack);
    let mut subjects = observe::observe(&evidence, &required);
    crate::plan::facts::supply_with_events(
        &program.scope().plan,
        &events,
        pack,
        &mut subjects,
        observed_at,
    );
    Ok(check::CheckReport {
        format: "flow-check/1",
        program: program.name().to_owned(),
        observed_at: pack::time_text(observed_at),
        merged_within_seconds: args.merged_within,
        repositories,
        pack: pack.into(),
        assessment: evaluate::evaluate(pack, &evaluator, subjects)?,
        evaluator,
        unavailable,
    })
}

fn resolve_program(name: &str) -> Result<crate::program_registry::ProgramDefinition, FlowError> {
    crate::program_registry::resolve_configured(name)
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))
}

/// What `flow check` reads of a program's changes, for a caller that acts on it.
pub struct ObservedChanges {
    /// One subject for each pull request, with the facts of the program's plan given where its
    /// sources gave none.
    pub subjects: Vec<evaluate::Subject>,
    /// The head commit of each pull request, by subject id.
    pub heads: std::collections::BTreeMap<String, String>,
    /// The description of each pull request, by subject id.
    pub bodies: std::collections::BTreeMap<String, String>,
    /// The pull requests that are merged, by subject id.
    pub merged: std::collections::BTreeSet<String>,
    /// Tracker completion dates per ticket, before pull-request facts combine several tickets.
    pub completed: Result<std::collections::BTreeMap<String, Option<String>>, String>,
    /// What this run left for a later one.
    pub deferred: observe::Deferred,
}

/// The subjects `flow check` would evaluate for `repositories`, and the heads of their pull
/// requests. Reads GitHub, the tracker and the relay.
///
/// # Errors
///
/// No repository could be read.
pub fn observe_changes(
    pack: &Pack,
    plan: &crate::plan::document::Plan,
    repositories: &[String],
    merged_within: i64,
) -> Result<ObservedChanges, FlowError> {
    let github = sources::github();
    observe_changes_with_events(
        pack,
        plan,
        &[],
        repositories,
        merged_within,
        &github,
        sources::TrackerObservation::default(),
    )
}

/// Observes changes while supplying plan facts from the factory event log.
pub(crate) fn observe_changes_with_events(
    pack: &Pack,
    plan: &crate::plan::document::Plan,
    events: &[crate::factory::event::Event],
    repositories: &[String],
    merged_within: i64,
    github: &crate::fleet::github::PullRequestReads,
    tracker: sources::TrackerObservation<'_>,
) -> Result<ObservedChanges, FlowError> {
    let observed_at = crate::work_scope::now_ms().div_euclid(1000);
    let mut unavailable = Vec::new();
    let evidence = sources::live(
        github,
        repositories,
        observed_at,
        merged_within,
        tracker.cached_only,
        tracker.linear_source,
        tracker.cache_path,
        &mut unavailable,
    )?;
    let github_failures = unavailable
        .iter()
        .filter(|failure| failure.source.starts_with("GitHub pull requests of "))
        .map(|failure| format!("{}: {}", failure.source, failure.reason))
        .collect::<Vec<_>>();
    if !github_failures.is_empty() {
        return Err(FlowError::new(
            FlowCode::Source,
            format!(
                "guarded GitHub observation was incomplete: {}",
                github_failures.join("; ")
            ),
        ));
    }
    let required = crate::review::ready::declared(pack);
    let mut subjects = observe::observe(&evidence, &required);
    crate::plan::facts::supply_with_events(plan, events, pack, &mut subjects, observed_at);
    let heads = evidence
        .pull_requests
        .iter()
        .map(|read| {
            (
                format!("{}#{}", read.pr.repository, read.pr.number),
                read.pr.head.clone(),
            )
        })
        .collect();
    let bodies = evidence
        .pull_requests
        .iter()
        .map(|read| {
            (
                format!("{}#{}", read.pr.repository, read.pr.number),
                read.pr.body.clone(),
            )
        })
        .collect();
    let merged = evidence
        .pull_requests
        .iter()
        .filter(|read| read.pr.merged_at.is_some())
        .map(|read| format!("{}#{}", read.pr.repository, read.pr.number))
        .collect();
    let completed = evidence
        .snapshot
        .as_ref()
        .map_err(Clone::clone)
        .map(|snapshot| {
            snapshot
                .issues
                .iter()
                .filter(|issue| issue.state_type == crate::WorkflowStateType::Completed)
                .map(|issue| (issue.identifier.clone(), issue.completed_at.clone()))
                .collect()
        });
    Ok(ObservedChanges {
        completed,
        subjects,
        heads,
        bodies,
        merged,
        deferred: evidence.deferred,
    })
}

#[implements("FR-073-AC-4")]
fn check_snapshots(args: &SnapshotArgs, json: bool) -> Result<bool, FlowError> {
    let program = args
        .audit_program
        .as_deref()
        .map(resolve_program)
        .transpose()?;
    let mut audit = program
        .as_ref()
        .map(|program| log::SnapshotAudit::new(program, snapshot_input_classes(args)));
    let result = check_snapshots_for(args, audit.as_mut(), json);
    if let (Some(audit), Err(error)) = (audit, &result) {
        audit.record_failure(error);
    }
    result
}

#[implements("FR-073-AC-5")]
fn snapshot_input_classes(args: &SnapshotArgs) -> &'static str {
    match (args.metrics.is_empty(), args.traces.is_empty()) {
        (false, false) => "metrics_and_traces",
        (false, true) => "metrics",
        (true, false) => "traces",
        (true, true) => "none",
    }
}

fn check_snapshots_for(
    args: &SnapshotArgs,
    mut audit: Option<&mut log::SnapshotAudit<'_>>,
    json: bool,
) -> Result<bool, FlowError> {
    if args.metrics.is_empty() && args.traces.is_empty() {
        return Err(FlowError::new(
            FlowCode::Source,
            "no snapshot: name one with --metrics or --traces",
        ));
    }
    if audit.is_some() && (!args.metrics.is_empty() || args.traces.is_empty()) {
        return Err(FlowError::new(
            FlowCode::Source,
            "audited snapshots require trace-only, program-scoped inputs",
        ));
    }
    let (pack, evaluator) = args.pack.open()?;
    let started = std::time::Instant::now();
    let observed_at = crate::work_scope::now_ms().div_euclid(1000);
    let report = measured::check_for_program(
        &pack,
        evaluator,
        &args.metrics,
        &args.traces,
        observed_at,
        audit.as_deref_mut(),
    )?;
    if let Some(audit) = audit.as_ref() {
        log::audit_snapshot(
            audit,
            &pack,
            &report.evaluator,
            &report.assessment,
            &report.unavailable,
            &report.observed_at,
            started.elapsed(),
        )?;
    }
    print(&report, report.render_text(), json);
    Ok(report.clean()
        && (audit.is_none() || (!pack.rules.is_empty() && !report.assessment.subjects.is_empty())))
}

fn extract_traces(args: &extract::ExtractArgs) -> Result<bool, FlowError> {
    let document = extract::extract(args, crate::work_scope::now_ms().div_euclid(1000))?;
    extract::write(&args.out, &document)?;
    println!("{}", args.out.display());
    Ok(true)
}

fn print(report: &impl Serialize, text: String, json: bool) {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(report).unwrap_or_default()
        );
    } else {
        println!("{text}");
    }
}

/// Runs a flow command and prints its result.
pub fn run(command: Command, json: bool) -> ExitCode {
    let clean = match command {
        Command::Replay(args) => args
            .open()
            .and_then(|(pack, evaluator)| replay::replay(&pack, &evaluator))
            .map(|report| {
                print(&report, report.render_text(), json);
                report.mismatched == 0
            }),
        Command::Check(args) => check_live(&args, json),
        Command::Report(args) => report::run(&args, json),
        Command::TicketReport(args) => ticket_report::run(&args, json),
        Command::BatchReport(args) => batch_report::run(&args, json),
        Command::Round(args) => round::run(&args, json),
        Command::Metrics(args) => metrics::run(&args, json),
        Command::Snapshot(args) => check_snapshots(&args, json),
        Command::ExtractTraces(args) => extract_traces(&args),
    };
    match clean {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            if json {
                println!("{}", serde_json::to_string(&error).unwrap_or_default());
            }
            eprintln!("{error}");
            ExitCode::from(error.code.exit())
        }
    }
}
