// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board factory ingest|log|replay` (FR-088).

use std::{collections::BTreeSet, path::PathBuf, process::ExitCode};

use clap::{Args, Subcommand};
use ix_trace_rs::implements;

use super::{
    error::{FactoryError, FactoryErrorCode},
    fold::{Cut, FoldKind, FoldRules, Replay, check_unambiguous, replay},
    ingest::{
        Adapter, BuildEvents, BuildRecords, ControllerRecords, HostCapacity, IngestReport,
        LaneRecords, ReviewRecords, TokenRecords, ingest, repo::RepoEvents, tracker::TrackerEvents,
    },
    log::FactoryLog,
    model::{BatchName, GroupName, ProgramId, Repository, Source, Subject, Ticket, Timestamp},
};
use crate::{
    flow::pack::Pack,
    plan::{
        lifecycle::Lifecycle,
        rules::{Fsl, KindRules, PackDirs, RuleRunner},
    },
    program_registry,
    program_store::RelayStore,
    work_scope::now_ms,
};

const EXIT_HELP: &str = "\
Exit status:
  0  done
  1  done, and a source was not read
  2  advance is disabled or replay refused the write
  3  an unknown program, source, pack or lifecycle
  4  the log or a source file cannot be read or written, or an event was refused";

/// `factory`: the program's event log.
#[derive(Args, Debug)]
#[command(after_help = EXIT_HELP)]
pub struct Command {
    #[command(subcommand)]
    action: Action,
}

#[derive(Debug, Subcommand)]
enum Action {
    /// Read the sources and append the facts they give to the log.
    Ingest(IngestArgs),
    /// Print the log, one event a line.
    Log(LogArgs),
    /// Fold the log into the state of every subject, as of a time.
    Replay(ReplayArgs),
    /// Record missing replay moves in the plan (off by default, requires [factory] advance).
    Advance(AdvanceArgs),
    /// Read the plan, waves and event evidence without changing the program.
    View(ViewArgs),
    /// Schedule the open work and optionally save the forecast as issued.
    Forecast(ForecastArgs),
}

#[derive(Args, Debug)]
struct ForecastArgs {
    /// The program.
    #[arg(long)]
    program: String,
    /// Save the immutable forecast and append its id to the log.
    #[arg(long, conflicts_with_all = ["order", "scenario", "compare"])]
    issue: bool,
    /// Replay a priority order (a JSON list of item ids). Repeat for alternatives.
    #[arg(long, value_name = "FILE")]
    order: Vec<PathBuf>,
    /// Replay alternative capacity from a JSON scenario without issuing a forecast.
    #[arg(long, value_name = "FILE", requires = "operation_model")]
    scenario: Option<PathBuf>,
    /// Put other plans beside the plan as it is, for one finish, from a JSON question.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["order", "scenario"])]
    compare: Option<PathBuf>,
    /// Use the versioned operation forecast and its separate issue archive.
    #[arg(long)]
    operation_model: bool,
    /// Seed of the bootstrap.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Number of replays.
    #[arg(long,default_value_t=super::forecast::RUNS,value_parser=clap::value_parser!(u32).range(1000..))]
    runs: u32,
    #[command(flatten)]
    packs: PackDirs,
    #[command(flatten)]
    more: FactoryPacks,
}

#[derive(Args, Debug)]
struct IngestArgs {
    /// The program.
    #[arg(long)]
    program: String,
    /// A source to read; repeat for several. Without it, every source that has an adapter.
    #[arg(long = "source", value_name = "NAME")]
    sources: Vec<String>,
    /// Also read each source's history this far back, such as 24h or 7d.
    #[arg(long, value_name = "DURATION", value_parser = parse_duration)]
    since: Option<u64>,
    /// ix-build's `build-events.jsonl`; default `~/.ix/ix-build/state/build-events.jsonl`.
    #[arg(long, value_name = "FILE")]
    build_events: Option<PathBuf>,
    /// ix-build's durable `builds.jsonl` records.
    #[arg(long, value_name = "FILE")]
    build_records: Option<PathBuf>,
    /// ix-build's `host-capacity/1` samples.
    #[arg(long, value_name = "FILE")]
    host_capacity: Option<PathBuf>,
    /// Session-cost state file; its adjacent finalized records file is read.
    #[arg(long, value_name = "FILE")]
    token_state: Option<PathBuf>,
    /// This host's fleet assignment ledger. Defaults to IX_BOARD_LEDGER_PATH or the fleet ledger.
    #[arg(long, value_name = "FILE")]
    lane_ledger: Option<PathBuf>,
    /// Shared controller observation records. Defaults to IX_BOARD_FACTORY_CONTROLLER_RECORDS.
    #[arg(long, value_name = "FILE")]
    controller_records: Option<PathBuf>,
}

const SECONDS_PER_DAY: u64 = 86_400;

/// Parses an ingest duration, including day values such as `7d`.
pub(crate) fn parse_duration(text: &str) -> Result<u64, String> {
    match text.trim().strip_suffix('d') {
        Some(days) => days
            .parse::<u64>()
            .ok()
            .filter(|days| *days > 0)
            .and_then(|days| days.checked_mul(SECONDS_PER_DAY))
            .ok_or_else(|| format!("duration {text:?} must be a positive number of days")),
        None => crate::agents::parse_duration(text).map_err(|error| format!("{error}, or d")),
    }
}

#[derive(Args, Debug)]
struct LogArgs {
    /// The program.
    #[arg(long)]
    program: String,
    /// Only the events of this source.
    #[arg(long, value_name = "NAME")]
    source: Option<String>,
}

#[derive(Args, Debug)]
struct ViewArgs {
    #[command(flatten)]
    replay: ReplayArgs,
    /// Limit the view to named sections. Repeat to combine.
    #[arg(long = "section", value_name = "NAME")]
    sections: Vec<super::view::Section>,
    /// Include batch grouping and activities. Live views use cached tracker metadata.
    #[arg(long)]
    gantt_details: bool,
    /// Request the version 2 operation projection.
    #[arg(long)]
    operation_model: bool,
    /// Include live batch analyses, lane evidence and open work outside batches.
    #[arg(long, conflicts_with_all = ["at", "known_at"])]
    planning_details: bool,
}

#[derive(Args, Debug)]
pub(super) struct AdvanceArgs {
    /// The program.
    #[arg(long)]
    pub(super) program: String,
    /// Advance an original forecast or improvement owner decision.
    #[arg(long, value_enum, requires = "subject")]
    pub(super) owner_step: Option<OwnerStep>,
    /// Exact forecast or intervention subject for the owner decision.
    #[arg(long, requires = "owner_step")]
    pub(super) subject: Option<String>,
    #[command(flatten)]
    pub(super) packs: PackDirs,
    #[command(flatten)]
    pub(super) more: FactoryPacks,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub(super) enum OwnerStep {
    Forecast,
    Improvement,
}

#[derive(Args, Debug)]
struct ReplayArgs {
    /// The program.
    #[arg(long)]
    program: String,
    /// Only the events that happened by this time, RFC 3339.
    #[arg(long, value_name = "TIME")]
    at: Option<String>,
    /// Only the events the log had by this time, RFC 3339; default now.
    #[arg(long, value_name = "TIME")]
    known_at: Option<String>,
    #[command(flatten)]
    packs: PackDirs,
    #[command(flatten)]
    more: FactoryPacks,
}

/// The packs of the subjects the plan does not hold.
#[derive(Args, Debug, Default)]
pub(super) struct FactoryPacks {
    /// Rule pack directory of builds.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_FACTORY_BUILD_PACK")]
    build_pack: Option<PathBuf>,
    /// Rule pack directory of reviews.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_FACTORY_REVIEW_PACK")]
    review_pack: Option<PathBuf>,
    /// Rule pack directory of forecasts.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_FACTORY_FORECAST_PACK")]
    forecast_pack: Option<PathBuf>,
    /// Rule pack directory of interventions.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_FACTORY_INTERVENTION_PACK")]
    intervention_pack: Option<PathBuf>,
}

/// A failure with its exit status.
#[derive(Debug)]
pub(super) struct Failure {
    pub(super) exit: u8,
    pub(super) error: FactoryError,
}

impl Failure {
    pub(super) fn unknown(message: impl Into<String>) -> Self {
        Self {
            exit: 3,
            error: FactoryError::new(FactoryErrorCode::Store, message),
        }
    }
}

impl From<FactoryError> for Failure {
    fn from(error: FactoryError) -> Self {
        Self {
            exit: error.code.exit().max(4),
            error,
        }
    }
}

/// Runs a `factory` command and prints its result.
pub fn run(command: &Command, json: bool) -> ExitCode {
    match execute(command, json) {
        Ok(status) => ExitCode::from(status),
        Err(failure) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string(&failure.error).unwrap_or_default()
                );
            }
            eprintln!("{}", failure.error);
            ExitCode::from(failure.exit)
        }
    }
}

fn execute(command: &Command, json: bool) -> Result<u8, Failure> {
    match &command.action {
        Action::Ingest(args) => ingest_command(args, json),
        Action::Log(args) => log_command(args),
        Action::Replay(args) => replay_command(args),
        Action::Advance(args) => {
            if let (Some(owner), Some(subject)) = (args.owner_step, args.subject.as_deref()) {
                use crate::plan::authority::outcomes::Machine;
                let machine = match owner {
                    OwnerStep::Forecast => Machine::Forecast,
                    OwnerStep::Improvement => Machine::Improvement,
                };
                return advance_owner(&args.program, machine, subject);
            }
            let changed = super::advance::run(&mut relay()?, args)?;
            if let Some(report) = changed {
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&report)
                            .map_err(|error| FactoryError::store(error.to_string()))?
                    );
                } else {
                    println!(
                        "{} moves, revision {}",
                        report.events.len(),
                        report.revision
                    );
                }
            } else if json {
                println!("null");
            } else {
                println!("no missing moves");
            }
            Ok(0)
        }
        Action::View(args) => view_command(args, json),
        Action::Forecast(args) => forecast_command(args, json),
    }
}

fn advance_owner(
    program: &str,
    machine: crate::plan::authority::outcomes::Machine,
    subject: &str,
) -> Result<u8, Failure> {
    let report = crate::plan::authority::outcomes::advance(program, machine, subject)
        .map_err(|error| Failure::unknown(format!("Board outcome held ({error:?})")))?;
    println!("{report}");
    Ok(0)
}

/// The relay the log is in; when it cannot be reached the command changes nothing and exits 4.
fn relay() -> Result<RelayStore, Failure> {
    program_registry::connect().map_err(|error| FactoryError::store(error.to_string()).into())
}

pub(super) fn lookup_failure(error: program_registry::RegistryError) -> Failure {
    match error {
        program_registry::RegistryError::Store(_) => FactoryError::store(error.to_string()).into(),
        _ => Failure::unknown(error.to_string()),
    }
}

fn known(store: &mut RelayStore, program: &str) -> Result<(), Failure> {
    program_registry::fetch(store, program)
        .map(|_| ())
        .map_err(lookup_failure)
}

fn source_named(name: &str) -> Result<Source, Failure> {
    Source::parse(name).ok_or_else(|| Failure::unknown(format!("{name:?} is not a source")))
}

#[implements("FR-088-AC-6", "FR-088-AC-23")]
fn ingest_sources(
    names: &[String],
    local_lanes: bool,
    controller_records: bool,
) -> Result<Vec<Source>, Failure> {
    let mut wanted = vec![
        Source::Build,
        Source::Review,
        Source::Token,
        Source::Repo,
        Source::Tracker,
    ];
    if names.is_empty() {
        if local_lanes {
            wanted.push(Source::Lane);
        }
        if controller_records {
            wanted.push(Source::Controller);
        }
        return Ok(wanted);
    }
    wanted.clear();
    for name in names {
        let source = source_named(name)?;
        if matches!(source, Source::Plan | Source::Factory | Source::Log) {
            return Err(Failure::unknown(format!(
                "source {source} has no ingest adapter; available sources are build, review, token, repo, tracker, lane and controller"
            )));
        }
        if !wanted.contains(&source) {
            wanted.push(source);
        }
    }
    Ok(wanted)
}

fn ingest_command(args: &IngestArgs, json: bool) -> Result<u8, Failure> {
    let program = ProgramId::new(args.program.as_str())?;
    ingest_into(args, json, &program, &mut relay()?, TrackerEvents::from_env)
}

#[implements("FR-088-AC-6", "FR-088-AC-15", "FR-088-AC-23", "FR-088-AC-31")]
fn ingest_into(
    args: &IngestArgs,
    json: bool,
    program: &ProgramId,
    store: &mut dyn crate::program_store::ProgramStore,
    tracker: impl FnOnce(Vec<Ticket>, Option<crate::work_scope::Scope>) -> TrackerEvents,
) -> Result<u8, Failure> {
    let definition = program_registry::fetch(store, program.as_str()).map_err(lookup_failure)?;
    let mut ticket_names = definition
        .scope()
        .plan
        .changes
        .iter()
        .map(|change| change.ticket.clone())
        .collect::<std::collections::BTreeSet<_>>();
    if let Some(scope) = &definition.scope().scope {
        ticket_names.extend(
            scope
                .refs
                .iter()
                .filter(|reference| reference.kind == crate::work_scope::ScopeRefKind::Ticket)
                .map(|reference| reference.id.clone()),
        );
    }
    let tickets = ticket_names
        .iter()
        .cloned()
        .map(Ticket::new)
        .collect::<Result<Vec<_>, _>>()?;
    let plan = &definition.scope().plan;
    let mut build_subjects = tickets
        .iter()
        .cloned()
        .map(Subject::Change)
        .collect::<BTreeSet<_>>();
    for batch in &plan.batches {
        build_subjects.insert(Subject::Batch(BatchName::new(&batch.name)?));
    }
    for group in &plan.landing_groups {
        build_subjects.insert(Subject::LandingGroup(GroupName::new(&group.name)?));
    }
    let build_events = args
        .build_events
        .clone()
        .or_else(BuildEvents::default_path)
        .map(|path| {
            let events = BuildEvents::new(path).for_subjects(build_subjects);
            if args.build_events.is_some() {
                events.required()
            } else {
                events
            }
        });
    let explicit_build_sources =
        args.build_events.is_some() || args.build_records.is_some() || args.host_capacity.is_some();
    let include_build_events = args.build_events.is_some()
        || (!explicit_build_sources && build_events.as_ref().is_some_and(BuildEvents::exists));
    let needs_build = args.sources.is_empty()
        || args
            .sources
            .iter()
            .any(|name| Source::parse(name) == Some(Source::Build));
    let canonical_phases = if needs_build && include_build_events {
        build_events
            .as_ref()
            .and_then(|adapter| adapter.read(None).ok())
            .into_iter()
            .flat_map(|facts| facts.facts)
            .filter(|event| {
                matches!(
                    &event.payload,
                    super::event::Payload::BuildEnded(_) | super::event::Payload::BuildAdmitted(_)
                )
            })
            .map(|event| event.id.as_str().to_owned())
            .collect::<BTreeSet<_>>()
    } else {
        BTreeSet::new()
    };
    let host_capacity = args
        .host_capacity
        .clone()
        .or_else(HostCapacity::default_path)
        .map(|path| {
            let capacity = HostCapacity::new(path);
            if args.host_capacity.is_some() {
                capacity.required()
            } else {
                capacity
            }
        });
    let token_records = args
        .token_state
        .clone()
        .or_else(TokenRecords::default_state_path)
        .map(TokenRecords::new);
    let lanes = LaneRecords::new(definition.scope(), args.lane_ledger.clone());
    let records = args.controller_records.clone().or_else(|| {
        std::env::var_os(super::ingest::controller::RECORDS_ENV)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
    });
    let wanted = ingest_sources(
        &args.sources,
        args.lane_ledger.is_some() || lanes.configured(),
        records.is_some(),
    )?;
    let controller = ControllerRecords::new(records, program.clone());
    let review_records = if wanted.contains(&Source::Review) {
        let tickets: Vec<String> = definition
            .scope()
            .plan
            .changes
            .iter()
            .map(|change| change.ticket.clone())
            .collect();
        Some(match crate::LinearGraphQlSource::from_env() {
            Ok(source) => {
                let tracker = crate::tracker::LinearTracker(source);
                ReviewRecords::from_tickets(&tickets, &tracker)
                    .unwrap_or_else(|error| ReviewRecords::unreadable(error.0))
            }
            Err(error) => ReviewRecords::unreadable(error.to_string()),
        })
    } else {
        None
    };
    let repositories = definition
        .scope()
        .repos
        .iter()
        .map(|repository| repository.name.as_str())
        .chain(
            definition
                .scope()
                .plan
                .changes
                .iter()
                .flat_map(|change| change.repositories()),
        )
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|name| Repository::new(name.to_owned()))
        .collect::<Result<Vec<_>, _>>()?;
    let build_records = args
        .build_records
        .clone()
        .or_else(BuildRecords::default_path)
        .map(|path| {
            let records = BuildRecords::new(path)
                .excluding_phases(canonical_phases)
                .for_tickets(ticket_names);
            if args.build_records.is_some() {
                records.required()
            } else {
                records
            }
        });
    let scope = definition.scope().scope.clone();
    let needs_repo_issue_candidates = wanted.contains(&Source::Repo)
        && (!tickets.is_empty()
            || scope.as_ref().is_some_and(|scope| {
                scope.refs.iter().any(|reference| {
                    matches!(
                        reference.kind,
                        crate::work_scope::ScopeRefKind::Project
                            | crate::work_scope::ScopeRefKind::Initiative
                    )
                })
            }));
    let tracker_events = (wanted.contains(&Source::Tracker) || needs_repo_issue_candidates)
        .then(|| tracker(tickets, scope).with_backfill(args.since.is_some()));
    let mut repo_issues = Vec::new();
    let mut repo_unavailable = None;
    if needs_repo_issue_candidates {
        match tracker_events.as_ref() {
            Some(adapter) => match adapter.repo_issue_candidates() {
                Ok(candidates) => repo_issues = candidates,
                Err(error) => repo_unavailable = Some(error.0),
            },
            None => {
                repo_unavailable =
                    Some("Linear project or initiative scope was not initialized".to_owned())
            }
        }
    }
    let mut repo_events =
        RepoEvents::new(repositories, repo_issues).at_revision(definition.revision());
    if let Some(reason) = repo_unavailable {
        repo_events = repo_events.with_unavailable(reason);
    }
    let mut log = FactoryLog::new(store, program);
    if wanted.contains(&Source::Repo) {
        log.prepare_repo(&mut repo_events)?;
    }
    let mut adapters: Vec<&dyn Adapter> = Vec::new();
    for source in &wanted {
        if *source == Source::Build {
            if let Some(adapter) = build_events.as_ref().filter(|_| include_build_events) {
                adapters.push(adapter);
            }
            if let Some(adapter) = build_records
                .as_ref()
                .filter(|_| args.build_records.is_some() || !explicit_build_sources)
            {
                adapters.push(adapter);
            }
            if let Some(adapter) = host_capacity.as_ref().filter(|adapter| {
                args.host_capacity.is_some() || (!explicit_build_sources && adapter.exists())
            }) {
                adapters.push(adapter);
            }
        } else if *source == Source::Review {
            let adapter = review_records
                .as_ref()
                .ok_or_else(|| Failure::unknown("review source was not initialized"))?;
            adapters.push(adapter);
        } else if *source == Source::Token {
            let adapter = token_records
                .as_ref()
                .ok_or_else(|| Failure::unknown("HOME is not set; name --token-state"))?;
            adapters.push(adapter);
        } else if *source == Source::Repo {
            adapters.push(&repo_events);
        } else if *source == Source::Lane {
            adapters.push(&lanes);
        } else if *source == Source::Controller {
            adapters.push(&controller);
        } else if *source == Source::Tracker
            && let Some(adapter) = tracker_events.as_ref()
        {
            adapters.push(adapter);
        }
    }
    let now = Timestamp::from_millis(now_ms())?;
    let since = args
        .since
        .map(|seconds| {
            i64::try_from(seconds)
                .ok()
                .and_then(|seconds| seconds.checked_mul(1000))
                .and_then(|ms| now.millis().checked_sub(ms))
                .ok_or_else(|| Failure::unknown("--since is too long"))
                .and_then(|ms| Timestamp::from_millis(ms).map_err(Failure::from))
        })
        .transpose()?;
    let report = ingest(&mut log, program, &adapters, since, now)?;
    print_report(&report, json);
    Ok(if !report.refused.is_empty() {
        4
    } else if !report.unread.is_empty() {
        1
    } else {
        0
    })
}

fn print_report(report: &IngestReport, json: bool) {
    if json {
        println!("{}", serde_json::to_string(report).unwrap_or_default());
        return;
    }
    println!(
        "appended {}, duplicates {}, conflicts {}, refused {}, unread {}",
        report.appended,
        report.duplicates,
        report.conflicts.len(),
        report.refused.len(),
        report.unread.len()
    );
    for refused in &report.refused {
        println!(
            "  line {}: {}: {}",
            refused.line, refused.error, refused.message
        );
    }
}

fn log_command(args: &LogArgs) -> Result<u8, Failure> {
    let source = args.source.as_deref().map(source_named).transpose()?;
    let program = ProgramId::new(args.program.as_str())?;
    let mut store = relay()?;
    known(&mut store, &args.program)?;
    for event in FactoryLog::new(&mut store, &program).read()? {
        if source.is_none_or(|source| event.source() == source) {
            println!("{}", event.line()?);
        }
    }
    Ok(0)
}

fn time_arg(text: Option<&String>) -> Result<Option<Timestamp>, Failure> {
    text.map(|text| Timestamp::parse(text).map_err(Failure::from))
        .transpose()
}

fn pack_of(dir: &Option<PathBuf>) -> Result<Option<KindRules>, Failure> {
    let Some(dir) = dir else { return Ok(None) };
    let pack = Pack::load(dir).map_err(|error| Failure::unknown(error.message))?;
    let lifecycle =
        Lifecycle::load(&pack).map_err(|error| Failure::unknown(error.message.clone()))?;
    let rules = KindRules { pack, lifecycle };
    check_unambiguous(&rules).map_err(Failure::unknown)?;
    Ok(Some(rules))
}

/// The lifecycles and packs the directories name.
pub(super) fn rules_of(
    packs: &PackDirs,
    more: &FactoryPacks,
    required: bool,
) -> Result<FoldRules, Failure> {
    let mut rules = FoldRules::new();
    let mut any = false;
    for (kind, dir) in [
        (FoldKind::Change, &packs.change_pack),
        (FoldKind::Batch, &packs.batch_pack),
        (FoldKind::LandingGroup, &packs.landing_pack),
        (FoldKind::Build, &more.build_pack),
        (FoldKind::Review, &more.review_pack),
        (FoldKind::Forecast, &more.forecast_pack),
        (FoldKind::Intervention, &more.intervention_pack),
    ] {
        if let Some(found) = pack_of(dir)? {
            rules = rules.with(kind, found);
            any = true;
        }
    }
    if any || !required {
        Ok(rules)
    } else {
        Err(Failure::unknown(
            "no rule pack is named: use --change-pack and the like",
        ))
    }
}

/// Live stalls for a `flow round` wake, using the plan packs and event stream that define its
/// current fold. Causes unavailable from the inputs are reported by the stall derivation as
/// `not_recorded`.
pub(crate) fn round_stalls(
    program_name: &str,
    plan: &crate::plan::document::Plan,
    change_pack: Option<PathBuf>,
    now_ms: i64,
) -> Result<Vec<super::view::stalls::Stall>, String> {
    let env_path = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let packs = PackDirs {
        change_pack,
        batch_pack: env_path("IX_BOARD_PLAN_BATCH_PACK"),
        landing_pack: env_path("IX_BOARD_PLAN_LANDING_PACK"),
        fsl: env_path("IX_BOARD_FSL").unwrap_or_else(|| PathBuf::from("fsl")),
    };
    if packs.change_pack.is_none() && packs.batch_pack.is_none() && packs.landing_pack.is_none() {
        return Ok(Vec::new());
    }
    let more = FactoryPacks {
        build_pack: env_path("IX_BOARD_FACTORY_BUILD_PACK"),
        review_pack: env_path("IX_BOARD_FACTORY_REVIEW_PACK"),
        forecast_pack: env_path("IX_BOARD_FACTORY_FORECAST_PACK"),
        intervention_pack: env_path("IX_BOARD_FACTORY_INTERVENTION_PACK"),
    };
    let rules = rules_of(&packs, &more, true).map_err(|failure| failure.error.to_string())?;
    let mut timers = Vec::new();
    for (kind, dir) in [
        (FoldKind::Change, &packs.change_pack),
        (FoldKind::Batch, &packs.batch_pack),
        (FoldKind::LandingGroup, &packs.landing_pack),
    ] {
        if let Some(dir) = dir {
            let pack = Pack::load(dir).map_err(|error| error.to_string())?;
            timers.extend(
                super::view::stalls::StateTimer::from_pack(kind, &pack)
                    .map_err(|error| error.to_string())?,
            );
        }
    }
    let program = ProgramId::new(program_name).map_err(|error| error.to_string())?;
    let mut store = relay().map_err(|failure| failure.error.to_string())?;
    let definition =
        program_registry::fetch(&mut store, program_name).map_err(|error| error.to_string())?;
    let events = FactoryLog::new(&mut store, &program)
        .read()
        .map_err(|error| error.to_string())?;
    let at = Timestamp::from_millis(now_ms).map_err(|error| error.to_string())?;
    let runner = Fsl(packs.fsl.clone());
    let report = super::fold::project(
        &Replay {
            rules: &rules,
            plan: &definition.scope().plan,
            program: definition.name(),
            plan_revision: definition.revision(),
            runner: &runner,
        },
        &events,
        Cut {
            at: Some(at),
            known_at: None,
        },
    );
    let snapshot = crate::model::WorkspaceSnapshot {
        projects: Vec::new(),
        issues: Vec::new(),
        fetched_at: now_ms.div_euclid(1000),
    };
    let members = plan
        .changes
        .iter()
        .map(|change| change.ticket.as_str().to_ascii_uppercase())
        .collect();
    let facts = crate::logjam_facts::WaitFacts {
        owner_holds: crate::logjam_facts::owner_holds(plan),
        recorded_gates: crate::logjam_facts::recorded_gates(plan),
        ..crate::logjam_facts::WaitFacts::default()
    };
    let logjam = crate::logjam::LogjamInput {
        program: program_name,
        snapshot: &snapshot,
        members: &members,
        now: now_ms.div_euclid(1000),
        stuck_after_seconds: crate::logjam::DEFAULT_STUCK_AFTER_SECONDS,
        api_limit_until: None,
        facts: &facts,
    };
    Ok(super::view::stalls::derive(
        plan, &report, &events, &timers, &logjam, now_ms,
    ))
}

fn json_file<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Result<T, Failure> {
    let bytes = std::fs::read(path)
        .map_err(|err| FactoryError::store(format!("{}: {err}", path.display())))?;
    serde_json::from_slice(&bytes)
        .map_err(|err| Failure::unknown(format!("{}: {err}", path.display())))
}

#[implements("FR-091-AC-8", "FR-091-AC-12", "FR-091-AC-13")]
fn forecast_command(args: &ForecastArgs, json: bool) -> Result<u8, Failure> {
    use super::{
        forecast::{ForecastModel, archive_store, forecast_for_model, issue},
        model::ItemId,
    };
    let rules = rules_of(&args.packs, &args.more, true)?;
    let program_id = ProgramId::new(args.program.as_str())?;
    let mut store = relay()?;
    let program = program_registry::fetch(&mut store, &args.program).map_err(lookup_failure)?;
    if args.issue && args.operation_model && !program.scope().plan.handoffs.operation_model {
        return Err(Failure::unknown(
            "enable the program operation model before issuing version 2 forecasts",
        ));
    }
    let runner = Fsl(args.packs.fsl.clone());
    let input = Replay {
        rules: &rules,
        plan: &program.scope().plan,
        program: program.name(),
        plan_revision: program.revision(),
        runner: &runner,
    };
    let mut log = FactoryLog::new(&mut store, &program_id);
    let events = log.read()?;
    let as_of = events
        .iter()
        .filter(|event| event.source() != Source::Factory)
        .map(|event| event.observed_time)
        .max()
        .unwrap_or(Timestamp::EPOCH);
    let now = Timestamp::from_millis(now_ms())?;
    let archive = if args.operation_model {
        archive_store::operation_path()
    } else {
        archive_store::default_path()
    };
    let (earlier, archive) = earlier_forecasts(archive, args.issue)?;
    if let Some(path) = &args.compare {
        let comparison = super::forecast::compare(
            &input,
            &program.scope().lanes,
            &events,
            as_of,
            (args.seed, args.runs),
            &json_file(path)?,
            args.operation_model,
            &earlier,
        )?;
        if json {
            let text = serde_json::to_string_pretty(&comparison);
            println!(
                "{}",
                text.map_err(|err| FactoryError::store(err.to_string()))?
            );
        } else {
            print!("{comparison}");
        }
        return Ok(0);
    }
    let scenario = args
        .scenario
        .as_ref()
        .map(|path| json_file::<super::forecast::Scenario>(path))
        .transpose()?;
    let mut orders = Vec::new();
    for path in &args.order {
        orders.push(json_file::<Vec<ItemId>>(path)?);
    }
    if orders.is_empty() {
        orders.push(Vec::new());
    }
    let mut records = Vec::new();
    for order in orders {
        let record = forecast_for_model(
            &input,
            &program.scope().lanes,
            &events,
            as_of,
            args.seed,
            args.runs,
            ForecastModel {
                order: &order,
                scenario: scenario.as_ref().filter(|_| args.operation_model),
                operations: args.operation_model,
                added: None,
            },
            &earlier,
        )?;
        if let Some(archive) = archive.as_ref().filter(|_| args.issue) {
            issue(&mut log, archive, &record, now)?;
        }
        records.push(record);
    }
    let output = match records.as_slice() {
        [one] => serde_json::to_string_pretty(one),
        _ => serde_json::to_string_pretty(&records),
    };
    println!(
        "{}",
        output.map_err(|err| FactoryError::store(err.to_string()))?
    );
    Ok(0)
}

/// The issued forecasts and where they are. Only issuing needs them: a preview goes on without.
#[implements("FR-103-AC-9")]
fn earlier_forecasts(
    archive: Result<PathBuf, super::forecast::archive_store::ForecastError>,
    issue: bool,
) -> Result<(Vec<super::forecast::Issued>, Option<PathBuf>), FactoryError> {
    let read = archive.and_then(|path| {
        let earlier = super::forecast::archive_store::issued(&path)?;
        Ok((earlier, Some(path)))
    });
    match read {
        Err(error) if issue => Err(FactoryError::store(error.to_string())),
        Err(error) => {
            eprintln!("not corrected by earlier forecasts: {error}");
            Ok((Vec::new(), None))
        }
        Ok(read) => Ok(read),
    }
}

pub(super) fn replay_checked(
    input: &Replay<'_>,
    events: &[super::event::Event],
    cut: Cut,
) -> Result<super::fold::ReplayReport, Failure> {
    super::advance::replay::verify_identities(events)?;
    Ok(replay(input, events, cut))
}

fn replay_command(args: &ReplayArgs) -> Result<u8, Failure> {
    let at = time_arg(args.at.as_ref())?;
    let known_at = time_arg(args.known_at.as_ref())?;
    let rules = rules_of(&args.packs, &args.more, true)?;
    let program_id = ProgramId::new(args.program.as_str())?;
    let mut store = relay()?;
    let program = program_registry::fetch(&mut store, &args.program).map_err(lookup_failure)?;
    let runner: Box<dyn RuleRunner> = Box::new(Fsl(args.packs.fsl.clone()));
    let events = FactoryLog::new(&mut store, &program_id).read()?;
    let report = replay_checked(
        &Replay {
            rules: &rules,
            plan: &program.scope().plan,
            program: program.name(),
            plan_revision: program.revision(),
            runner: runner.as_ref(),
        },
        &events,
        Cut { at, known_at },
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|error| FactoryError::store(error.to_string()))?
    );
    Ok(0)
}

#[implements("FR-090-AC-16")]
fn view_history(
    args: &ViewArgs,
    events: &[super::event::Event],
    cut: Cut,
    legacy: impl FnOnce() -> Result<PathBuf, super::forecast::archive_store::ForecastError>,
    operations: impl FnOnce() -> Result<PathBuf, super::forecast::archive_store::ForecastError>,
) -> Result<Vec<super::forecast::Issued>, String> {
    use super::forecast::ArchiveVersion;
    use super::forecast::archive_store::issued;
    use super::view::Section;
    let version = ArchiveVersion::requested(args.operation_model);
    if !events.iter().any(|event| {
        version.issuance(&event.payload).is_some()
            && cut
                .at
                .is_none_or(|at| event.event_time.unwrap_or(event.observed_time) <= at)
            && cut
                .known_at
                .is_none_or(|known| event.observed_time <= known)
    }) || !(args.gantt_details
        || args.operation_model
        || args.sections.is_empty()
        || args.sections.iter().any(|section| {
            matches!(
                section,
                Section::Timeline
                    | Section::Scoreboard
                    | Section::ForecastScores
                    | Section::Delivery
            )
        }))
    {
        return Ok(Vec::new());
    }
    let archive = match version {
        ArchiveVersion::Legacy => legacy(),
        ArchiveVersion::Operations => operations(),
    };
    archive
        .and_then(|path| issued(&path))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod operation_view_tests {
    use super::*;
    use crate::factory::{
        event::{Blocker, Event, ForecastIssued, NewEvent, Payload},
        forecast::{
            Finish, Issued, OperationForecast,
            archive_store::{Entry, append},
        },
        model::{ForecastId, ItemId},
        view::{Section, derive_with_history_at},
    };
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-088-AC-1", "FR-090-AC-16", "FR-091-AC-8", "FR-100-AC-6")]
    fn handoff_review_repair_keeps_forecast_histories_separate() {
        use crate::factory::{
            event::{Moved, Origin},
            forecast::{ArchiveVersion, archive::Span, issue},
            view::SectionResult,
        };
        use crate::program_store::MemoryStore;
        use serde_json::json;

        let root = tempfile::tempdir().unwrap();
        let legacy_path = root.path().join("legacy.jsonl");
        let operations_path = root.path().join("operations.jsonl");
        let at = |ms| Timestamp::from_millis(ms).unwrap();
        let program = ProgramId::new("DEMO").unwrap();
        let ticket = Ticket::new("EX-1").unwrap();
        let item = ItemId::new("EX-1").unwrap();
        let legacy = Issued {
            format: ArchiveVersion::Legacy.format().into(),
            id: ForecastId::new("legacy-forecast").unwrap(),
            program: program.clone(),
            plan_revision: 1,
            cutoff: at(5),
            as_of: at(10),
            model_version: 1,
            seed: 1,
            runs: 1000,
            resources: vec![],
            order: vec![item.clone()],
            items: [(
                item.clone(),
                Finish::Range {
                    range: Span {
                        low_ms: 25,
                        median_ms: 30,
                        high_ms: 35,
                    },
                    samples: 3,
                    chain: vec![],
                },
            )]
            .into(),
            chain: vec![],
            operations: vec![],
            uncorrected: Default::default(),
            pace_ms: None,
            track: Vec::new(),
            starts: Default::default(),
            workers: None,
            build_times: Vec::new(),
            goals: vec![],
            targets: vec![],
            scenario: None,
        };
        let operations = Issued {
            format: ArchiveVersion::Operations.format().into(),
            id: ForecastId::new("operation-forecast").unwrap(),
            as_of: at(20),
            model_version: 2,
            ..legacy.clone()
        };
        let mut store = MemoryStore::default();
        let mut log = FactoryLog::new(&mut store, &program);
        issue(&mut log, &legacy_path, &legacy, at(10)).unwrap();
        issue(&mut log, &operations_path, &operations, at(20)).unwrap();
        let mut events = log.read().unwrap();
        let wire = |event: &Event| {
            serde_json::from_str::<serde_json::Value>(&event.line().unwrap()).unwrap()
        };
        assert_eq!(wire(&events[0])["format"], "factory-event/1");
        assert_eq!(wire(&events[0])["kind"], "forecast_issued");
        assert_eq!(wire(&events[1])["format"], "factory-event/2");
        assert_eq!(wire(&events[1])["kind"], "operation_forecast_issued");
        let mut wrong_format = wire(&events[1]);
        wrong_format["format"] = json!("factory-event/1");
        assert_eq!(
            Event::parse(&wrong_format.to_string()).unwrap_err().code,
            FactoryErrorCode::Format
        );

        std::fs::write(
            root.path().join("lifecycle.json"),
            json!({
                "format":"lifecycle/1","id":"EXAMPLE","title":"Example",
                "states":["Active","Done"],
                "moves":[{"from":"Active","operation":"finish","to":"Done","guard":null}]
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            root.path().join("pack.json"),
            json!({
                "format":"flow-rule-pack/2","lifecycle":"EXAMPLE","lifecycle_file":"lifecycle.json",
                "process":"Example","domain":"Example"
            })
            .to_string(),
        )
        .unwrap();
        let pack = Pack::load(root.path()).unwrap();
        let rules = FoldRules::new().with(
            FoldKind::Change,
            KindRules {
                lifecycle: Lifecycle::load(&pack).unwrap(),
                pack,
            },
        );
        let plan = serde_json::from_value(
            json!({"changes":[{"ticket":"EX-1","repository":"example/repo",
            "status":{"lifecycle":"EXAMPLE","state":"Active","since_ms":0}}]}),
        )
        .unwrap();
        events.push(Event {
            fact: NewEvent::exact(
                "finish",
                at(30),
                Subject::Change(ticket),
                Payload::PlanMoved(Moved {
                    revision: 1,
                    item,
                    operation: "finish".into(),
                    from: "Active".into(),
                    to: "Done".into(),
                    guard_not_checked: None,
                    r#final: true,
                    origin: Origin::Command,
                    source: None,
                }),
            )
            .unwrap(),
            observed_time: at(30),
        });
        let input = Replay {
            rules: &rules,
            plan: &plan,
            program: program.as_str(),
            plan_revision: 1,
            runner: &Fsl("fsl".into()),
        };
        let args_of = |section, operation_model| ViewArgs {
            replay: ReplayArgs {
                program: program.to_string(),
                at: None,
                known_at: None,
                packs: PackDirs {
                    change_pack: None,
                    batch_pack: None,
                    landing_pack: None,
                    fsl: "fsl".into(),
                },
                more: FactoryPacks::default(),
            },
            sections: vec![section],
            gantt_details: false,
            operation_model,
            planning_details: false,
        };
        let read_view = |operation_model| {
            let args = args_of(Section::ForecastScores, operation_model);
            let cut = Cut::default();
            let history = view_history(
                &args,
                &events,
                cut,
                || Ok(legacy_path.clone()),
                || Ok(operations_path.clone()),
            );
            derive_with_history_at(
                &input,
                &events,
                cut,
                &args.sections,
                (
                    ArchiveVersion::requested(operation_model),
                    history.as_deref().map_err(String::as_str),
                ),
                None,
                None,
            )
            .select_contract(operation_model)
        };
        for (operation_model, expected) in [(false, &legacy), (true, &operations)] {
            let Some(SectionResult::Available { data, .. }) =
                read_view(operation_model).forecast_scores
            else {
                panic!("the selected archive must have a complete score history");
            };
            assert_eq!(data.scores.len(), 1);
            assert_eq!(data.scores[0].forecast_id, expected.id);
            // The delivery section, asked for alone, reads the same archive.
            let history = view_history(
                &args_of(Section::Delivery, operation_model),
                &events,
                Cut::default(),
                || Ok(legacy_path.clone()),
                || Ok(operations_path.clone()),
            );
            assert_eq!(history.unwrap(), std::slice::from_ref(expected));
        }
        std::fs::remove_file(&operations_path).unwrap();
        assert!(matches!(
            read_view(true).forecast_scores,
            Some(SectionResult::Unavailable { .. })
        ));
        assert!(matches!(
            read_view(false).forecast_scores,
            Some(SectionResult::Available { .. })
        ));
    }

    #[test]
    #[trace("FR-090-AC-16", "FR-089-AC-1")]
    fn handoff_gantt_loads_issued_placement_for_narrow_sections_and_preserves_v1() {
        use crate::plan::handoff::ForecastStatus;
        use serde_json::json;
        let mut args = ViewArgs {
            replay: ReplayArgs {
                program: "P".into(),
                at: None,
                known_at: None,
                packs: PackDirs {
                    change_pack: None,
                    batch_pack: None,
                    landing_pack: None,
                    fsl: "fsl".into(),
                },
                more: FactoryPacks::default(),
            },
            sections: vec![],
            gantt_details: true,
            operation_model: true,
            planning_details: false,
        };
        let at = Timestamp::from_millis(10).unwrap();
        let end = Timestamp::from_millis(50).unwrap();
        let hidden_operation =
            json!({"change":"EX-2","from":"Ready","operation":"start","to":"Doing"});
        let need = json!({"operation":hidden_operation,"resource":"lab"});
        let plan: crate::plan::document::Plan = serde_json::from_value(json!({
            "changes":[{"ticket":"EX-1","repository":"example/repo","status":{
                "lifecycle":"EX","state":"Ready","since_ms":0}},{"ticket":"EX-2","repository":"example/repo","status":{
                "lifecycle":"EX","state":"Ready","since_ms":0}}],
            "handoffs":{"operation_model":true,"paths":[{"change":"EX-1","lifecycle":"unset",
                "operations":[{"change":"EX-1","from":"Ready","operation":"start","to":"Doing"}]},
                {"change":"EX-2","lifecycle":"unset","operations":[hidden_operation]}],
                "outputs":[],"uses":[],"observations":[],
                "environments":[{"id":"lab","owner":"host:demo:lab","source":"calendar"}],
                "resource_needs":[need],
                "reservations":[{"owner":"host:demo:lab","recorded_at":at,
                    "window":{"program":"P","need":need,"booking":"hidden","source":"calendar",
                        "from":at,"until":end,"observed_at":at}}]}
        }))
        .unwrap();
        let op = plan.handoffs.paths[0].operations[0].clone();
        let record = Issued {
            format: "forecast-issued/2".into(),
            id: ForecastId::new("forecast-a").unwrap(),
            program: ProgramId::new("P").unwrap(),
            plan_revision: 1,
            cutoff: at,
            as_of: at,
            model_version: 2,
            seed: 1,
            runs: 1000,
            resources: vec![],
            order: vec![],
            items: Default::default(),
            chain: vec![],
            uncorrected: Default::default(),
            pace_ms: None,
            track: Vec::new(),
            starts: Default::default(),
            workers: None,
            build_times: Vec::new(),
            goals: vec![],
            targets: vec![],
            operations: vec![OperationForecast {
                operation: op,
                key: ItemId::new("operation-a").unwrap(),
                start: Some(crate::factory::forecast::archive::Span {
                    low_ms: 12,
                    median_ms: 13,
                    high_ms: 14,
                }),
                finish: Finish::Range {
                    range: crate::factory::forecast::archive::Span {
                        low_ms: 20,
                        median_ms: 21,
                        high_ms: 22,
                    },
                    samples: 3,
                    chain: vec![],
                },
                reservations: vec![],
            }],
            scenario: None,
        };
        let mut events = vec![Event {
            fact: NewEvent::exact(
                "forecast-a",
                at,
                Subject::Forecast(record.id.clone()),
                Payload::FactoryOperationForecastIssued(ForecastIssued { items: vec![] }),
            )
            .unwrap(),
            observed_time: at,
        }];
        events.push(Event {
            fact: NewEvent::exact(
                "assignment",
                at,
                Subject::Change(Ticket::new("EX-1").unwrap()),
                Payload::PlanAssigned(super::super::event::Assigned {
                    revision: 1,
                    item: ItemId::new("EX-1").unwrap(),
                    lane: None,
                }),
            )
            .unwrap(),
            observed_time: at,
        });
        events.push(Event {
            fact: NewEvent::exact(
                "outside-wait",
                at,
                Subject::Change(Ticket::new("EX-1").unwrap()),
                Payload::TrackerBlockerAdded(Blocker {
                    blocker: Ticket::new("OUTSIDE").unwrap(),
                }),
            )
            .unwrap(),
            observed_time: at,
        });
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("forecast.operations.jsonl");
        append(
            &archive,
            &[Entry::Issued {
                forecast: Box::new(record.clone()),
            }],
        )
        .unwrap();
        let rules = FoldRules::new();
        let runner = Fsl("fsl".into());
        let input = Replay {
            rules: &rules,
            plan: &plan,
            program: "P",
            plan_revision: 1,
            runner: &runner,
        };
        let read_view = |args: &ViewArgs| {
            let history = view_history(
                args,
                &events,
                Cut {
                    at: Some(at),
                    known_at: Some(at),
                },
                || Ok(root.path().join("legacy")),
                || Ok(archive.clone()),
            );
            derive_with_history_at(
                &input,
                &events,
                Cut {
                    at: Some(at),
                    known_at: Some(at),
                },
                &args.sections,
                (
                    super::super::forecast::ArchiveVersion::requested(args.operation_model),
                    history.as_deref().map_err(String::as_str),
                ),
                None,
                Some(Err("historical fixture")),
            )
            .select_contract(args.operation_model)
        };
        let full = read_view(&args);
        args.sections = vec![Section::WhyNotMoving];
        let narrow = read_view(&args);
        assert_eq!(full.gantt, narrow.gantt);
        let row = &narrow.gantt.as_ref().unwrap().handoffs.operations[0];
        assert_eq!(row.forecast_status, Some(ForecastStatus::Joined));
        assert_eq!(row.forecasts[0].placement, record.operations[0]);
        assert_eq!(
            narrow.gantt.as_ref().unwrap().handoffs.reservations[0]
                .window
                .booking,
            "hidden"
        );
        let Some(super::super::view::SectionResult::Available { data, .. }) =
            &narrow.why_not_moving
        else {
            panic!("missing same-cut holds");
        };
        assert!(data["EX-1"].iter().any(
            |hold| matches!(hold, super::super::view::Hold::DependencyOpen {
            ticket, source: Source::Tracker, ..
        } if ticket == "OUTSIDE")
        ));
        args.operation_model = false;
        let v1 = serde_json::to_value(read_view(&args)).unwrap();
        assert_eq!(v1["format"], "factory-view/1");
        assert!(v1["gantt"].get("handoffs").is_none());
        args.operation_model = true;
        std::fs::remove_file(&archive).unwrap();
        let missing = read_view(&args);
        assert_eq!(
            missing.gantt.unwrap().handoffs.operations[0].forecast_status,
            Some(ForecastStatus::ArchiveUnavailable)
        );
        let mut mismatched = record;
        mismatched.plan_revision = 2;
        append(
            &archive,
            &[Entry::Issued {
                forecast: Box::new(mismatched),
            }],
        )
        .unwrap();
        let mismatch = read_view(&args);
        assert_eq!(
            mismatch.gantt.unwrap().handoffs.operations[0].forecast_status,
            Some(ForecastStatus::RevisionMismatch)
        );
    }
}

#[implements("FR-090-AC-14", "FR-090-AC-16")]
fn view_command(args: &ViewArgs, json: bool) -> Result<u8, Failure> {
    use super::view::{FactoryView, derive_with_history_at};
    let opts = &args.replay;
    let cut = Cut {
        at: time_arg(opts.at.as_ref())?,
        known_at: time_arg(opts.known_at.as_ref())?,
    };
    let id = ProgramId::new(opts.program.as_str())?;
    let read = || -> Result<FactoryView, Failure> {
        let mut store = relay()?;
        let program = program_registry::fetch(&mut store, &opts.program).map_err(lookup_failure)?;
        let events = FactoryLog::new(&mut store, &id).read()?;
        let rules = rules_of(&opts.packs, &opts.more, false)?;
        let runner = Fsl(opts.packs.fsl.clone());
        let input = Replay {
            rules: &rules,
            plan: &program.scope().plan,
            program: program.name(),
            plan_revision: program.revision(),
            runner: &runner,
        };
        use super::forecast::archive_store::{default_path, operation_path};
        let history = view_history(args, &events, cut, default_path, operation_path);
        let snapshot = (args.planning_details || args.gantt_details).then(|| {
            if cut.at.is_some() || cut.known_at.is_some() {
                return Err(
                    "tracker metadata is unavailable at the requested historical cut".to_owned(),
                );
            }
            crate::LinearGraphQlSource::from_env()
                .and_then(crate::ReadService::open_default)
                .and_then(|service| service.cached_workspace_snapshot())
                .map_err(|error| error.to_string())
                .and_then(|snapshot| snapshot.ok_or_else(|| "no cached tracker snapshot".into()))
        });
        let snapshot = snapshot
            .as_ref()
            .map(|snapshot| snapshot.as_ref().map_err(String::as_str));
        let mut view = derive_with_history_at(
            &input,
            &events,
            cut,
            &args.sections,
            (
                super::forecast::ArchiveVersion::requested(args.operation_model),
                history.as_deref().map_err(String::as_str),
            ),
            Some(now_ms()),
            snapshot.filter(|_| args.gantt_details),
        );
        if let Some(details) = &mut view.gantt {
            details.lanes = super::view::gantt::slots(&program.scope().lanes);
        }
        if let Some(snapshot) = snapshot.filter(|_| args.planning_details) {
            view.planning = Some(crate::plan::analysis::live(
                &program,
                None,
                Ok(&events),
                Some(crate::plan::unplanned::from_snapshot(&program, snapshot)),
            ));
        }
        Ok(view)
    };
    let (view, exit) = match read() {
        Ok(view) => (view, 0),
        Err(failure) => (
            FactoryView::failed(&opts.program, &args.sections, &failure.error),
            failure.exit,
        ),
    };
    let view = view.select_contract(args.operation_model);
    let output = if json {
        serde_json::to_string(&view)
    } else {
        serde_json::to_string_pretty(&view)
    };
    println!(
        "{}",
        output.map_err(|error| FactoryError::store(error.to_string()))?
    );
    Ok(exit)
}

#[cfg(test)]
mod source_tests {
    use ix_trace_rs::trace;

    use super::{Source, earlier_forecasts, ingest_sources};

    #[test]
    #[trace("FR-090-AC-1", "FR-090-AC-12")]
    fn planning_evidence_cli_only_accepts_the_live_view() {
        use clap::Parser;

        use super::Action;
        #[derive(Parser)]
        struct Factory {
            #[command(subcommand)]
            action: Action,
        }
        let base = ["factory", "view", "--program", "P", "--planning-details"];
        let Action::View(view) = Factory::try_parse_from(base).unwrap().action else {
            unreachable!()
        };
        assert!(view.planning_details);
        assert!(!view.gantt_details);
        for flag in ["--at", "--known-at"] {
            let gantt = [
                "factory",
                "view",
                "--program",
                "P",
                "--gantt-details",
                flag,
                "2026-12-26T00:00:00Z",
            ];
            let Action::View(view) = Factory::try_parse_from(gantt).unwrap().action else {
                unreachable!()
            };
            assert!(view.gantt_details);
            let err =
                Factory::try_parse_from(base.into_iter().chain([flag, "2026-12-26T00:00:00Z"]))
                    .err()
                    .unwrap();
            assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
        }
    }

    #[test]
    #[trace("FR-103-AC-9")]
    fn only_issuing_needs_a_readable_forecast_archive() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("forecasts.jsonl");
        let none = earlier_forecasts(Ok(path.clone()), true).unwrap();
        assert!(none.0.is_empty() && none.1.as_ref() == Some(&path));
        std::fs::write(&path, "not a record\n").unwrap();
        assert!(earlier_forecasts(Ok(path.clone()), true).is_err());
        let (earlier, archive) = earlier_forecasts(Ok(path), false).unwrap();
        assert!(earlier.is_empty() && archive.is_none());
    }

    #[test]
    #[trace("FR-088-AC-11")]
    fn ingest_accepts_seven_days_as_one_week() {
        use clap::Parser;

        use super::Action;

        #[derive(Parser)]
        struct Factory {
            #[command(subcommand)]
            action: Action,
        }

        fn parse(duration: &str) -> Result<Option<u64>, clap::Error> {
            let cli = Factory::try_parse_from([
                "factory",
                "ingest",
                "--program",
                "FPC",
                "--since",
                duration,
            ])?;
            let Action::Ingest(args) = cli.action else {
                unreachable!()
            };
            Ok(args.since)
        }
        assert_eq!(parse("7d").unwrap(), Some(604_800));
        assert_eq!(parse("168h").unwrap(), Some(604_800));
        assert!(parse("0d").is_err());
        assert!(parse("18446744073709551615d").is_err());
    }

    #[test]
    #[trace(
        "FR-088-AC-2",
        "FR-088-AC-6",
        "FR-088-AC-11",
        "FR-031-AC-5",
        "FR-088-AC-31"
    )]
    fn combined_ingest_counts_cold_warm_failed_and_backfill_reads() {
        use clap::Parser;
        use serde_json::{Value, json};

        use super::{Action, FactoryLog, ProgramId, TrackerEvents, ingest_into};
        use crate::factory::event::Payload;
        use crate::linear::{MockResponse, mock_linear_http};
        use crate::work_scope::{Scope, ScopeRef, ScopeRefKind};
        use crate::{LinearGraphQlSource, WorkspaceSource, program_review::ProgramScope};
        use crate::{program_store::MemoryStore, quota::QuotaGate};

        #[derive(Parser)]
        struct Factory {
            #[command(subcommand)]
            action: Action,
        }

        fn response(data: Value) -> MockResponse {
            (
                200,
                vec![("X-Complexity", "187".to_owned())],
                json!({ "data": data }),
            )
        }

        let connection = |nodes| {
            json!({
                "nodes": nodes, "pageInfo": { "hasNextPage": false, "endCursor": null }
            })
        };
        let issue = |suffix: u32, project| {
            json!({
                "id": format!("issue-{suffix}"), "identifier": format!("EX-{suffix}"),
                "title": "Fixture issue", "description": null, "priority": 0, "sortOrder": 0,
                "createdAt": "2026-01-01T00:00:00Z", "updatedAt": "2026-01-01T00:00:00Z",
                "state": { "name": "Started", "type": "started" }, "team": { "key": "EX" },
                "assignee": null, "project": project, "projectMilestone": null, "parent": null,
                "relations": connection(json!([])), "inverseRelations": connection(json!([])),
                "attachments": connection(json!([])), "labels": connection(json!([]))
            })
        };
        let page = |id, nodes, end: Option<&str>| {
            json!({
                "id": id, "history": {
                    "nodes": nodes, "pageInfo": { "hasNextPage": end.is_some(), "endCursor": end }
                }
            })
        };
        let event = |id: &str, at: &str, relations| {
            json!({
                "id": id, "createdAt": at, "toState": { "name": "Started", "type": "started" },
                "relationChanges": relations
            })
        };
        let recent = chrono::DateTime::from_timestamp(super::now_ms() / 1_000 - 86_400, 0)
            .unwrap()
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let first = response(json!({
            "issue0": page("issue-1", json!([event("started", &recent, json!([]))]), Some("older-1")),
            "issue1": page("issue-2", json!([]), None)
        }));
        let old = event(
            "old",
            "2026-01-01T00:00:00Z",
            json!([{ "identifier": "EX-2", "type": "ab" }]),
        );
        let last = response(json!({ "issue0": page("issue-1", json!([old]), None) }));
        let workspace_failed = (
            200,
            vec![],
            json!({ "errors": [{ "message": "fixture workspace unavailable" }] }),
        );
        let missed_history = response(json!({
            "issue0": page("issue-1", json!([]), None), "issue1": null
        }));
        let late = event(
            "late",
            &recent,
            json!([{ "identifier": "EX-1", "type": "rb" }]),
        );
        let out_of_range = event("too-old", "2000-01-01T00:00:00Z", json!([]));
        let projects = response(json!({ "projects": connection(json!([])) }));
        let issues = response(json!({ "issues": connection(json!([
            issue(1, json!({ "id": "selected" })),
            issue(2, json!({ "id": "selected" })),
            issue(3, json!({ "id": "outside" }))
        ])) }));
        let empty_history = response(json!({
            "issue0": page("issue-1", json!([]), None),
            "issue1": page("issue-2", json!([]), None)
        }));
        let (endpoint, server) = mock_linear_http(vec![
            projects.clone(),
            issues.clone(),
            first.clone(),
            last.clone(),
            first,
            last,
            missed_history,
            workspace_failed,
            projects.clone(),
            issues,
            empty_history,
            projects,
            response(json!({ "issues": connection(json!([])) })),
            response(json!({ "initiatives": connection(json!([])) })),
            response(json!({
                "issue0": page("issue-1", json!([]), None),
                "issue1": page("issue-2", json!([late, out_of_range]), None)
            })),
        ]);

        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("cache.sqlite3");
        let mut source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
        source.configure_cache(&cache).unwrap();
        let program = ProgramId::new("DEMO").unwrap();
        let mut store = MemoryStore::default();
        let mut scope = ProgramScope::new("DEMO");
        scope.scope = Some(Scope {
            refs: vec![ScopeRef {
                kind: ScopeRefKind::Project,
                id: "selected".into(),
                label: None,
            }],
            ..Scope::default()
        });
        crate::program_registry::create(&mut store, &scope, "test").unwrap();
        let mut run = |since: &[&str], expected_exit, expected_requests| {
            let cmd = [
                "factory",
                "ingest",
                "--program",
                "DEMO",
                "--source",
                "repo",
                "--source",
                "tracker",
            ];
            let cli =
                Factory::try_parse_from(cmd.into_iter().chain(since.iter().copied())).unwrap();
            let Action::Ingest(args) = cli.action else {
                panic!("expected ingest");
            };
            assert_eq!(
                ingest_into(&args, true, &program, &mut store, |tickets, scope| {
                    TrackerEvents::new(source.clone(), tickets, scope)
                })
                .unwrap(),
                expected_exit
            );
            let gate = QuotaGate::open(&cache, &crate::quota::QuotaConfig::default()).unwrap();
            assert_eq!(
                gate.request_caller_counts_last_hour()
                    .unwrap()
                    .iter()
                    .map(|row| row.requests)
                    .sum::<u64>(),
                expected_requests
            );
        };
        run(&[], 0, 4);
        run(&[], 0, 6);
        run(&[], 1, 7);
        let mut cache_writer =
            crate::cache::SnapshotCache::open(&cache, &source.cache_namespace()).unwrap();
        let now = super::now_ms() / 1_000;
        let local_replacement = crate::WorkspaceSnapshot {
            projects: Vec::new(),
            issues: Vec::new(),
            fetched_at: now,
        };
        cache_writer.replace(now, &local_replacement).unwrap();
        assert_eq!(cache_writer.fresh(now).unwrap(), Some(local_replacement));
        run(&[], 1, 8);
        run(&[], 1, 11);
        run(&["--since", "7d"], 1, 15);
        let quota = QuotaGate::open(&cache, &crate::quota::QuotaConfig::default())
            .unwrap()
            .status()
            .unwrap();
        assert_eq!(quota.complexity_used, 14 * 187 + 10_000);

        let requests = server.join().unwrap();
        let query = requests[2]["query"]
            .as_str()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        // Check the wire selection against Linear's Issue.history schema. Aliases
        // keep each issue's history connection and cursor independent.
        assert_eq!(
            query,
            concat!(
                "query FactoryIssueHistories($id0: String!, $after0: String, $id1: String!, $after1: String, ) { ",
                "issue0: issue(id: $id0) { id history(first: 100, after: $after0) { nodes { id createdAt toState { name type } relationChanges { identifier type } } pageInfo { hasNextPage endCursor } } } ",
                "issue1: issue(id: $id1) { id history(first: 100, after: $after1) { nodes { id createdAt toState { name type } relationChanges { identifier type } } pageInfo { hasNextPage endCursor } } } }"
            )
        );
        assert_eq!(
            requests[2]["variables"],
            json!({
                "id0": "issue-1", "after0": null, "id1": "issue-2", "after1": null
            })
        );
        assert_eq!(
            requests[3]["variables"],
            json!({ "id0": "issue-1", "after0": "older-1" })
        );
        assert_eq!(requests[4], requests[2]);
        assert_eq!(requests[5], requests[3]);
        assert_eq!(requests[8], requests[0]);
        assert_eq!(requests[9], requests[1]);
        assert_eq!(requests[10], requests[2]);
        assert!(requests[11]["variables"]["filter"]["updatedAt"]["gte"].is_string());
        assert!(requests[12]["variables"]["filter"]["updatedAt"]["gte"].is_string());
        let events = FactoryLog::new(&mut store, &program).read().unwrap();
        assert_eq!(events.len(), 8);
        for source in [Source::Repo, Source::Tracker] {
            assert_eq!(
                events
                    .iter()
                    .filter(|event| {
                        matches!(&event.payload, Payload::LogSourceGap(gap) if gap.source == source)
                    })
                    .count(),
                1
            );
            assert_eq!(events.iter().filter(|event| {
                matches!(&event.payload, Payload::LogSourceResumed(resumed) if resumed.source == source)
            }).count(), usize::from(source == Source::Tracker));
        }
        let removed = events
            .iter()
            .find(|event| matches!(event.payload, Payload::TrackerBlockerRemoved(_)))
            .unwrap();
        assert_eq!(
            removed.event_time,
            Some(super::Timestamp::parse(&recent).unwrap())
        );
        assert_eq!(
            removed.time_quality,
            crate::factory::model::TimeQuality::Exact
        );
    }

    #[test]
    #[trace("FR-088-AC-2", "FR-088-AC-6", "FR-088-AC-23", "FR-089-AC-1")]
    fn controller_cli_records_a_single_gap_and_recovers_in_the_program_log() {
        use clap::Parser;

        use super::{Action, FactoryLog, ProgramId, ingest_into};
        use crate::{
            factory::event::Payload, program_review::ProgramScope, program_store::MemoryStore,
        };

        #[derive(Parser)]
        struct Factory {
            #[command(subcommand)]
            action: Action,
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("controller.jsonl");
        let cli = Factory::try_parse_from([
            "factory",
            "ingest",
            "--program",
            "DEMO",
            "--source",
            "controller",
            "--controller-records",
            path.to_str().unwrap(),
        ])
        .unwrap();
        let Action::Ingest(args) = cli.action else {
            panic!("expected ingest");
        };
        let program = ProgramId::new("DEMO").unwrap();
        let mut store = MemoryStore::default();
        crate::program_registry::create(&mut store, &ProgramScope::new("DEMO"), "test").unwrap();
        for _ in 0..2 {
            assert_eq!(
                ingest_into(
                    &args,
                    true,
                    &program,
                    &mut store,
                    super::TrackerEvents::from_env
                )
                .unwrap(),
                1
            );
        }
        std::fs::write(
            &path,
            r#"{"format":"controller-observation/1","program":"DEMO","ticket":"T-1","at":"2026-01-01T00:00:00Z","fact":{"kind":"close_observed"}}"#,
        )
        .unwrap();
        for _ in 0..2 {
            assert_eq!(
                ingest_into(
                    &args,
                    true,
                    &program,
                    &mut store,
                    super::TrackerEvents::from_env
                )
                .unwrap(),
                0
            );
        }
        let events = FactoryLog::new(&mut store, &program).read().unwrap();
        assert_eq!(events.len(), 3);
        assert!(
            matches!(&events[0].payload, Payload::LogSourceGap(g) if g.source == Source::Controller)
        );
        assert!(
            matches!(&events[1].payload, Payload::ControllerCloseObserved(c) if c.ticket.as_str() == "T-1")
        );
        assert!(
            matches!(&events[2].payload, Payload::LogSourceResumed(r) if r.source == Source::Controller)
        );
    }

    #[trace("FR-088-AC-23", "FR-088-AC-6")]
    #[test]
    fn optional_sources_are_selected_when_configured_or_explicitly_requested() {
        let defaults = ingest_sources(&[], false, false).ok().unwrap();
        assert!(!defaults.contains(&Source::Lane));
        assert!(!defaults.contains(&Source::Controller));
        let configured = ingest_sources(&[], true, true).ok().unwrap();
        assert!(configured.contains(&Source::Lane));
        assert!(configured.contains(&Source::Controller));
        assert_eq!(
            ingest_sources(
                &["lane".into(), "controller".into(), "lane".into()],
                false,
                false
            )
            .ok(),
            Some(vec![Source::Lane, Source::Controller])
        );
        assert_eq!(
            ingest_sources(&["build".into()], true, true).ok(),
            Some(vec![Source::Build])
        );
        assert!(ingest_sources(&["plan".into()], true, true).is_err());
    }
}
